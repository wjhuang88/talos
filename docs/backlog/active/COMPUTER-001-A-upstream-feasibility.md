# COMPUTER-001-A: Desktop backend feasibility

Status: Complete

Completion Commit: ea71333693af996e6d38130b91c34003fd5a2a25

**Type**: Spike (documentary research)
**Parent Epic**: [COMPUTER-001](COMPUTER-001-managed-computer-use.md) / #1192
**Related**: [PLUGIN-002](PLUGIN-002-official-bundle-delivery.md) / #1189

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | Documentary backend feasibility and controlled PoC plan only |
| Claimed At | 2026-12-08 |
| Source Issue | #1192 |
| Governance Claim PR | #1210 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested design and delivery of #1192; effective on target-branch merge. |
| Implementation PR | #1211 (merged) |
| Last Updated | 2026-12-08 |
| Handoff / Release Condition | Deliver I355 research and controlled-device validation plan; hand off B–G decisions after independent review |


## Identity / Goal / Value

Maintainers need source-backed evidence to decide whether an optional native computer backend can be delivered without violating Rust-first, platform trust, permission or distribution boundaries. Establish a falsifiable comparison before freezing public protocol. No #1189 implementation prerequisite.

## Scope

- Inspect upstream Cua Driver and computer-use-linux at immutable revisions, map platform/session operations and exact dependency/runtime/privilege requirements; compare alternative native approaches only where needed.
- Record license, redistribution/signing/TCC, Windows UIA/UIPI, X11/Wayland/compositor constraints and what target binding/cancellation actually means; distinguish documentary claims from measured evidence.
- Design a controlled native PoC with owned test desktops, explicit approval, no secrets or production data, teardown and negative tests. A PoC execution, dependency addition or real native dispatch requires a separately approved bounded scope and applicable security gate.
- Produce a proposal with recommended candidates, rejected alternatives, evidence URLs/revisions, unresolved blockers and acceptance matrix for B–G. No new protocol or implementation accepted through this Spike.

## Exclusions

No production code, dependency adoption, plugin publishing, arbitrary runtime exceptions, real desktop access, process supervisor changes or default tool exposure. Do not duplicate HOST-TRUST-001, #1033 or WEB-007; use existing findings and record distinct desktop requirements.

## Dependencies / Decision Links And Constraints

Parent and #1189 design constraints; ADR-027/072/073/086; AGENTS.md hard constraints (Rust-first, no unsafe without ADR, security and public API review). No accepted native helper ADR or upstream platform support claim is implied. Unknown capability, license or privilege assumptions remain blocking for implementation.

## Uncertainty And Validation Path

Read immutable upstream source and licensing evidence. Each Windows/macOS/Linux row records candidate revision, OS/session, available operation, target binding, OS permissions, cancellation/cleanup, source reference, evidence type, unknowns and proposed test. Mark unsupported or unverified explicitly; source analysis is not a native test. Record reproducible commands and expected outcomes for separately scoped PoC.

## State/Status Owners

This child owns only research; parent tracks residuals and downstream Story selection. I355 selects this research slice. Update owner before derived indexes; create/reconcile child Issue at activation if needed. Any real-device acceptance remains in E/F/G; generic carrier in PLUGIN-002.

## User-Facing Documentation

No product behavior change. Publish source-grounded proposal and proposed supported-platform/permission matrix as research, not user-facing support promise.

## Required Reads

- `AGENTS.md`; `docs/sop/REQUIREMENT-INTAKE.md`; `docs/sop/AGENT-COLLABORATION.md`; `docs/sop/START-ITERATION.md`; `docs/sop/DOC-CHECK.md`.
- [COMPUTER-001](COMPUTER-001-managed-computer-use.md); [PLUGIN-002](PLUGIN-002-official-bundle-delivery.md); [WEB-007-F](WEB-007-F-frame-aware-contract.md); [HOST-TRUST-001](HOST-TRUST-001-external-native-program-trust.md).
- Upstream candidate source: https://github.com/trycua/cua/tree/main/libs/cua-driver ; https://github.com/agent-sh/computer-use-linux (pin exact revisions).

## Acceptance For Technical/Governance Work

- [x] Research proposal identifies immutable upstream revisions, license/redistribution findings and platform/security/dependency matrix with source links.
- [x] Controlled PoC plan covers observe, authorized input, denial, revocation, stale target/focus, Unicode/DPI, cleanup and unsupported environments; no fabricated native evidence.
- [x] Review distinguishes admitted assumptions and unresolved blockers, explicitly hands off B–G decisions and #1189 dependencies.
- [x] Both governance validators, applicable exact-head CI and independent documentary review pass; owner-first completion cites an already-existing evidence commit.

Evidence: [reviewed research proposal](../../proposals/I355-desktop-backend-feasibility.md), #1211 at 38d62d21, independent documentary approval and applicable checks passed. Native acceptance remains with E/F/G.
