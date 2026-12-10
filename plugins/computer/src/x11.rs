//! Pixel layout validation for the XComposite window capture adapter.
mod bounded_stream;
mod connection;
type CaptureConnection = x11rb::rust_connection::RustConnection<bounded_stream::BoundedStream>;
mod target;
pub use target::{
    CaptureReceipt, CapturedFrame, ObservationRequest, ObservedWindow, SnapshotRef,
    with_observed_window,
};
use x11rb::protocol::xproto::{Format, GetImageReply, ImageOrder, VisualClass, Visualtype};

/// A validated TrueColor layout for one bounded window image.
pub struct WindowImageLayout {
    bytes: usize,
    order: ImageOrder,
}

impl WindowImageLayout {
    /// Qualify the drawable's setup format and visual before requesting image data.
    pub fn new(
        dimensions: (u16, u16),
        format: &Format,
        visual: &Visualtype,
        order: ImageOrder,
        byte_budget: usize,
    ) -> Option<Self> {
        if format.depth != 24
            || format.bits_per_pixel != 32
            || !matches!(format.scanline_pad, 8 | 16 | 32)
            || visual.class != VisualClass::TRUE_COLOR
            || (visual.red_mask, visual.green_mask, visual.blue_mask) != (0xff0000, 0xff00, 0xff)
            || ![ImageOrder::LSB_FIRST, ImageOrder::MSB_FIRST].contains(&order)
        {
            return None;
        }
        // Every supported row occupies a whole number of 32-bit scanline units.
        let bytes = usize::from(dimensions.0)
            .checked_mul(usize::from(dimensions.1))?
            .checked_mul(4)?;
        (bytes > 0 && bytes <= byte_budget).then_some(Self { bytes, order })
    }

    /// Convert a named pixmap reply to opaque RGBA in place, rejecting size or depth drift.
    pub fn into_rgba(&self, reply: GetImageReply) -> Option<Vec<u8>> {
        if reply.depth != 24 || reply.data.len() != self.bytes {
            return None;
        }
        let mut data = reply.data;
        for pixel in data.as_chunks_mut::<4>().0 {
            let [a, b, c, d] = *pixel;
            let rgba = if self.order == ImageOrder::LSB_FIRST {
                [c, b, a, 255]
            } else {
                [b, c, d, 255]
            };
            *pixel = rgba;
        }
        Some(data)
    }
}

/// Read one already-authorized, redirected window backing pixmap on its dedicated connection.
/// The caller owns redirect cleanup and must revalidate the live target before disclosure.
fn read_backing_pixmap(
    connection: &CaptureConnection,
    pixmap: u32,
    dimensions: (u16, u16),
    layout: &WindowImageLayout,
) -> std::io::Result<Vec<u8>> {
    use std::io::{Error, ErrorKind};
    use x11rb::protocol::xproto::{ConnectionExt, ImageFormat};

    let geometry = connection
        .get_geometry(pixmap)
        .map_err(Error::other)?
        .reply()
        .map_err(Error::other)?;
    if geometry.depth != 24 || (geometry.width, geometry.height) != dimensions {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "X11 backing geometry changed",
        ));
    }
    connection.stream().limit_payload(layout.bytes);
    let reply = connection
        .get_image(
            ImageFormat::Z_PIXMAP,
            pixmap,
            0,
            0,
            dimensions.0,
            dimensions.1,
            u32::MAX,
        )
        .map_err(Error::other)?
        .reply()
        .map_err(Error::other)?;
    connection
        .stream()
        .limit_payload(connection::METADATA_LIMIT);
    layout
        .into_rgba(reply)
        .ok_or_else(|| Error::new(ErrorKind::InvalidData, "unexpected X11 image layout"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn format() -> Format {
        Format {
            depth: 24,
            bits_per_pixel: 32,
            scanline_pad: 32,
        }
    }

    fn visual() -> Visualtype {
        Visualtype {
            class: VisualClass::TRUE_COLOR,
            red_mask: 0xff0000,
            green_mask: 0xff00,
            blue_mask: 0xff,
            ..Default::default()
        }
    }

    #[test]
    fn converts_both_server_orders_in_place() {
        for (order, data) in [
            (ImageOrder::LSB_FIRST, vec![3, 2, 1, 17]),
            (ImageOrder::MSB_FIRST, vec![17, 1, 2, 3]),
        ] {
            let layout = WindowImageLayout::new((1, 1), &format(), &visual(), order, 4).unwrap();
            let reply = GetImageReply {
                depth: 24,
                data,
                ..Default::default()
            };
            assert_eq!(layout.into_rgba(reply).unwrap(), [1, 2, 3, 255]);
        }
    }

    #[test]
    fn rejects_budget_visual_and_reply_mismatches() {
        let layout = |dims, visual: &Visualtype, budget| {
            WindowImageLayout::new(dims, &format(), visual, ImageOrder::LSB_FIRST, budget)
        };
        assert!(layout((160, 120), &visual(), 76_799).is_none());
        assert!(layout((0, 1), &visual(), 4).is_none());
        assert!(
            layout(
                (1, 1),
                &Visualtype {
                    red_mask: 0xff,
                    ..visual()
                },
                4
            )
            .is_none()
        );
        let valid = layout((1, 1), &visual(), 4).unwrap();
        for (depth, bytes) in [(32, 4), (24, 3), (24, 8)] {
            assert!(
                valid
                    .into_rgba(GetImageReply {
                        depth,
                        data: vec![0; bytes],
                        ..Default::default()
                    })
                    .is_none()
            );
        }
    }
}
