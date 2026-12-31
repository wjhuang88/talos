//! Early sender discovery only. Unsupported is evidence about one fixed
//! invocation, never permission to run a command or retry a mutation.
use super::{AddPlan, GitToolError, Operation, Phase};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RootQuery {
    AttrSystem,
    AttrGlobal,
    ConfigSystem,
    ConfigGlobal,
}

impl RootQuery {
    fn variable(self) -> &'static str {
        match self {
            Self::AttrSystem => "GIT_ATTR_SYSTEM",
            Self::AttrGlobal => "GIT_ATTR_GLOBAL",
            Self::ConfigSystem => "GIT_CONFIG_SYSTEM",
            Self::ConfigGlobal => "GIT_CONFIG_GLOBAL",
        }
    }

    fn classify_failure(
        self,
        operation: &Operation,
        phase: Phase,
        code: Option<i32>,
        stdout: &[u8],
        stderr: &[u8],
    ) -> DiscoveryFailure {
        if phase == Phase::SenderConfiguration
            && matches!(operation, Operation::Checkout(_) | Operation::Commit(_))
            && code == Some(129)
            && stdout.is_empty()
            && matches!(
                stderr,
                b"usage: git var (-l | <variable>)\n" | b"usage: git var (-l | <variable>)\r\n"
            )
        {
            DiscoveryFailure::Unsupported(self)
        } else {
            DiscoveryFailure::Refused(self.failure(code))
        }
    }

    fn failure(self, code: Option<i32>) -> GitToolError {
        match self {
            Self::AttrSystem | Self::AttrGlobal => attribute_failure(),
            Self::ConfigSystem | Self::ConfigGlobal => config_failure(self.variable(), code),
        }
    }
}

pub(super) fn attribute_failure() -> GitToolError {
    GitToolError::InvalidInput(
        "Git attribute path discovery unavailable; use a Git installation supporting GIT_ATTR_SYSTEM/GLOBAL or a separately authorized invocation".into(),
    )
}

pub(super) fn config_failure(variable: &str, code: Option<i32>) -> GitToolError {
    GitToolError::InvalidInput(format!(
        "Git configuration path discovery unavailable ({variable}, exit code {code:?}); use a separately authorized invocation"
    ))
}

#[derive(Debug)]
pub(super) enum DiscoveryFailure {
    Unsupported(RootQuery),
    Refused(GitToolError),
}

impl From<GitToolError> for DiscoveryFailure {
    fn from(error: GitToolError) -> Self {
        Self::Refused(error)
    }
}

impl DiscoveryFailure {
    // Until distinct command admission exists, both outcomes remain terminal.
    pub(super) fn refuse(self) -> GitToolError {
        match self {
            Self::Unsupported(query) => query.failure(Some(129)),
            Self::Refused(error) => error,
        }
    }
}

impl AddPlan {
    pub(super) async fn inspect_root_query(
        &self,
        query: RootQuery,
    ) -> Result<Vec<PathBuf>, DiscoveryFailure> {
        let variable = query.variable();
        let output = self
            .path_query_output(&self.repository.workdir, variable)
            .await?;
        if !output.status.success() {
            let code = output.status.code();
            return Err(query.classify_failure(
                &self.operation,
                self.phase,
                code,
                &output.stdout,
                &output.stderr,
            ));
        }
        match query {
            RootQuery::AttrSystem | RootQuery::AttrGlobal => {
                Ok(vec![Self::parse_attribute_path(&output.stdout)?])
            }
            RootQuery::ConfigSystem | RootQuery::ConfigGlobal => {
                Ok(Self::parse_config_paths(variable, &output.stdout)?)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{GitCheckoutInput, GitCommitInput, GitPullInput, GitPushInput};
    use super::*;

    const USAGE: &[u8] = b"usage: git var (-l | <variable>)\n";
    const QUERIES: [RootQuery; 4] = [
        RootQuery::AttrSystem,
        RootQuery::AttrGlobal,
        RootQuery::ConfigSystem,
        RootQuery::ConfigGlobal,
    ];

    fn commit() -> Operation {
        Operation::Commit(GitCommitInput {
            message: "fixture".into(),
            all: false,
        })
    }

    #[test]
    fn i363_only_early_root_queries_are_classified() {
        for operation in [
            commit(),
            Operation::Checkout(GitCheckoutInput {
                branch: "main".into(),
                create: false,
            }),
        ] {
            for query in QUERIES {
                for stderr in [USAGE, b"usage: git var (-l | <variable>)\r\n"] {
                    let result = query.classify_failure(
                        &operation,
                        Phase::SenderConfiguration,
                        Some(129),
                        b"",
                        stderr,
                    );
                    assert!(matches!(result, DiscoveryFailure::Unsupported(q) if q == query));
                    assert!(matches!(result.refuse(), GitToolError::InvalidInput(_)));
                }
                for phase in [
                    Phase::Mutation,
                    Phase::CheckoutChildConfiguration,
                    Phase::ReceiverConfiguration,
                    Phase::TargetConfiguration,
                ] {
                    assert!(matches!(
                        query.classify_failure(&operation, phase, Some(129), b"", USAGE),
                        DiscoveryFailure::Refused(_)
                    ));
                }
            }
        }
        for other in [
            Operation::Add,
            Operation::Pull(GitPullInput { remote: None }),
            Operation::Push(GitPushInput {
                remote: None,
                branch: None,
                force: false,
            }),
        ] {
            for query in QUERIES {
                assert!(matches!(
                    query.classify_failure(
                        &other,
                        Phase::SenderConfiguration,
                        Some(129),
                        b"",
                        USAGE
                    ),
                    DiscoveryFailure::Refused(_)
                ));
            }
        }
    }

    #[test]
    fn i363_ambiguous_responses_are_terminal() {
        for (code, stdout, stderr) in [
            (None, b"".as_slice(), USAGE),
            (Some(1), b"", USAGE),
            (Some(128), b"", USAGE),
            (Some(129), USAGE, b""),
            (Some(129), b"\n", USAGE),
            (Some(129), b"", b""),
            (Some(129), b"", b"usage: git var"),
            (
                Some(129),
                b"",
                b"warning\nusage: git var (-l | <variable>)\n",
            ),
            (Some(129), b"", b"usage: git var (-l | <variable>)\n\x00"),
        ] {
            for query in QUERIES {
                assert!(matches!(
                    query.classify_failure(
                        &commit(),
                        Phase::SenderConfiguration,
                        code,
                        stdout,
                        stderr
                    ),
                    DiscoveryFailure::Refused(_)
                ));
            }
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn i363_runner_preserves_query_identity_and_budget() {
        use super::super::tests::{fixture, prepare};
        use std::os::unix::fs::PermissionsExt;
        let root = fixture();
        let mut plan = prepare(root.path());
        plan.operation = commit();
        plan.program = root.path().join("git-fixture");
        std::fs::write(
            &plan.program,
            r#"#!/bin/sh
[ "$#" = 3 ] && [ "$1" = --no-pager ] && [ "$2" = var ] || exit 1
echo "$3" >> queries
echo 'usage: git var (-l | <variable>)' >&2
exit 129
"#,
        )
        .expect("write fixture");
        std::fs::set_permissions(&plan.program, std::fs::Permissions::from_mode(0o700))
            .expect("executable fixture");
        plan.command_budget.lock().expect("budget").commands = 4;
        for query in QUERIES {
            assert!(
                matches!(plan.inspect_root_query(query).await, Err(DiscoveryFailure::Unsupported(q)) if q == query)
            );
        }
        let error = plan
            .inspect_root_query(RootQuery::AttrSystem)
            .await
            .expect_err("budget exhausted");
        assert!(matches!(error, DiscoveryFailure::Refused(_)));
        assert!(
            error
                .refuse()
                .to_string()
                .contains("cumulative command/output budget")
        );
        assert_eq!(
            std::fs::read_to_string(root.path().join("queries")).expect("query log"),
            "GIT_ATTR_SYSTEM\nGIT_ATTR_GLOBAL\nGIT_CONFIG_SYSTEM\nGIT_CONFIG_GLOBAL\n"
        );
    }
}

// Exercise the proposed handoff without enabling fallback or issuing a writer proof.
#[cfg(test)]
#[path = "legacy_review.rs"]
mod legacy_review;
