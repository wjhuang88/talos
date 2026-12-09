//! Deadline enforcement for a dedicated, caller-authorized X11 transport.
use std::{
    io,
    net::Shutdown,
    os::unix::net::UnixStream,
    sync::atomic::{AtomicBool, Ordering},
    sync::mpsc::{self, RecvTimeoutError},
    thread,
    time::{Duration, Instant},
};
use x11rb::rust_connection::{DefaultStream, RustConnection};

pub(super) const METADATA_LIMIT: usize = 256 * 1024;

/// Run setup, X requests and cleanup under one absolute deadline.
///
/// The caller supplies a dedicated socket and its authentication data. Closing the
/// socket interrupts a blocked protocol read even when the server stays connected.
pub(super) fn with_connection<T>(
    socket: UnixStream,
    screen: usize,
    auth: (Vec<u8>, Vec<u8>),
    deadline: Instant,
    revoked: &AtomicBool,
    operation: impl FnOnce(&super::CaptureConnection) -> io::Result<T>,
) -> io::Result<T> {
    if revoked.load(Ordering::Acquire) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    if Instant::now() >= deadline {
        return Err(io::ErrorKind::TimedOut.into());
    }
    let interrupt = socket.try_clone()?;
    let (done, completed) = mpsc::channel::<()>();
    thread::scope(|scope| {
        let watchdog = thread::Builder::new().spawn_scoped(scope, move || {
            loop {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if revoked.load(Ordering::Acquire) || remaining.is_zero() {
                    interrupt.shutdown(Shutdown::Both)?;
                    break;
                }
                match completed.recv_timeout(remaining.min(Duration::from_millis(25))) {
                    Err(RecvTimeoutError::Timeout) => continue,
                    _ => break,
                }
            }
            Ok::<_, io::Error>(())
        })?;
        // Keep the sender inside this closure so unwinding also wakes the watchdog.
        let result = (move || {
            let _done = done;
            let (stream, _) = DefaultStream::from_unix_stream(socket)?;
            let connection = RustConnection::connect_to_stream_with_auth_info(
                super::bounded_stream::BoundedStream::new(stream),
                screen,
                auth.0,
                auth.1,
            )
            .map_err(io::Error::other)?;
            connection.stream().limit_payload(METADATA_LIMIT);
            operation(&connection)
        })();
        watchdog
            .join()
            .map_err(|_| io::Error::other("X11 watchdog panicked"))??;
        if revoked.load(Ordering::Acquire) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        if Instant::now() >= deadline {
            return Err(io::ErrorKind::TimedOut.into());
        }
        result
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::Read, time::Duration};

    #[test]
    fn withdrawal_interrupts_an_outstanding_get_image() {
        use std::io::Write;
        use x11rb::protocol::xproto::{
            ConnectionExt, GET_IMAGE_REQUEST, ImageFormat, Screen, Setup,
        };
        use x11rb::x11_utils::Serialize;

        let (client, mut server) = UnixStream::pair().unwrap();
        let revoked = AtomicBool::new(false);
        thread::scope(|scope| {
            scope.spawn(|| {
                let mut handshake = [0; 12];
                server.read_exact(&mut handshake).unwrap();
                let mut setup = Setup {
                    status: 1,
                    protocol_major_version: 11,
                    resource_id_base: 0x100000,
                    resource_id_mask: 0xffff,
                    maximum_request_length: u16::MAX,
                    roots: vec![Screen::default()],
                    ..Default::default()
                };
                setup.length = ((setup.serialize().len() - 8) / 4).try_into().unwrap();
                server.write_all(&setup.serialize()).unwrap();
                let mut request = [0; 20];
                server.read_exact(&mut request).unwrap();
                assert_eq!(request[0], GET_IMAGE_REQUEST);
                revoked.store(true, Ordering::Release);
                // Keep the peer alive without answering until the client closes its socket.
                assert_eq!(server.read(&mut [0]).unwrap(), 0);
            });
            let result = with_connection(
                client,
                0,
                (vec![], vec![]),
                Instant::now() + Duration::from_secs(10),
                &revoked,
                |c| {
                    c.get_image(ImageFormat::Z_PIXMAP, 1, 0, 0, 1, 1, u32::MAX)
                        .map_err(io::Error::other)?
                        .reply()
                        .map_err(io::Error::other)
                },
            );
            assert_eq!(result.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
        });
    }

    #[test]
    fn live_revocation_interrupts_wait_for_silent_peer() {
        let (client, mut server) = UnixStream::pair().unwrap();
        let revoked = AtomicBool::new(false);
        thread::scope(|scope| {
            scope.spawn(|| {
                let mut setup = [0; 12];
                server.read_exact(&mut setup).unwrap();
                revoked.store(true, Ordering::Release);
            });
            let result: io::Result<()> = with_connection(
                client,
                0,
                (vec![], vec![]),
                Instant::now() + Duration::from_secs(60),
                &revoked,
                |_| panic!("silent server completed setup"),
            );
            assert_eq!(result.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
        });
    }

    #[test]
    fn silent_peer_cannot_hold_setup_open() {
        let (client, mut server) = UnixStream::pair().unwrap();
        let deadline = Instant::now() + Duration::from_millis(100);
        let result: io::Result<()> = with_connection(
            client,
            0,
            (vec![], vec![]),
            deadline,
            &AtomicBool::new(false),
            |_| {
                panic!("silent server completed X11 setup");
            },
        );
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::TimedOut);
        let mut received = Vec::new();
        server.read_to_end(&mut received).unwrap();
        // Scheduling may consume the deadline before the handshake writes anything.
        assert!(received.len() <= 12);
    }
}
