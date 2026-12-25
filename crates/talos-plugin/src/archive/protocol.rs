//! Shared decoding for offline recordings and live Computer exchanges (ADR-146, ADR-155).
pub(super) mod computer;

use super::native::{read_local, valid_capability};
use schemars::JsonSchema;
use serde::Deserialize;
use std::{path::Path, time::Instant};

const MAX_RECORDING: usize = 1024 * 1024;
const HANDSHAKE: usize = 1024;
const MAX_FRAME: usize = 64 * 1024;
const MAX_CALLS: u32 = 32;

/// A failed offline check. Diagnostics never include recording data or paths.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ProtocolError {
    /// The input could not be read as a bounded regular file.
    #[error("expected a regular local recording of at most 1 MiB")]
    File,
    /// No request is awaiting a reply, but the recording is invalid.
    #[error("invalid helper protocol recording")]
    Invalid,
    /// A request lacks a matching reply. Do not infer an effect or retry it.
    #[error("helper reply indeterminate")]
    Indeterminate,
    /// The checker itself was interrupted, independently of recorded events.
    #[error("helper protocol check interrupted")]
    Interrupted,
}

use ProtocolError::{Indeterminate, Interrupted, Invalid};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Handshake {
    session: String,
    major: u32,
    minor: u32,
    capability: String,
    max_frame: usize,
}

impl Handshake {
    fn agrees(&self, capability: &str, limit: usize) -> bool {
        (self.major, self.minor) == (1, 0)
            && self.capability == capability
            && (HANDSHAKE..=limit).contains(&self.max_frame)
    }
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Reply {
    session: String,
    id: u32,
    payload: String,
}

// Only these messages can advance a successful recording. A cancel, including
// one with a timeout reason, always ends the exchange at the current state.
#[derive(Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
enum Frame {
    Hello(Handshake),
    Ready(Handshake),
    Request {
        session: String,
        id: u32,
        timeout_ms: u32,
        payload: String,
    },
    Result(Reply),
    Error(Reply),
    Stop {
        session: String,
    },
    Stopped {
        session: String,
    },
}

fn decode(input: &mut &[u8], limit: usize, schema: &jsonschema::Validator) -> Option<Frame> {
    let len = u32::from_be_bytes(input.split_off(..4)?.try_into().ok()?) as usize;
    if !(1..=limit).contains(&len) {
        return None;
    }
    let body = input.split_off(..len)?;
    // Decode directly first. Converting to a Value first would merge repeated
    // keys, including escaped aliases. The schema checks the original shape.
    let frame = serde_json::from_slice(body).ok()?;
    let value = serde_json::from_slice(body).ok()?;
    schema.is_valid(&value).then_some(frame)
}

fn valid_payload(text: &str) -> bool {
    (1..=16 * 1024).contains(&text.len())
}

fn valid_nonce(nonce: &str) -> bool {
    nonce.len() == 32
        && nonce.as_bytes() != [b'0'; 32]
        && nonce.bytes().all(|b| matches!(b,b'0'..=b'9'|b'a'..=b'f'))
}

fn schema() -> Result<jsonschema::Validator, ProtocolError> {
    let schema = serde_json::to_value(schemars::schema_for!(Frame)).map_err(|_| Invalid)?;
    jsonschema::validator_for(&schema).map_err(|_| Invalid)
}

fn inspect(
    mut bytes: &[u8],
    capability: &str,
    check: &dyn Fn() -> Result<(), ProtocolError>,
) -> Result<String, ProtocolError> {
    let validator = schema()?;
    let mut next = |limit, failure| {
        check()?;
        let frame = decode(&mut bytes, limit, &validator);
        check()?;
        frame.ok_or(failure)
    };
    let Frame::Hello(hello) = next(HANDSHAKE, Invalid)? else {
        return Err(Invalid);
    };
    if !hello.agrees(capability, MAX_FRAME) || !valid_nonce(&hello.session) {
        return Err(Invalid);
    }
    let Frame::Ready(ready) = next(HANDSHAKE, Invalid)? else {
        return Err(Invalid);
    };
    if ready.session != hello.session || !ready.agrees(capability, hello.max_frame) {
        return Err(Invalid);
    }
    let limit = ready.max_frame;
    let mut calls = 0;
    let mut errors = 0;
    loop {
        match next(limit, Invalid)? {
            Frame::Stop { session } if calls > 0 && session == hello.session => break,
            Frame::Request {
                session,
                id,
                timeout_ms,
                payload,
            } if calls < MAX_CALLS
                && id == calls + 1
                && session == hello.session
                && (1..=60_000).contains(&timeout_ms)
                && valid_payload(&payload) =>
            {
                calls = id;
            }
            _ => return Err(Invalid),
        }
        let reply = match next(limit, Indeterminate)? {
            Frame::Result(reply) => reply,
            Frame::Error(reply) => {
                errors += 1;
                reply
            }
            _ => return Err(Indeterminate),
        };
        if reply.session != hello.session || reply.id != calls || !valid_payload(&reply.payload) {
            return Err(Indeterminate);
        }
    }
    match next(limit, Invalid)? {
        Frame::Stopped { session } if session == hello.session && bytes.is_empty() => Ok(format!(
            "offline-only protocol=1.0 requests={calls} results={} errors={errors}\n",
            calls - errors
        )),
        _ => Err(Invalid),
    }
}

/// Check a synthetic helper recording against an expected native capability.
///
/// Use a stable, operator-controlled local directory. Reads and frame checks
/// have a cooperative deadline. A valid recording establishes message order
/// and counts only. It cannot authenticate a peer or authorize execution.
pub fn check_protocol(
    path: &Path,
    capability: &str,
    cancelled: impl Fn() -> bool,
) -> Result<String, ProtocolError> {
    let start = Instant::now();
    let timeout = crate::ResolutionLimits::default().timeout;
    let check = || {
        if cancelled() || start.elapsed() >= timeout {
            return Err(Interrupted);
        }
        Ok(())
    };
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        check()?;
        if !valid_capability(capability) {
            return Err(Invalid);
        }
        let bytes = read_local(path, MAX_RECORDING, || ProtocolError::File, &check)?;
        check()?;
        inspect(&bytes, capability, &check)
    }))
    .map_err(|_| Interrupted)?
}

#[cfg(test)]
mod tests;
