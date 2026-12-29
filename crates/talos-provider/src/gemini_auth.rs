//! Vertex credential admission. Network discovery belongs to explicit Vertex dispatch only.

use serde_json::Value;
use talos_core::provider::{ProviderError, ProviderResult};

const MAX_CREDENTIAL_BYTES: usize = 1024 * 1024;

/// Admit supported credential files before constructing any signer or HTTP request.
/// Error messages intentionally exclude source JSON, paths and upstream errors.
pub(crate) fn parse_credentials(bytes: &[u8]) -> ProviderResult<Value> {
    let invalid =
        || ProviderError::InvalidResponse("invalid or unsupported Vertex credentials".into());
    if bytes.len() > MAX_CREDENTIAL_BYTES {
        return Err(invalid());
    }
    let value: Value = serde_json::from_slice(bytes).map_err(|_| invalid())?;
    if !matches!(
        value.get("type").and_then(Value::as_str),
        Some("service_account" | "authorized_user")
    ) || value.get("credential_source").is_some()
        || value.get("service_account_impersonation_url").is_some()
        || value
            .get("universe_domain")
            .is_some_and(|v| v.as_str() != Some("googleapis.com"))
        || value.get("token_uri").is_some_and(|v| {
            !matches!(
                v.as_str(),
                Some(
                    "https://oauth2.googleapis.com/token"
                        | "https://accounts.google.com/o/oauth2/token"
                )
            )
        })
    {
        return Err(invalid());
    }
    let fields: &[&str] = if value["type"] == "service_account" {
        &[
            "client_email",
            "private_key_id",
            "private_key",
            "project_id",
        ]
    } else {
        &["client_id", "client_secret", "refresh_token"]
    };
    if fields.iter().any(|name| {
        value
            .get(*name)
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
    }) {
        return Err(invalid());
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn admits_user_refresh_credentials() {
        let v = json!({"type":"authorized_user", "client_id":"fixture-client",
            "client_secret":"fixture-secret", "refresh_token":"fixture-refresh"});
        assert_eq!(
            parse_credentials(v.to_string().as_bytes()).expect("valid"),
            v
        );
    }

    #[test]
    fn rejects_execution_relocation_and_oversized_input_without_disclosure() {
        for v in [
            json!({"type":"external_account", "credential_source":{"executable":{"command":"fixture"}}}),
            json!({"type":"authorized_user", "token_uri":"https://example.invalid/fixture-secret"}),
            json!({"type":"service_account", "universe_domain":"example.invalid"}),
        ] {
            let error = parse_credentials(v.to_string().as_bytes()).expect_err("reject");
            assert!(!error.to_string().contains("fixture-secret"));
        }
        assert!(parse_credentials(&vec![b' '; MAX_CREDENTIAL_BYTES + 1]).is_err());
    }
}

/// Read an explicitly selected credential file. The caller owns the dispatch deadline.
/// Never fall back to metadata or another account when a selected file is invalid.
pub(crate) async fn read_credentials(
    path: &std::path::Path,
    deadline: std::time::Instant,
) -> ProviderResult<Value> {
    use tokio::io::AsyncReadExt;
    tokio::time::timeout_at(deadline.into(), async {
        let file = tokio::fs::File::open(path)
            .await
            .map_err(|_| auth_error("cannot open Vertex credential file"))?;
        let mut bytes = Vec::new();
        file.take((MAX_CREDENTIAL_BYTES + 1) as u64)
            .read_to_end(&mut bytes)
            .await
            .map_err(|_| auth_error("cannot read Vertex credential file"))?;
        parse_credentials(&bytes)
    })
    .await
    .map_err(|_| auth_error("Vertex credential file read timed out"))?
}

/// Load local ADC only after explicit Vertex dispatch. The caller resolves platform paths.
/// Only absence of the well-known file permits a subsequent metadata decision; an explicitly
/// selected file, permission failure, or invalid file must never switch accounts silently.
pub(crate) async fn read_local_adc(
    explicit: Option<&std::path::Path>,
    well_known: &std::path::Path,
    deadline: std::time::Instant,
) -> ProviderResult<Option<Value>> {
    if deadline <= std::time::Instant::now() {
        return Err(auth_error("Vertex credential file read timed out"));
    }
    if let Some(path) = explicit {
        return read_credentials(path, deadline).await.map(Some);
    }
    use tokio::io::AsyncReadExt;
    tokio::time::timeout_at(deadline.into(), async {
        let file = match tokio::fs::File::open(well_known).await {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(auth_error("cannot open Vertex credential file")),
        };
        let mut bytes = Vec::new();
        file.take((MAX_CREDENTIAL_BYTES + 1) as u64)
            .read_to_end(&mut bytes)
            .await
            .map_err(|_| auth_error("cannot read Vertex credential file"))?;
        parse_credentials(&bytes).map(Some)
    })
    .await
    .map_err(|_| auth_error("Vertex credential file read timed out"))?
}

#[cfg(test)]
mod file_tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[tokio::test]
    async fn local_adc_only_falls_through_for_absent_well_known_file() {
        let dir = tempfile::tempdir().expect("directory");
        let path = dir.path().join("adc.json");
        let deadline = || Instant::now() + Duration::from_secs(2);
        assert!(
            read_local_adc(None, &path, deadline())
                .await
                .expect("absent")
                .is_none()
        );
        assert!(
            read_local_adc(Some(&path), &path, deadline())
                .await
                .is_err()
        );
        std::fs::write(&path, b"invalid JSON").expect("write");
        assert!(read_local_adc(None, &path, deadline()).await.is_err());
        let valid = br#"{"type":"authorized_user","client_id":"fixture-client","client_secret":"fixture-secret","refresh_token":"fixture-refresh"}"#;
        std::fs::write(&path, valid).expect("write");
        assert_eq!(
            read_local_adc(None, &path, deadline())
                .await
                .expect("valid"),
            Some(parse_credentials(valid).expect("credentials"))
        );
        let missing = dir.path().join("explicit-missing.json");
        assert!(
            read_local_adc(Some(&missing), &path, deadline())
                .await
                .is_err()
        );
        assert!(
            read_local_adc(None, &path, Instant::now() - Duration::from_secs(1))
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn explicit_invalid_file_fails_without_account_fallback_or_path_disclosure() {
        let dir = tempfile::tempdir().expect("directory");
        let path = dir.path().join("private-account-name.json");
        std::fs::write(&path, b"not credential JSON").expect("write");
        let error = read_credentials(&path, Instant::now() + Duration::from_secs(2))
            .await
            .expect_err("invalid file")
            .to_string();
        assert!(!error.contains("private-account-name"));
        std::fs::write(&path, vec![b' '; MAX_CREDENTIAL_BYTES + 1]).expect("large file");
        assert!(
            read_credentials(&path, Instant::now() + Duration::from_secs(2))
                .await
                .is_err()
        );
    }
}

/// Request-owned OAuth refresh for admitted user and service-account credentials.
#[derive(Clone)]
pub(crate) struct VertexTokenSource {
    client: reqwest::Client,
    credentials: std::sync::Arc<Value>,
    cache: std::sync::Arc<tokio::sync::Mutex<Option<CachedToken>>>,
    endpoint: String,
    metadata: bool,
    stop: (tokio::sync::watch::Sender<bool>, Cancellation),
}

struct CachedToken {
    token: String,
    refresh_at: std::time::Instant,
}

impl std::fmt::Debug for VertexTokenSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VertexTokenSource").finish_non_exhaustive()
    }
}

fn auth_error(message: &'static str) -> ProviderError {
    ProviderError::InvalidResponse(message.into())
}

/// Use only the official local service-account signer, never its token cache or ADC builder.
async fn service_account_assertion(credentials: &Value) -> ProviderResult<String> {
    use base64::Engine;
    use futures_util::FutureExt;
    use std::time::{SystemTime, UNIX_EPOCH};
    let key = credentials["private_key"]
        .as_str()
        .ok_or_else(|| auth_error("invalid Vertex signing key"))?;
    if key.len() > 16 * 1024 {
        return Err(auth_error("Vertex signing key exceeds limit"));
    }
    let issued = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| auth_error("invalid Vertex signing clock"))?
        .as_secs();
    let expires = issued
        .checked_add(3600)
        .ok_or_else(|| auth_error("invalid Vertex signing clock"))?;
    let encode = |v: Value| base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(v.to_string());
    let header = encode(
        serde_json::json!({"alg":"RS256", "typ":"JWT", "kid":credentials["private_key_id"]}),
    );
    let claims = encode(serde_json::json!({
        "iss":credentials["client_email"],
        "scope":"https://www.googleapis.com/auth/cloud-platform",
        "aud":"https://oauth2.googleapis.com/token", "iat":issued, "exp":expires,
    }));
    let input = format!("{header}.{claims}");
    let signer = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        google_cloud_auth::credentials::service_account::Builder::new(credentials.clone())
            .build_signer()
    }))
    .map_err(|_| auth_error("Vertex signer initialization failed"))?
    .map_err(|_| auth_error("Vertex signer initialization failed"))?;
    let signature = std::panic::AssertUnwindSafe(signer.sign(input.as_bytes()))
        .catch_unwind()
        .await
        .map_err(|_| auth_error("Vertex signing failed"))?
        .map_err(|_| auth_error("Vertex signing failed"))?;
    Ok(format!(
        "{input}.{}",
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(signature)
    ))
}

/// Resolve documented ADC locations without logging account-specific filesystem paths.
fn adc_paths(
    lookup: impl Fn(&str) -> Option<std::ffi::OsString>,
) -> ProviderResult<(Option<std::path::PathBuf>, std::path::PathBuf)> {
    use std::path::PathBuf;
    if let Some(path) = lookup("GOOGLE_APPLICATION_CREDENTIALS") {
        if path.is_empty() {
            return Err(auth_error("Vertex credential path is empty"));
        }
        let path = PathBuf::from(path);
        // The explicit source never falls through, so no home-directory lookup is needed.
        return Ok((Some(path.clone()), path));
    }
    let root_name = if cfg!(windows) { "APPDATA" } else { "HOME" };
    let root = lookup(root_name)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| auth_error("Vertex ADC directory is unavailable"))?;
    let mut path = PathBuf::from(root);
    if !cfg!(windows) {
        path.push(".config");
    }
    path.push("gcloud");
    path.push("application_default_credentials.json");
    Ok((None, path))
}

impl VertexTokenSource {
    #[cfg(test)]
    pub(crate) fn with_test_endpoint(mut self, endpoint: String) -> Self {
        self.endpoint = endpoint;
        self
    }

    #[cfg(test)]
    pub(crate) fn from_bytes(bytes: &[u8]) -> ProviderResult<Self> {
        Self::from_validated_credentials(parse_credentials(bytes)?)
    }

    fn from_validated_credentials(credentials: Value) -> ProviderResult<Self> {
        Ok(Self {
            client: crate::inference_http::client_builder()
                .no_proxy()
                .build()
                .map_err(|_| auth_error("Vertex auth client initialization failed"))?,
            credentials: std::sync::Arc::new(credentials),
            cache: std::sync::Arc::new(tokio::sync::Mutex::new(None)),
            endpoint: "https://oauth2.googleapis.com/token".into(),
            metadata: false,
            stop: crate::credential_lifecycle::cancellation_pair(),
        })
    }

    /// Discover ADC locations only after standard Vertex transport admission.
    /// Environment reads do not start network requests; token acquisition remains request-owned.
    pub(crate) async fn from_environment(
        allow_metadata: bool,
        deadline: std::time::Instant,
    ) -> ProviderResult<Self> {
        let (explicit, well_known) = adc_paths(|name| std::env::var_os(name))?;
        Self::from_adc(explicit.as_deref(), &well_known, allow_metadata, deadline).await
    }

    /// Resolve local credentials before explicitly allowed metadata credentials.
    /// The caller must first select the validated standard Vertex transport.
    pub(crate) async fn from_adc(
        explicit: Option<&std::path::Path>,
        well_known: &std::path::Path,
        allow_metadata: bool,
        deadline: std::time::Instant,
    ) -> ProviderResult<Self> {
        let credentials = read_local_adc(explicit, well_known, deadline).await?;
        if std::time::Instant::now() >= deadline {
            return Err(auth_error("Vertex credential acquisition timed out"));
        }
        match credentials {
            Some(credentials) => Self::from_validated_credentials(credentials),
            None if allow_metadata => Self::metadata(),
            None => Err(auth_error(
                "Vertex ADC credentials unavailable; metadata is disabled",
            )),
        }
    }

    /// Construct only after explicit Vertex ADC selection and absent local credentials.
    /// Ignore metadata host environment overrides and never send this request through proxies.
    pub(crate) fn metadata() -> ProviderResult<Self> {
        Ok(Self {
            client: reqwest::Client::builder()
                .no_proxy()
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .map_err(|_| auth_error("Vertex metadata client initialization failed"))?,
            credentials: std::sync::Arc::new(Value::Null),
            cache: std::sync::Arc::new(tokio::sync::Mutex::new(None)),
            endpoint:
                "http://169.254.169.254/computeMetadata/v1/instance/service-accounts/default/token"
                    .into(),
            metadata: true,
            stop: crate::credential_lifecycle::cancellation_pair(),
        })
    }

    pub(crate) fn check_open(&self) -> ProviderResult<()> {
        if self.stop.1.is_cancelled() {
            return Err(auth_error("Vertex profile closed"));
        }
        Ok(())
    }

    pub(crate) async fn shutdown_metadata(
        &self,
        deadline: std::time::Instant,
    ) -> ProviderResult<()> {
        self.stop.0.send_replace(true);
        let mut cache = tokio::time::timeout_at(deadline.into(), self.cache.lock())
            .await
            .map_err(|_| auth_error("Vertex shutdown incomplete"))?;
        *cache = None;
        Ok(())
    }

    /// Lock acquisition and refresh share the caller's deadline. No background refresh is spawned.
    pub(crate) async fn token(&self, deadline: std::time::Instant) -> ProviderResult<String> {
        if deadline <= std::time::Instant::now() {
            return Err(auth_error("Vertex credential acquisition timed out"));
        }
        let mut stop = self.stop.1.clone();
        tokio::select! {
            biased;
            ()=stop.cancelled()=>Err(auth_error("Vertex profile closed")),
            result=tokio::time::timeout_at(deadline.into(),self.refresh(deadline))=>result.map_err(|_|auth_error("Vertex credential acquisition timed out"))?,
        }
    }

    async fn refresh(&self, deadline: std::time::Instant) -> ProviderResult<String> {
        use std::time::{Duration, Instant};
        let mut cached = self.cache.lock().await;
        self.check_open()?;
        if let Some(token) = cached.as_ref().filter(|t| Instant::now() < t.refresh_at) {
            return Ok(token.token.clone());
        }
        let started = Instant::now();
        let (token, lifetime) = exchange(
            &self.client,
            &self.credentials,
            &self.endpoint,
            self.metadata,
            deadline,
            Some(&self.stop.1),
        )
        .await?;
        self.check_open()?;
        *cached = Some(CachedToken {
            token: token.clone(),
            refresh_at: started + lifetime.saturating_sub(Duration::from_secs(60)),
        });
        Ok(token)
    }

    pub(crate) fn into_grant(self) -> Result<FileGrant, Self> {
        if self.metadata {
            return Err(self);
        }
        Ok(FileGrant {
            client: self.client,
            credentials: self.credentials,
            endpoint: self.endpoint,
        })
    }
}

pub(crate) struct FileGrant {
    client: reqwest::Client,
    credentials: std::sync::Arc<Value>,
    endpoint: String,
}

impl FileGrant {
    pub(crate) fn endpoint(&self) -> &str {
        &self.endpoint
    }
}

use crate::credential_lifecycle::{
    AcquiredCredential, Binding, Cancellation, CredentialError, CredentialMaterial,
    CredentialResult, CredentialSource,
};

#[async_trait::async_trait]
impl CredentialSource for FileGrant {
    async fn acquire(
        &self,
        _: Binding,
        mut cancellation: Cancellation,
        deadline: tokio::time::Instant,
    ) -> CredentialResult<AcquiredCredential> {
        let handoff = cancellation.clone();
        let (token, ttl) = tokio::select! {
            biased;
            () = cancellation.cancelled() => return Err(CredentialError::Cancelled),
            () = tokio::time::sleep_until(deadline) => return Err(CredentialError::Deadline),
            result = exchange(&self.client,&self.credentials,&self.endpoint,false,deadline.into_std(),Some(&handoff)) => result.map_err(|_| CredentialError::Acquisition)?,
        };
        Ok(AcquiredCredential {
            material: CredentialMaterial::new(token.as_bytes())?,
            ttl: Some(ttl),
            absolute_expiry: None,
        })
    }
}

// Signing and form encoding can finish in the same poll. Recheck at handoff
// because the outer select cannot interrupt synchronous work.
async fn send_exchange(
    request: reqwest::RequestBuilder,
    deadline: std::time::Instant,
    cancellation: Option<&Cancellation>,
) -> ProviderResult<reqwest::Response> {
    if cancellation.is_some_and(Cancellation::is_cancelled) {
        return Err(auth_error("Vertex credential acquisition cancelled"));
    }
    if std::time::Instant::now() >= deadline {
        return Err(auth_error("Vertex credential acquisition timed out"));
    }
    request
        .send()
        .await
        .map_err(|_| auth_error("Vertex token request failed"))
}

async fn exchange(
    client: &reqwest::Client,
    credentials: &Value,
    endpoint: &str,
    metadata: bool,
    deadline: std::time::Instant,
    cancellation: Option<&Cancellation>,
) -> ProviderResult<(String, std::time::Duration)> {
    use std::time::{Duration, Instant};
    let started = Instant::now();
    let body = if metadata {
        Value::Null
    } else if credentials["type"] == "service_account" {
        serde_json::json!({
            "grant_type": "urn:ietf:params:oauth:grant-type:jwt-bearer",
            "assertion": service_account_assertion(credentials).await?,
        })
    } else {
        serde_json::json!({
            "grant_type": "refresh_token",
            "client_id": credentials["client_id"],
            "client_secret": credentials["client_secret"],
            "refresh_token": credentials["refresh_token"],
        })
    };
    if std::time::Instant::now() >= deadline {
        return Err(auth_error("Vertex credential acquisition timed out"));
    }
    let request = if metadata {
        client.get(endpoint).header("Metadata-Flavor", "Google")
    } else {
        client.post(endpoint).form(&body)
    };
    let mut response = send_exchange(request, deadline, cancellation).await?;
    if metadata {
        let mut values = response.headers().get_all("Metadata-Flavor").iter();
        if values.next().map(|v| v.as_bytes()) != Some(b"Google".as_slice())
            || values.next().is_some()
        {
            return Err(auth_error("invalid Vertex metadata response origin"));
        }
    }
    if !response.status().is_success() {
        return Err(auth_error("Vertex token request rejected"));
    }
    const MAX_RESPONSE: usize = 64 * 1024;
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| auth_error("Vertex token response failed"))?
    {
        if chunk.len() > MAX_RESPONSE.saturating_sub(bytes.len()) {
            return Err(auth_error("Vertex token response exceeds limit"));
        }
        bytes.extend_from_slice(&chunk);
    }
    // Named fields reject duplicate token, type and lifetime values.
    #[derive(serde::Deserialize)]
    struct TokenResponse {
        access_token: String,
        token_type: String,
        expires_in: u64,
    }
    let response: TokenResponse =
        serde_json::from_slice(&bytes).map_err(|_| auth_error("invalid Vertex token response"))?;
    let token = response.access_token;
    if token.is_empty()
        || token.bytes().any(|b| b.is_ascii_whitespace())
        || reqwest::header::HeaderValue::from_str(&token).is_err()
    {
        return Err(auth_error("invalid Vertex access token"));
    }
    if !response.token_type.eq_ignore_ascii_case("Bearer") {
        return Err(auth_error("invalid Vertex token type"));
    }
    let lifetime = response.expires_in;
    if !(1..=86400).contains(&lifetime) {
        return Err(auth_error("invalid Vertex token lifetime"));
    }
    if started + Duration::from_secs(lifetime) <= Instant::now() {
        return Err(auth_error("Vertex token expired during acquisition"));
    }
    Ok((token, Duration::from_secs(lifetime)))
}

#[cfg(test)]
pub(crate) fn grant_fields(req: &mockito::Request) -> Vec<(String, String)> {
    let body = std::str::from_utf8(req.body().expect("body")).expect("UTF-8 form");
    let mut url = reqwest::Url::parse("https://fixture.invalid/").expect("fixture URL");
    url.set_query(Some(body));
    url.query_pairs().into_owned().collect()
}

#[cfg(test)]
mod refresh_tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn source() -> VertexTokenSource {
        VertexTokenSource::from_bytes(br#"{"type":"authorized_user","client_id":"fixture-client","client_secret":"fixture-secret","refresh_token":"fixture-refresh"}"#).expect("credentials")
    }
    fn deadline() -> Instant {
        Instant::now() + Duration::from_secs(5)
    }

    #[tokio::test]
    async fn cancelled_or_expired_after_encoding_sends_no_exchange() {
        let mut server = mockito::Server::new_async().await;
        let never = server.mock("POST", "/").expect(0).create_async().await;
        let client = source().client;
        let encoded = || {
            client
                .post(server.url())
                .form(&[("grant_type", "refresh_token")])
        };
        let (cancel, signal) = crate::credential_lifecycle::cancellation_pair();
        let pending = send_exchange(encoded(), deadline(), Some(&signal));
        cancel.send_replace(true);
        assert!(pending.await.is_err());
        assert!(
            send_exchange(encoded(), Instant::now(), None)
                .await
                .is_err()
        );
        never.assert_async().await;
    }

    #[test]
    fn adc_environment_paths_preserve_priority_and_reject_missing_roots() {
        let (explicit, path) = adc_paths(|name| {
            assert_eq!(name, "GOOGLE_APPLICATION_CREDENTIALS");
            Some("fixture-explicit.json".into())
        })
        .expect("explicit needs no home");
        assert_eq!(explicit.as_deref(), Some(path.as_path()));
        assert!(adc_paths(|_| Some("".into())).is_err());
        assert!(adc_paths(|_| None).is_err());
        let (explicit, path) = adc_paths(|name| {
            if name == "GOOGLE_APPLICATION_CREDENTIALS" {
                None
            } else {
                Some("fixture-root".into())
            }
        })
        .expect("default location");
        assert!(explicit.is_none());
        let mut expected = std::path::PathBuf::from("fixture-root");
        if !cfg!(windows) {
            expected.push(".config");
        }
        expected.push("gcloud/application_default_credentials.json");
        assert_eq!(path, expected);
    }

    #[tokio::test]
    async fn adc_selection_requires_opt_in_and_never_masks_invalid_files() {
        let dir = tempfile::tempdir().expect("directory");
        let default = dir.path().join("default.json");
        let explicit = dir.path().join("explicit.json");
        assert!(
            VertexTokenSource::from_adc(None, &default, false, deadline())
                .await
                .is_err()
        );
        assert!(
            VertexTokenSource::from_adc(None, &default, true, deadline())
                .await
                .expect("metadata")
                .metadata
        );
        assert!(
            VertexTokenSource::from_adc(Some(&explicit), &default, true, deadline())
                .await
                .is_err()
        );
        let credentials = |client: &str| {
            serde_json::json!({"type":"authorized_user",
            "client_id":client,"client_secret":"fixture-secret","refresh_token":"fixture-refresh"})
        };
        std::fs::write(&default, credentials("default-client").to_string()).expect("default");
        std::fs::write(&explicit, credentials("explicit-client").to_string()).expect("explicit");
        let selected = VertexTokenSource::from_adc(Some(&explicit), &default, true, deadline())
            .await
            .expect("explicit source");
        assert!(!selected.metadata);
        assert_eq!(selected.credentials["client_id"], "explicit-client");
        let fallback = VertexTokenSource::from_adc(None, &default, true, deadline())
            .await
            .expect("local ADC");
        assert!(!fallback.metadata);
        assert_eq!(fallback.credentials["client_id"], "default-client");
        std::fs::write(&explicit, b"invalid").expect("corrupt explicit");
        assert!(
            VertexTokenSource::from_adc(Some(&explicit), &default, true, deadline())
                .await
                .is_err()
        );
        std::fs::write(&default, b"invalid").expect("corrupt default");
        assert!(
            VertexTokenSource::from_adc(None, &default, true, deadline())
                .await
                .is_err()
        );
        // A corrupt fixture would mask a missing deadline check with a parse error.
        std::fs::write(&default, credentials("valid-client").to_string()).expect("valid default");
        for present in [true, false] {
            if !present {
                std::fs::remove_file(&default).expect("remove default");
            }
            let error = VertexTokenSource::from_adc(
                None,
                &default,
                true,
                Instant::now() - Duration::from_secs(1),
            )
            .await
            .expect_err("expired deadline");
            assert!(error.to_string().contains("timed out"));
        }
    }

    #[tokio::test]
    async fn metadata_requires_flavor_and_caches_only_valid_response() {
        for flavor in [None, Some("Other"), Some("Google")] {
            let mut server = mockito::Server::new_async().await;
            let mut mock = server.mock("GET", "/").match_header("Metadata-Flavor", "Google")
                .match_header("authorization", mockito::Matcher::Missing)
                .with_body(r#"{"access_token":"fixture-metadata","token_type":"Bearer","expires_in":3600}"#)
                .expect(1);
            if let Some(value) = flavor {
                mock = mock.with_header("Metadata-Flavor", value);
            }
            let mock = mock.create_async().await;
            let mut auth = VertexTokenSource::metadata().expect("metadata source");
            assert!(auth.endpoint.starts_with("http://169.254.169.254/"));
            auth.endpoint = server.url();
            let result = auth.token(deadline()).await;
            if flavor == Some("Google") {
                assert_eq!(result.expect("token"), "fixture-metadata");
                assert_eq!(
                    auth.token(deadline()).await.expect("cached"),
                    "fixture-metadata"
                );
            } else {
                assert!(result.is_err());
                assert!(auth.cache.lock().await.is_none());
            }
            mock.assert_async().await;
        }
    }

    #[tokio::test]
    async fn metadata_rejects_ambiguous_flavor_without_caching() {
        for second in ["Other", "Google"] {
            let mut server = mockito::Server::new_async().await;
            let mock = server
                .mock("GET", "/")
                .match_header("Metadata-Flavor", "Google")
                .match_header("authorization", mockito::Matcher::Missing)
                .with_header("Metadata-Flavor", "Google")
                .with_header("Metadata-Flavor", second)
                .with_body(
                    r#"{"access_token":"fixture-secret","token_type":"Bearer","expires_in":3600}"#,
                )
                .expect(2)
                .create_async()
                .await;
            let auth = VertexTokenSource::metadata()
                .expect("metadata source")
                .with_test_endpoint(server.url());
            for _ in 0..2 {
                let err = auth.token(deadline()).await.expect_err("duplicate flavor");
                assert!(!err.to_string().contains("fixture-secret"));
                assert!(auth.cache.lock().await.is_none());
            }
            mock.assert_async().await;
        }
    }

    #[tokio::test]
    async fn metadata_redirect_cannot_relocate_request() {
        let mut server = mockito::Server::new_async().await;
        let mut target = mockito::Server::new_async().await;
        let forbidden = target.mock("GET", "/").expect(0).create_async().await;
        let redirect = server
            .mock("GET", "/")
            .with_status(302)
            .with_header("Metadata-Flavor", "Google")
            .with_header("Location", &target.url())
            .create_async()
            .await;
        let mut auth = VertexTokenSource::metadata().expect("source");
        auth.endpoint = server.url();
        assert!(auth.token(deadline()).await.is_err());
        assert!(auth.cache.lock().await.is_none());
        redirect.assert_async().await;
        forbidden.assert_async().await;
    }

    #[tokio::test]
    async fn authorized_user_exchanges_escaped_form_fields() {
        let mut server = mockito::Server::new_async().await;
        let mock = server
            .mock("POST", "/")
            .match_header("content-type", "application/x-www-form-urlencoded")
            .match_request(|req| {
                let mut fields = grant_fields(req);
                fields.sort();
                fields
                    == [
                        ("client_id".into(), "fixture-client".into()),
                        ("client_secret".into(), "a+b &=/%".into()),
                        ("grant_type".into(), "refresh_token".into()),
                        ("refresh_token".into(), "refresh+token&x=1".into()),
                    ]
            })
            .with_body(
                r#"{"access_token":"fixture-token","token_type":"Bearer","expires_in":3600}"#,
            )
            .expect(1)
            .create_async()
            .await;
        let mut auth = VertexTokenSource::from_bytes(
            br#"{"type":"authorized_user","client_id":"fixture-client","client_secret":"a+b &=/%","refresh_token":"refresh+token&x=1"}"#,
        ).expect("authorized user");
        auth.endpoint = server.url();
        assert_eq!(
            auth.token(deadline()).await.expect("form exchange"),
            "fixture-token"
        );
        mock.assert_async().await;
    }

    #[tokio::test]
    async fn service_account_exchanges_signed_assertion_and_caches_token() {
        use base64::Engine;
        let credentials = serde_json::json!({
            "type":"service_account", "client_email":"fixture@example.invalid",
            "private_key_id":"fixture-key", "project_id":"fixture-project",
            "private_key":include_str!("../tests/fixtures/gemini/test-only-service-account.pem"),
        });
        let (tx, mut rx) = tokio::sync::mpsc::channel(1);
        let mut server = mockito::Server::new_async().await;
        let mock = server
            .mock("POST", "/")
            .match_header("content-type", "application/x-www-form-urlencoded")
            .match_request(move |req| {
                let fields = grant_fields(req);
                fields.len() == 2
                    && fields.iter().any(|(k, v)| {
                        k == "grant_type" && v == "urn:ietf:params:oauth:grant-type:jwt-bearer"
                    })
                    && fields
                        .into_iter()
                        .any(|(k, v)| k == "assertion" && tx.try_send(v).is_ok())
            })
            .with_body(
                r#"{"access_token":"fixture-token","token_type":"Bearer","expires_in":3600}"#,
            )
            .expect(1)
            .create_async()
            .await;
        let mut auth =
            VertexTokenSource::from_bytes(credentials.to_string().as_bytes()).expect("source");
        auth.endpoint = server.url();
        assert_eq!(
            auth.token(deadline()).await.expect("exchange"),
            "fixture-token"
        );
        assert_eq!(
            auth.token(deadline()).await.expect("cached"),
            "fixture-token"
        );
        mock.assert_async().await;
        let assertion = rx.try_recv().expect("captured assertion");
        let parts: Vec<_> = assertion.split('.').collect();
        assert_eq!(parts.len(), 3);
        let decode = |s: &str| -> Value {
            serde_json::from_slice(
                &base64::engine::general_purpose::URL_SAFE_NO_PAD
                    .decode(s)
                    .expect("base64"),
            )
            .expect("json")
        };
        assert_eq!(decode(parts[0])["alg"], "RS256");
        let claims = decode(parts[1]);
        assert_eq!(claims["iss"], "fixture@example.invalid");
        assert_eq!(
            claims["scope"],
            "https://www.googleapis.com/auth/cloud-platform"
        );
        assert_eq!(claims["aud"], "https://oauth2.googleapis.com/token");
        assert_eq!(
            claims["exp"].as_u64().expect("expiry") - claims["iat"].as_u64().expect("issued"),
            3600
        );
        assert_eq!(
            base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(parts[2])
                .expect("signature")
                .len(),
            256
        );
        let mut invalid = credentials;
        invalid["private_key"] = "fixture-invalid-private-key".into();
        let error = service_account_assertion(&invalid)
            .await
            .expect_err("invalid key")
            .to_string();
        assert!(!error.contains("fixture-invalid-private-key"));
    }

    #[tokio::test]
    async fn cache_reuses_valid_token_and_short_lifetime_refreshes() {
        let mut server = mockito::Server::new_async().await;
        let first = server
            .mock("POST", "/")
            .with_body(r#"{"access_token":"first","token_type":"Bearer","expires_in":1}"#)
            .expect(1)
            .create_async()
            .await;
        let mut auth = source();
        auth.endpoint = server.url();
        assert_eq!(auth.token(deadline()).await.expect("first"), "first");
        first.assert_async().await;
        first.remove_async().await;
        let next = server
            .mock("POST", "/")
            .with_body(r#"{"access_token":"next","token_type":"Bearer","expires_in":3600}"#)
            .expect(1)
            .create_async()
            .await;
        assert_eq!(auth.token(deadline()).await.expect("refresh"), "next");
        assert_eq!(auth.token(deadline()).await.expect("cached"), "next");
        next.assert_async().await;
        assert!(!format!("{auth:?}").contains("fixture-secret"));
    }

    #[tokio::test]
    async fn redirects_do_not_forward_credentials() {
        let mut server = mockito::Server::new_async().await;
        let mut target = mockito::Server::new_async().await;
        let forbidden = target.mock("POST", "/").expect(0).create_async().await;
        let redirect = server
            .mock("POST", "/")
            .with_status(307)
            .with_header("Location", &target.url())
            .with_body("fixture-secret")
            .create_async()
            .await;
        let mut auth = source();
        auth.endpoint = server.url();
        let error = auth
            .token(deadline())
            .await
            .expect_err("redirect")
            .to_string();
        assert!(!error.contains("fixture-secret"));
        redirect.assert_async().await;
        forbidden.assert_async().await;
    }

    #[tokio::test]
    async fn dropping_inflight_refresh_closes_connection_and_releases_lock() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let mut auth = source();
        auth.endpoint = format!("http://{}", listener.local_addr().expect("address"));
        let (entered_tx, entered_rx) = tokio::sync::oneshot::channel();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.expect("accept");
            // Consume the complete request before testing EOF; unread request bytes are not EOF.
            let mut request = Vec::new();
            let mut byte = [0];
            while !request.ends_with(b"\r\n\r\n") {
                socket.read_exact(&mut byte).await.expect("request header");
                request.push(byte[0]);
                assert!(request.len() < 8192);
            }
            let headers = String::from_utf8(request).expect("headers");
            let length: usize = headers
                .lines()
                .find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    name.eq_ignore_ascii_case("content-length")
                        .then(|| value.trim().parse().expect("length"))
                })
                .expect("content length");
            let mut body = vec![0; length];
            socket.read_exact(&mut body).await.expect("request body");
            socket
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n")
                .await
                .expect("response headers");
            entered_tx.send(()).expect("notify");
            let closed = tokio::time::timeout(Duration::from_secs(2), socket.read(&mut byte))
                .await
                .expect("connection closed");
            // Cancellation may close cleanly or reset while response headers are in flight.
            // Both prove the request-owned exchange ended; other errors/data must fail.
            match closed {
                Ok(0) => {}
                Err(error) if error.kind() == std::io::ErrorKind::ConnectionReset => {}
                other => panic!("expected closed refresh connection, got {other:?}"),
            }
        });
        let mut refresh = Box::pin(auth.token(deadline()));
        tokio::select! {
            result = entered_rx => { result.expect("server ready"); },
            _ = &mut refresh => panic!("refresh ended before cancellation"),
        }
        drop(refresh);
        assert!(auth.cache.try_lock().is_ok());
        server.await.expect("server");
        assert!(auth.cache.lock().await.is_none());
    }

    #[tokio::test]
    async fn invalid_token_responses_never_enter_cache_or_errors() {
        for body in [
            r#"{"access_token":"fixture-secret","token_type":"Bearer","expires_in":0}"#.to_owned(),
            r#"{"access_token":"fixture-secret","token_type":"Other","expires_in":3600}"#
                .to_owned(),
            r#"{"access_token":"bad\r\nheader","token_type":"Bearer","expires_in":3600}"#
                .to_owned(),
            r#"{"access_token":"fixture-secret","token_type":"Bearer","expires_in":86401}"#
                .to_owned(),
            r#"{"access_token":"old","access_token":"fixture-secret","token_type":"Bearer","expires_in":3600}"#.into(),
            r#"{"access_token":"fixture-secret","token_type":"Other","token_type":"Bearer","expires_in":3600}"#.into(),
            r#"{"access_token":"fixture-secret","token_type":"Bearer","expires_in":0,"expires_in":3600}"#.into(),
            "x".repeat(64 * 1024 + 1),
            "not JSON fixture-secret".into(),
        ] {
            let mut server = mockito::Server::new_async().await;
            let mock = server
                .mock("POST", "/")
                .with_body(body)
                .create_async()
                .await;
            let mut auth = source();
            auth.endpoint = server.url();
            let error = auth
                .token(deadline())
                .await
                .expect_err("invalid response")
                .to_string();
            assert!(!error.contains("fixture-secret"));
            assert!(auth.cache.lock().await.is_none());
            mock.assert_async().await;
        }
    }

    #[tokio::test]
    async fn expired_deadline_cannot_return_cached_credentials() {
        let auth = source();
        *auth.cache.lock().await = Some(CachedToken {
            token: "fixture-cached-token".into(),
            refresh_at: Instant::now() + Duration::from_secs(3600),
        });
        let error = auth
            .token(Instant::now() - Duration::from_secs(1))
            .await
            .expect_err("expired caller deadline");
        assert!(!error.to_string().contains("fixture-cached-token"));
        assert!(auth.cache.try_lock().is_ok());
    }

    #[tokio::test]
    async fn deadline_bounds_cache_lock_wait() {
        let auth = source();
        let guard = auth.cache.lock().await;
        assert!(
            auth.token(Instant::now() + Duration::from_millis(5))
                .await
                .is_err()
        );
        drop(guard);
        assert!(auth.cache.try_lock().is_ok());
    }
}
