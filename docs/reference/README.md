# Reference

## Purpose

Stable technical facts about the project. Not procedures or status — those live in `sop/` and
`iterations/` respectively.

## Contents

| Document | Content |
|----------|---------|
| `ARCHITECTURE.md` | System design, crate structure, data flow, core traits |
| [LANGUAGE-DOWNLOAD.md](LANGUAGE-DOWNLOAD.md) | Preview, approve and retrieve one signed Rust or Python package over HTTPS |
| [OFFLINE-BUNDLES.md](OFFLINE-BUNDLES.md) | Signed offline language Bundle verification, approval, installation and recovery |
| `REFERENCE-PROJECTS.md` | Analysis of projects that influenced Talos design |
| `CRATE-PUBLICATION-MATRIX.md` | crates.io publish readiness, dry-run evidence, install gate |
| `RUNTIME-SDK-CONTRACT.md` | talos-runtime pre-1.0 embedding support boundary and caveats |
| `PROVIDER-TERMINAL-OUTCOMES.md` | Explicit completion, truncation, provider terminal errors, and retained diagnostic behavior |
| `SQLITE-CONSUMER-INVENTORY.md` | ADR-008 exact allowlist, schemas/migrations, failure evidence, and validator operation |
| `SQLITE-CONSUMER-POLICY.json` | ADR-008 normative machine-readable SQLite consumer allowlist and classification policy |
| `TUI-NATIVE-SELECTION-MATRIX.md` | I184 baseline causal observations and TUI-046-B exact-head terminal acceptance schema |
| `DOCS-SYNC-CHECKLIST.md` | Surfaces that must stay in sync when behavior/install/tools change |
| `WINDOWS-VALIDATION-2026-11-17-I324.md` | #919 exact-candidate native Windows results, failure classification and remaining acceptance |
| `WINDOWS-VALIDATION-2026-11-21-I324.md` | #928 native query matrix, Windows fixture cleanup repair and optional Rust results |
| `RELEASE-NOTES-DRAFT-2026-07-02.md` | Draft post-v0.2.0 release notes and known gaps |
| `I090-I093-HIGH-RISK-CLOSEOUT-2026-07-04.md` | Closeout and residual owner matrix for the direct senior-agent high-risk execution track |
| `PERMISSION-EXPERIENCE-REFERENCE-STUDY-2026-07-05.md` | Permission UX reference comparison and Talos permission taxonomy for PERM-003 |
| `REL-002-READINESS-REPORT-2026-07-02.md` | v1 self-bootstrap readiness report and residual owner list |
| `REL-002-READINESS-REPORT-2026-07-04.md` | Updated REL-002 readiness report for I093 runtime/governance/architecture audit |
| `SELF-BOOTSTRAP-EVIDENCE-TEMPLATE.md` | Template for Talos-on-Talos rehearsal evidence records |
| `config.reference.toml` | Full configuration schema with examples for all providers |

## Rules

- Reference docs describe what IS, not what SHOULD BE.
- Update when architecture changes, not when work is planned.
- Procedures belong in `docs/sop/`.
- Moving status belongs in `docs/iterations/` or `docs/backlog/`.
