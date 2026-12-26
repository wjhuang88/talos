//! Closed host-side ADR-146 exchanges. No I/O, policy or activation.
use super::{
    Frame, HANDSHAKE, Indeterminate, Invalid, MAX_CALLS, MAX_FRAME, ProtocolError, decode,
    valid_payload,
};
use serde_json::json;

#[derive(PartialEq)]
enum Phase {
    New,
    Negotiating,
    Idle,
    Waiting,
    Stopping,
    Ended,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Computer,
    Browser,
}

impl Kind {
    fn capability(self) -> &'static str {
        match self {
            Self::Computer => "computer",
            Self::Browser => "browser",
        }
    }

    fn offer(self) -> usize {
        match self {
            Self::Computer => MAX_FRAME,
            Self::Browser => 16 * 1024,
        }
    }
}

struct Exchange {
    kind: Kind,
    session: String,
    schema: jsonschema::Validator,
    phase: Phase,
    limit: usize,
    id: u32,
}

/// The exact domain text from a matching reply. The caller must still
/// validate the payload and the effect against the authorized operation.
pub enum ComputerReply {
    /// An asserted success.
    Result(String),
    /// A typed domain failure.
    Error(String),
}

/// Original text from an isolated Browser reply, still requiring domain validation.
pub use ComputerReply as BrowserReply;

/// One sequential Computer exchange over private pipes. Discard after any error.
pub struct ComputerProtocol(Exchange);

/// One Browser fixture session over private pipes. Discard after any error.
pub struct BrowserProtocol(Exchange);

// Keep the live capabilities distinct at the API boundary. Neither peer
// may select a different capability, deadline policy or empty-session rule.
macro_rules! live_protocol {
    ($peer:ident, $kind:ident, $reply:ident) => {
        impl $peer {
            /// Use a fresh random nonce per launch. A nonce alone cannot authenticate the peer.
            pub fn new(session: String) -> Result<Self, ProtocolError> {
                Exchange::new(session, Kind::$kind).map(Self)
            }
            /// Maximum body size to accept before allocating a response buffer.
            pub fn limit(&self) -> usize {
                self.0.limit
            }
            /// Offer protocol 1.0. All frames include a four-byte network-order length.
            pub fn hello(&mut self) -> Result<Vec<u8>, ProtocolError> {
                self.0.hello()
            }
            /// Bind the peer and the negotiated bound before sending any request.
            pub fn ready(&mut self, bytes: &[u8]) -> Result<(), ProtocolError> {
                self.0.ready(bytes)
            }
            /// Reserve the next request ID for one already admitted operation.
            pub fn request(
                &mut self,
                payload: &str,
                timeout_ms: u32,
            ) -> Result<Vec<u8>, ProtocolError> {
                self.0.request(payload, timeout_ms)
            }
            /// Check a single reply. Malformed or mismatched replies are terminal.
            pub fn reply(&mut self, bytes: &[u8]) -> Result<$reply, ProtocolError> {
                self.0.reply(bytes)
            }
            /// Request shutdown when no reply is outstanding.
            pub fn stop(&mut self) -> Result<Vec<u8>, ProtocolError> {
                self.0.stop()
            }
            /// Check the terminal message. The caller owns termination and reaping.
            pub fn stopped(&mut self, bytes: &[u8]) -> Result<(), ProtocolError> {
                self.0.stopped(bytes)
            }
        }
    };
}
live_protocol!(ComputerProtocol, Computer, ComputerReply);
live_protocol!(BrowserProtocol, Browser, BrowserReply);

impl ComputerProtocol {
    /// End a pending exchange. Even a subsequent success cannot resolve the effect.
    pub fn cancel(&mut self, timed_out: bool) -> Result<Vec<u8>, ProtocolError> {
        self.0.cancel(timed_out)
    }
}

impl Exchange {
    fn new(session: String, kind: Kind) -> Result<Self, ProtocolError> {
        if !super::valid_nonce(&session) {
            return Err(Invalid);
        }
        let schema = super::schema()?;
        Ok(Self {
            kind,
            session,
            schema,
            phase: Phase::New,
            limit: HANDSHAKE,
            id: 0,
        })
    }

    fn encode(&mut self, body: serde_json::Value, next: Phase) -> Result<Vec<u8>, ProtocolError> {
        let bytes = serde_json::to_vec(&body).map_err(|_| Invalid)?;
        if bytes.len() > self.limit {
            return Err(Invalid);
        }
        self.phase = next;
        let mut message = (bytes.len() as u32).to_be_bytes().to_vec();
        message.extend(bytes);
        Ok(message)
    }

    fn receive(&self, mut bytes: &[u8]) -> Option<Frame> {
        let frame = decode(&mut bytes, self.limit, &self.schema)?;
        bytes.is_empty().then_some(frame)
    }

    fn expect(&mut self, expected: Phase) -> Result<(), ProtocolError> {
        match std::mem::replace(&mut self.phase, Phase::Ended) {
            phase if phase == expected => Ok(()),
            Phase::Waiting => Err(Indeterminate),
            _ => Err(Invalid),
        }
    }

    fn hello(&mut self) -> Result<Vec<u8>, ProtocolError> {
        self.expect(Phase::New)?;
        self.encode(
            json!({"type":"hello","session":self.session,"major":1,"minor":0,
            "capability":self.kind.capability(),"max_frame":self.kind.offer()}),
            Phase::Negotiating,
        )
    }

    fn ready(&mut self, bytes: &[u8]) -> Result<(), ProtocolError> {
        self.expect(Phase::Negotiating)?;
        let Some(Frame::Ready(ready)) = self.receive(bytes) else {
            return Err(Invalid);
        };
        if ready.session != self.session
            || !ready.agrees(self.kind.capability(), self.kind.offer())
            || (self.kind == Kind::Browser && ready.max_frame != self.kind.offer())
        {
            return Err(Invalid);
        }
        self.limit = ready.max_frame;
        self.phase = Phase::Idle;
        Ok(())
    }

    fn request(&mut self, payload: &str, timeout_ms: u32) -> Result<Vec<u8>, ProtocolError> {
        self.expect(Phase::Idle)?;
        let maximum = if self.kind == Kind::Browser {
            30_000
        } else {
            60_000
        };
        if self.id >= MAX_CALLS || !valid_payload(payload) || !(1..=maximum).contains(&timeout_ms) {
            return Err(Invalid);
        }
        self.id += 1;
        self.encode(
            json!({"type":"request","session":self.session,"id":self.id,
            "timeout_ms":timeout_ms,"payload":payload}),
            Phase::Waiting,
        )
    }

    fn reply(&mut self, bytes: &[u8]) -> Result<ComputerReply, ProtocolError> {
        self.expect(Phase::Waiting)?;
        let (reply, success) = match self.receive(bytes) {
            Some(Frame::Result(reply)) => (reply, true),
            Some(Frame::Error(reply)) => (reply, false),
            _ => return Err(Indeterminate),
        };
        if reply.session != self.session || reply.id != self.id || !valid_payload(&reply.payload) {
            return Err(Indeterminate);
        }
        self.phase = Phase::Idle;
        Ok(if success {
            ComputerReply::Result(reply.payload)
        } else {
            ComputerReply::Error(reply.payload)
        })
    }

    fn cancel(&mut self, timed_out: bool) -> Result<Vec<u8>, ProtocolError> {
        self.expect(Phase::Waiting)?;
        self.encode(
            json!({"type":"cancel","session":self.session,"id":self.id,
            "reason": if timed_out {"timeout"} else {"cancelled"}}),
            Phase::Ended,
        )
    }

    fn stop(&mut self) -> Result<Vec<u8>, ProtocolError> {
        self.expect(Phase::Idle)?;
        if self.id == 0 && self.kind == Kind::Computer {
            return Err(Invalid);
        }
        self.encode(
            json!({"type":"stop","session":self.session}),
            Phase::Stopping,
        )
    }

    fn stopped(&mut self, bytes: &[u8]) -> Result<(), ProtocolError> {
        self.expect(Phase::Stopping)?;
        match self.receive(bytes) {
            Some(Frame::Stopped { session }) if session == self.session => Ok(()),
            _ => Err(Invalid),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const NONCE: &str = "0123456789abcdef0123456789abcdef";
    fn frame(json: &str) -> Vec<u8> {
        let mut data = (json.len() as u32).to_be_bytes().to_vec();
        data.extend(json.as_bytes());
        data
    }
    fn start() -> ComputerProtocol {
        let mut peer = ComputerProtocol::new(NONCE.into()).expect("test fixture");
        assert_eq!(peer.limit(), 1024);
        let hello = peer.hello().expect("test fixture");
        let text = std::str::from_utf8(&hello[4..])
            .expect("test fixture")
            .replace("hello", "ready");
        peer.ready(&frame(&text)).expect("test fixture");
        assert_eq!(peer.limit(), 65536);
        peer
    }
    #[test]
    fn a_single_bounded_exchange_and_stop() {
        let mut peer = start();
        for id in 1..=32 {
            peer.request("request", 50).expect("test fixture");
            let data = frame(
                &json!({"type":"error","id":id,"session":NONCE,"payload":"error"}).to_string(),
            );
            assert!(matches!(peer.reply(&data),Ok(ComputerReply::Error(s)) if s=="error"));
        }
        peer.stop().expect("test fixture");
        peer.stopped(&frame(
            &json!({"type":"stopped","session":NONCE}).to_string(),
        ))
        .expect("test fixture");
        assert!(peer.hello().is_err());
        assert!(peer.request("after stop", 100).is_err());
    }

    #[test]
    fn wrong_or_cancelled_reply_cannot_be_repaired() {
        let good = json!({"type":"result","session":NONCE,"id":1,"payload":"done"}).to_string();
        for bad in [
            good.replace(NONCE, "abc"),
            good.replace("\"id\":1", "\"id\":2"),
            good.replacen('{', r#"{"\u0069d":1,"#, 1),
            good.clone() + &good,
        ] {
            let mut peer = start();
            peer.request("write", 2000).expect("test fixture");
            assert!(matches!(peer.reply(&frame(&bad)), Err(Indeterminate)));
            assert!(peer.reply(&frame(&good)).is_err());
            assert!(peer.request("write", 2000).is_err());
        }
        let mut peer = start();
        peer.request("write", 2000).expect("test fixture");
        peer.cancel(true).expect("test fixture");
        assert!(peer.reply(&frame(&good)).is_err());
        assert!(peer.stop().is_err());
    }
}

#[cfg(test)]
mod browser_tests {
    use super::*;
    const NONCE: &str = "0123456789abcdef0123456789abcdef";

    fn frame(message: &str) -> Vec<u8> {
        [
            (message.len() as u32).to_be_bytes().as_slice(),
            message.as_bytes(),
        ]
        .concat()
    }

    fn begin() -> (BrowserProtocol, String) {
        let mut wire = BrowserProtocol::new(NONCE.into()).expect("nonce");
        assert_eq!(wire.limit(), 1024);
        let hello = wire.hello().expect("hello");
        let text = std::str::from_utf8(&hello[4..]).expect("hello");
        assert!(
            text.contains(r#""capability":"browser""#) && text.contains(r#""max_frame":16384"#)
        );
        (wire, text.replace("hello", "ready"))
    }
    fn started() -> BrowserProtocol {
        let (mut wire, ready) = begin();
        wire.ready(&frame(&ready)).expect("ready");
        assert_eq!(wire.limit(), 16384);
        wire
    }
    #[test]
    fn exact_browser_limits_and_zero_request_shutdown() {
        for change in ["1024", "16383", "16385", "65536"] {
            let (mut wire, ready) = begin();
            assert!(wire.ready(&frame(&ready.replace("16384", change))).is_err());
            assert!(wire.ready(&frame(&ready)).is_err());
        }
        let (mut wire, ready) = begin();
        assert!(
            wire.ready(&frame(&ready.replace("browser", "computer")))
                .is_err()
        );
        let mut wire = started();
        wire.stop().expect("zero requests");
        wire.stopped(&frame(
            &json!({"type":"stopped","session":NONCE}).to_string(),
        ))
        .expect("receipt");
        let mut computer = ComputerProtocol::new(NONCE.into()).expect("computer");
        let hello = computer.hello().expect("hello");
        computer
            .ready(&frame(
                &std::str::from_utf8(&hello[4..])
                    .expect("text")
                    .replace("hello", "ready"),
            ))
            .expect("ready");
        assert!(computer.stop().is_err());
        assert!(started().request("x", 0).is_err());
        assert!(started().request("x", 30001).is_err());
        assert!(started().request(&"\"".repeat(8192), 1).is_err());
        let mut wire = started();
        for id in 1..=32 {
            wire.request("x", 30000).expect("bounded");
            let result =
                frame(&json!({"type":"result","session":NONCE,"id":id,"payload":"ok"}).to_string());
            assert!(matches!(wire.reply(&result),Ok(BrowserReply::Result(value)) if value=="ok"));
        }
        assert!(wire.request("x", 1).is_err());
    }

    #[test]
    fn malformed_browser_reply_ends_the_exchange() {
        let good = json!({"type":"result","session":NONCE,"id":1,"payload":"ok"}).to_string();
        for bad in [
            good.replace(NONCE, "0"),
            good.replace("\"id\":1", "\"id\":2"),
            good.replacen('{', r#"{"\u0069d":1,"#, 1),
            good.replace("ok", &"a".repeat(16384)),
            format!("{good}x"),
            r#"["result","nonce",1,"ok"]"#.to_owned(),
        ] {
            let mut wire = started();
            wire.request("click", 1).expect("request");
            assert!(matches!(wire.reply(&frame(&bad)), Err(Indeterminate)));
            assert!(wire.reply(&frame(&good)).is_err());
            assert!(wire.request("click", 1).is_err());
        }
    }
    proptest::proptest! {
        #[test]
        fn invalid_browser_reply_id_is_terminal(id in 2..=u32::MAX) {
            let mut wire=started();
            wire.request("read",1).expect("request");
            let response=frame(&json!({"type":"result","session":NONCE,"id":id,"payload":"ok"}).to_string());
            proptest::prop_assert!(matches!(wire.reply(&response),Err(Indeterminate)));
            proptest::prop_assert!(wire.stop().is_err());
        }
    }
}
