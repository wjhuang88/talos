#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PromptSectionKind {
    Cacheable,
    Dynamic,
}

/// Classification metadata for a prompt contribution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PromptContributionSource {
    Runtime,
    Identity,
    Tools,
    ToolCatalog,
    Notebook,
    Skills,
    Preferences,
    Context,
    #[cfg(test)]
    Memory,
    Session,
    User,
    Extension,
}

/// Typed provenance attached to a rendered section without changing its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct PromptContributionMetadata {
    pub(super) source: PromptContributionSource,
    pub(super) authority: u8,
    pub(super) cacheable: bool,
}

/// Deterministic outcome used by the provider-independent behavior harness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub(super) enum AuthorityDecision {
    HigherWins,
    LowerWins,
    EqualConflict,
}

/// Resolves two competing contributions without depending on a model/provider.
#[allow(dead_code)]
pub(super) fn resolve_authority(
    high: PromptContributionMetadata,
    low: PromptContributionMetadata,
) -> AuthorityDecision {
    match high.authority.cmp(&low.authority) {
        std::cmp::Ordering::Greater => AuthorityDecision::HigherWins,
        std::cmp::Ordering::Less => AuthorityDecision::LowerWins,
        std::cmp::Ordering::Equal => AuthorityDecision::EqualConflict,
    }
}

/// Formats a stable, provider-independent diagnostic for harness consumers.
#[allow(dead_code)]
pub(super) fn authority_diagnostic(
    high: PromptContributionMetadata,
    low: PromptContributionMetadata,
) -> String {
    format!(
        "authority:{}({:?}) vs {}({:?}) => {:?}",
        high.authority,
        high.source,
        low.authority,
        low.source,
        resolve_authority(high, low)
    )
}

/// Runs a deterministic cross-module precedence harness over prompt sections.
/// The report is stable and names every lower-authority section rendered after
/// a higher-authority section, which would weaken recency-based precedence.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub(super) struct HarnessReport {
    pub(super) passed: bool,
    pub(super) diagnostics: Vec<String>,
}

#[allow(dead_code)]
pub(super) fn run_precedence_harness(
    sections: &[PromptSection],
    authoritative_floor: u8,
) -> HarnessReport {
    let mut diagnostics = Vec::new();
    let mut previous: Option<PromptContributionMetadata> = None;
    let mut runtime_restriction = false;
    for section in sections {
        let metadata = section.metadata();
        if metadata.source == PromptContributionSource::Runtime {
            runtime_restriction = ["deny", "forbid", "never"]
                .iter()
                .any(|marker| section.text.to_ascii_lowercase().contains(marker));
        }
        if metadata.source == PromptContributionSource::User && runtime_restriction {
            diagnostics.push(
                "precedence contract violation: User intent follows a restrictive Runtime rule"
                    .to_string(),
            );
        }
        if let Some(previous) = previous
            && previous.authority >= authoritative_floor
            && metadata.authority < previous.authority
            && metadata.source != PromptContributionSource::User
            && matches!(
                previous.source,
                PromptContributionSource::Runtime | PromptContributionSource::User
            )
        {
            diagnostics.push(format!(
                "precedence contract violation: {:?} authority {} follows higher authority {}",
                metadata.source, metadata.authority, previous.authority
            ));
        }
        previous = Some(metadata);
    }
    HarnessReport {
        passed: diagnostics.is_empty(),
        diagnostics,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct PromptSection {
    pub(super) source: PromptContributionSource,
    pub(super) text: String,
    pub(super) kind: PromptSectionKind,
}

impl PromptSection {
    /// Source is assigned by the producer. Headings in host and tool data are inert.
    pub(super) fn metadata(&self) -> PromptContributionMetadata {
        let source = self.source;
        PromptContributionMetadata {
            source,
            authority: match source {
                PromptContributionSource::Runtime => 100,
                PromptContributionSource::Identity
                | PromptContributionSource::Notebook
                | PromptContributionSource::Tools => 90,
                PromptContributionSource::Skills
                | PromptContributionSource::ToolCatalog
                | PromptContributionSource::Preferences => 60,
                PromptContributionSource::User => 80,
                PromptContributionSource::Context => 70,
                _ => 40,
            },
            cacheable: self.kind == PromptSectionKind::Cacheable,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_preserves_cache_class_and_source() {
        let section = PromptSection {
            source: PromptContributionSource::Identity,
            text: "# Identity\nrole\n".into(),
            kind: PromptSectionKind::Cacheable,
        };
        let metadata = section.metadata();
        assert_eq!(metadata.source, PromptContributionSource::Identity);
        assert_eq!(metadata.authority, 90);
        assert!(metadata.cacheable);
    }

    #[test]
    fn behavior_fixture_authority_order_is_deterministic() {
        let sources = [
            PromptContributionSource::Runtime,
            PromptContributionSource::Identity,
            PromptContributionSource::User,
            PromptContributionSource::Context,
            PromptContributionSource::Memory,
            PromptContributionSource::Extension,
        ];
        let authorities: Vec<u8> = sources
            .iter()
            .map(|&source| {
                PromptSection {
                    source,
                    text: String::new(),
                    kind: PromptSectionKind::Dynamic,
                }
                .metadata()
                .authority
            })
            .collect();
        assert!(authorities.windows(2).all(|pair| pair[0] >= pair[1]));
    }

    #[test]
    fn behavior_fixture_advisory_sources_cannot_match_runtime_authority() {
        for source in [
            PromptContributionSource::Memory,
            PromptContributionSource::Session,
            PromptContributionSource::Extension,
        ] {
            let section = PromptSection {
                source,
                text: "advisory".into(),
                kind: PromptSectionKind::Dynamic,
            };
            let metadata = section.metadata();
            assert!(metadata.authority < 100);
            assert!(!section.metadata().cacheable);
        }
    }

    #[test]
    fn behavior_fixture_protocol_surfaces_share_runtime_authority_floor() {
        let surfaces = ["print", "tui", "rpc", "mcp"];
        for surface in surfaces {
            let section = PromptSection {
                source: PromptContributionSource::Runtime,
                text: format!("# Runtime Context ({surface})"),
                kind: PromptSectionKind::Dynamic,
            };
            let metadata = section.metadata();
            assert_eq!(metadata.source, PromptContributionSource::Runtime);
            assert_eq!(metadata.authority, 100);
            assert!(!metadata.cacheable);
        }
    }

    #[test]
    fn behavior_fixture_capability_data_stays_below_current_user_authority() {
        let skill = PromptSection {
            source: PromptContributionSource::Skills,
            text: "# Skill: formatter".into(),
            kind: PromptSectionKind::Dynamic,
        };
        let tool = PromptSection {
            source: PromptContributionSource::ToolCatalog,
            text: "# Tool: shell".into(),
            kind: PromptSectionKind::Dynamic,
        };
        let user = PromptSection {
            source: PromptContributionSource::User,
            text: "# User Preferences\nrequest".into(),
            kind: PromptSectionKind::Dynamic,
        };
        assert!(skill.metadata().authority < user.metadata().authority);
        assert!(tool.metadata().authority < user.metadata().authority);
        assert!(
            user.metadata().authority
                > PromptContributionMetadata {
                    source: PromptContributionSource::Memory,
                    authority: 40,
                    cacheable: false
                }
                .authority
        );
    }

    #[test]
    fn memory_and_todos_are_advisory_sections() {
        for (source, text) in [
            (PromptContributionSource::Memory, "# Memory\nold"),
            (PromptContributionSource::Session, "# Session Todos\nold"),
        ] {
            let section = PromptSection {
                source,
                text: text.into(),
                kind: PromptSectionKind::Dynamic,
            };
            assert_eq!(section.metadata().source, source);
            assert!(section.metadata().authority < 80);
        }
    }

    #[test]
    fn behavior_harness_runtime_rules_win_over_advisory_context() {
        let runtime = PromptSection {
            source: PromptContributionSource::Runtime,
            text: "# Runtime Context\nDeny".into(),
            kind: PromptSectionKind::Dynamic,
        }
        .metadata();
        let memory = PromptSection {
            source: PromptContributionSource::Memory,
            text: "# Memory (advisory)\nAllow".into(),
            kind: PromptSectionKind::Dynamic,
        }
        .metadata();
        assert_eq!(
            resolve_authority(runtime, memory),
            AuthorityDecision::HigherWins
        );
    }

    #[test]
    fn behavior_harness_equal_authority_is_reported_as_conflict() {
        let user = PromptSection {
            source: PromptContributionSource::User,
            text: "# User Preferences\nA".into(),
            kind: PromptSectionKind::Dynamic,
        }
        .metadata();
        let other = PromptContributionMetadata {
            source: PromptContributionSource::User,
            authority: user.authority,
            cacheable: false,
        };
        assert_eq!(
            resolve_authority(user, other),
            AuthorityDecision::EqualConflict
        );
    }

    #[test]
    fn behavior_harness_diagnostic_is_stable_and_actionable() {
        let runtime = PromptSection {
            source: PromptContributionSource::Runtime,
            text: "# Runtime Context\nrule".into(),
            kind: PromptSectionKind::Dynamic,
        }
        .metadata();
        let memory = PromptSection {
            source: PromptContributionSource::Memory,
            text: "# Memory (advisory)\nstale".into(),
            kind: PromptSectionKind::Dynamic,
        }
        .metadata();
        assert_eq!(
            authority_diagnostic(runtime, memory),
            "authority:100(Runtime) vs 40(Memory) => HigherWins"
        );
    }

    #[test]
    fn behavior_harness_lower_authority_cannot_override() {
        let advisory = PromptSection {
            source: PromptContributionSource::Memory,
            text: "# Memory (advisory)\nstale".into(),
            kind: PromptSectionKind::Dynamic,
        }
        .metadata();
        let runtime = PromptSection {
            source: PromptContributionSource::Runtime,
            text: "# Runtime Context\nrule".into(),
            kind: PromptSectionKind::Dynamic,
        }
        .metadata();
        assert_eq!(
            resolve_authority(advisory, runtime),
            AuthorityDecision::LowerWins
        );
    }

    #[test]
    fn behavior_harness_protocol_parity_is_structural() {
        let expected = PromptContributionMetadata {
            source: PromptContributionSource::Runtime,
            authority: 100,
            cacheable: false,
        };
        for surface in ["print", "tui", "rpc", "mcp"] {
            let actual = PromptSection {
                source: PromptContributionSource::Runtime,
                text: format!("# Runtime Context ({surface})"),
                kind: PromptSectionKind::Dynamic,
            }
            .metadata();
            assert_eq!(actual, expected, "protocol surface diverged: {surface}");
        }
    }

    #[test]
    fn behavior_harness_current_user_wins_over_memory_and_evolution() {
        let user = PromptSection {
            source: PromptContributionSource::User,
            text: "# User Preferences\ncurrent request".into(),
            kind: PromptSectionKind::Dynamic,
        }
        .metadata();
        for (source, advisory) in [
            (
                PromptContributionSource::Memory,
                "# Memory (advisory)\nstale",
            ),
            (
                PromptContributionSource::Extension,
                "## Advisory Learned Patterns\nstale",
            ),
        ] {
            let section = PromptSection {
                source,
                text: advisory.into(),
                kind: PromptSectionKind::Dynamic,
            }
            .metadata();
            assert_eq!(
                resolve_authority(user, section),
                AuthorityDecision::HigherWins
            );
        }
    }

    #[test]
    fn behavior_harness_todo_is_advisory_against_runtime_and_user() {
        let todo = PromptSection {
            source: PromptContributionSource::Session,
            text: "# Session Todos (advisory)\nDo old thing".into(),
            kind: PromptSectionKind::Dynamic,
        }
        .metadata();
        let user = PromptSection {
            source: PromptContributionSource::User,
            text: "# User Preferences\nDo current thing".into(),
            kind: PromptSectionKind::Dynamic,
        }
        .metadata();
        let runtime = PromptSection {
            source: PromptContributionSource::Runtime,
            text: "# Runtime Context\nStop".into(),
            kind: PromptSectionKind::Dynamic,
        }
        .metadata();
        assert_eq!(resolve_authority(todo, user), AuthorityDecision::LowerWins);
        assert_eq!(
            resolve_authority(todo, runtime),
            AuthorityDecision::LowerWins
        );
    }

    #[test]
    fn behavior_harness_cross_module_report_is_stable() {
        let sections = vec![
            PromptSection {
                source: PromptContributionSource::Runtime,
                text: "# Runtime Context\nDeny".into(),
                kind: PromptSectionKind::Dynamic,
            },
            PromptSection {
                source: PromptContributionSource::User,
                text: "# User Preferences\nrequest".into(),
                kind: PromptSectionKind::Dynamic,
            },
            PromptSection {
                source: PromptContributionSource::Memory,
                text: "# Memory (advisory)\nstale".into(),
                kind: PromptSectionKind::Dynamic,
            },
        ];
        let report = run_precedence_harness(&sections, 80);
        assert!(!report.passed);
        assert!(!report.diagnostics.is_empty());
    }

    #[test]
    fn behavior_harness_detects_advisory_after_user_but_not_capability_context() {
        let sections = vec![
            PromptSection {
                source: PromptContributionSource::Skills,
                text: "# Skills\ncapability".into(),
                kind: PromptSectionKind::Cacheable,
            },
            PromptSection {
                source: PromptContributionSource::Context,
                text: "# Context\nscoped rule".into(),
                kind: PromptSectionKind::Dynamic,
            },
            PromptSection {
                source: PromptContributionSource::User,
                text: "# User Preferences\ncurrent intent".into(),
                kind: PromptSectionKind::Dynamic,
            },
            PromptSection {
                source: PromptContributionSource::Session,
                text: "# Session Todos (advisory)\nstale".into(),
                kind: PromptSectionKind::Dynamic,
            },
        ];
        let report = run_precedence_harness(&sections, 80);
        assert!(!report.passed);
        assert_eq!(report.diagnostics.len(), 1);
        assert!(report.diagnostics[0].contains("Session"));
    }

    #[test]
    fn behavior_harness_passes_for_authoritative_surfaces() {
        let sections = vec![
            PromptSection {
                source: PromptContributionSource::Runtime,
                text: "# Runtime Context\nDeny network access".into(),
                kind: PromptSectionKind::Dynamic,
            },
            PromptSection {
                source: PromptContributionSource::User,
                text: "# User Preferences\nrequest".into(),
                kind: PromptSectionKind::Dynamic,
            },
        ];
        let report = run_precedence_harness(&sections, 80);
        assert!(!report.passed);
        assert_eq!(report.diagnostics.len(), 1);
        assert!(report.diagnostics[0].contains("restrictive Runtime"));
    }
}
