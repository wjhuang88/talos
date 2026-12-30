//! One live service per configured connection. A replacement is published
//! only after its handshake and tool discovery finish, never by old work.
use super::*;
use crate::client::{McpCallOutcome, McpDelivery, McpRemoteTool, McpSessionLoss, delivery};
use dispatch::Dispatch;
use futures_util::FutureExt;
use futures_util::future::{BoxFuture, WeakShared};
use rmcp::model::{
    ClientRequest, DEFAULT_LIST_ALL_MAX_PAGES, ListToolsRequest, ListToolsResult,
    PaginatedRequestParams, ServerPeerInfo, ServerResult, Tool,
};
use rmcp::service::PeerRequestOptions;
use std::sync::{
    OnceLock,
    atomic::{AtomicBool, Ordering::SeqCst},
};
use tokio::time::Instant;

type Opening = BoxFuture<'static, std::result::Result<Arc<Generation>, Arc<McpError>>>;

#[derive(Default)]
struct Slot {
    current: Option<Arc<Generation>>,
    opening: Option<WeakShared<Opening>>,
}

#[derive(Default)]
pub(super) struct Sessions {
    slot: Mutex<Slot>,
    original: OnceLock<Binding>,
}

struct Binding {
    initial: Health,
    peer: Option<Arc<ServerPeerInfo>>,
    tools: OnceLock<Arc<Catalogue>>,
}

pub(super) struct Generation {
    pub(super) service: ClientService,
    pub(super) health: Health,
    tools: Mutex<Option<Arc<Catalogue>>>,
}

impl Generation {
    pub(super) fn new(service: ClientService, health: Health) -> Self {
        Self {
            service,
            health,
            tools: Default::default(),
        }
    }

    fn loss(&self) -> Option<McpSessionLoss> {
        if self.service.is_transport_closed() {
            self.health.closed();
        }
        self.health.loss()
    }
}

#[cfg(test)]
impl Sessions {
    pub(super) async fn loss(&self) -> Option<McpSessionLoss> {
        self.slot.lock().await.current.as_ref()?.loss()
    }
}

struct Catalogue {
    first: ListToolsResult,
    remaining: Vec<Tool>,
    stale: Arc<AtomicBool>,
}

impl Catalogue {
    fn invalidate(current: &mut Option<Arc<Self>>) {
        if let Some(old) = current.take() {
            old.stale.store(true, SeqCst);
        }
    }

    fn unique(&self, name: &str) -> Option<&Tool> {
        let mut found = self
            .first
            .tools
            .iter()
            .chain(&self.remaining)
            .filter(|tool| tool.name == name);
        let tool = found.next()?;
        found.next().is_none().then_some(tool)
    }
}

impl Binding {
    fn matches(
        &self,
        live: &Generation,
        tools: &Catalogue,
        name: &str,
        adapter: Option<&McpRemoteTool>,
        server: &str,
    ) -> bool {
        let same_server = match (&self.peer, live.service.peer_info()) {
            (Some(a), Some(b)) => {
                a.protocol_version == b.protocol_version && a.server_info == b.server_info
            }
            // A peer that rejects initialize has no verifiable identity on a new session.
            (None, None) => self.initial.same_session(&live.health),
            _ => false,
        };
        let Some(old) = self.tools.get().and_then(|tools| tools.unique(name)) else {
            return false;
        };
        same_server
            && Some(old) == tools.unique(name)
            && adapter.is_none_or(|tool| {
                let descriptor = &tool.original;
                tool.server == server
                    && descriptor.name == name
                    && descriptor.description == old.description.as_deref().unwrap_or_default()
                    && descriptor.input_schema.as_object() == Some(old.input_schema.as_ref())
                    && descriptor.read_only_hint
                        == old
                            .annotations
                            .as_ref()
                            .and_then(|a| a.read_only_hint)
                            .unwrap_or(false)
            })
    }
}

impl McpTransport {
    pub(super) async fn service(
        &self,
        initialize: bool,
        loss: &mut Option<McpSessionLoss>,
    ) -> Result<Arc<Generation>> {
        let mut slot = self.session.sessions.slot.lock().await;
        if let Some(live) = &slot.current {
            if !self.is_remote() || live.loss().is_none() {
                return Ok(live.clone());
            }
            *loss = live.loss();
        }
        let opening = match slot.opening.as_ref().and_then(WeakShared::upgrade) {
            Some(opening) => opening,
            None => {
                let this = self.clone();
                let replace = slot.current.is_some();
                let opening = async move {
                    // Bound the shared operation itself. Overlapping callers
                    // must not extend one stalled attempt indefinitely.
                    let establish = async {
                        let next = this.start(initialize).await?;
                        // Bind identity at handshake, even if the very first
                        // listing expires before any tools have been advertised.
                        this.session.sessions.original.get_or_init(|| Binding {
                            initial: next.health.clone(),
                            peer: next.service.peer_info(),
                            tools: OnceLock::new(),
                        });
                        if replace {
                            this.catalogue(&next, false).await.map_err(|_| {
                                rpc_error(
                                    &this.session.server,
                                    "tools/list",
                                    "MCP tool rediscovery failed",
                                )
                            })?;
                        }
                        Ok(Arc::new(next))
                    };
                    let result = tokio::time::timeout(REQUEST_TIMEOUT, establish)
                        .await
                        .unwrap_or_else(|_| Err(timeout(&this.session.server, "initialize")))
                        .map_err(Arc::new);
                    let mut slot = this.session.sessions.slot.lock().await;
                    if let Ok(next) = &result {
                        slot.current = Some(next.clone());
                    }
                    // Clear failed flights here, before any waiter gets the
                    // result. A delayed waiter may still hold a Shared clone.
                    slot.opening = None;
                    result
                }
                .boxed()
                .shared();
                // A dropped waiter cannot strand its peers. Dropping every
                // waiter cancels the opening instead of keeping it alive here.
                slot.opening = opening.downgrade();
                opening
            }
        };
        drop(slot);
        let server = &self.session.server;
        opening.await.map_err(|error| match error.as_ref() {
            McpError::Timeout { .. } => timeout(server, "initialize"),
            McpError::Rpc {
                method, message, ..
            } => rpc_error(server, method, message),
            McpError::Disconnected(_) => McpError::Disconnected(server.clone()),
            _ => rpc_error(server, "initialize", "MCP connection failed"),
        })
    }

    async fn page(&self, live: &Generation, cursor: Option<String>) -> Result<ListToolsResult> {
        let request =
            ListToolsRequest::with_param(PaginatedRequestParams::default().with_cursor(cursor));
        match live
            .service
            .send_request(ClientRequest::ListToolsRequest(request))
            .await
        {
            Ok(ServerResult::ListToolsResult(page)) => Ok(page),
            Ok(_) => Err(rpc_error(
                &self.session.server,
                "tools/list",
                "Invalid MCP tool list",
            )),
            Err(e) => Err(self.error("tools/list", e)),
        }
    }

    async fn catalogue(&self, live: &Generation, refresh: bool) -> Result<Arc<Catalogue>> {
        let mut current = live.tools.lock().await;
        if !refresh && let Some(tools) = current.as_ref() {
            return Ok(tools.clone());
        }
        // Invalidate before awaiting the first page. Errors and cancellation
        // leave no usable snapshot, including for calls still queued by rmcp.
        Catalogue::invalidate(&mut current);
        // Preserve the raw first page (including nextCursor and metadata) for
        // callers. Check every page for duplicate names within the SDK budget.
        let first = self.page(live, None).await?;
        let mut cursor = first.next_cursor.clone();
        let mut remaining = Vec::new();
        for _ in 1..DEFAULT_LIST_ALL_MAX_PAGES {
            let Some(next) = cursor.take() else { break };
            let page = self.page(live, Some(next)).await?;
            remaining.extend(page.tools);
            cursor = page.next_cursor;
        }
        if cursor.is_some() {
            return Err(rpc_error(
                &self.session.server,
                "tools/list",
                "Incomplete MCP tool list",
            ));
        }
        let tools = Arc::new(Catalogue {
            first,
            remaining,
            stale: Default::default(),
        });
        if let Some(binding) = self.session.sessions.original.get() {
            binding.tools.get_or_init(|| tools.clone());
        }
        *current = Some(tools.clone());
        Ok(tools)
    }

    async fn ready(
        &self,
        loss: &mut Option<McpSessionLoss>,
        refresh: bool,
    ) -> Result<(Arc<Generation>, Arc<Catalogue>)> {
        loop {
            let live = self.service(true, loss).await?;
            match self.catalogue(&live, refresh && loss.is_none()).await {
                Ok(tools) => return Ok((live, tools)),
                Err(error) => {
                    // Only a session-bearing HTTP 404 justifies repeating a
                    // failed listing. Preserve other errors, e.g. a truncated
                    // body, and leave recovery to the next invocation.
                    let cause = live.loss();
                    let recover = loss.is_none() && cause == Some(McpSessionLoss::Expired);
                    *loss = cause.or(*loss);
                    if !recover {
                        return Err(error);
                    }
                }
            }
        }
    }

    pub(super) async fn remote_list(&self, params: Option<Value>) -> Result<Value> {
        if params
            .as_ref()
            .is_some_and(|p| !p.is_null() && !p.as_object().is_some_and(|m| m.is_empty()))
        {
            // A custom page or metadata-specific listing is not a complete
            // binding. Forward it as supplied and require full discovery next.
            let live = self.service(true, &mut None).await?;
            let mut current = live.tools.lock().await;
            Catalogue::invalidate(&mut current);
            let request = serde_json::from_value(message("tools/list", params))?;
            let page = live
                .service
                .send_request(request)
                .await
                .map_err(|e| self.error("tools/list", e))?;
            return Ok(serde_json::to_value(page)?);
        }
        let (_, tools) = self.ready(&mut None, true).await?;
        Ok(serde_json::to_value(&tools.first)?)
    }

    pub(in crate::client) async fn remote_call(
        &self,
        params: Option<Value>,
        adapter: Option<&McpRemoteTool>,
    ) -> (Result<Value>, McpCallOutcome) {
        let observer = delivery::begin();
        let deadline = Instant::now() + REQUEST_TIMEOUT;
        let mut call = Call {
            gate: None,
            loss: None,
            replied: false,
        };
        let server = &self.session.server;
        let result = tokio::time::timeout_at(
            deadline,
            self.send_call(params, adapter, deadline, &mut call),
        )
        .await
        .unwrap_or_else(|_| Err(timeout(server, "tools/call")));
        let delivery = if !call.sent() {
            McpDelivery::Unsent
        } else if call.replied {
            McpDelivery::Replied
        } else {
            McpDelivery::Unknown
        };
        let outcome = McpCallOutcome {
            delivery,
            session_loss: call.loss,
        };
        if let Some(observer) = observer {
            let _ = observer.set(outcome);
        }
        let result = result.map_err(|mut error| {
            if let McpError::Rpc { message, .. } = &mut error {
                message.insert_str(0, delivery.advice());
            }
            error
        });
        (result, outcome)
    }

    async fn send_call(
        &self,
        params: Option<Value>,
        adapter: Option<&McpRemoteTool>,
        deadline: Instant,
        call: &mut Call,
    ) -> Result<Value> {
        let server = &self.session.server;
        let ClientRequest::CallToolRequest(mut request) =
            serde_json::from_value(message("tools/call", params))?
        else {
            return Err(McpError::InvalidConfig("Invalid MCP tool call".into()));
        };
        loop {
            let (live, tools) = self.ready(&mut call.loss, false).await?;
            if !self.session.sessions.original.get().is_some_and(|binding| {
                binding.matches(&live, &tools, &request.params.name, adapter, server)
            }) {
                return Err(rpc_error(
                    server,
                    "tools/call",
                    "MCP tool binding changed or unavailable. Restart and review the tool.",
                ));
            }
            let gate = call
                .gate
                .insert(Dispatch::new(deadline, tools.stale.clone()));
            gate.attach(&mut request);
            let sent = live
                .service
                .send_request_with_option(
                    ClientRequest::CallToolRequest(request.clone()),
                    PeerRequestOptions::with_timeout(
                        deadline.saturating_duration_since(Instant::now()),
                    ),
                )
                .await;
            let response = match sent {
                Ok(handle) => handle.await_response().await,
                Err(e) => Err(e),
            };
            match response {
                Ok(reply) => {
                    call.replied = true;
                    return Ok(serde_json::to_value(reply)?);
                }
                Err(rmcp::ServiceError::Timeout { .. }) => {
                    return Err(timeout(server, "tools/call"));
                }
                Err(error) => {
                    if matches!(error, rmcp::ServiceError::TransportClosed) {
                        live.health.closed();
                    }
                    if matches!(error, rmcp::ServiceError::McpError(_)) {
                        call.replied = true;
                    } else if let Some(loss) = live.loss() {
                        let retry = call.loss.is_none() && !call.sent();
                        call.loss = Some(loss);
                        if retry {
                            continue;
                        }
                    }
                    return Err(self.error("tools/call", error));
                }
            }
        }
    }
}

struct Call {
    gate: Option<Dispatch>,
    loss: Option<McpSessionLoss>,
    replied: bool,
}

impl Call {
    fn sent(&self) -> bool {
        self.gate
            .as_ref()
            .is_some_and(Dispatch::revoke_and_check_sent)
    }
}
