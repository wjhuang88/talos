//! The SDK can queue and clone messages beyond the lifetime of their callers.
//! Only the caller owns the guard. The non-serialized request extension shares
//! the atomic handoff, never the authority to make a second POST.
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::SeqCst};

use rmcp::model::{ClientJsonRpcMessage, ClientRequest};
use tokio::time::Instant;

use crate::client::McpSessionLoss;

#[derive(Clone, Default)]
pub(super) struct Health(Arc<AtomicU8>);

impl Health {
    pub(super) fn same_session(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    pub(super) fn closed(&self) {
        let _ = self.0.compare_exchange(0, 1, SeqCst, SeqCst);
    }

    pub(super) fn expired(&self) {
        self.0.store(2, SeqCst);
    }

    pub(super) fn loss(&self) -> Option<McpSessionLoss> {
        match self.0.load(SeqCst) {
            0 => None,
            1 => Some(McpSessionLoss::Closed),
            _ => Some(McpSessionLoss::Expired),
        }
    }

    pub(super) fn admit(&self, item: &ClientJsonRpcMessage) -> bool {
        match item {
            ClientJsonRpcMessage::Request(request) => match &request.request {
                ClientRequest::CallToolRequest(call) => {
                    call.extensions.get::<Arc<Handoff>>().is_some_and(|gate| {
                        self.loss().is_none()
                            && !gate.stale.load(SeqCst)
                            && Instant::now() < gate.deadline
                            && gate
                                .state
                                .compare_exchange(QUEUED, SENT, SeqCst, SeqCst)
                                .is_ok()
                    })
                }
                other => other.method() != "tools/call",
            },
            ClientJsonRpcMessage::Notification(n) => n.notification.method() != "tools/call",
            _ => true,
        }
    }
}

const QUEUED: u8 = 0;
const SENT: u8 = 1;
const REVOKED: u8 = 2;

struct Handoff {
    state: AtomicU8,
    deadline: Instant,
    stale: Arc<AtomicBool>,
}

pub(super) struct Dispatch(Arc<Handoff>);

impl Dispatch {
    pub(super) fn new(deadline: Instant, stale: Arc<AtomicBool>) -> Self {
        Self(Arc::new(Handoff {
            state: AtomicU8::new(QUEUED),
            deadline,
            stale,
        }))
    }

    pub(super) fn attach(&self, request: &mut rmcp::model::CallToolRequest) {
        request.extensions.insert(self.0.clone());
    }

    // Linearize a timeout or failure against a concurrently starting POST.
    pub(super) fn revoke_and_check_sent(&self) -> bool {
        self.0
            .state
            .compare_exchange(QUEUED, REVOKED, SeqCst, SeqCst)
            == Err(SENT)
    }
}

impl Drop for Dispatch {
    fn drop(&mut self) {
        self.revoke_and_check_sent();
    }
}
