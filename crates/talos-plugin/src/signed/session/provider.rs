//! Per-operation admission. Only this private wrapper can reach the loaded module.
use super::*;
use crate::signed::trust;
use std::sync::{Weak, atomic::AtomicBool};
use talos_text::{
    HighlightProvider, HighlightResult, LanguageId, SourceLocation, SymbolInfo, SymbolProvider,
    symbol_queries::{ImportInfo, SymbolResult},
};

#[derive(Default)]
pub(super) struct Usage {
    pub(super) initialized: AtomicBool,
    #[cfg(test)]
    pub(crate) counts: [std::sync::atomic::AtomicUsize; 4],
    #[cfg(test)]
    pub(super) after_compile: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

pub(super) fn context(
    guest: Option<LoadedLanguageProvider>,
    owner: &Arc<PluginLifecycle>,
    candidate: Candidate,
    usage: Arc<Usage>,
) -> Result<(SharedLanguageProvider, Arc<Mutex<Authority>>)> {
    // Batch still holds the shared installation lock. The independent receipt
    // handle travels with the provider, including retired and queued contexts.
    let lease = candidate.receipt.lease(&candidate.preview.store)?;
    let live = owner.language_gate();
    let authority = Arc::new(Mutex::new(Authority {
        root: candidate.preview.store,
        receipt: candidate.receipt,
        selection_digest: candidate.preview.selection_sha256,
        trusted_bytes: local::encode(&candidate.trust)?,
        expiry: candidate.trust.expiry()?,
        trust: candidate.trust,
        language: candidate.preview.language,
        revision: candidate.preview.policy_revision.map_or(0, u32::from),
        policy_bytes: None,
    }));
    let provider = Provider {
        owner: Arc::downgrade(owner),
        live: live.clone(),
        language: candidate.preview.language.name(),
        abi: candidate.preview.abi,
        bytes: if guest.is_none() {
            candidate.bytes
        } else {
            Vec::new()
        },
        usage,
        guest,
        _lease: lease,
        authority: authority.clone(),
    };
    Ok((
        SharedLanguageProvider::new_with_gate(Box::new(provider), live),
        authority,
    ))
}

struct Provider {
    owner: Weak<PluginLifecycle>,
    live: Arc<AtomicBool>,
    language: &'static str,
    abi: u32,
    bytes: Vec<u8>,
    guest: Option<LoadedLanguageProvider>,
    usage: Arc<Usage>,
    _lease: std::fs::File,
    authority: Arc<Mutex<Authority>>,
}

pub(super) struct Authority {
    root: PathBuf,
    receipt: store::Receipt,
    selection_digest: String,
    trusted_bytes: Vec<u8>,
    expiry: Timestamp,
    trust: Trust,
    language: Language,
    revision: u32,
    policy_bytes: Option<Vec<u8>>,
}

impl Authority {
    fn check(&mut self, guard: &Guard<'_>) -> Result<()> {
        local::directory(&self.root)?;
        if !local::dir(&self.root, true)? {
            return Err(Error::State);
        }
        let id = &self.receipt.release.custom.bundle_id;
        let base = self.root.join(id);
        let _lock = inventory::shared_lock(&base)?;
        let bytes = local::read(&base.join("trust.json"), trust::RECORD_LIMIT, guard)?;
        if self.trusted_bytes != bytes {
            let next = Trust::load(&base, id, guard)?.ok_or(Error::State)?;
            self.trust.successor(&next, guard.now)?;
            if next
                .targets
                .as_ref()
                .ok_or(Error::State)?
                .select(&self.receipt.release.custom.version)?
                != &self.receipt.release
                || local::encode(&next)? != bytes
            {
                return Err(Error::Ineligible);
            }
            self.expiry = next.expiry()?;
            self.trust = next;
            self.trusted_bytes = bytes;
        }
        // Upgrades and rollback may move the selection. Neither can replace
        // the authorized target or redirect this handle to a different file.
        let selection = digest(&local::read(
            &base.join("selection.json"),
            store::RECORD_LIMIT,
            guard,
        )?);
        if selection != self.selection_digest {
            let record =
                store::Record::read_record(&base, Some(&self.trust), guard)?.ok_or(Error::State)?;
            let next = record.selected().ok_or(Error::State)?;
            if digest(&local::encode(next)?) != selection
                || (next.current.release.custom == self.receipt.release.custom
                    && next.current.release != self.receipt.release)
            {
                return Err(Error::Conflict);
            }
            self.selection_digest = selection;
        }
        let versions = base.join("versions");
        let dir = versions.join(&self.receipt.release.custom.version);
        if !local::dir(&versions, true)?
            || !local::dir(&dir, true)?
            || local::read(&dir.join("receipt.json"), store::RECORD_LIMIT, guard)?
                != local::encode(&self.receipt)?
        {
            return Err(Error::State);
        }
        let release = &self.receipt.release;
        release.verify_bytes(
            &local::read(&dir.join("bundle.tbnd"), release.length, guard)?,
            guard,
        )?;
        let policy = policy::read(&self.root, guard)?;
        // An absent file means revision zero, even before the first cache fill.
        if policy.is_none() || policy != self.policy_bytes {
            let checked = policy::parse(policy.as_deref())?;
            if checked.exclusions.contains_key(id)
                || checked.revision(self.language) != self.revision
            {
                return Err(Error::Ineligible);
            }
            self.policy_bytes = policy;
        }
        if self.expiry <= Timestamp::now() {
            return Err(Error::Expired);
        }
        guard.check()
    }

    pub(super) fn authorize(
        authority: &Mutex<Self>,
        owner: &PluginLifecycle,
        cancelled: impl Fn() -> bool,
    ) -> Result<()> {
        let live = owner.language_gate();
        if !live.load(Ordering::Acquire) {
            return Err(Error::Session);
        }
        // Keep observations in order through retirement. A concurrent clear
        // cannot overtake a denial observed by the diagnostics worker.
        let mut evidence = authority.lock().map_err(|_| {
            let _ = owner.stop();
            Error::State
        })?;
        let result = bounded(ResolutionLimits::default(), cancelled, |guard| {
            if !live.load(Ordering::Acquire) {
                return Err(Error::Session);
            }
            evidence.check(guard)
        });
        if !matches!(result, Ok(()) | Err(Error::Busy | Error::Cancelled)) {
            let _ = owner.stop();
        }
        result
    }
}

#[cfg(test)]
impl Drop for Provider {
    fn drop(&mut self) {
        self.usage.counts[3].fetch_add(1, Ordering::Relaxed);
    }
}

impl Provider {
    // Called only under SharedLanguageProvider's per-binding lock. No
    // authorization is held across compilation or execution of guest code.
    fn authorize(&self, owner: &PluginLifecycle) -> Result<()> {
        Authority::authorize(&self.authority, owner, || {
            !self.live.load(Ordering::Acquire)
        })?;
        if !self.live.load(Ordering::Acquire) {
            return Err(Error::Session);
        }
        Ok(())
    }

    fn initialize(&mut self, owner: &PluginLifecycle) -> Result<()> {
        #[cfg(test)]
        self.usage.counts[0].fetch_add(1, Ordering::Relaxed);
        let runtime = Arc::new(WasmRuntime::new(100_000, 250).map_err(|_| Error::Guest)?);
        let module = WasmModule::from_bytes(runtime, &self.bytes).map_err(|_| Error::Guest)?;
        let provider = WasmLanguageProvider::new(Default::default());
        #[cfg(test)]
        if let Some(action) = self.usage.after_compile.lock().expect("hook").take() {
            action();
        }
        self.authorize(owner)?;
        #[cfg(test)]
        self.usage.counts[1].fetch_add(1, Ordering::Relaxed);
        if provider.validated_abi(&module).map_err(|_| Error::Guest)? != self.abi {
            return Err(Error::Guest);
        }
        self.authorize(owner)?;
        self.guest = Some(LoadedLanguageProvider {
            language: self.language.to_owned(),
            module,
            provider,
        });
        self.bytes = Vec::new();
        self.usage.initialized.store(true, Ordering::Release);
        Ok(())
    }

    // One with_symbols callback can issue many requests. Check here, inside
    // the serialized context, for each actual guest call. Never expose the
    // raw provider, even temporarily, to an application callback.
    fn call<T>(
        &mut self,
        language: &str,
        f: impl FnOnce(&mut LoadedLanguageProvider) -> T,
    ) -> Option<T> {
        if language != self.language || !self.live.load(Ordering::Acquire) {
            return None;
        }
        let owner = self.owner.upgrade()?;
        self.authorize(&owner).ok()?;
        let value = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if self.guest.is_none() {
                self.initialize(&owner)?;
            }
            let guest = self.guest.as_mut().ok_or(Error::Guest)?;
            if !self.live.load(Ordering::Acquire) {
                return Err(Error::Session);
            }
            #[cfg(test)]
            self.usage.counts[2].fetch_add(1, Ordering::Relaxed);
            Ok(f(guest))
        }));
        match value {
            Ok(Ok(output)) => {
                self.authorize(&owner).ok()?;
                Some(output)
            }
            _ => {
                let _ = owner.stop();
                None
            }
        }
    }
}

impl HighlightProvider for Provider {
    fn supports(&self, language: &LanguageId) -> bool {
        self.live.load(Ordering::Acquire) && language.as_str() == self.language
    }

    fn highlight(&mut self, language: &LanguageId, source: &str) -> HighlightResult {
        self.call(language.as_str(), |p| p.highlight(language, source))
            .unwrap_or(HighlightResult::PlainText)
    }
}

impl SymbolProvider for Provider {
    fn find_symbol(
        &mut self,
        language: &str,
        source: &str,
        root: &Path,
        path: &Path,
        name: &str,
    ) -> Option<SymbolResult> {
        self.try_find_symbol(language, source, root, path, name)
            .ok()
            .flatten()
    }

    fn try_find_symbol(
        &mut self,
        language: &str,
        source: &str,
        root: &Path,
        path: &Path,
        name: &str,
    ) -> std::result::Result<Option<SymbolResult>, String> {
        self.call(language, |p| {
            p.try_find_symbol(language, source, root, path, name)
        })
        .ok_or("provider unavailable")?
    }

    fn find_references(
        &mut self,
        language: &str,
        source: &str,
        path: &Path,
        name: &str,
    ) -> std::result::Result<Vec<SourceLocation>, String> {
        self.call(language, |p| {
            p.find_references(language, source, path, name)
        })
        .ok_or("provider unavailable")?
    }

    fn list_symbols(
        &mut self,
        language: &str,
        source: &str,
        file: &str,
        kind: Option<&str>,
    ) -> std::result::Result<Vec<SymbolInfo>, String> {
        self.call(language, |p| p.list_symbols(language, source, file, kind))
            .ok_or("provider unavailable")?
    }

    fn list_imports(
        &mut self,
        language: &str,
        source: &str,
        path: &Path,
    ) -> std::result::Result<Vec<ImportInfo>, String> {
        self.call(language, |p| p.list_imports(language, source, path))
            .ok_or("provider unavailable")?
    }
}
