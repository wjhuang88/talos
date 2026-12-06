//! Build script for talos-config.
//!
//! Normal builds: no-op (the committed `src/models.toml` is used as-is).
//!
//! When `BUILD_MODELS=1` is set, fetches the models.dev `api.json` dataset
//! and regenerates `src/models.toml` deterministically. This is an explicit
//! developer action; normal builds never require network access.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::process::Command;

#[path = "src/protocol_signal.rs"]
mod protocol_signal;

const API_JSON_URL: &str = "https://models.dev/api.json";

fn main() {
    println!("cargo:rerun-if-changed=src/models.toml");

    // Compress models.toml with zstd and embed the compressed bytes.
    // 1.1 MB → ~53 KB (22× compression). Runtime decompression via zstd
    // takes <1ms on first call. zstd is already in the dependency tree
    // via talos-session, so zero extra compile time.
    let toml_bytes = std::fs::read("src/models.toml").expect("models.toml must exist");

    let compressed = zstd::encode_all(toml_bytes.as_slice(), 22)
        .expect("failed to compress models.toml with zstd");

    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR must be set");
    let dest = std::path::Path::new(&out_dir).join("models_data.zst");
    std::fs::write(&dest, &compressed).expect("failed to write models_data.zst");

    println!(
        "cargo:warning=models.toml compressed: {} → {} bytes ({:.1}×)",
        toml_bytes.len(),
        compressed.len(),
        toml_bytes.len() as f64 / compressed.len() as f64
    );

    if std::env::var("BUILD_MODELS").is_err() {
        return;
    }

    println!("cargo:rerun-if-env-changed=BUILD_MODELS");
    match refresh_models_toml() {
        Ok(count) => {
            println!("cargo:warning=BUILD_MODELS: refreshed {count} models into src/models.toml");
            let toml_bytes =
                std::fs::read("src/models.toml").expect("models.toml must exist after refresh");
            let compressed =
                zstd::encode_all(toml_bytes.as_slice(), 22).expect("re-compress with zstd");
            std::fs::write(&dest, &compressed).expect("failed to re-write models_data.zst");
        }
        Err(e) => {
            println!("cargo:warning=BUILD_MODELS: failed to refresh models.toml: {e}");
            println!("cargo:warning=BUILD_MODELS: keeping existing committed models.toml");
        }
    }
}

fn refresh_models_toml() -> Result<usize, String> {
    let json = fetch_api_json()?;
    let (providers, models) = parse_api_json(&json)?;
    if models.is_empty() {
        return Err("no models with tool_call=true found in api.json".to_string());
    }
    let count = models.len();
    let toml_path = std::path::Path::new("src/models.toml");
    let previous = match std::fs::read_to_string(toml_path) {
        Ok(contents) => Some(
            toml::from_str::<TomlDataset>(&contents)
                .map_err(|error| format!("parse existing models.toml: {error}"))?,
        ),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(format!("read existing models.toml: {error}")),
    };
    let toml_output = generate_toml(providers, models, previous.as_ref());
    std::fs::write(toml_path, toml_output).map_err(|e| format!("write models.toml: {e}"))?;
    Ok(count)
}

fn fetch_api_json() -> Result<String, String> {
    let output = Command::new("curl")
        .args(["-fsSL", API_JSON_URL])
        .output()
        .map_err(|e| format!("failed to run curl: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("curl failed: {stderr}"));
    }

    String::from_utf8(output.stdout).map_err(|e| format!("invalid UTF-8 in response: {e}"))
}

#[derive(Deserialize)]
struct ApiProvider {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    api: Option<String>,
    #[serde(default)]
    npm: Option<String>,
    #[serde(default, deserialize_with = "deser_env")]
    env: Option<String>,
    #[serde(default)]
    doc: Option<String>,
    #[serde(default)]
    models: BTreeMap<String, ApiModel>,
}

fn deser_env<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum EnvField {
        Single(String),
        Array(Vec<String>),
    }

    match Option::<EnvField>::deserialize(d)? {
        Some(EnvField::Single(s)) => Ok(Some(s)),
        Some(EnvField::Array(arr)) => Ok(arr.into_iter().next()),
        None => Ok(None),
    }
}

#[derive(Deserialize)]
struct ApiModel {
    #[serde(default)]
    limit: Option<ApiLimit>,
    #[serde(default)]
    cost: Option<ApiCost>,
    #[serde(default)]
    tool_call: Option<bool>,
    #[serde(default)]
    reasoning: Option<bool>,
    #[serde(default)]
    structured_output: Option<bool>,
    #[serde(default)]
    attachment: Option<bool>,
    #[serde(default)]
    release_date: Option<String>,
    #[serde(default)]
    provider: Option<ApiModelProvider>,
}

#[derive(Deserialize)]
struct ApiModelProvider {
    #[serde(default)]
    npm: Option<String>,
    #[serde(default)]
    shape: Option<String>,
    #[serde(default)]
    api: Option<String>,
}

#[derive(Deserialize)]
struct ApiLimit {
    #[serde(default)]
    context: Option<u64>,
    #[serde(default)]
    output: Option<u64>,
}

#[derive(Deserialize)]
struct ApiCost {
    #[serde(default)]
    input: Option<f64>,
    #[serde(default)]
    output: Option<f64>,
    #[serde(default)]
    cache_read: Option<f64>,
}

fn parse_api_json(json: &str) -> Result<(Vec<TomlProvider>, Vec<TomlModel>), String> {
    let root: BTreeMap<String, ApiProvider> =
        serde_json::from_str(json).map_err(|e| format!("parse api.json: {e}"))?;

    let mut providers = Vec::new();
    let mut models = Vec::new();

    for (provider_id, provider) in &root {
        // Provider-level metadata from api.json
        let name = provider.name.clone().unwrap_or_else(|| provider_id.clone());
        let api_base_url = provider.api.clone();
        let protocol = infer_provider_protocol(provider.npm.as_deref(), api_base_url.as_deref());
        let env_var = provider.env.clone();
        let doc_url = provider.doc.clone();

        providers.push(TomlProvider {
            id: provider_id.clone(),
            name,
            api_base_url,
            protocol,
            env_var,
            doc_url,
        });

        for (model_id, model) in &provider.models {
            let tool_call = model.tool_call.unwrap_or(false);
            if !tool_call {
                continue;
            }

            let capabilities = TomlCapabilities {
                tools: true,
                structured_output: model.structured_output.unwrap_or(false),
                reasoning: model.reasoning.unwrap_or(false),
                image_input: model.attachment.unwrap_or(false),
            };

            let pricing = model.cost.as_ref().and_then(|c| {
                if c.input.is_some() || c.output.is_some() || c.cache_read.is_some() {
                    Some(TomlPricing {
                        input_per_1m: c.input,
                        output_per_1m: c.output,
                        cache_read_per_1m: c.cache_read,
                    })
                } else {
                    None
                }
            });

            let context_limit = model
                .limit
                .as_ref()
                .and_then(|l| l.context)
                .map(|v| v as u32);
            let output_limit = model
                .limit
                .as_ref()
                .and_then(|l| l.output)
                .map(|v| v as u32);
            let mut protocol = infer_model_protocol(
                model.provider.as_ref(),
                provider.npm.as_deref(),
                provider.api.as_deref(),
            );

            let mut api_base_url = infer_model_api_base_url(
                model.provider.as_ref(),
                provider.npm.as_deref(),
                provider.api.as_deref(),
            );
            if let Some(api) = api_base_url.as_deref()
                && !protocol.as_ref().is_some_and(|wire| {
                    reviewed_model_endpoint(provider_id, provider.api.as_deref(), api, wire)
                })
            {
                protocol = None;
                api_base_url = None;
            }
            models.push(TomlModel {
                id: model_id.clone(),
                provider: provider_id.clone(),
                api_base_url,
                protocol,
                context_limit,
                output_limit,
                release_date: model.release_date.clone(),
                pricing,
                capabilities,
                variants: Vec::new(),
            });
        }
    }

    providers.sort_by(|a, b| a.id.cmp(&b.id));
    models.sort_by(|a, b| a.provider.cmp(&b.provider).then_with(|| a.id.cmp(&b.id)));

    Ok((providers, models))
}

#[derive(Deserialize, Serialize)]
struct TomlDataset {
    providers: Vec<TomlProvider>,
    models: Vec<TomlModel>,
}

#[derive(Deserialize, Serialize)]
struct TomlProvider {
    id: String,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    api_base_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    protocol: Option<TomlProviderProtocol>,
    #[serde(skip_serializing_if = "Option::is_none")]
    env_var: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    doc_url: Option<String>,
}

#[derive(Clone, Deserialize, Serialize)]
enum TomlProviderProtocol {
    #[serde(rename = "anthropic-messages")]
    AnthropicMessages,
    #[serde(rename = "openai-chat")]
    OpenAIChat,
}

fn infer_provider_protocol(
    npm_package: Option<&str>,
    api_base_url: Option<&str>,
) -> Option<TomlProviderProtocol> {
    let package = npm_package.unwrap_or_default().to_ascii_lowercase();
    if package.contains("anthropic") {
        return Some(TomlProviderProtocol::AnthropicMessages);
    }

    let url = api_base_url.unwrap_or_default().to_ascii_lowercase();
    if url.contains("/anthropic/") {
        return Some(TomlProviderProtocol::AnthropicMessages);
    }

    if npm_package.is_some() || api_base_url.is_some() {
        return Some(TomlProviderProtocol::OpenAIChat);
    }

    None
}

#[derive(Clone, Deserialize, Serialize)]
enum TomlModelProtocol {
    #[serde(rename = "anthropic-messages")]
    AnthropicMessages,
    #[serde(rename = "openai-chat")]
    OpenAIChat,
    #[serde(rename = "openai-responses")]
    OpenAIResponses,
}

fn infer_model_protocol(
    model_provider: Option<&ApiModelProvider>,
    provider_npm: Option<&str>,
    provider_api: Option<&str>,
) -> Option<TomlModelProtocol> {
    use protocol_signal::{WireProtocolHint, infer_wire_protocol};
    // A message shape alone does not implement Azure, SigV4, Vertex or another transport.
    infer_wire_protocol(provider_npm, None)?;
    let npm_package = model_provider
        .and_then(|provider| provider.npm.as_deref())
        .or(provider_npm);
    infer_wire_protocol(npm_package, None)?;
    // URL overrides must be implemented HTTP transports, not Realtime/WebSocket endpoints.
    if let Some(api) = model_provider.and_then(|provider| provider.api.as_deref()) {
        // Runtime catalog routing requires a bindable, unchanged provider root. Do not emit a
        // wire hint that would leave its paired model endpoint unusable and fall back elsewhere.
        let parent = provider_api?;
        if !protocol_signal::is_http_model_endpoint(api)
            || !protocol_signal::is_http_model_endpoint(parent)
        {
            return None;
        }
    }
    infer_wire_protocol(
        npm_package,
        model_provider.and_then(|provider| provider.shape.as_deref()),
    )
    .map(|hint| match hint {
        WireProtocolHint::Chat => TomlModelProtocol::OpenAIChat,
        WireProtocolHint::Responses => TomlModelProtocol::OpenAIResponses,
        WireProtocolHint::Anthropic => TomlModelProtocol::AnthropicMessages,
    })
}

fn infer_model_api_base_url(
    model_provider: Option<&ApiModelProvider>,
    provider_npm: Option<&str>,
    provider_api: Option<&str>,
) -> Option<String> {
    infer_model_protocol(model_provider, provider_npm, provider_api)?;
    let api = model_provider?.api.as_deref()?;
    let parent = provider_api?;
    if api.trim().trim_end_matches('/') == parent.trim().trim_end_matches('/') {
        return None;
    }
    Some(api.trim().trim_end_matches('/').to_string())
}

// A different endpoint is also a credential destination. These exact provider/root/wire pairs
// were checked against primary vendor sources; SDK names alone do not establish vendor auth.
// See the 2026-10-28 endpoint review in PROVIDER-008-A-CATALOG-PROTOCOLS.md. No live input can
// expand this list. New pairs require a separately reviewed projection and transport evidence.
fn reviewed_model_endpoint(
    provider: &str,
    parent: Option<&str>,
    endpoint: &str,
    protocol: &TomlModelProtocol,
) -> bool {
    let expected = match (provider, protocol) {
        ("github-copilot", TomlModelProtocol::AnthropicMessages) => (
            "https://api.githubcopilot.com",
            "https://api.githubcopilot.com/v1",
        ),
        ("neon", TomlModelProtocol::OpenAIResponses) => (
            "${NEON_AI_GATEWAY_BASE_URL}/v1",
            "${NEON_AI_GATEWAY_BASE_URL}/openai/v1",
        ),
        ("ofox", TomlModelProtocol::AnthropicMessages) => {
            ("https://api.ofox.ai/v1", "https://api.ofox.ai/anthropic/v1")
        }
        ("zenmux", TomlModelProtocol::AnthropicMessages) => (
            "https://zenmux.ai/api/v1",
            "https://zenmux.ai/api/anthropic/v1",
        ),
        ("freemodel", TomlModelProtocol::OpenAIChat) => (
            "https://cc.freemodel.dev/v1",
            "https://api.freemodel.dev/v1",
        ),
        _ => return false,
    };
    parent.is_some_and(|parent| parent.trim().trim_end_matches('/') == expected.0)
        && endpoint.trim().trim_end_matches('/') == expected.1
}

#[derive(Clone, Deserialize, Serialize)]
struct TomlModel {
    id: String,
    provider: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    protocol: Option<TomlModelProtocol>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    api_base_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    context_limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    output_limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    release_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pricing: Option<TomlPricing>,
    capabilities: TomlCapabilities,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    variants: Vec<TomlVariant>,
}

#[derive(Clone, Deserialize, Serialize)]
struct TomlPricing {
    #[serde(skip_serializing_if = "Option::is_none")]
    input_per_1m: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    output_per_1m: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cache_read_per_1m: Option<f64>,
}

#[derive(Clone, Deserialize, Serialize)]
struct TomlCapabilities {
    #[serde(default)]
    #[serde(skip_serializing_if = "is_false")]
    tools: bool,
    #[serde(default)]
    #[serde(skip_serializing_if = "is_false")]
    structured_output: bool,
    #[serde(default)]
    #[serde(skip_serializing_if = "is_false")]
    reasoning: bool,
    #[serde(default)]
    #[serde(skip_serializing_if = "is_false")]
    image_input: bool,
}

#[derive(Clone, Deserialize, Serialize)]
struct TomlVariant {
    id: String,
    label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    reasoning_effort: Option<String>,
}

fn is_false(b: &bool) -> bool {
    !b
}

fn generate_toml(
    providers: Vec<TomlProvider>,
    mut models: Vec<TomlModel>,
    previous: Option<&TomlDataset>,
) -> String {
    if let Some(previous) = previous {
        for model in &mut models {
            if let Some(old) = previous
                .models
                .iter()
                .find(|old| old.provider == model.provider && old.id == model.id)
            {
                model.variants = old.variants.clone();
            }
        }

        // Preserve the compatibility alias and the reviewed Vertex transport
        // entry when the upstream feed retires either ID.
        for (provider, id) in [
            ("kimi-for-coding", "k2p7"),
            ("google-vertex", "gemini-2.5-flash"),
        ] {
            if !models
                .iter()
                .any(|model| model.provider == provider && model.id == id)
                && let Some(legacy) = previous
                    .models
                    .iter()
                    .find(|model| model.provider == provider && model.id == id)
            {
                models.push(legacy.clone());
            }
        }
    }
    let dataset = TomlDataset { providers, models };
    let body = toml::to_string_pretty(&dataset).unwrap_or_default();

    let mut output = String::new();
    output.push_str("# Built-in model dataset for Talos.\n");
    output.push_str("# Regenerated from models.dev via BUILD_MODELS=1.\n");
    output.push_str("# Only models with tool calling support are included.\n\n");
    output.push_str(&body);
    output
}

#[cfg(test)]
mod protocol_admission_tests {
    use super::*;

    fn signal(npm: &str, shape: &str, api: Option<&str>) -> ApiModelProvider {
        ApiModelProvider {
            npm: Some(npm.into()),
            shape: Some(shape.into()),
            api: api.map(str::to_string),
        }
    }

    #[test]
    fn responses_shape_does_not_admit_unimplemented_host_transports() {
        let model = signal("@ai-sdk/openai", "responses", None);
        for host in [
            "@ai-sdk/amazon-bedrock",
            "@ai-sdk/azure",
            "@ai-sdk/google-vertex",
            "@vendor/unknown",
        ] {
            assert!(infer_model_protocol(Some(&model), Some(host), None).is_none());
        }
        assert!(matches!(
            infer_model_protocol(Some(&model), Some("@ai-sdk/openai-compatible"), None),
            Some(TomlModelProtocol::OpenAIResponses)
        ));
    }

    #[test]
    fn model_specific_http_endpoint_is_preserved_with_its_protocol() {
        let model = signal(
            "@ai-sdk/openai",
            "responses",
            Some("https://gateway.test/other/v1"),
        );
        assert!(matches!(
            infer_model_protocol(
                Some(&model),
                Some("@ai-sdk/openai-compatible"),
                Some("https://gateway.test/v1")
            ),
            Some(TomlModelProtocol::OpenAIResponses)
        ));
        assert_eq!(
            infer_model_api_base_url(
                Some(&model),
                Some("@ai-sdk/openai-compatible"),
                Some("https://gateway.test/v1")
            )
            .as_deref(),
            Some("https://gateway.test/other/v1")
        );
        assert!(matches!(
            infer_model_protocol(
                Some(&model),
                Some("@ai-sdk/openai-compatible"),
                Some("https://gateway.test/other/v1/")
            ),
            Some(TomlModelProtocol::OpenAIResponses)
        ));
    }

    #[test]
    fn model_endpoint_transport_is_not_implied_by_sdk_shape() {
        for api in [
            "wss://gateway.test/realtime",
            "ws://gateway.test/realtime",
            "ftp://gateway.test",
            "http://remote.test/v1",
            "http://localhost:80@remote.test/v1",
            "http://[::1]@remote.test/v1",
        ] {
            let model = signal("@ai-sdk/openai-compatible", "completions", Some(api));
            assert!(
                infer_model_protocol(
                    Some(&model),
                    Some("@ai-sdk/openai-compatible"),
                    Some("https://gateway.test/v1")
                )
                .is_none()
            );
            assert!(
                infer_model_api_base_url(
                    Some(&model),
                    Some("@ai-sdk/openai-compatible"),
                    Some("https://gateway.test/v1")
                )
                .is_none()
            );
        }
        let model = signal(
            "@ai-sdk/openai",
            "responses",
            Some("${GATEWAY_ROOT}/openai/v1"),
        );
        assert_eq!(
            infer_model_api_base_url(
                Some(&model),
                Some("@ai-sdk/openai-compatible"),
                Some("${GATEWAY_ROOT}/v1")
            )
            .as_deref(),
            Some("${GATEWAY_ROOT}/openai/v1")
        );
    }

    #[test]
    fn model_endpoint_without_a_bindable_provider_root_has_no_wire_hint() {
        let model = signal(
            "@ai-sdk/openai",
            "responses",
            Some("https://model.test/openai/v1"),
        );
        for root in [None, Some("wss://provider.test/realtime")] {
            assert!(
                infer_model_protocol(Some(&model), Some("@ai-sdk/openai-compatible"), root)
                    .is_none()
            );
            assert!(
                infer_model_api_base_url(Some(&model), Some("@ai-sdk/openai-compatible"), root)
                    .is_none()
            );
        }
    }

    #[test]
    fn different_endpoint_admission_requires_reviewed_wire_and_credential_destination() {
        assert!(reviewed_model_endpoint(
            "neon",
            Some("${NEON_AI_GATEWAY_BASE_URL}/v1"),
            "${NEON_AI_GATEWAY_BASE_URL}/openai/v1",
            &TomlModelProtocol::OpenAIResponses
        ));
        assert!(reviewed_model_endpoint(
            "freemodel",
            Some("https://cc.freemodel.dev/v1"),
            "https://api.freemodel.dev/v1",
            &TomlModelProtocol::OpenAIChat
        ));
        assert!(reviewed_model_endpoint(
            "github-copilot",
            Some("https://api.githubcopilot.com"),
            "https://api.githubcopilot.com/v1",
            &TomlModelProtocol::AnthropicMessages
        ));
        assert!(!reviewed_model_endpoint(
            "neon",
            Some("https://replaced.test/v1"),
            "${NEON_AI_GATEWAY_BASE_URL}/openai/v1",
            &TomlModelProtocol::OpenAIResponses
        ));
        assert!(!reviewed_model_endpoint(
            "neon",
            Some("${NEON_AI_GATEWAY_BASE_URL}/v1"),
            "https://unreviewed.test/openai/v1",
            &TomlModelProtocol::OpenAIResponses
        ));
        assert!(!reviewed_model_endpoint(
            "neon",
            Some("${NEON_AI_GATEWAY_BASE_URL}/v1"),
            "${NEON_AI_GATEWAY_BASE_URL}/openai/v1",
            &TomlModelProtocol::OpenAIChat
        ));
        let source = r#"{"github-copilot":{"npm":"@ai-sdk/openai-compatible","api":"https://api.githubcopilot.com","models":{"fixture":{"tool_call":true,"provider":{"npm":"@ai-sdk/anthropic","api":"https://api.githubcopilot.com/v1"}}}}}"#;
        let (_, models) = parse_api_json(source).expect("catalog fixture");
        assert!(matches!(
            models[0].protocol,
            Some(TomlModelProtocol::AnthropicMessages)
        ));
        assert_eq!(
            models[0].api_base_url.as_deref(),
            Some("https://api.githubcopilot.com/v1")
        );
        assert!(!reviewed_model_endpoint(
            "github-copilot",
            Some("https://gateway.test"),
            "https://api.githubcopilot.com/v1",
            &TomlModelProtocol::AnthropicMessages
        ));
        assert!(!reviewed_model_endpoint(
            "github-copilot",
            Some("https://api.githubcopilot.com"),
            "https://api.githubcopilot.com/v1",
            &TomlModelProtocol::OpenAIChat
        ));
    }

    #[test]
    fn unknown_model_sdk_or_shape_has_no_automatic_protocol() {
        let unknown = signal("@ai-sdk/amazon-bedrock/mantle", "responses", None);
        assert!(
            infer_model_protocol(Some(&unknown), Some("@ai-sdk/openai-compatible"), None).is_none()
        );
        let future = signal("@ai-sdk/openai", "future", None);
        assert!(infer_model_protocol(Some(&future), Some("@ai-sdk/openai"), None).is_none());
    }
}
