//! Explicit one-invocation use of installed languages (ADR-125).
//! No network, extraction, persisted approval or implicit fallback.

mod provider;

use super::{
    Error, Guard, Proof, Result, Selection, Trust, approval_digest, digest,
    discovery::{Report, Source, inventory},
    download::{self, Language},
    local, policy, store, valid_hash, with_budget,
};
use crate::{
    LoadedLanguageProvider, ResolutionLimits, WasmLanguageProvider,
    archive::PortableArchive,
    lifecycle::PluginLifecycle,
    wasm::{WasmModule, WasmRuntime},
};
use jiff::Timestamp;
use serde::Serialize;
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex, atomic::Ordering},
};
use talos_core::{CapabilityRegistry, CapabilityRequest, ResolutionResult};
use talos_text::SharedLanguageProvider;

/// Private local consent material. Never include it in prompts or session logs.
#[derive(Serialize)]
pub struct Preview {
    schema_version: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    policy_revision: Option<std::num::NonZeroU32>,
    operation: &'static str,
    store: PathBuf,
    language: Language,
    bundle_id: &'static str,
    component_id: String,
    capability: String,
    capability_version: &'static str,
    carrier: &'static str,
    abi: u32,
    version: String,
    source: String,
    initial_root_sha256: String,
    current_root: Proof,
    trust_sha256: String,
    selection_sha256: String,
    receipt_sha256: String,
    earliest_expiry: String,
    target: String,
    archive_bytes: usize,
    archive_sha256: String,
    module_sha256: String,
    warning: &'static str,
}

impl Preview {
    /// Bind this entire preview to one explicit choice. A digest is not consent.
    pub fn approval_digest(&self) -> Result<String> {
        approval_digest(self)
    }
}

struct Candidate {
    preview: Preview,
    trust: Trust,
    receipt: store::Receipt,
    bytes: Vec<u8>,
}

impl Candidate {
    fn checked(
        root: &Path,
        language: Language,
        trust: &Trust,
        selection: &Selection,
        stored: &store::Receipt,
        archive: &PortableArchive,
    ) -> Result<Self> {
        // Offline installations may contain more than the download profile allows.
        download::check_language(archive)?;
        let guest = archive.components().next().ok_or(Error::Identity)?;
        let target = &stored.release;
        let preview = Preview {
            schema_version: 1,
            policy_revision: None,
            operation: "use_language_for_session",
            store: root.to_owned(),
            language,
            bundle_id: language.id(),
            component_id: guest.id.to_owned(),
            capability: format!("language.{}", guest.language),
            capability_version: "1.0.0",
            carrier: "wasm",
            abi: guest.abi,
            version: archive.version().to_owned(),
            source: selection.current.origin()?.to_owned(),
            initial_root_sha256: trust.initial.clone(),
            current_root: Proof::of(&trust.root)?,
            trust_sha256: digest(&local::encode(trust)?),
            selection_sha256: digest(&local::encode(selection)?),
            receipt_sha256: digest(&local::encode(stored)?),
            earliest_expiry: trust.expiry()?.to_string(),
            target: target.custom.target.clone(),
            archive_bytes: target.length,
            archive_sha256: target.hashes.sha256.clone(),
            module_sha256: digest(guest.bytes),
            warning: "Check the publisher and initial pin independently. The selected WASM guest can receive matching source for highlighting and symbol queries during this invocation. No new permissions.",
        };
        Ok(Self {
            preview,
            trust: trust.clone(),
            receipt: stored.clone(),
            bytes: guest.bytes.to_vec(),
        })
    }
}

struct Batch {
    views: Vec<inventory::View>,
    policy: Option<Vec<u8>>,
    candidates: Vec<Candidate>,
    expiry: Timestamp,
}

impl Batch {
    fn check(&self, root: &Path, guard: &Guard<'_>) -> Result<()> {
        inventory::recheck(root, &self.views, self.policy.as_deref(), guard)?;
        if self.expiry <= Timestamp::now() {
            return Err(Error::Expired);
        }
        Ok(())
    }
}

fn inspect(
    root: &Path,
    languages: &[Language],
    sources: &[Source],
    guard: &Guard<'_>,
) -> Result<Batch> {
    let mut candidates = Vec::new();
    let mut report = Report {
        managed_only: sources.is_empty(),
        issues: Default::default(),
        rows: vec![],
    };
    let (views, policy) = inventory::collect(
        root,
        sources,
        guard,
        &mut report,
        |trust, selection, stored, archive| {
            if let Some(&language) = languages.iter().find(|lang| lang.id() == archive.id()) {
                candidates.push(Candidate::checked(
                    root, language, trust, selection, stored, archive,
                )?);
            }
            Ok(())
        },
    )?;
    guard.check()?;
    report.finish();
    if !report.issues.is_empty()
        || candidates.len() != languages.len()
        || !languages.iter().all(|lang| {
            report.rows.iter().any(|row| {
                row.bundle_id.as_deref() == Some(lang.id()) && row.eligible == Some(true)
            })
        })
    {
        return Err(Error::Session);
    }
    let mut expiry = Timestamp::MAX;
    // Bind only the chosen language to the exact policy bytes inspected above.
    // Revision zero retains the original preview and approval digest.
    let checked = policy::parse(policy.as_deref())?;
    for candidate in &mut candidates {
        let preview = &mut candidate.preview;
        if let Some(revision) = std::num::NonZeroU32::new(checked.revision(preview.language)) {
            preview.schema_version = 2;
            preview.policy_revision = Some(revision);
        }
        expiry = expiry.min(candidate.trust.expiry()?);
    }
    let batch = Batch {
        views,
        policy,
        candidates,
        expiry,
    };
    batch.check(root, guard)?;
    Ok(batch)
}

fn bounded<T>(
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
    f: impl FnOnce(&Guard<'_>) -> Result<T>,
) -> Result<T> {
    with_budget(limits, cancelled, |guard| {
        let value = f(guard)?;
        guard.check()?;
        Ok(value)
    })
}

/// Review one eligible installed language offline. Does not compile or instantiate a guest.
/// Use a blocking worker with a trusted clock and an operator-controlled private store.
pub fn preview(
    root: &Path,
    language: Language,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
) -> Result<Preview> {
    bounded(limits, cancelled, |guard| {
        let mut batch = inspect(root, &[language], &[], guard)?;
        Ok(batch.candidates.pop().ok_or(Error::Session)?.preview)
    })
}

/// Runtime owner of one approved version. Dropping or stopping it retires all cloned handles.
pub struct Binding {
    owner: Arc<PluginLifecycle>,
    context: SharedLanguageProvider,
    authority: Arc<Mutex<provider::Authority>>,
    language: Language,
    version: String,
}

impl Binding {
    /// The canonical language and stable package identity.
    pub fn language(&self) -> Language {
        self.language
    }

    /// The pinned version, independent of the selection now on disk.
    pub fn version(&self) -> &str {
        &self.version
    }

    /// Clone a checked handle. Each operation rechecks local authority after waiting.
    pub fn context(&self) -> SharedLanguageProvider {
        self.context.clone()
    }

    /// Whether this registration has yet to retire. This does not grant admission.
    pub fn is_active(&self) -> bool {
        self.owner.language_gate().load(Ordering::Acquire)
    }

    /// Check the pinned selection for local diagnostics without running code.
    /// Like a guest request this can retire a revoked binding. Use a blocking worker.
    pub fn recheck(&self, cancelled: impl Fn() -> bool) -> Result<()> {
        provider::Authority::authorize(&self.authority, &self.owner, cancelled)
    }

    /// Withdraw the registration and deny queued calls. Safe to repeat.
    pub fn stop(&self) {
        let _ = self.owner.stop();
    }
}

impl Drop for Binding {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Admit one or both explicitly reviewed choices as a private batch on a blocking worker.
/// Supply the current host sources and capability registry snapshot for collision checks.
/// Retain the owners for the runtime lifetime. Only publish handles after successful setup.
pub fn bind(
    root: &Path,
    choices: &[(Language, &str)],
    sources: &[Source],
    registry: CapabilityRegistry,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
) -> Result<Vec<Binding>> {
    bounded(limits, cancelled, |guard| {
        if !(1..=2).contains(&choices.len()) || choices.iter().any(|(_, token)| !valid_hash(token))
        {
            return Err(Error::Consent);
        }
        let mut languages = Vec::new();
        for &(lang, _) in choices {
            let request = CapabilityRequest {
                capability_id: format!("language.{}", lang.name()),
                version: "1.0.0".into(),
            };
            if languages.contains(&lang)
                || !matches!(registry.resolve(&request), ResolutionResult::Unavailable)
            {
                return Err(Error::Conflict);
            }
            languages.push(lang);
        }
        let mut batch = inspect(root, &languages, sources, guard)?;
        // Check *all* choices before the first managed ABI probe.
        for candidate in &batch.candidates {
            let digest = candidate.preview.approval_digest()?;
            if !choices.contains(&(candidate.preview.language, digest.as_str())) {
                return Err(Error::Consent);
            }
        }
        let registry = Arc::new(Mutex::new(registry));
        let runtime = Arc::new(WasmRuntime::new(100_000, 250).map_err(|_| Error::Guest)?);
        let mut bindings = Vec::new();
        for candidate in std::mem::take(&mut batch.candidates) {
            guard.check()?;
            let module = WasmModule::from_bytes(runtime.clone(), &candidate.bytes)
                .map_err(|_| Error::Guest)?;
            let provider = WasmLanguageProvider::new(Default::default());
            batch.check(root, guard)?;
            if provider.validated_abi(&module).map_err(|_| Error::Guest)? != candidate.preview.abi {
                return Err(Error::Guest);
            }
            let language = candidate.preview.language;
            let version = candidate.preview.version.clone();
            let owner = Arc::new(
                PluginLifecycle::managed_language(registry.clone(), language, &version)
                    .map_err(|_| Error::Conflict)?,
            );
            let loaded = LoadedLanguageProvider {
                language: language.name().to_owned(),
                provider,
                module,
            };
            let (context, authority) = provider::context(loaded, &owner, candidate)?;
            bindings.push(Binding {
                owner,
                context,
                authority,
                language,
                version,
            });
        }
        batch.check(root, guard)?;
        Ok(bindings)
    })
}
