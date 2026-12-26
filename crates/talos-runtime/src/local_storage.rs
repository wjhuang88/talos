//! Explicit composition of existing local persistence implementations (STORE-002 I328 E).
//!
//! The profile is *selection*, not an eager database factory or a new provider
//! hierarchy. Its methods delegate to the same concrete domain stores and
//! constructors already used by Talos. The host binds an authenticated profile.
//! In particular, default Session startup reconciliation and custom-directory
//! construction have intentionally different semantics.
//!
//! Notebook cleanup is idempotent and precedes transcript removal. Session
//! startup, indexing, transcript and compaction stay with the Session owner.

use std::path::{Path, PathBuf};

use talos_core::storage_capability::StorageCapabilityKind;
use talos_evolution::{EvolutionResult, store::KnowledgeStore};
use talos_exploration::{ExplorationError, ExplorationStore};
use talos_memory::notebook::Notebook;
use talos_session::{
    PendingSubmissionStore, Session, SessionError, SessionManager, TodoError, TodoRepository,
};

/// Paths and bounded constructor choices for the existing local implementations.
///
/// Merely constructing this value creates **no** files or directories. Stores
/// are opened only by the explicitly named methods below; callers retain
/// control of when optional resources are selected or ignored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalStorageProfile {
    talos_root: PathBuf,
}

impl LocalStorageProfile {
    /// Select the existing local filenames underneath an explicit `.talos` root.
    ///
    /// This is path selection only: no Session index reconciliation or database
    /// creation occurs. It does not override the actual default home-directory
    /// semantics of `SessionManager::new()`.
    pub fn under_talos_root(root: impl Into<PathBuf>) -> Self {
        Self {
            talos_root: root.into(),
        }
    }

    /// Select current local filenames beneath a supplied home directory.
    pub fn under_home_dir(home: impl AsRef<Path>) -> Self {
        Self::under_talos_root(home.as_ref().join(".talos"))
    }

    /// Report whether this profile supplies an implementation for a capability.
    /// This describes the selected backends without opening or probing any files.
    pub fn supports(&self, kind: StorageCapabilityKind) -> bool {
        use StorageCapabilityKind::*;
        match kind {
            Log | Relational | LexicalSearch => true,
            Object | VectorSearch | Embedding | Rerank => false,
        }
    }

    /// The selected `.talos` root.
    pub fn talos_root(&self) -> &Path {
        &self.talos_root
    }

    /// Current session transcript and metadata directory.
    pub fn sessions_dir(&self) -> PathBuf {
        self.talos_root.join("sessions")
    }

    /// Profile-private notebook database.
    pub fn notebook_db(&self) -> PathBuf {
        self.talos_root.join("notebook.db")
    }

    /// Current exploration SQLite/FTS5 file.
    pub fn exploration_db(&self) -> PathBuf {
        self.talos_root.join("exploration.db")
    }

    /// Existing runtime Evolution hook store path.
    ///
    /// The hook's existing `open_default` must still perform its own directory
    /// creation and pattern-size cleanup; this selector does not replace it.
    pub fn evolution_hook_db(&self) -> PathBuf {
        self.talos_root.join("evolution").join("knowledge.db")
    }

    /// Historical CLI learned-mode path, distinct from the Evolution hook.
    ///
    /// The existing CLI uses `.talos/index.db` for this read path; E must not
    /// silently combine it with `.talos/evolution/knowledge.db`.
    pub fn learned_index_db(&self) -> PathBuf {
        self.talos_root.join("index.db")
    }

    /// Use the existing default Session startup path, including its bounded
    /// index/orphan-sidecar reconciliation and diagnostics.
    ///
    /// This is deliberately separate from the custom-directory selector.
    pub fn default_session_manager() -> Result<SessionManager, SessionError> {
        let manager = SessionManager::new()?;
        let root = manager
            .sessions_dir()
            .parent()
            .filter(|p| p.is_absolute())
            .ok_or_else(|| SessionError::DurableTurn("missing private profile".into()))?;
        let retire = Self::under_talos_root(root).session_retirement();
        Ok(manager.with_retirement(retire))
    }

    /// Use the existing custom Session constructor **without** startup
    /// index/orphan-sidecar reconciliation or implicit directory creation.
    pub fn custom_session_manager(&self) -> SessionManager {
        SessionManager::with_dir(self.sessions_dir()).with_retirement(self.session_retirement())
    }

    /// Retain the session-owned pending receipt and generation-fence storage.
    pub fn pending_for_session(session: &Session) -> PendingSubmissionStore {
        PendingSubmissionStore::for_session(session)
    }

    /// Open the existing session-scoped Todo SQLite repository on demand.
    ///
    /// This delegates to `SessionManager::todo_repository` so domain schema
    /// initialization and error semantics stay where they are today.
    pub fn todo_repository(&self) -> Result<TodoRepository, TodoError> {
        self.custom_session_manager().todo_repository()
    }

    /// Bind retirement to the same private profile as the session manager.
    pub fn session_retirement(&self) -> talos_session::SessionRetirement {
        let profile = self.clone();
        std::sync::Arc::new(move |id| {
            profile
                .notebook(Some(id))
                .retire_session()
                .map_err(|err| SessionError::DurableTurn(err.to_string()))
        })
    }

    /// A host may keep its durable transcripts outside the profile (Desktop).
    /// Namespace such UUIDs by their actual store so a copied workspace or a
    /// coincident UUID can neither read nor retire a different session's pages.
    pub fn notebook_for_durable(
        &self,
        session: &talos_session::DurableSession,
    ) -> Result<Notebook, SessionError> {
        Ok(self.notebook_at_root(&crate::notebook::durable_root(session)?, session.id()))
    }

    fn notebook_at_root(&self, root: &Path, mut id: uuid::Uuid) -> Notebook {
        if self.sessions_dir().canonicalize().ok().as_deref() != Some(root) {
            id = crate::notebook::external_session_id(root, id);
        }
        self.notebook(Some(id))
    }

    /// Bind deletion on an externally stored durable session. Forks retain
    /// this store binding but supply their own ID. Rebind independent opens.
    pub fn bind_notebook_session(
        &self,
        session: talos_session::DurableSession,
    ) -> Result<talos_session::DurableSession, SessionError> {
        let root = crate::notebook::durable_root(&session)?;
        let profile = self.clone();
        Ok(session.with_retirement(std::sync::Arc::new(move |id| {
            profile
                .notebook_at_root(&root, id)
                .retire_session()
                .map_err(|e| SessionError::DurableTurn(e.to_string()))
        })))
    }

    /// Bind a user management handle without creating or activating storage.
    pub fn notebook(&self, session: Option<uuid::Uuid>) -> Notebook {
        Notebook::new(&self.talos_root, session)
    }

    /// Read/query exploration only if its database is already initialized.
    pub fn exploration_if_exists(&self) -> Result<Option<ExplorationStore>, ExplorationError> {
        let path = self.exploration_db();
        if !path.exists() {
            return Ok(None);
        }
        ExplorationStore::open(path).map(Some)
    }

    /// Explicit research-ingest path; preserves the existing SQLite/FTS5
    /// constructor and its create/migrate semantics.
    pub fn exploration_for_ingest(&self) -> Result<ExplorationStore, ExplorationError> {
        ExplorationStore::open(self.exploration_db())
    }

    /// Preserve the historical learned-mode read path and its absent-DB no-op.
    ///
    /// This deliberately does not change `EvolutionHookHandler::open_default`
    /// or its separate cleanup and default-directory behavior.
    pub fn learned_knowledge_if_exists(&self) -> EvolutionResult<Option<KnowledgeStore>> {
        let path = self.learned_index_db();
        if !path.exists() {
            return Ok(None);
        }
        KnowledgeStore::open(learned_index_path_utf8(&path)?).map(Some)
    }
}

// Keep the existing fallible conversion after the absent-file check. Separating
// it makes the typed error testable even when macOS rejects non-UTF-8 names
// before they can be created on disk (EILSEQ).
fn learned_index_path_utf8(path: &Path) -> EvolutionResult<&str> {
    path.to_str().ok_or_else(|| {
        talos_evolution::EvolutionError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "learned index path cannot be represented as UTF-8",
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use talos_evolution::KnowledgePersistence;
    use talos_exploration::ExplorationPersistence;

    #[test]
    fn selecting_defaults_and_read_only_missing_stores_creates_nothing() {
        let dir = tempfile::tempdir().expect("tempdir");
        let profile = LocalStorageProfile::under_home_dir(dir.path());
        let root = dir.path().join(".talos");
        assert_eq!(profile.talos_root(), root);
        assert_eq!(profile.sessions_dir(), root.join("sessions"));
        assert_eq!(profile.notebook_db(), root.join("notebook.db"));
        assert_eq!(profile.exploration_db(), root.join("exploration.db"));
        assert_eq!(
            profile.evolution_hook_db(),
            root.join("evolution/knowledge.db")
        );
        assert_eq!(profile.learned_index_db(), root.join("index.db"));
        assert_ne!(profile.evolution_hook_db(), profile.learned_index_db());
        assert!(!root.exists());

        let sessions = profile.custom_session_manager();
        assert_eq!(sessions.sessions_dir(), profile.sessions_dir());
        assert!(
            profile
                .notebook(None)
                .bind()
                .expect("notebook gate")
                .is_none()
        );
        assert!(
            profile
                .exploration_if_exists()
                .expect("research gate")
                .is_none()
        );
        assert!(
            profile
                .learned_knowledge_if_exists()
                .expect("learned gate")
                .is_none()
        );
        assert!(
            !root.exists(),
            "selection must not create a local DB or directory"
        );
    }

    #[test]
    fn corrupt_existing_stores_preserve_domain_errors_and_bytes() {
        let dir = tempfile::tempdir().expect("tempdir");
        let profile = LocalStorageProfile::under_home_dir(dir.path());
        std::fs::create_dir_all(profile.notebook_db().parent().expect("database directory"))
            .expect("create fixture directory");
        let corrupt = [0xab; 4096];
        for path in [
            profile.notebook_db(),
            profile.exploration_db(),
            profile.learned_index_db(),
        ] {
            std::fs::write(path, corrupt).expect("write corrupt fixture");
        }

        fn check<E: std::fmt::Display>(direct: E, selected: E) {
            assert_eq!(
                std::mem::discriminant(&direct),
                std::mem::discriminant(&selected)
            );
            assert_eq!(direct.to_string(), selected.to_string());
        }

        assert!(profile.notebook(None).bind().is_err());
        check(
            ExplorationStore::open(profile.exploration_db())
                .err()
                .expect("direct exploration error"),
            profile
                .exploration_if_exists()
                .err()
                .expect("selected exploration error"),
        );
        check(
            KnowledgeStore::open(profile.learned_index_db().to_str().expect("fixture path"))
                .err()
                .expect("direct knowledge error"),
            profile
                .learned_knowledge_if_exists()
                .err()
                .expect("selected knowledge error"),
        );
        for path in [
            profile.notebook_db(),
            profile.exploration_db(),
            profile.learned_index_db(),
        ] {
            assert_eq!(
                std::fs::read(path).expect("read failed-open fixture"),
                corrupt
            );
        }
    }

    #[test]
    fn profile_and_direct_session_managers_reopen_the_same_record_chain() {
        use talos_core::message::Message;

        let dir = tempfile::tempdir().expect("tempdir");
        let profile = LocalStorageProfile::under_home_dir(dir.path());
        let direct = SessionManager::with_dir(dir.path().join(".talos/sessions"));
        let session = direct.create_session("cross-entry", "").expect("create");
        session
            .append(&Message::User {
                content: "first".into(),
            })
            .expect("direct append");
        let id = session.id;
        let first = session.read_entries().expect("direct read")[0].id.clone();
        drop(session);
        drop(direct);

        let selected = profile
            .custom_session_manager()
            .get_session(&id)
            .expect("profile reopen");
        assert_eq!(selected.read_entries().expect("profile read")[0].id, first);
        selected
            .append(&Message::User {
                content: "second".into(),
            })
            .expect("profile append");
        drop(selected);

        let reopened = SessionManager::with_dir(dir.path().join(".talos/sessions"))
            .get_session(&id)
            .expect("direct reopen");
        let entries = reopened.read_entries().expect("direct replay");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].id, first);
        assert_eq!(entries[1].parent_id.as_deref(), Some(first.as_str()));
    }

    #[test]
    fn profile_offers_only_local_implemented_capabilities() {
        let dir = tempfile::tempdir().expect("tempdir");
        let profile = LocalStorageProfile::under_home_dir(dir.path());
        let supported: Vec<_> = StorageCapabilityKind::ALL
            .into_iter()
            .filter(|kind| profile.supports(*kind))
            .collect();
        use StorageCapabilityKind::{LexicalSearch, Log, Relational};
        assert_eq!(supported, [Log, Relational, LexicalSearch]);
        assert!(!profile.talos_root().exists());
    }

    #[test]
    fn selected_todo_repository_reuses_session_directory_and_domain_contract() {
        let dir = tempfile::tempdir().expect("tempdir");
        let profile = LocalStorageProfile::under_home_dir(dir.path());
        let selected_db = profile.sessions_dir().join("todos.sqlite");
        assert!(!selected_db.exists());

        let store = profile.todo_repository().expect("selected todo repository");
        assert_eq!(store.db_path(), selected_db.as_path());
        let contract: &dyn talos_session::TodoPersistence = &store;
        assert!(
            contract
                .list(uuid::Uuid::new_v4(), talos_session::TodoQuery::default())
                .expect("session scoped empty todo list")
                .is_empty()
        );
        assert!(
            selected_db.is_file(),
            "explicit Todo open must use selected SQLite path"
        );
    }

    #[test]
    fn explicit_local_stores_delegate_to_existing_domain_traits() {
        let dir = tempfile::tempdir().expect("tempdir");
        let profile = LocalStorageProfile::under_home_dir(dir.path());
        let notes = profile.notebook(None);
        notes.enable().expect("enable notebook");
        assert!(notes.bind().expect("notebook").is_some());
        assert_eq!(notes.status().expect("status").global, 0);

        let exploration = profile
            .exploration_for_ingest()
            .expect("explicit exploration open");
        let exploration_ops: &dyn ExplorationPersistence = &exploration;
        assert_eq!(exploration_ops.count_sources().expect("source count"), 0);
        assert!(
            profile
                .exploration_if_exists()
                .expect("existing exploration")
                .is_some()
        );

        let legacy_path = profile.learned_index_db();
        let learned = KnowledgeStore::open(legacy_path.to_str().expect("UTF-8 tempdir"))
            .expect("explicit learned creation");
        let knowledge_ops: &dyn KnowledgePersistence = &learned;
        assert!(
            knowledge_ops
                .get_all_patterns()
                .expect("patterns")
                .is_empty()
        );
        assert!(
            profile
                .learned_knowledge_if_exists()
                .expect("existing learned")
                .is_some()
        );
    }

    #[cfg(unix)]
    #[test]
    fn learned_query_rejects_non_utf8_paths_without_substituting_a_database() {
        use std::os::unix::ffi::OsStringExt;

        let dir = tempfile::tempdir().expect("tempdir");
        let non_utf8 = std::ffi::OsString::from_vec(b"broken-\xff".to_vec());
        let profile = LocalStorageProfile::under_talos_root(dir.path().join(non_utf8));
        let selected_db = profile.learned_index_db();
        assert!(selected_db.to_str().is_none());

        // Exercise the same typed conversion independently of filesystem name
        // support, including macOS volumes that reject invalid UTF-8 at mkdir.
        match learned_index_path_utf8(&selected_db) {
            Err(talos_evolution::EvolutionError::Io(error)) => {
                assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
            }
            _ => panic!("non-UTF-8 path conversion must return InvalidInput"),
        }

        if let Err(error) = std::fs::create_dir_all(profile.talos_root()) {
            // macOS commonly rejects non-UTF-8 directory names with EILSEQ (92).
            // The unreadable absent path must remain a no-op, not be redirected
            // to another database or silently converted with to_string_lossy().
            if cfg!(target_os = "macos") && error.raw_os_error() == Some(92) {
                assert!(
                    profile
                        .learned_knowledge_if_exists()
                        .expect("missing learned index stays optional")
                        .is_none()
                );
                assert!(!selected_db.exists());
                assert!(!dir.path().join("index.db").exists());
                return;
            }
            panic!("unexpected failure creating selected dir: {error}");
        }
        std::fs::write(&selected_db, b"non-sqlite fixture").expect("write selected DB fixture");

        match profile.learned_knowledge_if_exists() {
            Err(talos_evolution::EvolutionError::Io(error)) => {
                assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
            }
            _ => panic!("existing non-UTF-8 path must fail with InvalidInput"),
        }
        assert!(selected_db.exists());
    }
}
