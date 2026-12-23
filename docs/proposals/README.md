# Proposals

## Purpose

Capture ideas and directions that are not yet ready for implementation. Proposals are NOT tasks —
Agents must not start coding from a proposal without going through requirement intake.

## Naming Convention

```
docs/proposals/
├── README.md           (this file)
├── <slug>.md           (proposal document)
└── ...
```

## Template

```markdown
# [Proposal Title]

## Problem
[What problem does this solve?]

## Proposed Approach
[High-level description]

## Alternatives Considered
[What else could work?]

## Open Questions
[What needs validation before this becomes a story?]

## Dependencies
[What must exist first?]
```

## Rules

- Proposals are explicitly NOT committed work.
- To move a proposal to implementation, follow `docs/sop/REQUIREMENT-INTAKE.md`.
- Update the proposal status when it becomes a backlog story.

## Current Proposals

- [Search provider boundary](search-provider-boundary.md) — I405 offline proposal under #1392. Live delegation remains blocked.

- [ADR-089 amendment: gix-native Git preflight](adr-089-gix-native-preflight-amendment.md) —
  **Proposed / not accepted**: replace fixed Git CLI preflight commands with authorized gix-native analysis; security decision required before I324 code.
- [gix Preflight / System Git Compatibility](gix-preflight-system-git-compatibility.md) —
  updated 2026-11-12 to gix-native, no Git CLI preflight or hardcoded Git version/installation exceptions; #919/I324 claim proposed, no implementation activation.
- [I300 Native Pull Command Authorization](i300-native-pull-command-authorization.md) — accepted Bash-granularity command approval; implementation and activation tracked by I300 / ADR-089.
- [Autonomous Validation Loop](autonomous-validation-loop.md) — proposed Phase 1/2/3 boundary for
  self-bootstrap validation planning, evidence, and no-hidden-pass rules.
- [Built-in Workspace Search Tools](builtin-workspace-search-tools.md) — detailed design for
  I012 `find_files` / `grep` tools and fff-inspired ranking/indexing follow-ups.
- [Intent-Driven Project Management](intent-driven-project-management.md) — proposal for integrating
  natural-language project-management intent recognition with GOV-003 typed governance execution.
- [Provider Plugin Architecture](provider-plugin-architecture.md) — long-term provider config
  and plugin direction behind I011-S2.
- [Reasoning / Thinking Field](reasoning-thinking-field.md) — provider-specific reasoning field
  handling.
- [Session Context Contamination](session-context-contamination.md) — context contamination
  investigation and mitigation direction.
- [Standard Agent Protocol Support](standard-agent-protocol-support.md) — medium-term
  compatibility direction for common Agent protocol/config conventions such as shared `~/.agent`
  configuration.
- [TUI Stream Markdown Rendering](tui-stream-markdown-rendering.md) — single-line and block
  Markdown recognition/rendering direction for the inline TUI stream renderer.
- [Tree-sitter Code Analysis](tree-sitter-code-analysis.md) — research proposal for adding
  parser-backed code analysis after dependency and ADR review.
- [Talos Crate Distribution Architecture](talos-crate-distribution-architecture.md) — proposal for
  making Talos-owned capabilities independently publishable as crates while keeping
  `talos-runtime` as the SDK facade.
- [Talos Desktop](talos-desktop.md) — refined entry for the future GPUI Desktop product; points to
  the goal-oriented workspace baseline and keeps implementation gated behind a separate
  prerequisite PR plus normal requirement intake/ADR/governance.
- [Talos Desktop Goal-Oriented Workspace](talos-desktop-goal-oriented-workspace.md) — consolidated
  design baseline for Mission/Work Graph interaction, Todo evolution, independent Goal/Mission
  evaluation, artifact review, Delivery, visual direction, and initial bilingual Desktop
  internationalization requirements.
- [Multi-Agent Architecture](multi-agent-architecture.md) — proposal sourced from GitHub issue #30
  for bounded orchestrator/worker agents under ADR-006 and permission constraints.
- [Unified Event Stream](unified-event-stream.md) — event stream proposal retained as reference.
- [Remote Session Protocol](remote-session-protocol.md) — far-future research proposal for remote
  session query and command protocol (mobile app, web dashboard, cross-device continuity).
- [WASM Runtime Plugin Protocol](wasm-runtime-plugin-protocol.md) — long-term protocol-first
  design for WASM plugins that can provide tools, commands, hooks, filters, and future capabilities.
- [Plugin Encapsulation Format](plugin-encapsulation-format.md) — historical baseline accepted
  through ADR-027/028/029/030; package terminology is superseded by ADR-072. Bundle is distribution,
  Plugin is executable. Native dynamic libraries remain rejected; this proposal grants no new
  implementation authority.
- [Optional Runtime Asset Distribution](optional-runtime-asset-distribution.md) — ADR-ready policy
  for optional model weights, WASM plugin packages, and resource packs with explicit consent,
  checksums/signatures, cache layout, offline/mirror behavior, and graceful fallback.
- [Model-Private Snapshot-Anchored File Edits](model-private-snapshot-anchored-file-edits.md) —
  **implemented by I134**: compact two-hex line anchors backed by Runtime-memory full revisions,
  with snapshot mechanics excluded from TUI/hooks/history/TLOG by ADR-045 projections.
