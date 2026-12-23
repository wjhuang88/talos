//! Computer's host side of the ADR-146 exchange. No I/O, policy or activation.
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

/// A single sequential Computer exchange. Use fresh private pipes and a new
/// random nonce per launch. Discard the peer after any error or interruption.
/// Every input and output includes the four-byte network-order length.
pub struct ComputerProtocol {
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

impl ComputerProtocol {
    /// Prepare a single peer. The nonce correlates frames, it does not authenticate them.
    pub fn new(session: String) -> Result<Self, ProtocolError> {
        if !super::valid_nonce(&session) {
            return Err(Invalid);
        }
        let schema = super::schema()?;
        Ok(Self {
            session,
            schema,
            phase: Phase::New,
            limit: HANDSHAKE,
            id: 0,
        })
    }

    /// Maximum response body size to allow before allocating memory.
    pub fn limit(&self) -> usize {
        self.limit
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

    /// Offer protocol 1.0 and the exact Computer capability.
    pub fn hello(&mut self) -> Result<Vec<u8>, ProtocolError> {
        self.expect(Phase::New)?;
        self.encode(
            json!({"type":"hello","session":self.session,"major":1,"minor":0,
            "capability":"computer","max_frame":MAX_FRAME}),
            Phase::Negotiating,
        )
    }

    /// Bind the negotiated peer and limit before sending any domain request.
    pub fn ready(&mut self, bytes: &[u8]) -> Result<(), ProtocolError> {
        self.expect(Phase::Negotiating)?;
        let Some(Frame::Ready(ready)) = self.receive(bytes) else {
            return Err(Invalid);
        };
        if ready.session != self.session || !ready.agrees("computer", MAX_FRAME) {
            return Err(Invalid);
        }
        self.limit = ready.max_frame;
        self.phase = Phase::Idle;
        Ok(())
    }

    /// Reserve the next request ID for one already admitted domain operation.
    pub fn request(&mut self, payload: &str, timeout_ms: u32) -> Result<Vec<u8>, ProtocolError> {
        self.expect(Phase::Idle)?;
        if self.id >= MAX_CALLS || !valid_payload(payload) || !(1..=60000).contains(&timeout_ms) {
            return Err(Invalid);
        }
        self.id += 1;
        self.encode(
            json!({"type":"request","session":self.session,"id":self.id,
            "timeout_ms":timeout_ms,"payload":payload}),
            Phase::Waiting,
        )
    }

    /// Accept at most one reply. Any unrelated or malformed input is terminal.
    pub fn reply(&mut self, bytes: &[u8]) -> Result<ComputerReply, ProtocolError> {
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

    /// End a pending exchange. Even a subsequent success cannot resolve the effect.
    pub fn cancel(&mut self, timed_out: bool) -> Result<Vec<u8>, ProtocolError> {
        self.expect(Phase::Waiting)?;
        self.encode(
            json!({"type":"cancel","session":self.session,"id":self.id,
            "reason": if timed_out {"timeout"} else {"cancelled"}}),
            Phase::Ended,
        )
    }

    /// Request shutdown after the final response.
    pub fn stop(&mut self) -> Result<Vec<u8>, ProtocolError> {
        self.expect(Phase::Idle)?;
        if self.id == 0 {
            return Err(Invalid);
        }
        self.encode(
            json!({"type":"stop","session":self.session}),
            Phase::Stopping,
        )
    }

    /// Check the terminal message. The caller still owns termination and reaping.
    pub fn stopped(&mut self, bytes: &[u8]) -> Result<(), ProtocolError> {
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
