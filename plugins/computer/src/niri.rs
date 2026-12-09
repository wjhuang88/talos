//! Explicit, session-bound niri window inventory.
use serde::Deserialize;
use serde::de::DeserializeOwned;
use std::collections::{HashMap, HashSet};
use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use uuid::Uuid;

#[derive(Deserialize)]
struct NativeWindow {
    id: u64,
}

#[derive(Deserialize)]
struct Inventory {
    #[serde(rename = "Windows")]
    windows: Vec<NativeWindow>,
}

impl Inventory {
    fn validate(&self) -> io::Result<()> {
        let mut seen = HashSet::new();
        if self.windows.len() > 165 || self.windows.iter().any(|w| !seen.insert(w.id)) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(())
    }
}

#[derive(Deserialize)]
struct Reply<T> {
    #[serde(rename = "Ok")]
    result: T,
}

/// A compositor connection supplied by the trusted caller. An I/O failure
/// invalidates the instance and all references issued through it.
pub struct NiriSession {
    stream: Option<UnixStream>,
    windows: HashMap<u64, Uuid>,
}

impl NiriSession {
    /// Bind an already-connected socket. Construction performs no desktop query.
    pub fn new(stream: UnixStream) -> Self {
        Self {
            stream: Some(stream),
            windows: HashMap::new(),
        }
    }

    /// Enumerate windows under the caller's inventory authorization.
    /// Results contain opaque identifiers scoped to this connection.
    pub fn inventory(
        &mut self,
        deadline: Instant,
        cancelled: &AtomicBool,
    ) -> io::Result<Vec<Uuid>> {
        let reply: Inventory = self.exchange(b"\"Windows\"\n", deadline, cancelled)?;
        reply.validate()?;
        let mut next = HashMap::new();
        let mut tokens = Vec::new();
        for window in reply.windows {
            let token = if let Some(token) = self.windows.get(&window.id) {
                *token
            } else {
                let mut random = [0; 16];
                std::fs::File::open("/dev/urandom")?.read_exact(&mut random)?;
                uuid::Builder::from_random_bytes(random).into_uuid()
            };
            next.insert(window.id, token);
            tokens.push(token);
        }
        if cancelled.load(Ordering::Acquire) || Instant::now() >= deadline {
            return Err(io::ErrorKind::Interrupted.into());
        }
        self.windows = next;
        Ok(tokens)
    }

    /// Focus a previously inventoried target with a caller-supplied cancellation flag.
    /// An uncertain result after dispatch must never be retried automatically.
    pub fn focus(
        &mut self,
        target: Uuid,
        deadline: Instant,
        cancelled: &AtomicBool,
    ) -> Result<(), FocusFailure> {
        let stopped = || cancelled.load(Ordering::Acquire) || Instant::now() >= deadline;
        if stopped() {
            return Err(FocusFailure::CancelledBeforeEffect);
        }
        let id = self
            .windows
            .iter()
            .find_map(|(id, token)| (*token == target).then_some(*id))
            .ok_or(FocusFailure::StaleTarget)?;
        let inventory: Inventory = self
            .exchange(b"\"Windows\"\n", deadline, cancelled)
            .map_err(|_| {
                if stopped() {
                    FocusFailure::CancelledBeforeEffect
                } else {
                    FocusFailure::Unavailable
                }
            })?;
        inventory
            .validate()
            .map_err(|_| FocusFailure::Unavailable)?;
        if !inventory.windows.iter().any(|window| window.id == id) {
            self.windows.remove(&id);
            return Err(FocusFailure::StaleTarget);
        }
        let request = format!("{{\"Action\":{{\"FocusWindow\":{{\"id\":{id}}}}}}}\n");
        if stopped() {
            return Err(FocusFailure::CancelledBeforeEffect);
        }
        let mut wrote_action = false;
        let ack: String = self
            .exchange_tracked(request.as_bytes(), deadline, cancelled, &mut wrote_action)
            .map_err(|_| {
                if wrote_action {
                    FocusFailure::Indeterminate
                } else if stopped() {
                    FocusFailure::CancelledBeforeEffect
                } else {
                    FocusFailure::Unavailable
                }
            })?;
        if ack != "Handled" || stopped() {
            return Err(FocusFailure::Indeterminate);
        }
        #[derive(Deserialize)]
        struct Focused {
            #[serde(rename = "FocusedWindow")]
            window: Option<NativeWindow>,
        }
        let focused: Focused = self
            .exchange(b"\"FocusedWindow\"\n", deadline, cancelled)
            .map_err(|_| FocusFailure::Indeterminate)?;
        if !stopped() && focused.window.is_some_and(|window| window.id == id) {
            Ok(())
        } else {
            Err(FocusFailure::Indeterminate)
        }
    }

    fn exchange<T: DeserializeOwned>(
        &mut self,
        request: &[u8],
        deadline: Instant,
        cancelled: &AtomicBool,
    ) -> io::Result<T> {
        self.exchange_tracked(request, deadline, cancelled, &mut false)
    }

    fn exchange_tracked<T: DeserializeOwned>(
        &mut self,
        mut request: &[u8],
        deadline: Instant,
        cancelled: &AtomicBool,
        wrote: &mut bool,
    ) -> io::Result<T> {
        let mut stream = self.stream.take().ok_or(io::ErrorKind::NotConnected)?;
        let remaining = || {
            deadline
                .checked_duration_since(Instant::now())
                .filter(|time| !time.is_zero())
                .ok_or(io::ErrorKind::TimedOut)
        };

        while !request.is_empty() {
            stream.set_write_timeout(Some(remaining()?))?;
            if cancelled.load(Ordering::Acquire) {
                return Err(io::ErrorKind::Interrupted.into());
            }
            let written = stream.write(request)?;
            if written == 0 {
                return Err(io::ErrorKind::WriteZero.into());
            }
            *wrote = true;
            request = &request[written..];
        }
        let mut bytes = Vec::new();
        let mut buffer = [0; 8192];
        loop {
            if cancelled.load(Ordering::Acquire) {
                return Err(io::ErrorKind::Interrupted.into());
            }
            stream.set_read_timeout(Some(remaining()?.min(Duration::from_millis(50))))?;
            let count = match stream.read(&mut buffer) {
                Err(err)
                    if matches!(
                        err.kind(),
                        io::ErrorKind::TimedOut
                            | io::ErrorKind::WouldBlock
                            | io::ErrorKind::Interrupted
                    ) =>
                {
                    continue;
                }
                result => result?,
            };
            if count == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            if bytes.len() + count > 1024 * 1024 {
                return Err(io::ErrorKind::InvalidData.into());
            }
            bytes.extend_from_slice(&buffer[..count]);
            if bytes.ends_with(b"\n") {
                break;
            }
        }
        let reply: Reply<T> = serde_json::from_slice(&bytes)?;
        remaining()?;
        self.stream = Some(stream);
        Ok(reply.result)
    }
}

/// Native focus outcome before or after potential dispatch.
#[derive(Debug, PartialEq, Eq)]
pub enum FocusFailure {
    /// The caller withdrew permission or the deadline elapsed before the action.
    CancelledBeforeEffect,
    /// The observed window is no longer available in this session.
    StaleTarget,
    /// The compositor could not be queried before dispatch.
    Unavailable,
    /// The action may have taken effect.
    Indeterminate,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};

    #[test]
    fn prewrite_cancel_leaves_peer_without_action_bytes() {
        let (client, mut peer) = UnixStream::pair().expect("socket pair");
        let mut session = NiriSession::new(client);
        let mut written = false;
        let result: io::Result<String> = session.exchange_tracked(
            b"action",
            Instant::now() + Duration::from_secs(5),
            &AtomicBool::new(true),
            &mut written,
        );
        assert_eq!(
            result.expect_err("cancelled").kind(),
            io::ErrorKind::Interrupted
        );
        assert!(!written);
        assert_eq!(peer.read(&mut [0]).expect("closed socket"), 0);
    }

    #[test]
    fn duplicate_inventory_neither_updates_tokens_nor_dispatches_focus() {
        let (client, peer) = UnixStream::pair().expect("socket pair");
        let mut session = NiriSession::new(client);
        std::thread::scope(|scope| {
            scope.spawn(move || {
                let mut peer = BufReader::new(peer);
                for ids in [vec![9], vec![10, 10], vec![9, 9]] {
                    let mut line = String::new();
                    peer.read_line(&mut line).expect("inventory request");
                    assert_eq!(line, "\"Windows\"\n");
                    let windows: Vec<_> = ids
                        .into_iter()
                        .map(|id| serde_json::json!({"id":id}))
                        .collect();
                    writeln!(
                        peer.get_mut(),
                        "{}",
                        serde_json::json!({"Ok":{"Windows":windows}})
                    )
                    .expect("reply");
                }
                let mut line = String::new();
                assert_eq!(peer.read_line(&mut line).expect("end of session"), 0);
            });
            let deadline = Instant::now() + Duration::from_secs(5);
            let flag = AtomicBool::new(false);
            let token = session.inventory(deadline, &flag).expect("inventory")[0];
            assert!(session.inventory(deadline, &flag).is_err());
            assert_eq!(session.windows, HashMap::from([(9, token)]));
            assert_eq!(
                session.focus(token, deadline, &flag),
                Err(FocusFailure::Unavailable)
            );
            drop(session);
        });
    }

    #[test]
    fn action_disconnect_and_revocation_never_replay() {
        for revoke in [false, true] {
            let (client, peer) = UnixStream::pair().expect("socket pair");
            let mut session = NiriSession::new(client);
            let cancelled = AtomicBool::new(false);
            let deadline = Instant::now() + Duration::from_secs(10);
            std::thread::scope(|scope| {
                let flag = &cancelled;
                scope.spawn(move || {
                    let mut peer = BufReader::new(peer);
                    for _ in 0..2 {
                        let mut line = String::new();
                        peer.read_line(&mut line).expect("inventory request");
                        assert_eq!(line, "\"Windows\"\n");
                        peer.get_mut()
                            .write_all(b"{\"Ok\":{\"Windows\":[{\"id\":9}]}}\n")
                            .expect("inventory reply");
                    }
                    let mut line = String::new();
                    peer.read_line(&mut line).expect("action");
                    assert_eq!(line, "{\"Action\":{\"FocusWindow\":{\"id\":9}}}\n");
                    if revoke {
                        flag.store(true, Ordering::Release);
                        // No reply: cancellation must close this connection.
                        line.clear();
                        assert_eq!(peer.read_line(&mut line).expect("disconnect"), 0);
                    }
                });
                let token = session.inventory(deadline, &cancelled).expect("tokens")[0];
                assert_eq!(
                    session.focus(token, deadline, &cancelled),
                    Err(FocusFailure::Indeterminate)
                );
                assert!(session.stream.is_none());
            });
        }
    }
}
