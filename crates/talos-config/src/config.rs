use crate::{
    Config, ConfigError, ConfigStore, ConfigUnsetOutcome, Credentials, ModelConfig,
    ProtocolResolution, ProviderConfig, ProviderProtocol, builtin_provider_config, home_dir, model,
    normalize_provider_endpoint, opencode, resolve_config_provider_protocol,
};
use std::env;
use std::path::PathBuf;

/// Provenance for the active model's resolved context window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextLimitSource {
    /// The user supplied an explicit per-model limit.
    Configured,
    /// A single packaged catalog record supplied the limit.
    CatalogInferred,
    /// No safe local catalog match exists.
    Unknown,
}

/// Context-window resolution result, including its provenance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContextLimitResolution {
    /// Resolved context window, or `None` when the catalog has no safe value.
    pub limit: Option<u32>,
    /// Why this value was (or was not) resolved.
    pub source: ContextLimitSource,
}

/// Source of one resolved model field; inference never verifies an endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelFieldSource {
    /// An explicit user value, including false.
    Configured,
    /// A uniquely matched canonical catalog record.
    CatalogInferred,
    /// No applicable value is known.
    Unknown,
}

/// A model field with its independent provenance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedModelField<T> {
    /// Known value; absence is distinct from an explicit false or zero.
    pub value: Option<T>,
    /// Authority that supplied the value.
    pub source: ModelFieldSource,
}

impl<T> ResolvedModelField<T> {
    fn resolve(configured: Option<T>, inferred: Option<T>) -> Self {
        let (value, source) = if configured.is_some() {
            (configured, ModelFieldSource::Configured)
        } else if inferred.is_some() {
            (inferred, ModelFieldSource::CatalogInferred)
        } else {
            (None, ModelFieldSource::Unknown)
        };
        Self { value, source }
    }
}

/// Canonical identity supplying inferred fields, not a verified endpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchedCatalogIdentity {
    /// Catalog provider owning the record.
    pub provider: String,
    /// Exact catalog model identifier.
    pub model: String,
}

/// Per-field model resolution without operational fallback or config mutation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelFieldResolution {
    /// Unique canonical identity, if one exists.
    pub matched_catalog: Option<MatchedCatalogIdentity>,
    /// Input context tokens.
    pub context_limit: ResolvedModelField<u32>,
    /// Output request ceiling in tokens.
    pub output_limit: ResolvedModelField<u32>,
    /// Image capability; unknown remains distinct from unsupported.
    pub image_input: ResolvedModelField<bool>,
    /// Reasoning capability, distinct from configured reasoning parameters.
    pub reasoning_supported: ResolvedModelField<bool>,
}

fn infer_catalog_context(
    catalog: &[model::ModelMetadata],
    provider: &str,
    model_id: &str,
) -> Option<u32> {
    infer_catalog_model(catalog, provider, model_id).and_then(|meta| meta.context_limit)
}

// Resolve identity once so every inferred field comes from the same record.
// Exact ambiguity must not fall through to a normalized identity.
fn infer_catalog_model<'a>(
    catalog: &'a [model::ModelMetadata],
    provider: &str,
    model_id: &str,
) -> Option<&'a model::ModelMetadata> {
    if model::builtin_providers()
        .iter()
        .any(|entry| entry.id == provider)
    {
        return model::find_model_by_provider(catalog, provider, model_id);
    }

    let mut exact = catalog.iter().filter(|meta| meta.id == model_id);
    if let Some(candidate) = exact.next() {
        return exact.next().is_none().then_some(candidate);
    }

    let normalized = model_id
        .split_once(['/', ':'])
        .and_then(|(_, remainder)| (!remainder.is_empty()).then_some(remainder))?;
    let mut matches = catalog.iter().filter(|meta| meta.id == normalized);
    let candidate = matches.next()?;
    matches.next().is_none().then_some(candidate)
}

impl Config {
    /// Resolve image eligibility without collapsing unknown into unsupported.
    /// Protocol support and file authorization remain separate host gates.
    #[must_use]
    pub fn resolved_image_input_capability(&self) -> talos_core::model::ImageInputCapability {
        use talos_core::model::ImageInputCapability;
        match self.resolve_model_fields().image_input.value {
            Some(true) => ImageInputCapability::Supported,
            Some(false) => ImageInputCapability::Unsupported,
            None => ImageInputCapability::Unknown,
        }
    }

    /// Resolve the active model's fields from packaged catalog metadata.
    ///
    /// Performs no network requests and never writes inferred values to config.
    #[must_use]
    pub fn resolve_model_fields(&self) -> ModelFieldResolution {
        self.resolve_model_fields_with_catalog(&model::builtin_models())
    }

    /// Resolve fields from one unique identity in the supplied local catalog.
    #[must_use]
    pub fn resolve_model_fields_with_catalog(
        &self,
        catalog: &[model::ModelMetadata],
    ) -> ModelFieldResolution {
        self.resolve_named_model_fields_with_catalog(&self.provider, &self.model, catalog)
    }

    /// Resolve a picker model without changing the active model or persisted config.
    #[must_use]
    pub fn resolve_named_model_fields_with_catalog(
        &self,
        provider: &str,
        model_id: &str,
        catalog: &[model::ModelMetadata],
    ) -> ModelFieldResolution {
        let configured = self
            .providers
            .get(provider)
            .and_then(|entry| entry.models.get(model_id));
        let matched = infer_catalog_model(catalog, provider, model_id);
        ModelFieldResolution {
            matched_catalog: matched.map(|meta| MatchedCatalogIdentity {
                provider: meta.provider.clone(),
                model: meta.id.clone(),
            }),
            context_limit: ResolvedModelField::resolve(
                configured.as_ref().and_then(|model| model.context_limit),
                matched.and_then(|model| model.context_limit),
            ),
            output_limit: ResolvedModelField::resolve(
                configured.as_ref().and_then(|model| model.output_limit),
                matched.and_then(|model| model.output_limit),
            ),
            reasoning_supported: ResolvedModelField::resolve(
                configured
                    .as_ref()
                    .and_then(|model| model.reasoning_supported),
                matched.map(|model| model.capabilities.reasoning),
            ),
            image_input: ResolvedModelField::resolve(
                configured.as_ref().and_then(|model| model.image_input),
                matched.map(|model| model.capabilities.image_input),
            ),
        }
    }

    /// Returns the default path for the configuration file: `~/.talos/config.toml`.
    pub fn default_path() -> PathBuf {
        let mut path = home_dir();
        path.push(".talos");
        path.push("config.toml");
        path
    }

    /// Loads configuration from the default path `~/.talos/config.toml`.
    ///
    /// If the file exists, it is read and environment variable substitution
    /// is performed. If the file does not exist, returns a default config
    /// (env-only mode).
    ///
    /// Does **not** enforce [`Config::validate`]'s "must be runnable" rules
    /// (non-empty `model`/`provider`, credential presence). An on-disk config
    /// with an empty `model` is a legitimate, expected state — for example,
    /// before the first-run setup wizard runs, or before `talos config set`
    /// has a chance to populate it. Callers that need a fully-configured,
    /// runnable session (interactive TUI/print/RPC modes) check
    /// `config.model.is_empty()` themselves and route to the setup wizard or
    /// a helpful error. Callers that persist an edit (`talos config set`)
    /// call [`Config::validate`] explicitly after applying the edit, before
    /// saving.
    pub fn load() -> Result<Self, ConfigError> {
        ConfigStore::default_store().load_effective()
    }

    fn uses_vertex_adc(&self) -> bool {
        self.provider_protocol() == ProviderProtocol::GoogleGemini
            && matches!(
                self.active_provider_config().gemini,
                Some(crate::GeminiTransportConfig::Vertex { .. })
            )
    }

    fn uses_azure_supplied_token(&self) -> bool {
        self.provider_protocol() == ProviderProtocol::AzureOpenAI
            && self
                .active_provider_config()
                .azure
                .as_ref()
                .is_some_and(|profile| {
                    matches!(
                        profile.authentication,
                        crate::AzureAuthentication::EntraToken { .. }
                    )
                })
    }

    fn uses_dispatch_credentials(&self) -> bool {
        self.provider_protocol() == ProviderProtocol::AmazonBedrock
            || self.uses_vertex_adc()
            || self.uses_azure_supplied_token()
    }

    /// Returns the API key for the current provider.
    ///
    /// Resolution order:
    /// 1. Inline `providers.<name>.api_key` from the config file.
    /// 2. Provider-specific env var from `providers.<name>.api_key_env`.
    /// 3. Built-in provider env var: `ANTHROPIC_API_KEY` or `OPENAI_API_KEY`.
    /// 4. For the built-in OpenAI provider only, additionally `OPENAI_COMPAT_API_KEY`.
    ///    This is the conventional name for keys issued by OpenAI-compatible
    ///    gateways (DashScope / Bailian / Z.ai / self-hosted). It is checked
    ///    after `OPENAI_API_KEY` so existing setups are unaffected.
    ///
    /// Vertex ADC, Azure supplied tokens and Bedrock SigV4 use credentials
    /// acquired by their selected transport at dispatch.
    pub fn api_key(&self) -> Result<String, ConfigError> {
        if self.uses_dispatch_credentials() {
            return Ok(String::new());
        }
        let provider = self.active_provider_config();

        if let Some(key) = provider.api_key.as_deref()
            && !key.is_empty()
        {
            return Ok(key.to_string());
        }

        let primary = provider
            .api_key_env
            .as_deref()
            .unwrap_or(match self.provider.as_str() {
                "anthropic" => "ANTHROPIC_API_KEY",
                "openai" => "OPENAI_API_KEY",
                _ => "",
            });

        if !primary.is_empty()
            && let Ok(key) = env::var(primary)
            && !key.is_empty()
        {
            return Ok(key);
        }

        if self.provider == "openai"
            && let Ok(key) = env::var("OPENAI_COMPAT_API_KEY")
            && !key.is_empty()
        {
            return Ok(key);
        }

        Err(ConfigError::MissingApiKey(
            self.provider.clone(),
            if self.provider == "openai" {
                "OPENAI_API_KEY or OPENAI_COMPAT_API_KEY".to_string()
            } else if primary.is_empty() {
                format!("providers.{}.api_key or api_key_env", self.provider)
            } else {
                primary.to_string()
            },
        ))
    }

    /// Returns the provider-level base URL override.
    ///
    /// Use [`Self::resolve_provider_endpoint`] for the effective model-specific connection.
    ///
    /// `None` means "use the provider's hard-coded default endpoint".
    /// `Some(url)` is sent verbatim to the provider's HTTP client via
    /// `with_base_url()`. Honored for both OpenAI and Anthropic providers.
    pub fn base_url(&self) -> Option<String> {
        self.active_provider_config().base_url
    }

    /// Returns the effective wire protocol used by provider construction.
    #[must_use]
    pub fn provider_protocol(&self) -> ProviderProtocol {
        self.resolve_provider_protocol().protocol
    }

    /// Resolves the provider wire protocol without endpoint probing or cross-protocol retry.
    ///
    /// Model and provider overrides, catalog evidence and confirmed defaults use the same
    /// precedence as the runtime adapter factory.
    #[must_use]
    pub fn resolve_provider_protocol(&self) -> ProtocolResolution<ProviderProtocol> {
        resolve_config_provider_protocol(self)
    }

    /// Resolves another model's protocol for selection previews without changing the active model.
    #[must_use]
    pub fn resolve_model_protocol(
        &self,
        provider: &str,
        model: &str,
    ) -> ProtocolResolution<ProviderProtocol> {
        crate::protocol_resolution::resolve_model_provider_protocol(self, provider, model)
    }

    #[must_use]
    pub fn tool_protocol(&self) -> talos_core::tool::ToolProtocol {
        self.active_provider_config().tool_protocol
    }

    /// Returns the configured context limit for the active provider/model.
    #[must_use]
    pub fn context_limit(&self) -> Option<u32> {
        self.active_model_config()
            .and_then(|model| model.context_limit)
    }

    /// Returns the configured output limit for the active provider/model.
    #[must_use]
    pub fn output_limit(&self) -> Option<u32> {
        self.active_model_config()
            .and_then(|model| model.output_limit)
    }

    /// Resolves model limits using the precedence chain:
    /// 1. User-configured limits in `~/.talos/config.toml`.
    /// 2. Built-in catalog from `builtin_models()`.
    /// 3. Conservative fallback `(128_000, None)`.
    #[must_use]
    pub fn resolve_model_limits(&self) -> (u32, Option<u32>) {
        self.resolve_model_limits_with_catalog(None)
    }

    /// Resolves only the context window and reports whether it was configured,
    /// conservatively inferred from the packaged catalog, or left unknown.
    ///
    /// Custom providers may use one leading gateway/provider segment in the
    /// model id (`gateway/model` or `gateway:model`). Matching is exact first;
    /// a normalized match is accepted only when exactly one catalog record has
    /// a known context limit. No fuzzy matching or network access occurs.
    #[must_use]
    pub fn resolve_context_limit(&self) -> ContextLimitResolution {
        self.resolve_context_limit_with_catalog(&model::builtin_models())
    }

    /// Variant of [`Config::resolve_context_limit`] for tests or callers with
    /// an explicit local catalog overlay.
    #[must_use]
    pub fn resolve_context_limit_with_catalog(
        &self,
        catalog: &[model::ModelMetadata],
    ) -> ContextLimitResolution {
        if let Some(limit) = self
            .active_model_config()
            .and_then(|model_config| model_config.context_limit)
        {
            return ContextLimitResolution {
                limit: Some(limit),
                source: ContextLimitSource::Configured,
            };
        }

        if let Some(context_limit) = infer_catalog_context(catalog, &self.provider, &self.model) {
            return ContextLimitResolution {
                limit: Some(context_limit),
                source: ContextLimitSource::CatalogInferred,
            };
        }

        ContextLimitResolution {
            limit: None,
            source: ContextLimitSource::Unknown,
        }
    }

    /// Resolves model limits with an optional catalog overlay.
    ///
    /// Precedence (highest first):
    /// 1. User-configured limits in `~/.talos/config.toml`.
    /// 2. Catalog DB data (when `catalog` is `Some`).
    /// 3. Built-in catalog from `builtin_models()`.
    /// 4. Conservative fallback `(128_000, None)`.
    ///
    /// When `catalog` is `None` (catalog unavailable or corrupt), the chain
    /// degrades gracefully to built-in data then fallback — startup is never
    /// blocked by catalog DB failure.
    #[must_use]
    pub fn resolve_model_limits_with_catalog(
        &self,
        catalog: Option<&[model::ModelMetadata]>,
    ) -> (u32, Option<u32>) {
        const CONSERVATIVE_FALLBACK: u32 = 128_000;

        let configured = self.active_model_config();
        let builtins = model::builtin_models();
        let inference_catalog = catalog.unwrap_or(&builtins);
        let inferred =
            infer_catalog_model(inference_catalog, &self.provider, &self.model).or_else(|| {
                // Built-in providers retain their packaged fallback if an
                // external catalog omits the model. Custom ambiguity never
                // falls through to a different catalog.
                model::builtin_providers()
                    .iter()
                    .any(|provider| provider.id == self.provider)
                    .then(|| model::find_model_by_provider(&builtins, &self.provider, &self.model))
                    .flatten()
            });

        // Resolve fields independently. A context override must not erase a
        // catalog output ceiling, and an output override does not require context.
        let context = configured
            .as_ref()
            .and_then(|model| model.context_limit)
            .or_else(|| inferred.and_then(|model| model.context_limit))
            .unwrap_or(CONSERVATIVE_FALLBACK);
        let output = configured
            .as_ref()
            .and_then(|model| model.output_limit)
            .or_else(|| inferred.and_then(|model| model.output_limit));
        (context, output)
    }

    /// Returns the active provider config with built-in defaults applied.
    #[must_use]
    pub fn active_provider_config(&self) -> ProviderConfig {
        let mut config = builtin_provider_config(&self.provider).unwrap_or_default();
        if let Some(user_config) = self.providers.get(&self.provider) {
            let protocol_explicit = !user_config.protocol.is_unspecified();
            if protocol_explicit {
                config.protocol = user_config.protocol.clone();
            }
            if user_config.base_url.is_some() {
                let raw_base_url = user_config.base_url.as_deref().unwrap_or_default();
                let endpoint = normalize_provider_endpoint(raw_base_url);
                if protocol_explicit {
                    let compatible_normalization = matches!(
                        (&user_config.protocol, &endpoint.protocol),
                        (
                            ProviderProtocol::AnthropicMessages,
                            ProviderProtocol::AnthropicMessages
                        ) | (ProviderProtocol::OpenAIChat, ProviderProtocol::OpenAIChat)
                    );
                    config.base_url = Some(if compatible_normalization {
                        endpoint.base_url
                    } else {
                        raw_base_url.trim().trim_end_matches('/').to_string()
                    });
                } else if endpoint.protocol == ProviderProtocol::AnthropicMessages
                    || config.protocol.is_unspecified()
                    || config.protocol == ProviderProtocol::OpenAIChat
                {
                    config.protocol = endpoint.protocol;
                    config.base_url = Some(endpoint.base_url);
                } else {
                    config.base_url = Some(raw_base_url.trim().trim_end_matches('/').to_string());
                }
            }
            if user_config.api_key.is_some() {
                config.api_key = user_config.api_key.clone();
            }
            if user_config.api_key_env.is_some() {
                config.api_key_env = user_config.api_key_env.clone();
            }
            if user_config.azure.is_some() {
                config.azure = user_config.azure.clone();
            }
            if user_config.gemini.is_some() {
                config.gemini = user_config.gemini.clone();
            }
            config.tool_protocol = user_config.tool_protocol;
            config.models.extend(user_config.models.clone());
            config.timeout = user_config.timeout.clone();
        }
        if config.protocol.is_unspecified() {
            config.protocol = ProviderProtocol::OpenAIChat;
        }
        config
    }

    fn active_model_config(&self) -> Option<ModelConfig> {
        self.active_provider_config()
            .models
            .get(&self.model)
            .cloned()
    }

    /// Validates the configuration against its JSON Schema.
    ///
    /// The schema is generated via `schemars` and the same constraints are
    /// enforced manually (model must be non-empty, provider must be valid).
    pub fn validate(&self) -> Result<(), ConfigError> {
        // Generate schema for external tooling (documentation, IDE support)
        let _schema = schemars::schema_for!(Config);

        // Manual validation of required constraints
        if self.provider.trim().is_empty() {
            return Err(ConfigError::InvalidConfig(
                "'provider' is required and must be non-empty".to_string(),
            ));
        }

        if self.model.trim().is_empty() {
            return Err(ConfigError::InvalidConfig(
                "'model' is required and must be non-empty".to_string(),
            ));
        }

        if self.provider_protocol() == ProviderProtocol::AmazonBedrock
            && self.configured_endpoint_url().is_some()
        {
            return Err(ConfigError::InvalidConfig(
                "Bedrock requires its regional service endpoint".into(),
            ));
        }
        self.resolve_provider_endpoint()?;
        let provider = self.active_provider_config();
        if self.providers.contains_key(&self.provider)
            && !self.uses_dispatch_credentials()
            && provider.api_key.is_none()
            && provider.api_key_env.is_none()
        {
            return Err(ConfigError::InvalidConfig(format!(
                "provider '{}' must set api_key or api_key_env",
                self.provider
            )));
        }

        if let Some(ref mc) = self.active_model_config()
            && let Some(ref reasoning) = mc.reasoning
        {
            let builtin = model::builtin_models();
            if let Some(meta) = model::find_model_by_provider(&builtin, &self.provider, &self.model)
                && !meta.capabilities.reasoning
            {
                tracing::warn!(
                    provider = %self.provider,
                    model = %self.model,
                    "reasoning configured but model lacks reasoning capability in catalog; skipping reasoning fields"
                );
            }
            if !reasoning.replay {
                tracing::warn!(
                    provider = %self.provider,
                    model = %self.model,
                    "reasoning replay disabled: Anthropic tool continuations will run without thinking; local-server KV caches may be invalidated"
                );
            }
        }

        Ok(())
    }

    /// Import opencode-style provider definitions and merge them into this config.
    ///
    /// Imports are one-way: opencode config is translated into Talos
    /// `ProviderConfig` values, but Talos config remains the source of truth
    /// after import.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError::ParseError`] if the input is not valid JSON or
    /// does not match the expected opencode provider schema.
    pub fn import_opencode_providers(&mut self, json: &str) -> Result<(), ConfigError> {
        let imported = opencode::import_opencode_providers(json)?;
        self.providers.extend(imported);
        Ok(())
    }

    /// Persists the current configuration to `~/.talos/config.toml`.
    ///
    /// `api_key` values are serialized in the main config file. Run
    /// `talos config list` or `talos config get` to view config without
    /// leaking keys.
    ///
    /// This method replaces the complete caller-owned snapshot. Long-lived
    /// interactive flows should use [`crate::ConfigStore::update_config`] so
    /// their semantic change is applied to the latest persisted state.
    pub fn save(&self) -> Result<(), ConfigError> {
        crate::ConfigStore::default_store().replace_config_snapshot(self)
    }

    /// Checks whether the named provider has a usable API key.
    ///
    /// Returns `true` if the provider's inline `api_key` is set, or if its
    /// `api_key_env` resolves to a non-empty environment variable.
    pub fn provider_authenticated(&self, name: &str) -> bool {
        let provider = match self.providers.get(name) {
            Some(p) => p.clone(),
            None => match builtin_provider_config(name) {
                Some(p) => p,
                None => return false,
            },
        };

        if let Some(key) = provider.api_key.as_deref()
            && !key.is_empty()
        {
            return true;
        }

        let env_var = provider.api_key_env.as_deref().unwrap_or(match name {
            "anthropic" => "ANTHROPIC_API_KEY",
            "openai" => "OPENAI_API_KEY",
            _ => "",
        });

        if !env_var.is_empty()
            && let Ok(key) = env::var(env_var)
            && !key.is_empty()
        {
            return true;
        }

        if name == "openai"
            && let Ok(key) = env::var("OPENAI_COMPAT_API_KEY")
            && !key.is_empty()
        {
            return true;
        }

        false
    }

    /// Whether a model has an applicable authentication configuration.
    /// Vertex ADC and Azure supplied tokens are selected lazily, without probing credentials.
    pub fn model_authentication_configured(&self, provider: &str, model: &str) -> bool {
        let protocol = self.resolve_model_protocol(provider, model).protocol;
        let configured = self.providers.get(provider);
        if protocol == ProviderProtocol::AmazonBedrock {
            return configured.is_some_and(|profile| {
                profile.base_url.is_none()
                    && profile
                        .models
                        .get(model)
                        .is_none_or(|entry| entry.base_url.is_none())
            });
        }
        // Supplied tokens are resolved at dispatch, without unrelated API-key fallback.
        if protocol == ProviderProtocol::AzureOpenAI
            && let Some(profile) = configured.and_then(|config| config.azure.as_ref())
            && matches!(
                profile.authentication,
                crate::AzureAuthentication::EntraToken { .. }
            )
        {
            return configured.is_some_and(|c| c.base_url.is_none())
                && profile
                    .resolve_model(model, configured.and_then(|c| c.models.get(model)))
                    .is_ok();
        }
        self.provider_authenticated(provider)
            || (protocol == ProviderProtocol::GoogleGemini
                && configured.is_some_and(|config| {
                    matches!(
                        config.gemini,
                        Some(crate::GeminiTransportConfig::Vertex { .. })
                    )
                }))
    }

    /// Returns all available models: built-in catalog merged with user-configured
    /// models from `providers.*.models`.
    pub fn all_models(&self) -> Vec<model::ModelMetadata> {
        self.all_models_with_catalog(None)
    }

    /// Returns all available models with an optional catalog overlay.
    ///
    /// Merge precedence (each layer overrides the previous for matching
    /// `(provider, model_id)` pairs):
    /// 1. Built-in catalog from `builtin_models()`.
    /// 2. Catalog DB data (when `catalog` is `Some`).
    /// 3. User-configured models from `providers.*.models`.
    ///
    /// When `catalog` is `None`, behavior is identical to [`all_models`].
    pub fn all_models_with_catalog(
        &self,
        catalog: Option<&[model::ModelMetadata]>,
    ) -> Vec<model::ModelMetadata> {
        let mut models = model::builtin_models();

        if let Some(catalog_models) = catalog {
            for cm in catalog_models {
                if let Some(existing) = models
                    .iter_mut()
                    .find(|m| m.provider == cm.provider && m.id == cm.id)
                {
                    *existing = cm.clone();
                } else {
                    models.push(cm.clone());
                }
            }
        }

        // Keep inference input separate from user overlays. A manually
        // configured row with the same opaque id must not make a unique
        // packaged row appear ambiguous.
        let inference_catalog = models.clone();

        for (provider_name, provider) in &self.providers {
            for (model_id, cfg) in &provider.models {
                if let Some(existing) = models
                    .iter_mut()
                    .find(|m| m.provider == *provider_name && m.id == *model_id)
                {
                    if cfg.context_limit.is_some() {
                        existing.context_limit = cfg.context_limit;
                    }
                    if cfg.output_limit.is_some() {
                        existing.output_limit = cfg.output_limit;
                    }
                    if let Some(image_input) = cfg.image_input {
                        existing.capabilities.image_input = image_input;
                    }
                    existing.source = model::ModelSource::Manual;
                } else {
                    models.push(model::ModelMetadata {
                        id: model_id.clone(),
                        provider: provider_name.clone(),
                        context_limit: cfg.context_limit,
                        output_limit: cfg.output_limit,
                        pricing: None,
                        capabilities: model::ModelCapabilities {
                            image_input: cfg.image_input.unwrap_or(false),
                            ..Default::default()
                        },
                        release_date: None,
                        variants: vec![],
                        source: model::ModelSource::Manual,
                    });
                }
            }
        }
        for (provider_name, provider) in &self.providers {
            for (model_id, cfg) in &provider.models {
                let matched = infer_catalog_model(&inference_catalog, provider_name, model_id);
                if let Some(existing) = models
                    .iter_mut()
                    .find(|entry| entry.provider == *provider_name && entry.id == *model_id)
                {
                    existing.context_limit = cfg
                        .context_limit
                        .or_else(|| matched.and_then(|model| model.context_limit));
                    existing.output_limit = cfg
                        .output_limit
                        .or_else(|| matched.and_then(|model| model.output_limit));
                    existing.capabilities.image_input = cfg
                        .image_input
                        .or_else(|| matched.map(|model| model.capabilities.image_input))
                        .unwrap_or(false);
                    existing.capabilities.reasoning = cfg
                        .reasoning_supported
                        .or_else(|| matched.map(|model| model.capabilities.reasoning))
                        .unwrap_or(false);
                    existing.variants = if existing.capabilities.reasoning {
                        matched
                            .map(|model| model.variants.clone())
                            .unwrap_or_default()
                    } else {
                        Vec::new()
                    };
                }
            }
        }
        models
    }

    /// Sets the active model by resolving it against all known models.
    ///
    /// Looks up `model_id` in [`Config::all_models`] to find the owning
    /// provider, then sets `self.model` and `self.provider` accordingly.
    /// Ensures the provider has an entry in `self.providers` (creates a
    /// default if missing).
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError::InvalidConfig`] if the model ID is not found, or
    /// if a bare (unqualified) model ID matches multiple providers and the
    /// caller must disambiguate with `provider/model_id`.
    pub fn set_active_model(&mut self, model_id: &str) -> Result<(), ConfigError> {
        let all = self.all_models();

        // Handle provider-qualified IDs (e.g. "zhipu/glm-5.2") for models
        // that exist under multiple providers. The prefix is only treated as
        // a provider qualifier if it matches a known provider name.
        let known_providers: std::collections::HashSet<&str> =
            all.iter().map(|m| m.provider.as_str()).collect();
        let (resolved_provider, resolved_id) = match model_id.split_once('/') {
            Some((prefix, rest)) if known_providers.contains(prefix) && !rest.is_empty() => {
                (Some(prefix), rest)
            }
            _ => (None, model_id),
        };

        let meta = match resolved_provider {
            Some(provider) => all
                .iter()
                .find(|m| m.id == resolved_id && m.provider == provider)
                .ok_or_else(|| {
                    ConfigError::InvalidConfig(format!(
                        "model '{resolved_id}' not found for provider '{provider}'"
                    ))
                })?,
            None => {
                let matches: Vec<_> = all.iter().filter(|m| m.id == resolved_id).collect();
                match matches.len() {
                    0 => {
                        return Err(ConfigError::InvalidConfig(format!(
                            "model '{resolved_id}' not found"
                        )));
                    }
                    1 => matches[0],
                    _ => {
                        let providers = matches
                            .iter()
                            .map(|m| m.provider.as_str())
                            .collect::<Vec<_>>()
                            .join(", ");
                        return Err(ConfigError::InvalidConfig(format!(
                            "model '{resolved_id}' is available from multiple providers: {providers}. \
                             Qualify with 'provider/{resolved_id}', e.g. '{}/{resolved_id}'",
                            matches[0].provider
                        )));
                    }
                }
            }
        };

        self.model = meta.id.clone();
        self.provider = meta.provider.clone();

        if !self.providers.contains_key(&meta.provider) {
            self.providers.insert(
                meta.provider.clone(),
                new_provider_overrides(&meta.provider),
            );
        }

        Ok(())
    }

    /// Sets the API key for the named provider.
    ///
    /// Creates a default `ProviderConfig` entry if the provider does not yet
    /// exist in `self.providers`. The key is stored in the in-memory
    /// `api_key` field for immediate runtime use.
    pub fn set_provider_credential(&mut self, name: &str, api_key: &str) {
        let entry = self
            .providers
            .entry(name.to_string())
            .or_insert_with(|| new_provider_overrides(name));
        entry.api_key = Some(api_key.to_string());
    }

    /// Removes a provider entry or clears a single credential via a dotted key
    /// (MODEL-010).
    ///
    /// Supported keys:
    /// - `providers.<name>` — removes the entire user-saved entry (including
    ///   model overrides). For custom providers the entry is gone entirely;
    ///   for builtin-backed providers the user configuration is cleared but
    ///   the builtin catalog entry remains available.
    /// - `providers.<name>.api_key` — sets `api_key` to `None` (omitted from
    ///   serialized TOML) while preserving all other fields and model
    ///   overrides.
    ///
    /// Returns a [`ConfigUnsetOutcome`] describing which semantic occurred so
    /// the caller can print an accurate message. Never carries credential
    /// values.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError::InvalidConfig`] for unsupported dotted keys or
    /// when the target provider entry is not present in the user configuration.
    pub fn unset_dotted(&mut self, key: &str) -> Result<ConfigUnsetOutcome, ConfigError> {
        let parts: Vec<&str> = key.split('.').collect();
        match parts.as_slice() {
            ["providers", name] => {
                if self.providers.remove(*name).is_some() {
                    if builtin_provider_config(name).is_some() {
                        Ok(ConfigUnsetOutcome::BuiltinProviderDisconnected {
                            name: (*name).to_string(),
                        })
                    } else {
                        Ok(ConfigUnsetOutcome::CustomProviderRemoved {
                            name: (*name).to_string(),
                        })
                    }
                } else {
                    Err(ConfigError::InvalidConfig(format!(
                        "provider '{name}' not found in user configuration"
                    )))
                }
            }
            ["providers", name, "api_key"] => {
                let provider = self.providers.get_mut(*name).ok_or_else(|| {
                    ConfigError::InvalidConfig(format!(
                        "provider '{name}' not found in user configuration"
                    ))
                })?;
                if provider.api_key.is_none() {
                    return Err(ConfigError::InvalidConfig(format!(
                        "providers.{name}.api_key is already unset"
                    )));
                }
                provider.api_key = None;
                Ok(ConfigUnsetOutcome::ApiKeyCleared {
                    name: (*name).to_string(),
                })
            }
            _ => Err(ConfigError::InvalidConfig(format!(
                "unsupported unset key: '{key}' — only 'providers.<name>' and 'providers.<name>.api_key' are supported"
            ))),
        }
    }

    /// Extracts all in-memory API keys into a [`Credentials`] store.
    /// Merges credentials into this config's provider `api_key` fields.
    ///
    /// For each provider that has a stored credential but no inline key,
    /// the credential is injected into `api_key`.
    pub(crate) fn merge_credentials(&mut self, creds: &Credentials) {
        for (name, key) in &creds.keys {
            if let Some(provider) = self.providers.get_mut(name) {
                if provider.api_key.is_none() {
                    provider.api_key = Some(key.clone());
                }
            } else {
                let mut provider = new_provider_overrides(name);
                provider.api_key = Some(key.clone());
                self.providers.insert(name.clone(), provider);
            }
        }
    }
}

// Copying built-in connection defaults must not turn an omitted protocol into user intent.
// The resolver can still consult built-in defaults; only an actual protocol edit is explicit.
fn new_provider_overrides(name: &str) -> ProviderConfig {
    let mut provider = builtin_provider_config(name).unwrap_or_default();
    provider.protocol = ProviderProtocol::Unspecified;
    provider
}

#[cfg(test)]
mod bedrock_host_tests {
    use super::*;
    #[test]
    fn bedrock_defers_credentials_and_rejects_endpoint_overrides() {
        let mut config = Config {
            provider: "regional".into(),
            model: "example".into(),
            ..Default::default()
        };
        config.providers.insert(
            config.provider.clone(),
            ProviderConfig {
                protocol: ProviderProtocol::AmazonBedrock,
                ..Default::default()
            },
        );
        assert!(config.validate().is_ok());
        assert_eq!(config.api_key().expect("api key should succeed"), "");
        assert!(config.model_authentication_configured("regional", "example"));
        let profile = config
            .providers
            .get_mut("regional")
            .expect("get mut should be present");
        profile.api_key = Some("unrelated".into());
        profile.base_url = Some("https://example.org".into());
        assert_eq!(config.api_key().expect("api key should succeed"), "");
        assert!(config.validate().is_err());
        assert!(!config.model_authentication_configured("regional", "example"));
    }
}
