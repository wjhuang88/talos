//! Provider construction and configuration helpers.

use std::sync::Arc;

use talos_config::{Config, McpConfig};
use talos_mcp::types::{McpClientConfig, McpServerLaunchConfig};

pub(crate) fn config_to_mcp_client_config(config: &McpConfig) -> McpClientConfig {
    McpClientConfig {
        servers: config
            .servers
            .iter()
            .map(|s| McpServerLaunchConfig {
                name: s.name.clone(),
                transport: s.transport.clone(),
                command: s.command.clone(),
                args: s.args.clone(),
                env: s.env.clone(),
                cwd: s.cwd.clone(),
                url: s.url.clone(),
                sse_post_url: s.sse_post_url.clone(),
                headers: s.headers.clone(),
                auth_token_env: s.auth_token_env.clone(),
                authorization_env: s.authorization_env.clone(),
            })
            .collect(),
    }
}

pub(crate) fn parse_provider(s: &str) -> anyhow::Result<String> {
    let provider = s.trim().to_lowercase();
    if provider.is_empty() {
        anyhow::bail!("provider must be non-empty");
    }
    Ok(provider)
}

/// Exact output token limit shared by Provider construction and request admission.
///
/// Models without an explicit configured limit receive a conservative, visible
/// fallback of one quarter of context, bounded to 4K..32K. The Provider body
/// and Agent budget use this same value.
#[must_use]
pub(crate) fn effective_output_limit(config: &Config) -> u32 {
    talos_provider::openai_responses::factory::effective_output_limit(config)
}

#[cfg(test)]
pub(crate) fn build_provider(
    config: &Config,
    api_key: &str,
    mock: bool,
) -> anyhow::Result<Arc<dyn talos_core::provider::LanguageModel>> {
    ProviderOwner::default().build(config, api_key, mock)
}

/// One owner per CLI invocation or active session. Borrowers receive only the model.
#[derive(Default)]
pub(crate) struct ProviderOwner(Option<talos_provider::openai_responses::factory::VertexShutdown>);

impl ProviderOwner {
    pub(crate) async fn shutdown(&self) -> anyhow::Result<()> {
        if let Some(control) = &self.0 {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
            control
                .shutdown(deadline)
                .await
                .map_err(|_| anyhow::anyhow!("Vertex credential shutdown incomplete"))?;
        }
        Ok(())
    }

    pub(crate) async fn finish<T>(&self, outcome: anyhow::Result<T>) -> anyhow::Result<T> {
        match (outcome, self.shutdown().await) {
            (Err(error), Err(_)) => Err(error.context("Vertex credential shutdown incomplete")),
            (Ok(_), Err(error)) => Err(error),
            (result, Ok(())) => result,
        }
    }

    pub(crate) fn build(
        &mut self,
        config: &Config,
        api_key: &str,
        mock: bool,
    ) -> anyhow::Result<Arc<dyn talos_core::provider::LanguageModel>> {
        anyhow::ensure!(self.0.is_none(), "Vertex owner already bound");
        let (runtime_config, resolution) =
            crate::model_lifecycle::materialize_runtime_model_config(config);
        if let Some(diagnostic) = resolution.diagnostic.as_deref() {
            tracing::warn!(
                provider = %config.provider,
                model = %config.model,
                variant = ?config.variant,
                "{diagnostic}"
            );
        }
        let config = &runtime_config;

        if mock {
            use talos_provider::mock::MockProvider;
            let api_key = api_key.to_string();
            let debug_config = config.clone();
            return Ok(Arc::new(MockProvider::new().with_request_debug_builder(
                move |messages| {
                    match talos_provider::openai_responses::factory::build_configured_provider(
                        &debug_config,
                        &api_key,
                    ) {
                        Ok(provider) => provider
                            .request_preview(messages)
                            .map(|snapshot| {
                                serde_json::to_string(&snapshot)
                                    .unwrap_or_else(|_| snapshot.to_string())
                            })
                            .unwrap_or_else(|| {
                                serde_json::json!({
                                    "error": "selected provider does not expose a request preview",
                                })
                                .to_string()
                            }),
                        Err(error) => serde_json::json!({
                            "error": error.to_string(),
                        })
                        .to_string(),
                    }
                },
            )));
        }

        let (model, control) =
            talos_provider::openai_responses::factory::build_configured_provider_with_shutdown(
                config, api_key,
            )?;
        self.0 = control;
        Ok(model)
    }
}

#[cfg(test)]
#[path = "../../../tests/fixtures/i424_vertex_shutdown.rs"]
mod vertex_fixture;

#[cfg(test)]
mod tests {
    #[tokio::test]
    async fn vertex_owner_closes_before_exit() {
        if !super::vertex_fixture::isolated() {
            return;
        }
        let config = super::vertex_fixture::config();
        for failed in [true, false] {
            let mut owner = ProviderOwner::default();
            let model = owner.build(&config, "", false).expect("Vertex");
            let result = if failed {
                Err(anyhow::anyhow!("mode failed"))
            } else {
                Ok(())
            };
            assert_eq!(owner.finish(result).await.is_err(), failed);
            super::vertex_fixture::assert_closed(model).await;
        }
    }

    use super::*;
    use talos_core::message::Message;

    fn openai_o3_config(variant: Option<&str>) -> Config {
        let mut config = Config::default();
        config
            .set_active_model("openai/o3")
            .expect("builtin openai/o3 model");
        crate::model_lifecycle::apply_variant_change(&mut config, variant);
        config
    }

    fn reasoning_effort_from_real_request(config: &Config) -> Option<String> {
        let provider = build_provider(config, "sk-test-materialization", false).expect("provider");
        let preview = provider
            .request_preview(&[Message::User {
                content: "runtime materialization probe".to_string(),
            }])
            .expect("real provider request preview");
        preview
            .pointer("/body/reasoning_effort")
            .or_else(|| preview.pointer("/body/reasoning/effort"))
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
    }

    #[test]
    fn credential_lifecycle_legacy_static_cli_preview() {
        let mut config = openai_o3_config(None);
        config.providers.entry("openai".into()).or_default().api_key =
            Some("synthetic-i338-host-canary".into());
        let key = config.api_key().expect("legacy inline key");
        assert_eq!(key, "synthetic-i338-host-canary");
        let provider = build_provider(&config, &key, false).expect("configured provider");
        let preview = provider.request_preview(&[]).expect("preview");
        assert!(preview["headers"].get("Authorization").is_some());
        assert!(!preview.to_string().contains(key.as_str()));
    }

    #[test]
    fn provider_build_materializes_variant_reasoning_into_real_request() {
        let config = openai_o3_config(Some("high-reasoning"));
        assert_eq!(
            reasoning_effort_from_real_request(&config).as_deref(),
            Some("high")
        );
    }

    #[test]
    fn provider_build_normalizes_default_to_baseline_request_options() {
        let baseline = openai_o3_config(None);
        let explicit_default = openai_o3_config(Some("DEFAULT"));
        assert_eq!(explicit_default.variant, None);
        assert_eq!(
            reasoning_effort_from_real_request(&explicit_default),
            reasoning_effort_from_real_request(&baseline)
        );
    }

    #[test]
    fn provider_build_uses_safe_fallback_for_unknown_variant() {
        let baseline = openai_o3_config(None);
        let unknown = openai_o3_config(Some("deleted-variant"));
        let (_, resolution) = crate::model_lifecycle::materialize_runtime_model_config(&unknown);
        assert!(resolution.diagnostic.is_some());
        assert_eq!(
            reasoning_effort_from_real_request(&unknown),
            reasoning_effort_from_real_request(&baseline)
        );
    }
}
