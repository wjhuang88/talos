//! Private-to-host command display, separate from serializable tool descriptions.
use super::{PreparedPlanIdentity, ToolNature, ToolPermissionFacet, ToolResourceKind};
use std::process::Command;

/// One immutable display and its fresh correlation identity. Never log the text.
/// The producer is responsible for eligibility and retaining the exact writer,
/// repository and frozen environment. This value confers no authority.
#[must_use]
pub struct GitCommandReview {
    plan: PreparedPlanIdentity,
    text: String,
    input: serde_json::Value,
    tool: &'static str,
    facets: [ToolPermissionFacet; 3],
}

impl GitCommandReview {
    /// Accept only the fixed discovery names and retained native argv layouts.
    /// No filesystem access, environment enumeration or lossy conversion.
    pub fn from_command(query: &str, command: &Command, input: &serde_json::Value) -> Option<Self> {
        if !matches!(
            query,
            "GIT_ATTR_SYSTEM" | "GIT_ATTR_GLOBAL" | "GIT_CONFIG_SYSTEM" | "GIT_CONFIG_GLOBAL"
        ) {
            return None;
        }
        let program = std::path::Path::new(command.get_program());
        let cwd = command.get_current_dir()?;
        if !program.is_absolute() || !cwd.is_absolute() {
            return None;
        }
        let program = program.to_str()?;
        let cwd = cwd.to_str()?;
        let args = command
            .get_args()
            .map(|s| s.to_str())
            .collect::<Option<Vec<_>>>()?;
        if [program, cwd]
            .into_iter()
            .chain(args.iter().copied())
            .any(|s| s.contains('\0'))
        {
            return None;
        }
        let rest = args.strip_prefix(&["--no-pager", "--literal-pathspecs"])?;
        let fields = input.as_object()?;
        let flag = |name: &str| match fields.get(name) {
            None => Some(false),
            Some(value) => value.as_bool(),
        };
        let (tool, capability) = match rest {
            ["checkout", ..] => {
                let branch = fields.get("branch")?.as_str()?;
                if fields
                    .keys()
                    .any(|k| !matches!(k.as_str(), "branch" | "create"))
                    || branch.is_empty()
                {
                    return None;
                }
                let create = flag("create")?;
                let branch = if branch == "-" && !create {
                    "@{-1}"
                } else {
                    branch
                };
                if branch.starts_with('-')
                    || (create && rest != ["checkout", "-b", branch, "--"])
                    || (!create && rest != ["checkout", branch, "--"])
                {
                    return None;
                }
                ("git_checkout", "git:checkout-command")
            }
            [
                "-c",
                "maintenance.autoDetach=false",
                "-c",
                "gc.autoDetach=false",
                "commit",
                "-m",
                message,
                tail @ ..,
            ] => {
                if fields
                    .keys()
                    .any(|k| !matches!(k.as_str(), "message" | "all"))
                    || fields.get("message")?.as_str()? != *message
                    || (flag("all")? && tail != ["--all"])
                    || (!flag("all")? && !tail.is_empty())
                {
                    return None;
                }
                ("git_commit", "git:commit-command")
            }
            _ => return None,
        };
        let quote = |s: &str| format!("\"{}\"", s.escape_default());
        let argv = args.into_iter().map(quote).collect::<Vec<_>>().join(", ");
        let text = format!(
            "Unsupported Git discovery: {query}\nExecutable: {}\nCwd: {}\nArguments: [{argv}]\nConfigured helpers may modify files, access networks and start other programs. Effects are not confined. No rollback guarantee.\nApprove once / Deny",
            quote(program),
            quote(cwd)
        );
        Some(Self {
            plan: PreparedPlanIdentity::new_human_once(),
            text,
            input: input.clone(),
            tool,
            facets: [
                ToolPermissionFacet::with_resource(ToolNature::Read, cwd, ToolResourceKind::Path),
                ToolPermissionFacet::with_resource(
                    ToolNature::Execute,
                    program,
                    ToolResourceKind::Command,
                ),
                ToolPermissionFacet::with_resource(
                    ToolNature::Execute,
                    capability,
                    ToolResourceKind::Remote,
                ),
            ],
        })
    }

    /// Compare without exporting the private input.
    pub fn matches_input(&self, input: &serde_json::Value) -> bool {
        self.input == *input
    }

    /// Sensitive exact display for the trusted prompt only.
    pub fn prompt_text(&self) -> &str {
        &self.text
    }
    /// A fresh identity even if another prompt displays identical bytes.
    pub fn identity(&self) -> &PreparedPlanIdentity {
        &self.plan
    }
    /// Expected native operation.
    pub fn tool_name(&self) -> &'static str {
        self.tool
    }
    /// Required review facets. The host must retain any additional restrictions.
    pub fn required_facets(&self) -> &[ToolPermissionFacet] {
        &self.facets
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn i363_review_requires_the_exact_command_and_reason() {
        let root = std::env::current_dir().expect("cwd");
        let mut cmd = Command::new(root.join("git"));
        cmd.current_dir(&root).args([
            "--no-pager",
            "--literal-pathspecs",
            "checkout",
            "-b",
            "topic",
            "--",
        ]);
        let input = json!({"branch":"topic","create":true});
        let build = |cmd: &Command, input: &serde_json::Value| {
            GitCommandReview::from_command("GIT_CONFIG_GLOBAL", cmd, input)
        };
        assert!(build(&cmd, &input).is_some());
        assert!(GitCommandReview::from_command("other", &cmd, &input).is_none());
        for wrong in [
            json!({"branch":"topic"}),
            json!({"branch":"other","create":true}),
            json!({"branch":"topic","create":true,"extra":true}),
        ] {
            assert!(build(&cmd, &wrong).is_none());
        }
        cmd.arg("extra");
        assert!(build(&cmd, &input).is_none());

        let mut commit = Command::new(root.join("git"));
        commit.current_dir(&root).args([
            "--no-pager",
            "--literal-pathspecs",
            "-c",
            "maintenance.autoDetach=false",
            "-c",
            "gc.autoDetach=false",
            "commit",
            "-m",
            "message",
        ]);
        assert!(build(&commit, &json!({"message":"message"})).is_some());
        assert!(build(&commit, &json!({"message":"changed"})).is_none());
        assert!(build(&commit, &json!({"message":"message","all":true})).is_none());
    }

    #[cfg(unix)]
    #[test]
    fn i363_review_never_substitutes_invalid_path_bytes() {
        use std::os::unix::ffi::OsStrExt;
        let mut cmd = Command::new(std::ffi::OsStr::from_bytes(b"/private/\xff"));
        cmd.current_dir("/").args([
            "--no-pager",
            "--literal-pathspecs",
            "checkout",
            "main",
            "--",
        ]);
        assert!(
            GitCommandReview::from_command("GIT_ATTR_GLOBAL", &cmd, &json!({"branch":"main"}))
                .is_none()
        );
    }
}
