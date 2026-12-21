//! Offline language bindings for one invocation (ADR-125) or saved use (ADR-140).
//! Only the separate choice operations can write a selection.

pub mod choice;
mod provider;
mod saved;

pub use saved::{SavedLanguages, bind_saved};

use super::{
    Error, Guard, Proof, Result, Selection, Trust, approval_digest, digest,
    discovery::{Source, inventory},
    download::Language,
    installed, local, policy, store, valid_hash, with_budget,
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
    fn set_revision(&mut self, revision: u32) {
        if let Some(revision) = std::num::NonZeroU32::new(revision) {
            self.schema_version = 2;
            self.policy_revision = Some(revision);
        }
    }

    /// Bind this entire preview to one explicit choice. A digest is not consent.
    pub fn approval_digest(&self) -> Result<String> {
        approval_digest(self)
    }
}

struct Candidate {
    preview: Preview,
    selection: Selection,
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
            selection: selection.clone(),
            trust: trust.clone(),
            receipt: stored.clone(),
            bytes: guest.bytes.to_vec(),
        })
    }
}

fn inspect(
    root: &Path,
    languages: &[Language],
    sources: &[Source],
    guard: &Guard<'_>,
    writer: Option<Language>,
) -> Result<installed::Batch<Candidate>> {
    let mut batch = installed::inspect(
        root,
        languages,
        sources,
        guard,
        writer,
        |language, trust, selection, stored, archive| {
            Candidate::checked(root, language, trust, selection, stored, archive)
        },
    )?;
    // Bind only the chosen language to the exact policy bytes inspected above.
    // Revision zero retains the original preview and approval digest.
    let checked = policy::parse(batch.policy.as_deref())?;
    for candidate in &mut batch.candidates {
        let preview = &mut candidate.preview;
        preview.set_revision(checked.revision(preview.language));
    }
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
        let mut batch = inspect(root, &[language], &[], guard, None)?;
        Ok(batch.candidates.pop().ok_or(Error::Session)?.preview)
    })
}

/// Runtime owner of one approved version. Dropping or stopping it retires all cloned handles.
pub struct Binding {
    owner: Arc<PluginLifecycle>,
    context: SharedLanguageProvider,
    authority: Arc<Mutex<provider::Authority>>,
    usage: Arc<provider::Usage>,
    saved: bool,
    language: Language,
    version: String,
}

impl Binding {
    fn admit(
        registry: Arc<Mutex<CapabilityRegistry>>,
        candidate: Candidate,
        loaded: Option<LoadedLanguageProvider>,
        saved: bool,
    ) -> Result<Self> {
        let language = candidate.preview.language;
        let version = candidate.preview.version.clone();
        let owner = Arc::new(
            PluginLifecycle::managed_language(registry, language, &version)
                .map_err(|_| Error::Conflict)?,
        );
        let usage = Arc::new(provider::Usage::default());
        if loaded.is_some() {
            usage.initialized.store(true, Ordering::Release);
        }
        let (context, authority) = provider::context(loaded, &owner, candidate, usage.clone())?;
        Ok(Self {
            owner,
            context,
            authority,
            usage,
            saved,
            language,
            version,
        })
    }

    /// Whether this runtime admitted a saved choice instead of a session digest.
    /// A later forget cannot change how this route was created.
    pub fn from_saved_choice(&self) -> bool {
        self.saved
    }

    /// Whether the ABI probe succeeded at least once. Does not initialize WASM
    /// or promise that future operations will be admitted.
    pub fn is_initialized(&self) -> bool {
        self.usage.initialized.load(Ordering::Acquire)
    }

    #[cfg(test)]
    pub(crate) fn after_compile(&self, action: impl FnOnce() + Send + 'static) {
        *self.usage.after_compile.lock().expect("hook") = Some(Box::new(action));
    }

    #[cfg(test)]
    pub(crate) fn counters(&self) -> impl Fn() -> [usize; 4] + use<> {
        let usage = self.usage.clone();
        move || std::array::from_fn(|idx| usage.counts[idx].load(Ordering::Relaxed))
    }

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
    bind_reviewed(root, choices, sources, registry, limits, cancelled, true)
}

/// Pin one or two explicitly approved session choices without running any WASM.
/// Use the same private preview and host inventory as [`bind`] on a blocking worker.
/// The first matching operation performs the ABI probe under live authority.
/// The caller must own the session decision. Saved CLI choices are never consulted.
pub fn bind_deferred(
    root: &Path,
    choices: &[(Language, &str)],
    sources: &[Source],
    registry: CapabilityRegistry,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
) -> Result<Vec<Binding>> {
    bind_reviewed(root, choices, sources, registry, limits, cancelled, false)
}

fn bind_reviewed(
    root: &Path,
    choices: &[(Language, &str)],
    sources: &[Source],
    registry: CapabilityRegistry,
    limits: ResolutionLimits,
    cancelled: impl Fn() -> bool,
    probe: bool,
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
        let mut batch = inspect(root, &languages, sources, guard, None)?;
        // Check *all* choices before the first managed ABI probe.
        for candidate in &batch.candidates {
            let digest = candidate.preview.approval_digest()?;
            if !choices.contains(&(candidate.preview.language, digest.as_str())) {
                return Err(Error::Consent);
            }
        }
        let registry = Arc::new(Mutex::new(registry));
        let runtime = if probe {
            Some(Arc::new(
                WasmRuntime::new(100_000, 250).map_err(|_| Error::Guest)?,
            ))
        } else {
            None
        };
        let mut bindings = Vec::new();
        for candidate in std::mem::take(&mut batch.candidates) {
            guard.check()?;
            let Some(runtime) = &runtime else {
                bindings.push(Binding::admit(registry.clone(), candidate, None, false)?);
                continue;
            };
            let module = WasmModule::from_bytes(runtime.clone(), &candidate.bytes)
                .map_err(|_| Error::Guest)?;
            let provider = WasmLanguageProvider::new(Default::default());
            batch.check(root, guard)?;
            if provider.validated_abi(&module).map_err(|_| Error::Guest)? != candidate.preview.abi {
                return Err(Error::Guest);
            }
            let loaded = LoadedLanguageProvider {
                language: candidate.preview.language.name().to_owned(),
                provider,
                module,
            };
            bindings.push(Binding::admit(
                registry.clone(),
                candidate,
                Some(loaded),
                false,
            )?);
        }
        batch.check(root, guard)?;
        Ok(bindings)
    })
}
