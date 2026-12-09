//! Deadline enforcement for a dedicated, caller-authorized X11 transport.
use std::{
    io,
    net::Shutdown,
    os::unix::net::UnixStream,
    sync::mpsc::{self, RecvTimeoutError},
    thread,
    time::Instant,
};
use x11rb::rust_connection::{DefaultStream, RustConnection};

/// Run setup, X requests and cleanup under one absolute deadline.
///
/// The caller supplies a dedicated socket and its authentication data. Closing the
/// socket interrupts a blocked protocol read even when the server stays connected.
pub(super) fn with_connection<T>(
    socket: UnixStream,
    screen: usize,
    auth: (Vec<u8>, Vec<u8>),
    deadline: Instant,
    operation: impl FnOnce(&RustConnection) -> io::Result<T>,
) -> io::Result<T> {
    if Instant::now() >= deadline {
        return Err(io::ErrorKind::TimedOut.into());
    }
    let interrupt = socket.try_clone()?;
    let (done, completed) = mpsc::channel::<()>();
    thread::scope(|scope| {
        let watchdog = thread::Builder::new().spawn_scoped(scope, move || {
            if completed.recv_timeout(deadline.saturating_duration_since(Instant::now()))
                == Err(RecvTimeoutError::Timeout)
            {
                interrupt.shutdown(Shutdown::Both)?;
            }
            Ok::<_, io::Error>(())
        })?;
        // Keep the sender inside this closure so unwinding also wakes the watchdog.
        let result = (move || {
            let _done = done;
            let (stream, _) = DefaultStream::from_unix_stream(socket)?;
            let connection =
                RustConnection::connect_to_stream_with_auth_info(stream, screen, auth.0, auth.1)
                    .map_err(io::Error::other)?;
            operation(&connection)
        })();
        watchdog
            .join()
            .map_err(|_| io::Error::other("X11 watchdog panicked"))??;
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
    fn silent_peer_cannot_hold_setup_open() {
        let (client, mut server) = UnixStream::pair().unwrap();
        let deadline = Instant::now() + Duration::from_millis(100);
        let result: io::Result<()> = with_connection(client, 0, (vec![], vec![]), deadline, |_| {
            panic!("silent server completed X11 setup");
        });
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::TimedOut);
        let mut received = Vec::new();
        server.read_to_end(&mut received).unwrap();
        // Scheduling may consume the deadline before the handshake writes anything.
        assert!(received.len() <= 12);
    }
}
