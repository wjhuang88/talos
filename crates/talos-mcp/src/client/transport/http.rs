//! Keep response excerpts out of worker diagnostics and validate every HTTP handshake.
//! rmcp's session recovery does not call the high-level client handler a second time.

use super::*;
use futures_util::stream::BoxStream;
use rmcp::model::{ClientJsonRpcMessage, ClientRequest, ServerJsonRpcMessage, ServerResult};
use rmcp::transport::streamable_http_client::{
    AuthRequiredError, HttpStatusError, InsufficientScopeError, StreamableHttpClient,
    StreamableHttpError as HttpError, StreamableHttpPostResponse as Reply,
    StreamableHttpResponseLimits as Limits,
};
use tracing::instrument::WithSubscriber;

#[derive(Clone)]
pub(super) struct Client(pub(super) reqwest::Client);

#[derive(Debug, thiserror::Error)]
pub(super) enum Failure {
    #[error("Invalid MCP HTTP response")]
    Invalid,
    #[error("Unsupported MCP protocol version")]
    Version,
    #[error("MCP HTTP transport failed")]
    Transport,
}

type Error = HttpError<Failure>;
type Headers = HashMap<HeaderName, HeaderValue>;
type Events = BoxStream<'static, std::result::Result<sse_stream::Sse, sse_stream::Error>>;

fn safe_events(events: Events) -> Events {
    events
        .map(|event| {
            event.map_err(|error| match error {
                sse_stream::Error::Body(_) => sse_stream::Error::Body(Box::new(Failure::Transport)),
                other => other,
            })
        })
        .boxed()
}

// The worker logs both Display and Debug representations, including errors before initialize.
fn redact(error: HttpError<reqwest::Error>) -> Error {
    match error {
        HttpError::SessionExpired => HttpError::SessionExpired,
        HttpError::ServerDoesNotSupportSse => HttpError::ServerDoesNotSupportSse,
        HttpError::ServerDoesNotSupportDeleteSession => {
            HttpError::ServerDoesNotSupportDeleteSession
        }
        HttpError::HttpStatus(status) => HttpStatusError::new(status.status, None).into(),
        HttpError::AuthRequired(_) => {
            HttpError::AuthRequired(AuthRequiredError::new(String::new()))
        }
        HttpError::InsufficientScope(_) => {
            HttpError::InsufficientScope(InsufficientScopeError::new(String::new(), None))
        }
        HttpError::ResponseBodyTooLarge { max_size } => {
            HttpError::ResponseBodyTooLarge { max_size }
        }
        HttpError::UnexpectedServerResponse(message) => {
            // Some status codes are only available as "HTTP <status>: <body>".
            match message
                .strip_prefix("HTTP ")
                .and_then(|tail| tail.get(..3))
                .and_then(|digits| reqwest::StatusCode::from_bytes(digits.as_bytes()).ok())
            {
                Some(status) => HttpStatusError::new(status.as_u16(), None).into(),
                None => HttpError::Client(Failure::Invalid),
            }
        }
        _ => HttpError::Client(Failure::Transport),
    }
}

pub(super) fn diagnostic(error: &rmcp::transport::DynamicTransportError) -> String {
    match error.error.downcast_ref::<Error>() {
        Some(HttpError::HttpStatus(status)) => format!("HTTP {}", status.status),
        Some(HttpError::AuthRequired(_)) => "HTTP 401".to_owned(),
        Some(HttpError::InsufficientScope(_)) => "HTTP 403".to_owned(),
        Some(HttpError::ResponseBodyTooLarge { .. }) => "MCP HTTP response too large".to_owned(),
        Some(HttpError::Client(failure)) => failure.to_string(),
        Some(_) => Failure::Transport.to_string(),
        None => "MCP transport failed".to_owned(),
    }
}

impl StreamableHttpClient for Client {
    type Error = Failure;

    async fn post_message(
        &self,
        uri: Arc<str>,
        message: ClientJsonRpcMessage,
        session: Option<Arc<str>>,
        auth: Option<String>,
        headers: Headers,
    ) -> std::result::Result<Reply, Error> {
        self.post_message_with_response_limits(
            uri,
            message,
            session,
            auth,
            headers,
            Limits::default(),
        )
        .await
    }

    async fn post_message_with_max_sse_event_size(
        &self,
        uri: Arc<str>,
        message: ClientJsonRpcMessage,
        session: Option<Arc<str>>,
        auth: Option<String>,
        headers: Headers,
        max_sse_event_size: usize,
    ) -> std::result::Result<Reply, Error> {
        let mut limits = Limits::default();
        limits.max_sse_event_size = max_sse_event_size;
        self.post_message_with_response_limits(uri, message, session, auth, headers, limits)
            .await
    }

    async fn post_message_with_response_limits(
        &self,
        uri: Arc<str>,
        message: ClientJsonRpcMessage,
        session: Option<Arc<str>>,
        auth: Option<String>,
        headers: Headers,
        limits: Limits,
    ) -> std::result::Result<Reply, Error> {
        let initialize = match &message {
            ClientJsonRpcMessage::Request(req)
                if matches!(req.request, ClientRequest::InitializeRequest(_)) =>
            {
                Some(req.id.clone())
            }
            _ => None,
        };
        // The parser can log an unexpected content type or a JSON parse error itself.
        let reply = self
            .0
            .post_message_with_response_limits(uri, message, session, auth, headers, limits)
            .with_subscriber(tracing::subscriber::NoSubscriber::default())
            .await
            .map_err(redact)?;
        let Some(id) = initialize else {
            return Ok(match reply {
                Reply::Sse(events, session) => Reply::Sse(safe_events(events), session),
                other => other,
            });
        };
        let (message, session) = reply
            .expect_initialized::<reqwest::Error>()
            .with_subscriber(tracing::subscriber::NoSubscriber::default())
            .await
            .map_err(redact)?;
        let ServerJsonRpcMessage::Response(response) = &message else {
            return Err(HttpError::Client(Failure::Invalid));
        };
        let ServerResult::InitializeResult(result) = &response.result else {
            return Err(HttpError::Client(Failure::Invalid));
        };
        if response.id != id {
            return Err(HttpError::Client(Failure::Invalid));
        }
        if !crate::handshake_versions().contains(&result.protocol_version) {
            return Err(HttpError::Client(Failure::Version));
        }
        Ok(Reply::Json(message, session))
    }

    async fn delete_session(
        &self,
        uri: Arc<str>,
        session: Arc<str>,
        auth: Option<String>,
        headers: Headers,
    ) -> std::result::Result<(), Error> {
        self.0
            .delete_session(uri, session, auth, headers)
            .await
            .map_err(redact)
    }

    async fn get_stream(
        &self,
        uri: Arc<str>,
        session: Option<Arc<str>>,
        last_event_id: Option<String>,
        auth: Option<String>,
        headers: Headers,
    ) -> std::result::Result<Events, Error> {
        self.get_stream_with_max_sse_event_size(
            uri,
            session,
            last_event_id,
            auth,
            headers,
            Limits::default().max_sse_event_size,
        )
        .await
    }

    async fn get_stream_with_max_sse_event_size(
        &self,
        uri: Arc<str>,
        session: Option<Arc<str>>,
        last_event_id: Option<String>,
        auth: Option<String>,
        headers: Headers,
        max_sse_event_size: usize,
    ) -> std::result::Result<Events, Error> {
        self.0
            .get_stream_with_max_sse_event_size(
                uri,
                session,
                last_event_id,
                auth,
                headers,
                max_sse_event_size,
            )
            .await
            .map(safe_events)
            .map_err(redact)
    }
}
