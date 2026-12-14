//! Opt-in, read-only local diagnostics independent of RuntimeBuilder and session persistence.

pub use talos_plugin::signed::discovery::{Evidence, Exclusion, Issue, Kind, Report, Row, Source};

/// Inspect the caller's absolute private directory on a blocking worker.
/// Pass None as the root to disable inspection entirely. There is no home
/// directory fallback. Session observations are optional and caller-owned.
/// A report never grants permission, selects a provider or changes a session.
pub fn inspect(
    root: Option<&std::path::Path>,
    session: Option<&[Source]>,
    cancelled: impl Fn() -> bool,
) -> Option<Report> {
    root.map(|root| talos_plugin::signed::discovery::inspect(root, session, cancelled))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_and_relative_roots_do_not_discover_a_user_store() {
        assert_eq!(inspect(None, None, || panic!("disabled")), None);
        let report =
            inspect(Some(std::path::Path::new("bundles")), None, || false).expect("enabled");
        assert!(report.issues.contains(&Issue::Inventory) && report.rows.is_empty());
    }

    #[test]
    fn explicit_private_root_needs_no_builder_and_creates_no_store() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().canonicalize()?.join("bundles");
        let report = inspect(Some(&root), None, || false).expect("explicit");
        assert!(report.managed_only && report.issues.is_empty());
        assert!(
            report
                .rows
                .iter()
                .all(|row| row.evidence == Evidence::Missing)
        );
        assert!(!root.exists());
        Ok(())
    }
}
