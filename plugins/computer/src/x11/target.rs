//! Single-target observation on a dedicated X11 connection.
use super::{WindowImageLayout, connection::with_connection, read_backing_pixmap};
use crate::WindowRef;
use std::io::Read;
use std::{
    io::{self, Error, ErrorKind},
    os::unix::net::UnixStream,
    time::Instant,
};
use uuid::Uuid;
use x11rb::{
    connection::Connection,
    protocol::{
        composite,
        xproto::{
            ChangeWindowAttributesAux, ConnectionExt, EventMask, MapState, Window, WindowClass,
        },
    },
};

/// A captured window frame. Raw pixels stay separate from its serializable receipt.
pub struct CapturedFrame {
    /// Window and snapshot identity and source dimensions.
    pub receipt: CaptureReceipt,
    /// Opaque RGBA, in row-major order from the top left.
    pub rgba: Vec<u8>,
}

/// Metadata for the v1 observed success payload.
#[derive(serde::Serialize)]
pub struct CaptureReceipt {
    /// Snapshot distinct from the inventory token.
    pub observation: SnapshotRef,
    /// Width in source pixels.
    pub width: u32,
    /// Height in source pixels.
    pub height: u32,
    /// This pixel-only backend reports no accessibility elements.
    pub elements: [Uuid; 0],
}

/// Identity of a single captured snapshot of an inventoried window.
#[derive(serde::Serialize)]
pub struct SnapshotRef {
    /// Session and window of the original observation request.
    pub window: WindowRef,
    /// Fresh identity for the returned frame.
    pub observation: Uuid,
}

fn fresh_id() -> io::Result<Uuid> {
    let mut random = [0; 16];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut random)?;
    Ok(uuid::Builder::from_random_bytes(random).into_uuid())
}

/// An observation usable only during the lifetime of its dedicated connection.
pub struct ObservedWindow<'a> {
    revoked: &'a std::sync::atomic::AtomicBool,
    deadline: Instant,
    connection: &'a super::CaptureConnection,
    reference: WindowRef,
    window: Window,
    dimensions: (u16, u16),
    layout: WindowImageLayout,
}

/// Limits and identity supplied by the trusted host for a fresh observation.
pub struct ObservationRequest<'a> {
    /// Live host withdrawal signal, including while waiting on X11.
    pub revoked: &'a std::sync::atomic::AtomicBool,
    /// Host session that authorized inventory.
    pub session: Uuid,
    /// Native candidate from trusted discovery.
    pub locator: Window,
    /// Maximum bytes authorized for the decoded frame.
    pub byte_budget: usize,
}

/// Observe a candidate on an authorized transport before binding an operation to it.
/// The numeric locator alone confers no capture authority. The caller must authorize
/// this fresh observation before capture. Only viewable, direct, leaf windows qualify.
pub fn with_observed_window<T>(
    socket: UnixStream,
    screen: usize,
    auth: (Vec<u8>, Vec<u8>),
    deadline: Instant,
    request: ObservationRequest<'_>,
    operation: impl FnOnce(ObservedWindow<'_>) -> io::Result<T>,
) -> io::Result<T> {
    with_connection(
        socket,
        screen,
        auth,
        deadline,
        request.revoked,
        |connection| {
            let ObservationRequest {
                session,
                locator,
                byte_budget,
                ..
            } = request;
            let root = &connection.setup().roots[screen];
            if connection.setup().roots.iter().any(|s| s.root == locator) {
                return Err(ErrorKind::PermissionDenied.into());
            }
            let mask = EventMask::STRUCTURE_NOTIFY | EventMask::SUBSTRUCTURE_NOTIFY;
            connection
                .change_window_attributes(
                    locator,
                    &ChangeWindowAttributesAux::new().event_mask(mask),
                )
                .map_err(Error::other)?
                .check()
                .map_err(Error::other)?;
            let tree = connection
                .query_tree(locator)
                .map_err(Error::other)?
                .reply()
                .map_err(Error::other)?;
            let attributes = connection
                .get_window_attributes(locator)
                .map_err(Error::other)?
                .reply()
                .map_err(Error::other)?;
            let geometry = connection
                .get_geometry(locator)
                .map_err(Error::other)?
                .reply()
                .map_err(Error::other)?;
            if tree.parent != root.root
                || !tree.children.is_empty()
                || geometry.border_width != 0
                || attributes.map_state != MapState::VIEWABLE
                || attributes.class != WindowClass::INPUT_OUTPUT
            {
                return Err(ErrorKind::Unsupported.into());
            }
            let dimensions = (geometry.width, geometry.height);
            let format = connection
                .setup()
                .pixmap_formats
                .iter()
                .find(|f| f.depth == geometry.depth)
                .ok_or(ErrorKind::Unsupported)?;
            let visual = root
                .allowed_depths
                .iter()
                .filter(|d| d.depth == geometry.depth)
                .flat_map(|d| &d.visuals)
                .find(|v| v.visual_id == attributes.visual)
                .ok_or(ErrorKind::Unsupported)?;
            let layout = WindowImageLayout::new(
                dimensions,
                format,
                visual,
                connection.setup().image_byte_order,
                byte_budget,
            )
            .ok_or(ErrorKind::Unsupported)?;
            let target = ObservedWindow {
                revoked: request.revoked,
                deadline,
                reference: WindowRef {
                    session,
                    window: fresh_id()?,
                },
                connection,
                window: locator,
                dimensions,
                layout,
            };
            target.check_generation()?;
            operation(target)
        },
    )
}

impl ObservedWindow<'_> {
    /// Identity returned to the trusted inventory caller for this observation.
    pub fn reference(&self) -> WindowRef {
        self.reference
    }

    fn check_grant(
        &self,
        requested: WindowRef,
        authorized: &impl Fn(WindowRef) -> bool,
    ) -> io::Result<()> {
        if self.reference != requested
            || !authorized(requested)
            || self.revoked.load(std::sync::atomic::Ordering::Acquire)
        {
            return Err(ErrorKind::PermissionDenied.into());
        }
        if Instant::now() >= self.deadline {
            return Err(ErrorKind::TimedOut.into());
        }
        Ok(())
    }

    fn check_generation(&self) -> io::Result<()> {
        // A round trip fences structure notifications before inspecting the queue.
        self.connection
            .get_window_attributes(self.window)
            .map_err(Error::other)?
            .reply()
            .map_err(Error::other)?;
        if self
            .connection
            .poll_for_event()
            .map_err(Error::other)?
            .is_some()
        {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "X11 window observation invalidated",
            ));
        }
        Ok(())
    }

    /// Capture once and recheck the caller's live grant before returning the RGBA bytes.
    pub fn capture(
        self,
        requested: WindowRef,
        authorized: impl Fn(WindowRef) -> bool,
    ) -> io::Result<CapturedFrame> {
        self.check_grant(requested, &authorized)?;
        self.check_generation()?;
        let c = self.connection;
        composite::query_version(c, 0, 4)
            .map_err(Error::other)?
            .reply()
            .map_err(Error::other)?;
        composite::redirect_window(c, self.window, composite::Redirect::AUTOMATIC)
            .map_err(Error::other)?
            .check()
            .map_err(Error::other)?;
        // An early error drops the dedicated connection, destroying all of its X resources.
        let pixmap = c.generate_id().map_err(Error::other)?;
        composite::name_window_pixmap(c, self.window, pixmap)
            .map_err(Error::other)?
            .check()
            .map_err(Error::other)?;
        let pixels = read_backing_pixmap(c, pixmap, self.dimensions, &self.layout)?;
        c.free_pixmap(pixmap)
            .map_err(Error::other)?
            .check()
            .map_err(Error::other)?;
        composite::unredirect_window(c, self.window, composite::Redirect::AUTOMATIC)
            .map_err(Error::other)?
            .check()
            .map_err(Error::other)?;
        let observation = fresh_id()?;
        self.check_generation()?;
        self.check_grant(requested, &authorized)?;
        Ok(CapturedFrame {
            receipt: CaptureReceipt {
                observation: SnapshotRef {
                    window: requested,
                    observation,
                },
                width: self.dimensions.0.into(),
                height: self.dimensions.1.into(),
                elements: [],
            },
            rgba: pixels,
        })
    }
}
