use serde_json::Value;
use talos_core::tool::ToolPermissionFacet;
use talos_permission::{PermissionDecision, PermissionEngine};

pub(super) fn check_denial(
    permissions: &PermissionEngine,
    facets: &[ToolPermissionFacet],
    input: &Value,
) -> Result<(), String> {
    if matches!(
        permissions.evaluate_profile("memory", facets, input),
        PermissionDecision::Deny(_)
    ) {
        return Err("notebook operation denied by policy".into());
    }
    Ok(())
}

#[cfg(feature = "local-storage")]
/// Load owner and workspace policy without granting any permission to the
/// model. Invalid or unreadable present files fail closed.
pub fn owner_policy(
    root: &std::path::Path,
    workspace: &std::path::Path,
) -> Result<PermissionEngine, String> {
    load(Some(root), workspace)
}

pub(super) fn load(
    root: Option<&std::path::Path>,
    workspace: &std::path::Path,
) -> Result<PermissionEngine, String> {
    let mut policy = PermissionEngine::new();
    for path in [
        Some(workspace.join(".talos/permissions.json")),
        root.map(|root| root.join("permissions.json")),
    ]
    .into_iter()
    .flatten()
    {
        match std::fs::symlink_metadata(&path) {
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
            Ok(metadata) if metadata.is_file() && metadata.len() <= 1024 * 1024 => {}
            _ => return Err("cannot read notebook permission policy".into()),
        }
        let bytes = std::fs::read(path).map_err(|_| "cannot read notebook permission policy")?;
        let config: Value =
            serde_json::from_slice(&bytes).map_err(|_| "invalid notebook permission policy")?;
        // The legacy config loader infers a single nature from a tool name.
        // A named notebook rule covers both read and write unless qualified.
        let rules: Vec<talos_permission::PermissionRule> =
            serde_json::from_value(config["rules"].clone())
                .map_err(|_| "invalid notebook permission rules")?;
        for rule in rules {
            rule.validate_patterns()
                .map_err(|_| "invalid notebook permission rules")?;
            policy.add_rule(rule);
        }
    }
    Ok(policy)
}
