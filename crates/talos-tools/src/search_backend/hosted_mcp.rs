//! Inactive hosted search: fixed, stateless MCP profile, never a generic dispatcher.
//! A3 uses outbound rmcp models and private strict framing over existing SearchTransport.

use std::{fmt, io::Write, sync::Arc};

use reqwest::Url;
use rmcp::model::{
    CallToolRequest, CallToolRequestParams, ClientJsonRpcMessage, ClientNotification,
    ClientRequest, Implementation, InitializeRequest, InitializeRequestParams,
    InitializedNotification, ListToolsRequest, NumberOrString, PaginatedRequestParams,
    ProtocolVersion,
};
use serde::de::{self, DeserializeSeed, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value, json};
use talos_core::tool::{ToolNetworkAuthority, ToolNetworkManifest};
use thiserror::Error;

mod sse;
use self::sse::{SseError, SseLimits, visit_sse};

use super::transport::{
    SearchDns, TransportProxy,
    hosted::{HostedMedia, HostedPhase, HostedPostError, HostedResponse, HostedTransport},
};

const VERSION: &str = "2025-06-18";
const MAX_POST: usize = 16 * 1024;
const MAX_OUTBOUND: usize = 64 * 1024;
const MAX_EVENTS: usize = 32;
const MAX_DEPTH: usize = 32;
const MAX_TOKENS: usize = 8192;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Profile {
    Exa,
    Parallel,
}

impl Profile {
    fn tool(self) -> &'static str {
        match self {
            Self::Exa => "web_search_exa",
            Self::Parallel => "web_search",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub(super) enum HostedError {
    #[error(transparent)]
    Post(#[from] HostedPostError),
    #[error("hosted_mcp_invalid_query")]
    Query,
    #[error("hosted_mcp_outbound_limit")]
    Outbound,
    #[error("hosted_mcp_auth")]
    Auth,
    #[error("hosted_mcp_rate_limit")]
    Rate,
    #[error("hosted_mcp_http_status_{0}")]
    Http(u16),
    #[error("hosted_mcp_invalid_protocol")]
    Protocol,
    #[error("hosted_mcp_invalid_version")]
    Version,
    #[error("hosted_mcp_invalid_id")]
    Id,
    #[error("hosted_mcp_json_depth")]
    Depth,
    #[error("hosted_mcp_json_tokens")]
    Tokens,
    #[error("hosted_mcp_sse_limit")]
    Events,
    #[error("hosted_mcp_schema")]
    Schema,
    #[error("hosted_mcp_rpc_error")]
    Rpc,
    #[error("hosted_mcp_tool_error")]
    Tool,
    #[error("hosted_mcp_invalid_result")]
    Result,
    #[error("hosted_mcp_no_results")]
    NoResults,
}

pub(super) struct SearchRow {
    pub(super) url: String,
    pub(super) title: String,
    pub(super) snippet: Option<String>,
}

/// No Debug/Clone: owns fixed serialized request bytes and immutable network scope.
/// Execution consumes the prepared invocation; no network during preparation.
pub(super) struct PreparedHostedSearch {
    manifest: ToolNetworkManifest,
    endpoint: Url,
    proxy: Option<Arc<TransportProxy>>,
    profile: Profile,
    max_results: usize,
    payloads: [Vec<u8>; 4],
    #[cfg(test)]
    documentary_schema: Option<Value>,
}

struct BoundedWriter {
    bytes: Vec<u8>,
    max: usize,
}

impl Write for BoundedWriter {
    fn write(&mut self, input: &[u8]) -> std::io::Result<usize> {
        if input.len() > self.max.saturating_sub(self.bytes.len()) {
            return Err(std::io::Error::other("hosted payload limit"));
        }
        self.bytes.extend_from_slice(input);
        Ok(input.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn encode(remaining: &mut usize, message: &ClientJsonRpcMessage) -> Result<Vec<u8>, HostedError> {
    let mut writer = BoundedWriter {
        bytes: Vec::new(),
        max: MAX_POST.min(*remaining),
    };
    serde_json::to_writer(&mut writer, message).map_err(|_| HostedError::Outbound)?;
    *remaining -= writer.bytes.len();
    Ok(writer.bytes)
}

fn request(id: i64, message: ClientRequest) -> ClientJsonRpcMessage {
    ClientJsonRpcMessage::request(message, NumberOrString::Number(id))
}

fn messages(profile: Profile, query: String) -> [ClientJsonRpcMessage; 4] {
    let mut arguments = Map::new();
    arguments.insert("query".into(), Value::String(query));
    messages_with_arguments(profile, arguments)
}

fn messages_with_arguments(
    profile: Profile,
    arguments: Map<String, Value>,
) -> [ClientJsonRpcMessage; 4] {
    [
        request(
            1,
            ClientRequest::InitializeRequest(InitializeRequest::new(
                InitializeRequestParams::new(Default::default(), Implementation::new("talos", "1"))
                    .with_protocol_version(ProtocolVersion::V_2025_06_18),
            )),
        ),
        ClientJsonRpcMessage::notification(ClientNotification::InitializedNotification(
            InitializedNotification::default(),
        )),
        request(
            2,
            ClientRequest::ListToolsRequest(ListToolsRequest::with_param(
                PaginatedRequestParams::default(),
            )),
        ),
        request(
            3,
            ClientRequest::CallToolRequest(CallToolRequest::new(
                CallToolRequestParams::new(profile.tool()).with_arguments(arguments),
            )),
        ),
    ]
}

impl PreparedHostedSearch {
    pub(super) fn prepare(
        manifest: ToolNetworkManifest,
        endpoint: Url,
        proxy: Option<Arc<TransportProxy>>,
        profile: Profile,
        query: String,
        max_results: usize,
    ) -> Result<Self, HostedError> {
        if query.is_empty()
            || query.len() > 4096
            || query.trim().is_empty()
            || !(1..=20).contains(&max_results)
        {
            return Err(HostedError::Query);
        }
        HostedTransport::validate_scope(&manifest, &endpoint)?;
        let mut remaining = MAX_OUTBOUND;
        let [init, notification, list, call] = messages(profile, query);
        let payloads = [
            encode(&mut remaining, &init)?,
            encode(&mut remaining, &notification)?,
            encode(&mut remaining, &list)?,
            encode(&mut remaining, &call)?,
        ];
        Ok(Self {
            manifest,
            endpoint,
            proxy,
            profile,
            max_results,
            payloads,
            #[cfg(test)]
            documentary_schema: None,
        })
    }

    // Only compiled into unit tests; no configuration or production admission path.
    #[cfg(test)]
    pub(super) fn with_documentary_fixture(
        mut self,
        arguments: Map<String, Value>,
        schema: Value,
    ) -> Result<Self, HostedError> {
        let mut remaining = MAX_OUTBOUND;
        let [init, notification, list, call] = messages_with_arguments(self.profile, arguments);
        self.payloads = [
            encode(&mut remaining, &init)?,
            encode(&mut remaining, &notification)?,
            encode(&mut remaining, &list)?,
            encode(&mut remaining, &call)?,
        ];
        self.documentary_schema = Some(schema);
        Ok(self)
    }

    pub(super) fn manifest(&self) -> &ToolNetworkManifest {
        &self.manifest
    }

    pub(super) async fn execute(
        self,
        authority: Arc<dyn ToolNetworkAuthority>,
        dns: Arc<dyn SearchDns>,
    ) -> Result<Vec<SearchRow>, HostedError> {
        let mut transport =
            HostedTransport::new(self.manifest, self.endpoint, authority, dns, self.proxy)?;
        let [init, notification, list, call] = self.payloads;
        let mut decode = DecodeBudget::new();
        let response = transport.post(HostedPhase::Initialize, init).await?;
        validate_init(&decode.reply(response, 1)?)?;
        transport.check_live()?;

        let response = transport
            .post(HostedPhase::Established, notification)
            .await?;
        status_ok(response.status, 202)?;
        if !response.body.is_empty() {
            return Err(HostedError::Protocol);
        }
        transport.check_live()?;

        let response = transport.post(HostedPhase::Established, list).await?;
        let tools = decode.reply(response, 2)?;
        #[cfg(test)]
        if let Some(schema) = &self.documentary_schema {
            validate_tools_against(&tools, self.profile, schema)?;
        } else {
            validate_tools(&tools, self.profile)?;
        }
        #[cfg(not(test))]
        validate_tools(&tools, self.profile)?;
        transport.check_live()?;

        let response = transport.post(HostedPhase::Established, call).await?;
        let result = decode.reply(response, 3)?;
        transport.check_live()?;
        let rows = project(result, self.max_results)?;
        transport.check_live()?;
        Ok(rows)
    }
}

fn status_ok(status: u16, expected: u16) -> Result<(), HostedError> {
    match status {
        s if s == expected => Ok(()),
        401 | 403 => Err(HostedError::Auth),
        429 => Err(HostedError::Rate),
        200..=299 => Err(HostedError::Protocol),
        other => Err(HostedError::Http(other)),
    }
}

struct DecodeBudget {
    tokens: usize,
    events: usize,
    failure: Option<HostedError>,
}

impl DecodeBudget {
    fn new() -> Self {
        Self {
            tokens: MAX_TOKENS,
            events: MAX_EVENTS,
            failure: None,
        }
    }

    fn charge<E: de::Error>(&mut self) -> Result<(), E> {
        if self.tokens == 0 {
            self.failure = Some(HostedError::Tokens);
            return Err(E::custom("hosted JSON token limit"));
        }
        self.tokens -= 1;
        Ok(())
    }

    fn json(&mut self, input: &str) -> Result<Value, HostedError> {
        let mut deserializer = serde_json::Deserializer::from_str(input);
        let value = Seed {
            budget: self,
            depth: 1,
        }
        .deserialize(&mut deserializer)
        .map_err(|_| self.failure.unwrap_or(HostedError::Protocol))?;
        deserializer.end().map_err(|_| HostedError::Protocol)?;
        Ok(value)
    }

    fn reply(&mut self, response: HostedResponse, id: u64) -> Result<Value, HostedError> {
        status_ok(response.status, 200)?;
        let body = std::str::from_utf8(&response.body).map_err(|_| HostedError::Protocol)?;
        match response.media {
            Some(HostedMedia::Json) => correlated(self.json(body)?, id),
            Some(HostedMedia::Sse) => {
                let limits = SseLimits {
                    max_events: self.events,
                    max_event_data_bytes: MAX_POST,
                };
                let mut answer = None;
                let mut rejection = None;
                let result = visit_sse(body, limits, |event, data| {
                    self.events -= 1;
                    let parsed = if answer.is_some() || !matches!(event, None | Some("message")) {
                        Err(HostedError::Protocol)
                    } else {
                        self.json(data).and_then(|value| correlated(value, id))
                    };
                    match parsed {
                        Ok(value) => {
                            answer = Some(value);
                            Ok(())
                        }
                        Err(error) => {
                            rejection = Some(error);
                            Err(SseError::VisitorRejected)
                        }
                    }
                });
                match result {
                    Ok(()) => answer.ok_or(HostedError::Protocol),
                    Err(SseError::EventLimit | SseError::DataLimit) => Err(HostedError::Events),
                    Err(_) => Err(rejection.unwrap_or(HostedError::Protocol)),
                }
            }
            None => Err(HostedError::Protocol),
        }
    }
}

// A bounded visitor rejects duplicate keys before inserting nested values.
// Each value and object key is charged to the invocation-wide token allowance.
struct Seed<'a> {
    budget: &'a mut DecodeBudget,
    depth: usize,
}

impl<'de> DeserializeSeed<'de> for Seed<'_> {
    type Value = Value;

    fn deserialize<D: de::Deserializer<'de>>(self, d: D) -> Result<Value, D::Error> {
        if self.depth > MAX_DEPTH {
            self.budget.failure = Some(HostedError::Depth);
            return Err(de::Error::custom("hosted JSON depth limit"));
        }
        self.budget.charge()?;
        d.deserialize_any(self)
    }
}

struct Key<'a>(&'a mut DecodeBudget);

impl<'de> DeserializeSeed<'de> for Key<'_> {
    type Value = String;

    fn deserialize<D: de::Deserializer<'de>>(self, d: D) -> Result<String, D::Error> {
        d.deserialize_str(self)
    }
}

impl<'de> Visitor<'de> for Key<'_> {
    type Value = String;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JSON object key")
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<String, E> {
        self.0.charge()?;
        Ok(value.to_owned())
    }
}

impl<'de> Visitor<'de> for Seed<'_> {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("bounded JSON value")
    }

    fn visit_bool<E: de::Error>(self, value: bool) -> Result<Value, E> {
        Ok(Value::Bool(value))
    }

    fn visit_i64<E: de::Error>(self, value: i64) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_u64<E: de::Error>(self, value: u64) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_f64<E: de::Error>(self, value: f64) -> Result<Value, E> {
        Number::from_f64(value)
            .map(Value::Number)
            .ok_or_else(|| E::custom("invalid JSON number"))
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Value, E> {
        Ok(Value::String(value.to_owned()))
    }

    fn visit_unit<E: de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let mut values = Vec::new();
        while let Some(value) = seq.next_element_seed(Seed {
            budget: &mut *self.budget,
            depth: self.depth + 1,
        })? {
            values.push(value);
        }
        Ok(Value::Array(values))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let mut values = Map::new();
        while let Some(key) = map.next_key_seed(Key(&mut *self.budget))? {
            if values.contains_key(&key) {
                return Err(de::Error::custom("duplicate JSON key"));
            }
            let value = map.next_value_seed(Seed {
                budget: &mut *self.budget,
                depth: self.depth + 1,
            })?;
            values.insert(key, value);
        }
        Ok(Value::Object(values))
    }
}

fn correlated(value: Value, id: u64) -> Result<Value, HostedError> {
    let Value::Object(mut object) = value else {
        return Err(HostedError::Protocol);
    };
    if object.remove("jsonrpc").as_ref().and_then(Value::as_str) != Some("2.0") {
        return Err(HostedError::Protocol);
    }
    if object.remove("id").as_ref().and_then(Value::as_u64) != Some(id) {
        return Err(HostedError::Id);
    }
    if object.len() != 1 {
        return Err(HostedError::Protocol);
    }
    if let Some(result) = object.remove("result") {
        return Ok(result);
    }
    if let Some(error) = object.remove("error")
        && error.get("code").and_then(Value::as_i64).is_some()
        && error.get("message").and_then(Value::as_str).is_some()
    {
        return Err(HostedError::Rpc);
    }
    Err(HostedError::Protocol)
}

fn validate_init(result: &Value) -> Result<(), HostedError> {
    if result.get("protocolVersion").and_then(Value::as_str) != Some(VERSION) {
        return Err(HostedError::Version);
    }
    let info = result
        .get("serverInfo")
        .and_then(Value::as_object)
        .ok_or(HostedError::Protocol)?;
    for field in ["name", "version"] {
        if !info
            .get(field)
            .and_then(Value::as_str)
            .is_some_and(|text| !text.trim().is_empty() && !text.chars().any(char::is_control))
        {
            return Err(HostedError::Protocol);
        }
    }
    let caps = result
        .get("capabilities")
        .and_then(Value::as_object)
        .ok_or(HostedError::Protocol)?;
    let tools = caps
        .get("tools")
        .and_then(Value::as_object)
        .ok_or(HostedError::Protocol)?;
    if caps.len() != 1
        || tools
            .iter()
            .any(|(key, value)| key != "listChanged" || value.as_bool() != Some(false))
    {
        return Err(HostedError::Protocol);
    }
    Ok(())
}

fn pinned_schema() -> Value {
    json!({
        "type": "object",
        "properties": {"query": {"type": "string"}},
        "required": ["query"],
        "additionalProperties": false
    })
}

fn validate_tools(result: &Value, profile: Profile) -> Result<(), HostedError> {
    validate_tools_against(result, profile, &pinned_schema())
}

fn validate_tools_against(
    result: &Value,
    profile: Profile,
    schema: &Value,
) -> Result<(), HostedError> {
    let tools = result
        .get("tools")
        .and_then(Value::as_array)
        .ok_or(HostedError::Schema)?;
    if result.get("nextCursor").is_some()
        || tools.len() != 1
        || tools[0].get("name").and_then(Value::as_str) != Some(profile.tool())
        || tools[0].get("outputSchema").is_some()
        || tools[0].get("inputSchema") != Some(schema)
    {
        return Err(HostedError::Schema);
    }
    Ok(())
}

fn field<'a>(row: &'a Value, key: &str, max: usize) -> Result<&'a str, HostedError> {
    row.get(key)
        .and_then(Value::as_str)
        .filter(|text| {
            !text.trim().is_empty() && text.len() <= max && !text.chars().any(char::is_control)
        })
        .ok_or(HostedError::Result)
}

fn project(result: Value, max_results: usize) -> Result<Vec<SearchRow>, HostedError> {
    // The pinned 2025-06-18 profile admits only a terminal search result.
    // Reject extensions (including resultType, inputRequests and requestState)
    // even when the response also contains otherwise valid search rows.
    let object = result.as_object().ok_or(HostedError::Result)?;
    if object
        .keys()
        .any(|key| !matches!(key.as_str(), "structuredContent" | "isError" | "content"))
    {
        return Err(HostedError::Result);
    }
    match result.get("isError") {
        Some(Value::Bool(true)) => return Err(HostedError::Tool),
        None | Some(Value::Bool(false)) => {}
        _ => return Err(HostedError::Result),
    }
    let rows = result
        .get("structuredContent")
        .and_then(|content| content.get("results"))
        .and_then(Value::as_array)
        .ok_or(HostedError::Result)?;
    if rows.is_empty() {
        return Err(HostedError::NoResults);
    }
    if rows.len() > 20 {
        return Err(HostedError::Result);
    }
    let mut output = Vec::new();
    let mut remaining: usize = 32 * 1024;
    for (index, row) in rows.iter().enumerate() {
        let url = field(row, "url", 2048)?;
        let title = field(row, "title", 512)?;
        let snippet = match row.get("snippet") {
            None => None,
            Some(Value::String(text))
                if text.len() <= 2048 && !text.chars().any(char::is_control) =>
            {
                Some(text.as_str())
            }
            _ => return Err(HostedError::Result),
        };
        let parsed = Url::parse(url).map_err(|_| HostedError::Result)?;
        let authority = url
            .split_once("://")
            .and_then(|(_, rest)| rest.split(['/', '?', '#']).next())
            .ok_or(HostedError::Result)?;
        if url.trim() != url
            || authority.contains('@')
            || url.contains('\\')
            || !matches!(parsed.scheme(), "http" | "https")
            || parsed.host_str().is_none()
            || !parsed.username().is_empty()
            || parsed.password().is_some()
        {
            return Err(HostedError::Result);
        }
        let bytes = url.len() + title.len() + snippet.map_or(0, str::len);
        remaining = remaining.checked_sub(bytes).ok_or(HostedError::Result)?;
        if index < max_results {
            output.push(SearchRow {
                url: url.to_owned(),
                title: title.to_owned(),
                snippet: snippet.map(str::to_owned),
            });
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outbound_sdk_messages_preserve_frozen_envelopes_and_bounds() {
        for profile in [Profile::Exa, Profile::Parallel] {
            let query = "fixture \"query\"\n中";
            let expected = [
                json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
                    "protocolVersion":VERSION,"capabilities":{},"clientInfo":{"name":"talos","version":"1"}
                }}),
                json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
                json!({"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}),
                json!({"jsonrpc":"2.0","id":3,"method":"tools/call",
                    "params":{"name":profile.tool(),"arguments":{"query":query}}}),
            ];
            let outbound = messages(profile, query.into());
            let mut remaining = MAX_OUTBOUND;
            for (message, expected) in outbound.iter().zip(expected) {
                let before = remaining;
                let bytes = encode(&mut remaining, message).expect("encode request envelope");
                assert_eq!(before - remaining, bytes.len());
                assert_eq!(
                    serde_json::from_slice::<Value>(&bytes).expect("decode request envelope"),
                    expected
                );
                let mut exact = bytes.len();
                assert_eq!(
                    encode(&mut exact, message).expect("encode at exact byte limit"),
                    bytes
                );
                assert_eq!(exact, 0);
                let mut one_under = bytes.len() - 1;
                assert!(matches!(
                    encode(&mut one_under, message),
                    Err(HostedError::Outbound)
                ));
                assert_eq!(one_under, bytes.len() - 1);
            }
            let [_, _, _, oversized] = messages(profile, "\0".repeat(4096));
            let mut remaining = MAX_OUTBOUND;
            assert!(matches!(
                encode(&mut remaining, &oversized),
                Err(HostedError::Outbound)
            ));
            assert_eq!(remaining, MAX_OUTBOUND);
        }
    }

    #[test]
    fn documentary_supplier_arguments_encode_exactly_without_admission() {
        let query = "fixture query";
        for (profile, name, arguments) in [
            (
                Profile::Parallel,
                "web_search",
                json!({"objective": query, "search_queries": [query]}),
            ),
            (
                Profile::Exa,
                "web_search_exa",
                json!({"query": query, "numResults": 5}),
            ),
        ] {
            let map = arguments.as_object().expect("fixture arguments").clone();
            let outbound = messages_with_arguments(profile, map);
            let mut remaining = MAX_OUTBOUND;
            for message in &outbound[..3] {
                encode(&mut remaining, message).expect("encode fixture prelude");
            }
            let bytes = encode(&mut remaining, &outbound[3]).expect("encode fixture call");
            assert_eq!(
                serde_json::from_slice::<Value>(&bytes).expect("decode fixture call"),
                json!({"jsonrpc":"2.0","id":3,"method":"tools/call",
                    "params":{"name":name,"arguments":arguments}})
            );
        }
    }

    // Documentary fixtures, not captured supplier descriptors. The existing
    // synthetic execution contract must reject these until wire qualification.
    #[test]
    fn documented_supplier_argument_shapes_do_not_admit_unpinned_descriptors() {
        let parallel = json!({
            "type": "object",
            "properties": {
                "objective": {"type": "string"},
                "search_queries": {"type": "array", "items": {"type": "string"}}
            },
            "required": ["objective", "search_queries"],
            "additionalProperties": false
        });
        let exa = json!({
            "type": "object",
            "properties": {
                "query": {"type": "string"},
                "numResults": {"type": "number"}
            },
            "required": ["query"],
            "additionalProperties": false
        });
        for profile in [Profile::Exa, Profile::Parallel] {
            for schema in [&parallel, &exa] {
                let descriptor = json!({
                    "tools": [{"name": profile.tool(), "inputSchema": schema}]
                });
                assert_eq!(
                    validate_tools(&descriptor, profile),
                    Err(HostedError::Schema)
                );
            }
        }
    }

    #[test]
    fn documentary_terminal_payloads_are_not_pinned_mcp_results() {
        let parallel = json!({
            "search_id": "fixture",
            "results": [{
                "url": "https://example.invalid/",
                "title": "fixture",
                "publish_date": null,
                "excerpts": ["fixture"]
            }]
        });
        let exa = json!({
            "content": [{"type": "text", "text": "Title: fixture"}]
        });
        for result in [parallel, exa] {
            assert!(matches!(project(result, 1), Err(HostedError::Result)));
        }
    }

    #[test]
    fn json_duplicate_keys_depth_and_cumulative_tokens_fail_closed() {
        let mut budget = DecodeBudget::new();
        assert_eq!(
            budget.json(r#"{"x":{"a":1,"\u0061":2}}"#),
            Err(HostedError::Protocol)
        );
        let nested = format!("{}0{}", "[".repeat(32), "]".repeat(32));
        assert!(
            DecodeBudget::new()
                .json(&nested[1..nested.len() - 1])
                .is_ok()
        );
        assert_eq!(DecodeBudget::new().json(&nested), Err(HostedError::Depth));
        let mut budget = DecodeBudget::new();
        budget.tokens = 5;
        assert!(budget.json(r#"{"a":1}"#).is_ok());
        assert!(budget.json("[0]").is_ok());
        assert_eq!(budget.json("0"), Err(HostedError::Tokens));
    }

    #[test]
    fn strict_correlation_rejects_noninteger_id_and_multiple_outcomes() {
        for id in [json!("1"), json!(true), json!(1.0), Value::Null, json!(2)] {
            assert_eq!(
                correlated(json!({"jsonrpc":"2.0","id":id,"result":{}}), 1),
                Err(HostedError::Id)
            );
        }
        assert_eq!(
            correlated(json!({"jsonrpc":"2.0","id":1,"result":{},"error":null}), 1),
            Err(HostedError::Protocol)
        );
    }

    #[test]
    fn finite_sse_rejects_second_reply_even_after_valid_first() {
        let data = "data: {\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n\n";
        let reply = |body: String| HostedResponse {
            status: 200,
            media: Some(HostedMedia::Sse),
            body: body.into_bytes(),
        };
        assert!(DecodeBudget::new().reply(reply(data.into()), 1).is_ok());
        assert_eq!(
            DecodeBudget::new().reply(reply(data.repeat(2)), 1),
            Err(HostedError::Protocol)
        );
        assert_eq!(
            DecodeBudget::new().reply(reply(data.trim_end().into()), 1),
            Err(HostedError::Protocol)
        );
    }

    #[test]
    fn sse_data_at_production_limit_and_one_byte_over() {
        let json = r#"{"jsonrpc":"2.0","id":1,"result":{}}"#;
        for size in [16 * 1024, 16 * 1024 + 1] {
            let body = format!("data: {json}{}\r\n\r\n", " ".repeat(size - json.len()));
            let response = HostedResponse {
                status: 200,
                media: Some(HostedMedia::Sse),
                body: body.into_bytes(),
            };
            let expected = if size == 16 * 1024 {
                Ok(json!({}))
            } else {
                Err(HostedError::Events)
            };
            assert_eq!(DecodeBudget::new().reply(response, 1), expected);
        }
    }

    #[test]
    fn projection_charges_rows_beyond_the_requested_count() {
        let url = "https://result.invalid/";
        let title = "x";
        let snippet = "s".repeat(2048 - url.len() - title.len());
        let row = json!({"url":url, "title":title, "snippet":snippet});
        let mut rows = vec![row; 16];
        let result = project(json!({"structuredContent":{"results":rows}}), 1).expect("32 KiB");
        assert_eq!(result.len(), 1);
        rows[15]["snippet"] = json!(format!("{snippet}s"));
        assert!(matches!(
            project(json!({"structuredContent":{"results":rows}}), 1),
            Err(HostedError::Result)
        ));
    }

    #[test]
    fn projection_enforces_exact_field_and_row_limits() {
        let prefix = "https://result.invalid/";
        let row = json!({
            "url": format!("{prefix}{}", "x".repeat(2048 - prefix.len())),
            "title": "t".repeat(512),
            "snippet": "s".repeat(2048)
        });
        let wrap = |rows: Vec<Value>| json!({"structuredContent":{"results":rows}});
        let result = project(wrap(vec![row.clone()]), 1).expect("exact field limits");
        assert_eq!(result[0].url.len(), 2048);
        assert_eq!(result[0].title.len(), 512);
        assert_eq!(result[0].snippet.as_deref().map(str::len), Some(2048));
        for key in ["url", "title", "snippet"] {
            let mut oversized = row.clone();
            let value = row[key].as_str().expect("fixture field");
            oversized[key] = json!(format!("{value}x"));
            assert!(matches!(
                project(wrap(vec![oversized]), 1),
                Err(HostedError::Result)
            ));
        }
        let small = json!({"url":prefix,"title":"fixture"});
        assert_eq!(
            project(wrap(vec![small.clone(); 20]), 20)
                .expect("exact row limit")
                .len(),
            20
        );
        assert!(matches!(
            project(wrap(vec![small.clone(); 21]), 1),
            Err(HostedError::Result)
        ));
        assert!(matches!(
            project(wrap(vec![]), 1),
            Err(HostedError::NoResults)
        ));
        for invalid in [
            json!({"url":prefix,"title":null}),
            json!({"url":prefix,"title":" "}),
            json!({"url":prefix,"title":"fixture","snippet":42}),
            json!({"url":prefix,"title":"fixture","snippet":"bad\ntext"}),
            json!({"url":"https://user@result.invalid/","title":"fixture"}),
        ] {
            assert!(matches!(
                project(wrap(vec![small.clone(), invalid]), 1),
                Err(HostedError::Result)
            ));
        }
    }

    #[test]
    fn projection_rejects_mixed_result_modes_and_unknown_fields() {
        let valid = json!({
            "structuredContent": {"results": [{"url": "https://example.invalid/", "title": "fixture"}]},
            "isError": false,
            "content": []
        });
        assert!(project(valid.clone(), 1).is_ok());
        for (field, value) in [
            ("resultType", json!("input-required")),
            ("resultType", json!("complete")),
            ("resultType", Value::Null),
            ("inputRequests", json!([])),
            ("inputResponses", json!({})),
            ("requestState", json!("fixture")),
            ("_meta", json!({})),
            ("futureMode", json!(true)),
        ] {
            let mut result = valid.clone();
            result[field] = value;
            assert!(matches!(project(result, 1), Err(HostedError::Result)));
        }
    }

    #[test]
    fn projection_rejects_invalid_urls_and_does_not_disclose_errors() {
        for url in [
            "file:///tmp/data",
            "https://user:secret@example.invalid/",
            "https://@example.invalid/",
            "https://x.invalid/\n",
        ] {
            let result = json!({"structuredContent":{"results":[{"url":url,"title":"fixture"}]}});
            assert!(matches!(project(result, 1), Err(HostedError::Result)));
        }
        assert!(matches!(
            project(json!({"isError":true,"content":[{"text":"private"}]}), 1),
            Err(HostedError::Tool)
        ));
    }
}
