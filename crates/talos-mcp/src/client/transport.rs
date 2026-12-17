//! MCP transport primitives.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use futures_util::StreamExt;
use reqwest::header::{ACCEPT, AUTHORIZATION, HeaderMap, HeaderName, HeaderValue};
use rmcp::model::{ClientConfig, ClientResult, ProtocolVersion, ServerNotification, ServerRequest};
use rmcp::service::{NotificationContext, RequestContext, RoleClient, Service};
use serde::Deserialize;
use serde_json::Value;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::process::{Child, Command};
use tokio::sync::Mutex;

use crate::error::{McpError, Result};

#[cfg(not(test))]
const REQUEST_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);
#[cfg(test)]
const REQUEST_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(500);

/// Minimal JSON-RPC error payload.
#[derive(Debug, Clone, Deserialize)]
pub struct RpcErrorBody {
    /// JSON-RPC error code.
    pub code: i64,
    /// JSON-RPC error message.
    pub message: String,
    /// Optional error data.
    pub data: Option<Value>,
}

/// Minimal JSON-RPC response envelope used by MCP.
#[derive(Debug, Deserialize)]
pub struct RpcResponse {
    /// JSON-RPC protocol version.
    pub jsonrpc: String,
    /// Correlated request id.
    pub id: u64,
    /// Success result.
    pub result: Option<Value>,
    /// Error payload.
    pub error: Option<RpcErrorBody>,
}

type ClientService = rmcp::service::RunningService<RoleClient, HandshakeClient>;

// ClientConfig advertises one version but its default Service accepts every SDK version.
// Limit negotiation before rmcp acknowledges the peer with notifications/initialized.
struct HandshakeClient(ClientConfig);

impl Service<RoleClient> for HandshakeClient {
    fn get_info(&self) -> ClientConfig {
        self.0.clone()
    }

    fn supported_protocol_versions(&self) -> std::borrow::Cow<'static, [ProtocolVersion]> {
        std::borrow::Cow::Borrowed(crate::handshake_versions())
    }

    async fn handle_request(
        &self,
        request: ServerRequest,
        context: RequestContext<RoleClient>,
    ) -> std::result::Result<ClientResult, rmcp::ErrorData> {
        self.0.handle_request(request, context).await
    }

    async fn handle_notification(
        &self,
        notification: ServerNotification,
        context: NotificationContext<RoleClient>,
    ) -> std::result::Result<(), rmcp::ErrorData> {
        self.0.handle_notification(notification, context).await
    }
}

type StartFuture = futures_util::future::BoxFuture<
    'static,
    std::result::Result<ClientService, rmcp::ServiceError>,
>;

enum Connection {
    Stdio(Box<dyn FnOnce(bool) -> StartFuture + Send>),
    Http(
        reqwest::Client,
        rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig,
    ),
    Sse(LegacySse),
}

struct Session {
    server: String,
    connection: Mutex<Option<Connection>>,
    service: tokio::sync::OnceCell<ClientService>,
    _stdio_guard: Option<Box<dyn Send + Sync>>,
}

/// A connection to one MCP server, shared by its tool adapters.
#[derive(Clone)]
pub struct McpTransport {
    session: Arc<Session>,
}

impl McpTransport {
    fn new(server: String, connection: Connection) -> Self {
        Self::new_with_guard(server, connection, None)
    }

    fn new_with_guard(
        server: String,
        connection: Connection,
        guard: Option<Box<dyn Send + Sync>>,
    ) -> Self {
        Self {
            session: Arc::new(Session {
                server,
                connection: Mutex::new(Some(connection)),
                service: Default::default(),
                _stdio_guard: guard,
            }),
        }
    }

    /// Creates a transport from arbitrary async reader/writer halves.
    pub fn from_io<R, W>(server: String, reader: R, writer: W) -> Self
    where
        R: AsyncRead + Send + Unpin + 'static,
        W: AsyncWrite + Send + Unpin + 'static,
    {
        Self::new(server, Self::stdio_connection(reader, writer))
    }

    /// Initializes a host-supervised stdio connection.
    ///
    /// The host establishes supervision before calling this function and observes service exit
    /// independently of the MCP connection. Dropping the startup future, a terminal initialization
    /// error (including timeout), or releasing the last connection owner drops `cleanup_guard`.
    /// The guard's destructor should request bounded cleanup without blocking or panicking.
    /// The host owns cleanup completion and must cover any descendants it promises to clean up.
    pub async fn connect_supervised_stdio<R, W>(
        server: String,
        reader: R,
        writer: W,
        cleanup_guard: impl Send + Sync + 'static,
    ) -> Result<Self>
    where
        R: AsyncRead + Send + Unpin + 'static,
        W: AsyncWrite + Send + Unpin + 'static,
    {
        let transport = Self::new_with_guard(
            server,
            Self::stdio_connection(reader, writer),
            Some(Box::new(cleanup_guard)),
        );
        transport.initialize().await?;
        Ok(transport)
    }

    fn stdio_connection<R, W>(reader: R, writer: W) -> Connection
    where
        R: AsyncRead + Send + Unpin + 'static,
        W: AsyncWrite + Send + Unpin + 'static,
    {
        Connection::Stdio(Box::new(move |initialize| {
            Box::pin(start_compatible_service(
                rmcp::transport::async_rw::AsyncRwTransport::new_client(reader, writer),
                initialize,
            ))
        }))
    }

    /// Creates a Streamable HTTP transport.
    pub fn streamable_http(server: String, url: String, headers: HeaderMap) -> Result<Self> {
        validate_http_url(&url)?;
        let client = reqwest::Client::builder()
            .connect_timeout(REQUEST_TIMEOUT)
            .build()?;
        Ok(Self::http_with_client(server, url, headers, client))
    }

    fn http_with_client(
        server: String,
        url: String,
        headers: HeaderMap,
        client: reqwest::Client,
    ) -> Self {
        use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
        let config = StreamableHttpClientTransportConfig::with_uri(url).custom_headers(
            headers
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        );
        Self::new(server, Connection::Http(client, config))
    }

    /// Connects to a legacy HTTP/SSE MCP transport.
    pub async fn connect_legacy_sse(
        server: String,
        url: String,
        post_url: Option<String>,
        headers: HeaderMap,
    ) -> Result<Self> {
        validate_http_url(&url)?;
        if let Some(url) = &post_url {
            validate_http_url(url)?;
        }
        let client = reqwest::Client::builder()
            .connect_timeout(REQUEST_TIMEOUT)
            .build()?;
        let connect = async {
            let response = client
                .get(&url)
                .headers(headers.clone())
                .header(ACCEPT, "text/event-stream")
                .send()
                .await?
                .error_for_status()?;
            let mut events =
                sse_stream::SseStream::from_bytes_stream(response.bytes_stream()).boxed();
            let post_url = match post_url {
                Some(url) => url,
                None => loop {
                    let event = events
                        .next()
                        .await
                        .ok_or_else(|| McpError::Disconnected(server.clone()))?
                        .map_err(|error| {
                            McpError::InvalidConfig(format!("invalid SSE endpoint event: {error}"))
                        })?;
                    if event.event.as_deref() == Some("endpoint") {
                        let endpoint = event
                            .data
                            .as_deref()
                            .filter(|value| !value.trim().is_empty())
                            .and_then(|value| resolve_sse_post_url(&url, value))
                            .ok_or_else(|| {
                                McpError::InvalidConfig("invalid SSE POST endpoint".into())
                            })?;
                        validate_http_url(&endpoint)?;
                        break endpoint;
                    }
                },
            };
            Ok::<_, McpError>(LegacySse {
                client,
                headers,
                post_url,
                events,
            })
        };
        let sse = tokio::time::timeout(REQUEST_TIMEOUT, connect)
            .await
            .map_err(|_| timeout(&server, "sse/connect"))??;
        Ok(Self::new(server, Connection::Sse(sse)))
    }

    async fn service(&self, initialize: bool) -> Result<&ClientService> {
        let session = self.session.clone();
        self.session
            .service
            .get_or_try_init(move || Self::start(session, initialize))
            .await
    }

    fn start(
        session: Arc<Session>,
        initialize: bool,
    ) -> futures_util::future::BoxFuture<'static, Result<ClientService>> {
        Box::pin(async move {
            let connection = session
                .connection
                .lock()
                .await
                .take()
                .ok_or_else(|| McpError::Disconnected(session.server.clone()))?;
            let result = match connection {
                Connection::Stdio(start) => start(initialize)
                    .await
                    .map_err(|e| rpc_error(&session.server, "initialize", e))?,
                Connection::Sse(adapter) => start_compatible_service(adapter, initialize)
                    .await
                    .map_err(|e| rpc_error(&session.server, "initialize", e))?,
                Connection::Http(client, config) => {
                    use rmcp::ServiceExt;
                    HandshakeClient(client_info())
                        .serve(rmcp::transport::StreamableHttpClientTransport::with_client(
                            client, config,
                        ))
                        .await
                        .map_err(|error| initialization_error(&session.server, error))?
                }
            };
            Ok(result)
        })
    }

    fn error(&self, method: &str, error: rmcp::ServiceError) -> McpError {
        let message = match error {
            rmcp::ServiceError::TransportSend(error) => transport_failure(&error),
            other => other.to_string(),
        };
        rpc_error(&self.session.server, method, message)
    }

    pub(super) async fn initialize(&self) -> Result<()> {
        tokio::time::timeout(REQUEST_TIMEOUT, self.service(true))
            .await
            .map_err(|_| timeout(&self.session.server, "initialize"))??;
        Ok(())
    }

    /// Sends a JSON-RPC request and waits for a matching response.
    pub async fn request(&self, method: &str, params: Option<Value>) -> Result<Value> {
        let operation = async {
            let service = self.service(method == "initialize").await?;
            if method == "initialize" {
                return Ok(serde_json::to_value(service.peer_info().as_deref())?);
            }
            let request = serde_json::from_value(message(method, params))?;
            let result = service
                .send_request(request)
                .await
                .map_err(|error| self.error(method, error))?;
            Ok(serde_json::to_value(result)?)
        };
        tokio::time::timeout(REQUEST_TIMEOUT, operation)
            .await
            .map_err(|_| timeout(&self.session.server, method))?
    }

    /// Sends a JSON-RPC notification without waiting for a response.
    pub async fn notify(&self, method: &str, params: Option<Value>) -> Result<()> {
        let operation = async {
            let service = self.service(false).await?;
            if method == "notifications/initialized" && service.peer_info().is_some() {
                return Ok(());
            }
            service
                .send_notification(serde_json::from_value(message(method, params))?)
                .await
                .map_err(|error| self.error(method, error))
        };
        tokio::time::timeout(REQUEST_TIMEOUT, operation)
            .await
            .map_err(|_| timeout(&self.session.server, method))?
    }
}

fn message(method: &str, params: Option<Value>) -> Value {
    let mut message = serde_json::json!({"method":method});
    if let Some(params) = params {
        message["params"] = params;
    }
    message
}

fn timeout(server: &str, method: &str) -> McpError {
    McpError::Timeout {
        server: server.into(),
        method: method.into(),
        timeout_secs: REQUEST_TIMEOUT.as_secs(),
    }
}

fn rpc_error(server: &str, method: &str, error: impl std::fmt::Display) -> McpError {
    McpError::Rpc {
        server: server.into(),
        method: method.into(),
        message: error.to_string(),
    }
}

fn initialization_error(server: &str, error: rmcp::service::ClientInitializeError) -> McpError {
    use rmcp::service::ClientInitializeError;
    let message = match error {
        ClientInitializeError::TransportError { error, .. } => transport_failure(&error),
        ClientInitializeError::NoCompatibleProtocolVersion { .. } => {
            "Unsupported MCP protocol version".to_owned()
        }
        _ => "Invalid MCP initialization response".to_owned(),
    };
    rpc_error(server, "initialize", message)
}

// rmcp may include a response excerpt or URL in its HTTP diagnostics.
fn transport_failure(error: &rmcp::transport::DynamicTransportError) -> String {
    use rmcp::transport::streamable_http_client::StreamableHttpError;
    match error
        .error
        .downcast_ref::<StreamableHttpError<reqwest::Error>>()
    {
        Some(StreamableHttpError::HttpStatus(status)) => format!("HTTP {}", status.status),
        Some(StreamableHttpError::AuthRequired(_)) => "HTTP 401".to_owned(),
        Some(StreamableHttpError::InsufficientScope(_)) => "HTTP 403".to_owned(),
        Some(StreamableHttpError::UnexpectedServerResponse(message)) => {
            // The SDK exposes some status codes only as "HTTP <status>: <body>".
            if let Some(status) = message
                .strip_prefix("HTTP ")
                .and_then(|tail| tail.get(..3))
                .and_then(|digits| reqwest::StatusCode::from_bytes(digits.as_bytes()).ok())
            {
                return format!("HTTP {}", status.as_u16());
            }
            "Invalid MCP HTTP response".to_owned()
        }
        Some(StreamableHttpError::ResponseBodyTooLarge { .. }) => {
            "MCP HTTP response too large".to_owned()
        }
        Some(_) => "MCP HTTP transport failed".to_owned(),
        None => "MCP transport failed".to_owned(),
    }
}

fn client_info() -> ClientConfig {
    ClientConfig::new(
        Default::default(),
        rmcp::model::Implementation::new("talos", env!("CARGO_PKG_VERSION")),
    )
    .with_protocol_version(crate::INITIALIZE_VERSION)
}

/// Stdio and legacy SSE historically admit peers that explicitly reject initialize.
async fn start_compatible_service<T: rmcp::transport::Transport<rmcp::RoleClient> + 'static>(
    transport: T,
    initialize: bool,
) -> std::result::Result<ClientService, rmcp::ServiceError> {
    use rmcp::model::{
        ClientRequest, ErrorCode, InitializeRequest, InitializedNotification, ServerResult,
    };
    let info = client_info();
    let service = rmcp::service::serve_directly(HandshakeClient(info.clone()), transport, None);
    if initialize {
        match service
            .send_request(ClientRequest::InitializeRequest(InitializeRequest::new(
                info,
            )))
            .await
        {
            Ok(ServerResult::InitializeResult(result))
                if crate::handshake_versions().contains(&result.protocol_version) =>
            {
                service.set_peer_info(result.into());
                service
                    .send_notification(InitializedNotification::default().into())
                    .await?;
            }
            Err(rmcp::ServiceError::McpError(error))
                if error.code == ErrorCode::METHOD_NOT_FOUND => {}
            Ok(_) => return Err(rmcp::ServiceError::UnexpectedResponse),
            Err(error) => return Err(error),
        }
    }
    Ok(service)
}

struct LegacySse {
    client: reqwest::Client,
    headers: HeaderMap,
    post_url: String,
    events: futures_util::stream::BoxStream<
        'static,
        std::result::Result<sse_stream::Sse, sse_stream::Error>,
    >,
}

impl rmcp::transport::Transport<rmcp::RoleClient> for LegacySse {
    type Error = McpError;

    fn send(
        &mut self,
        item: rmcp::model::ClientJsonRpcMessage,
    ) -> impl Future<Output = Result<()>> + Send + 'static {
        let request = self
            .client
            .post(&self.post_url)
            .headers(self.headers.clone())
            .header(ACCEPT, "application/json")
            .timeout(REQUEST_TIMEOUT)
            .json(&item);
        async move {
            request.send().await?.error_for_status()?;
            Ok(())
        }
    }

    async fn receive(&mut self) -> Option<rmcp::model::ServerJsonRpcMessage> {
        while let Some(event) = self.events.next().await {
            let event = event.ok()?;
            if event.event.as_deref().is_none_or(|name| name == "message")
                && let Some(data) = event.data
            {
                match serde_json::from_str(&data) {
                    Ok(message) => return Some(message),
                    Err(error) => tracing::warn!(%error,"invalid MCP SSE message"),
                }
            }
        }
        None
    }

    async fn close(&mut self) -> Result<()> {
        Ok(())
    }
}

/// Builds remote HTTP headers from non-secret config and environment-backed auth.
pub fn build_remote_headers(
    headers: &HashMap<String, String>,
    auth_token_env: Option<&str>,
    authorization_env: Option<&str>,
) -> Result<HeaderMap> {
    let mut map = HeaderMap::new();
    for (name, value) in headers {
        let name = HeaderName::from_bytes(name.as_bytes()).map_err(|source| {
            McpError::InvalidConfig(format!("invalid MCP HTTP header name '{name}': {source}"))
        })?;
        let value = HeaderValue::from_str(value).map_err(|source| {
            McpError::InvalidConfig(format!(
                "invalid MCP HTTP header value for '{name}': {source}"
            ))
        })?;
        map.insert(name, value);
    }

    if let Some(env_name) = auth_token_env.filter(|name| !name.trim().is_empty()) {
        let token = std::env::var(env_name).map_err(|_| {
            McpError::InvalidConfig(format!(
                "MCP auth_token_env '{env_name}' is set but the environment variable is missing"
            ))
        })?;
        let value = HeaderValue::from_str(&format!("Bearer {token}")).map_err(|source| {
            McpError::InvalidConfig(format!("invalid bearer token from '{env_name}': {source}"))
        })?;
        map.insert(AUTHORIZATION, value);
    }

    if let Some(env_name) = authorization_env.filter(|name| !name.trim().is_empty()) {
        let authorization = std::env::var(env_name).map_err(|_| {
            McpError::InvalidConfig(format!(
                "MCP authorization_env '{env_name}' is set but the environment variable is missing"
            ))
        })?;
        let value = HeaderValue::from_str(&authorization).map_err(|source| {
            McpError::InvalidConfig(format!(
                "invalid authorization header from '{env_name}': {source}"
            ))
        })?;
        map.insert(AUTHORIZATION, value);
    }

    Ok(map)
}

fn validate_http_url(url: &str) -> Result<()> {
    let parsed = reqwest::Url::parse(url).map_err(|source| {
        McpError::InvalidConfig(format!("invalid MCP HTTP URL '{url}': {source}"))
    })?;
    match parsed.scheme() {
        "http" | "https" => Ok(()),
        scheme => Err(McpError::InvalidConfig(format!(
            "invalid MCP HTTP URL '{url}': unsupported scheme '{scheme}'"
        ))),
    }
}

fn resolve_sse_post_url(sse_url: &str, endpoint: &str) -> Option<String> {
    if endpoint.starts_with("http://") || endpoint.starts_with("https://") {
        return Some(endpoint.to_string());
    }
    reqwest::Url::parse(sse_url)
        .ok()
        .and_then(|base| base.join(endpoint).ok())
        .map(|url| url.to_string())
}

/// Spawns a stdio child process and wires it to an MCP transport.
pub async fn spawn_stdio_transport(
    server: &str,
    command: &str,
    args: &[String],
    env: &HashMap<String, String>,
    cwd: Option<&Path>,
) -> Result<(McpTransport, Child)> {
    let mut cmd = Command::new(command);
    cmd.args(args);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    for (key, value) in env {
        cmd.env(key, value);
    }
    cmd.stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);

    let mut child = cmd.spawn().map_err(|source| McpError::Spawn {
        server: server.to_string(),
        source,
    })?;

    let child_stdout = child.stdout.take().ok_or_else(|| {
        McpError::InvalidConfig(format!("MCP server '{server}' missing stdout pipe"))
    })?;
    let child_stdin = child.stdin.take().ok_or_else(|| {
        McpError::InvalidConfig(format!("MCP server '{server}' missing stdin pipe"))
    })?;

    let transport = McpTransport::from_io(server.to_string(), child_stdout, child_stdin);
    Ok((transport, child))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[tokio::test]
    async fn initialize_rejects_versions_outside_the_handshake() {
        use tokio::io::{AsyncBufReadExt, BufReader};

        for version in ["2026-07-28", "2099-01-01"] {
            let (client, server) = tokio::io::duplex(4096);
            let (reader, writer) = tokio::io::split(client);
            let transport = McpTransport::from_io("fixture".into(), reader, writer);
            let mut peer = BufReader::new(server);
            let reply = async {
                let mut line = String::new();
                peer.read_line(&mut line).await.expect("initialize");
                let request: Value = serde_json::from_str(&line).expect("request");
                assert_eq!(request["method"], "initialize");
                assert_eq!(request["params"]["protocolVersion"], "2025-11-25");
                let response = serde_json::json!({
                    "jsonrpc": "2.0", "id": request["id"],
                    "result": {"protocolVersion":version,"capabilities":{},
                        "serverInfo":{"name":"fixture","version":"1"}}
                });
                peer.get_mut()
                    .write_all(format!("{response}\n").as_bytes())
                    .await
                    .expect("reply");
            };
            let (result, ()) = tokio::time::timeout(std::time::Duration::from_secs(5), async {
                tokio::join!(transport.initialize(), reply)
            })
            .await
            .expect("handshake completed");
            assert!(matches!(result, Err(McpError::Rpc { .. })));
        }
    }

    #[tokio::test]
    async fn silent_server_times_out_and_removes_pending_request() {
        let (client, _server) = tokio::io::duplex(256);
        let (reader, writer) = tokio::io::split(client);
        let transport = McpTransport::from_io("silent".to_string(), reader, writer);

        let error = transport
            .request("tools/list", Some(serde_json::json!({})))
            .await
            .expect_err("silent server should time out");

        assert!(matches!(error, McpError::Timeout { .. }));
    }

    #[tokio::test]
    async fn legacy_sse_discovered_and_explicit_endpoints_support_tools() {
        use crate::client::McpDispatcher;
        use serde_json::json;
        for explicit in [false, true] {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
                .await
                .expect("listen");
            let base = format!("http://{}", listener.local_addr().expect("address"));
            let server = tokio::spawn(async move {
                let (mut stream, _) = listener.accept().await.expect("SSE connection");
                read_http_request(&mut stream).await;
                stream
                    .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n\r\n")
                    .await
                    .expect("SSE headers");
                if !explicit {
                    stream
                        .write_all(b"event: endpoint\r\ndata: /message\r\n\r\n")
                        .await
                        .expect("announce endpoint");
                }
                for method in [
                    "initialize",
                    "notifications/initialized",
                    "tools/list",
                    "tools/call",
                ] {
                    let (mut socket, _) = listener.accept().await.expect("POST connection");
                    let request = read_http_request(&mut socket).await;
                    assert!(request.starts_with("POST /message "));
                    let (_, body) = request.split_once("\r\n\r\n").expect("HTTP body");
                    let msg: Value = serde_json::from_str(body).expect("JSON");
                    assert_eq!(msg["method"], method);
                    write_http_response(&mut socket, "application/json", "{}").await;
                    let result = match method {
                        "initialize" => {
                            assert_eq!(msg["params"]["protocolVersion"], "2025-11-25");
                            json!({"protocolVersion":"2024-11-05","capabilities":{"tools":{}},"serverInfo":{"name":"fixture","version":"1"}})
                        }
                        "notifications/initialized" => continue,
                        "tools/list" => {
                            json!({"tools":[{"name":"echo","inputSchema":{"type":"object"}}]})
                        }
                        "tools/call" => json!({"content":[{"type":"text","text":"ok"}]}),
                        _ => unreachable!(),
                    };
                    let response = json!({"jsonrpc":"2.0","id":msg["id"],"result":result});
                    stream
                        .write_all(format!("event: message\r\ndata: {response}\r\n\r\n").as_bytes())
                        .await
                        .expect("SSE response");
                }
            });
            let transport = McpTransport::connect_legacy_sse(
                "legacy".into(),
                format!("{base}/sse"),
                explicit.then(|| format!("{base}/message")),
                HeaderMap::new(),
            )
            .await
            .expect("connect");
            let dispatcher = McpDispatcher::new("legacy".into(), transport);
            dispatcher.initialize().await.expect("handshake");
            assert_eq!(
                dispatcher.list_tools().await.expect("tools")[0].name,
                "echo"
            );
            assert_eq!(
                dispatcher.call_tool("echo", json!({})).await.expect("call")["content"][0]["text"],
                "ok"
            );
            server.await.expect("fixture");
        }
    }

    #[tokio::test]
    async fn legacy_sse_rejects_invalid_endpoint_and_disconnect_during_discovery() {
        for event in ["event: endpoint\ndata: file:///tmp/message\n\n", ""] {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
                .await
                .expect("listen");
            let url = format!("http://{}/sse", listener.local_addr().expect("address"));
            let server = tokio::spawn(async move {
                let (mut stream, _) = listener.accept().await.expect("SSE connection");
                read_http_request(&mut stream).await;
                write_http_response(&mut stream, "text/event-stream", event).await;
            });
            let result =
                McpTransport::connect_legacy_sse("legacy".into(), url, None, HeaderMap::new())
                    .await;
            if event.is_empty() {
                assert!(matches!(result, Err(McpError::Disconnected(_))));
            } else {
                assert!(matches!(result, Err(McpError::InvalidConfig(_))));
            }
            server.await.expect("fixture");
        }
    }

    #[tokio::test]
    async fn stateful_http_sessions_are_isolated_on_a_shared_endpoint() {
        use crate::client::McpClientManager;
        use crate::types::{McpClientConfig, McpServerLaunchConfig};
        use serde_json::json;
        use talos_plugin::HookRegistry;

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let url = format!("http://{}/mcp", listener.local_addr().expect("address"));
        let server = tokio::spawn(async move {
            let mut calls = 0;
            while calls < 2 {
                let (mut socket, _) = listener.accept().await.expect("accept");
                let request = read_http_request(&mut socket).await;
                let (headers, body) = request.split_once("\r\n\r\n").expect("HTTP headers");
                if !headers.starts_with("POST ") {
                    socket
                        .write_all(b"HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\n\r\n")
                        .await
                        .expect("reply");
                    continue;
                }
                let header = |key: &str| {
                    headers
                        .lines()
                        .filter_map(|line| line.split_once(':'))
                        .find(|(name, _)| name.eq_ignore_ascii_case(key))
                        .map(|(_, value)| value.trim())
                };
                let session = format!("session-{}", header("x-client").expect("client label"));
                let msg: Value = serde_json::from_str(body).expect("RPC message");
                let method = msg["method"].as_str().expect("method");
                let mut extra = String::new();
                let result = if method == "initialize" {
                    assert_eq!(msg["params"]["protocolVersion"], "2025-11-25");
                    assert_eq!(header("mcp-session-id"), None);
                    extra = format!("Mcp-Session-Id: {session}\r\n");
                    json!({"protocolVersion":"2025-03-26","capabilities":{"tools":{}},"serverInfo":{"name":"fixture","version":"1"}})
                } else {
                    assert_eq!(header("mcp-session-id"), Some(session.as_str()), "{method}");
                    match method {
                        "notifications/initialized" => {
                            socket
                                .write_all(b"HTTP/1.1 202 Accepted\r\nContent-Length: 0\r\n\r\n")
                                .await
                                .expect("accept notification");
                            continue;
                        }
                        "tools/list" => {
                            json!({"tools":[{"name":"echo","inputSchema":{"type":"object"}}]})
                        }
                        "tools/call" => {
                            calls += 1;
                            json!({"content":[{"type":"text","text":session}]})
                        }
                        _ => panic!("unexpected method {method}"),
                    }
                };
                let body = json!({"jsonrpc":"2.0","id":msg["id"],"result":result}).to_string();
                let response = format!(
                    "HTTP/1.1 200 OK\r\n{extra}Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                    body.len()
                );
                socket
                    .write_all(response.as_bytes())
                    .await
                    .expect("write response");
            }
        });
        let servers = ["first", "second"]
            .into_iter()
            .map(|label| McpServerLaunchConfig {
                name: label.into(),
                url: Some(url.clone()),
                transport: "streamable_http".into(),
                headers: HashMap::from([("x-client".into(), label.into())]),
                ..Default::default()
            })
            .collect();
        let manager =
            McpClientManager::start(&McpClientConfig { servers }, Arc::new(HookRegistry::new()))
                .await
                .expect("start manager");
        assert!(
            manager.startup_failures().is_empty(),
            "{:?}",
            manager.startup_failures()
        );
        let tools = manager.discover_tools().await;
        assert_eq!(tools.len(), 2);
        for (label, tool) in ["first", "second"].into_iter().zip(tools) {
            assert_eq!(tool.name(), format!("mcp:{label}:echo"));
            let result = tool.execute(json!({})).await;
            assert!(!result.is_error, "{}", result.content);
            assert_eq!(result.content, format!("session-{label}"));
        }
        server.await.expect("session assertions");
    }

    async fn read_http_request(socket: &mut tokio::net::TcpStream) -> String {
        let mut bytes = Vec::new();
        let header_end = loop {
            let mut byte = [0_u8; 1];
            socket.read_exact(&mut byte).await.expect("read request");
            bytes.push(byte[0]);
            if bytes.ends_with(b"\r\n\r\n") {
                break bytes.len();
            }
        };
        let header_text = String::from_utf8_lossy(&bytes).to_string();
        let content_length = header_text
            .lines()
            .find_map(|line| {
                line.strip_prefix("content-length:")
                    .or_else(|| line.strip_prefix("Content-Length:"))
            })
            .and_then(|value| value.trim().parse::<usize>().ok())
            .unwrap_or(0);
        let mut body = vec![0_u8; content_length];
        socket.read_exact(&mut body).await.expect("read body");
        bytes.extend_from_slice(&body);
        let mut request = String::from_utf8_lossy(&bytes[..header_end]).to_string();
        request.push_str(&String::from_utf8_lossy(&body));
        request
    }

    async fn write_http_response(
        socket: &mut tokio::net::TcpStream,
        content_type: &str,
        body: &str,
    ) {
        let response = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: {content_type}\r\ncontent-length: {}\r\n\r\n{body}",
            body.len()
        );
        socket
            .write_all(response.as_bytes())
            .await
            .expect("write response");
    }
}

#[cfg(test)]
mod offline_search_tests;
