# TOOL-008: Tree-sitter Parser On-Demand Loading

**Status**: Planned
**Priority**: P3 (Medium-term)
**Source**: Binary size analysis 2026-06-20
**Depends on**: CODE-001, CODE-002 (tree-sitter infrastructure); TOOL-007 (tool set audit)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Released |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | Withdraw only the Phase 2 size ceiling for the standalone CLI |
| Claimed At | 2026-12-30 |
| Source Issue | None |
| Governance Claim PR | #1624 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer requested withdrawal of this ceiling. [#1624](https://github.com/wjhuang88/talos/pull/1624) records the checks, independent Agent review and separate merge decision. |
| Implementation PR | #1628 |
| Last Updated | 2026-12-31 |
| Handoff / Release Condition | [#1628](https://github.com/wjhuang88/talos/pull/1628) releases the size review on merge. Claim remaining feature and test work separately. |

## CLI size decision

At the maintainer’s request, TOOL-008 drops the 35 MB limit for the default
`talos-cli` release executable. TOOL-008 has no replacement size limit.
The [original six criteria](https://github.com/wjhuang88/talos/blob/d7895c1e35dcec6c7a5b7dea924fb09ca6c3e5dc/docs/backlog/active/TOOL-008-tree-sitter-on-demand.md#acceptance-criteria-phase-2)
remain available for interpreting the [I439 results](../../iterations/I439-language-distribution-footprint.md#c-hosts-and-tool-008).
Those builds exceeded the former limit even with zero native grammars.

Keep comparing like-for-like executable and package sizes under
[ADR-172](../../decisions/172-language-distribution-footprint.md#cli-size-amendment).
The [remaining five criteria](#acceptance-criteria-phase-2) stay with this
story. The common eight still require explicit selection. The two tool
test commands still need the feature coverage described in I439.
Any change to the current standalone defaults needs a separate decision.

The [distribution matrix](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md)
describes current options. The figures in the original plan below
are historical estimates, with no effect on acceptance.

## 2026-09-09 Current Ownership Split

The [September plan](https://github.com/wjhuang88/talos/blob/d7895c1e35dcec6c7a5b7dea924fb09ca6c3e5dc/docs/backlog/active/TOOL-008-tree-sitter-on-demand.md#2026-09-09-current-ownership-split)
assigned feature selection and the former size target to TOOL-008.
[LANG-004](LANG-004-language-provider-composition-migration-closure.md#migration-decision)
has since delivered routing, installation and retirement of the default
grammars. The runtime work stays separate.

[CAP-001](CAP-001-progressive-capability-provider-architecture.md) owns the architecture:
[TEXT-001](TEXT-001-ui-neutral-text-semantics.md) owns text semantics,
[LANG-001](LANG-001-language-provider-contract-migration.md) owns the shared Provider contract,
[LANG-002](LANG-002-rust-language-provider-vertical-slice.md) owns the first real Rust WASM slice,
and [LANG-003](LANG-003-language-provider-migration-default-distribution.md) owns expansion/defaults.
Those owners supersede Phase 3 as an execution entrypoint; none is activated here.

I246 centralized Arborium behind `crates/talos-text/`. Parser declarations
are in `crates/talos-text/Cargo.toml`. Continue to measure a new baseline
for changes to native defaults under [ADR-172](../../decisions/172-language-distribution-footprint.md).
ADR-072 and the I253 migration audit govern new architecture work.

## Problem

Talos embeds 23 tree-sitter language parsers (via arborium) as compile-time static
constants. Each parser's compiled grammar is a large data structure (1-9 MB per language),
contributing ~40 MB to the binary:

| Parser | Size |
|---|---|
| SQL | 9.3 MB |
| Kotlin | 5.3 MB |
| C++ | 5.2 MB |
| C# | 4.9 MB |
| Swift | 3.3 MB |
| Ruby | 2.1 MB |
| Rust, TypeScript, Bash, PHP, etc. | 1-2 MB each |
| 13 smaller parsers | <1 MB each |

The binary (64 MB release) spends ~60% of its size on parsers the user may never
use in a given session. A session working on a Rust project doesn't need the Kotlin,
SQL, or Swift parsers.

## Scope

Replace compile-time embedding of tree-sitter parsers with on-demand loading:

### Phase 1: Lazy static loading

- Keep parsers embedded but gate them behind `LazyLock` so they only
  materialize when first used.
- **Benefit**: zero code change to consumers; parsers still embedded but
  not all loaded at startup.
- **Binary size**: unchanged (parsers still in binary), but RSS/memory
  footprint reduced.

### Phase 2: Feature-gated parser selection

- Gate each language parser behind a Cargo feature flag.
- Default: only include the top 5-8 most common languages (Rust, Python,
  TypeScript, Go, C, C++, JavaScript, Bash).
- `--all-languages` feature flag for full set.
- **Binary size**: 64 MB → ~25-30 MB (default), ~40 MB (--all-languages).

### Phase 3: Runtime parser loading (long-term)

- Compile parsers to WASM modules using `tree-sitter` WASM compilation target.
- Load via PLUGIN-001 WASM runtime infrastructure (sandbox, lifecycle, security).
- Download and cache via DIST-001 optional asset distribution.
- **Binary size**: 64 MB → ~20-25 MB (core binary only, parsers as WASM modules).

> **2026-06-30 note.** ADR-027/028/029/030 unblocked plugin architecture decisions. Phase 3 is no
> longer blocked on missing architecture decisions, but it still depends on PLUGIN-001's local WASM
> runtime adapter existing and passing its dependency/security review before parser modules can be
> loaded at runtime.

## Non-Goals

- Do not remove tree-sitter as the code analysis engine.
- Do not change the `AgentTool` API for symbol tools.
- Do not add network dependencies at startup (Phase 2 is a compile-time fix).
- Phase 3 is gated on DIST-001 and a security review.

## Acceptance Criteria (Phase 2)

The [size decision](#cli-size-decision) removed the third original criterion.
These are the five remaining acceptance criteria.

- [ ] Each language parser is gated behind a Cargo feature flag
      (`lang-rust`, `lang-python`, etc.).
- [ ] Default feature set includes only commonly-used languages
      (Rust, Python, TypeScript, Go, C, C++, JavaScript, Bash).
- [ ] `cargo test -p talos-tools` (symbol tools) pass with default features.
- [ ] `cargo test -p talos-tools --all-features` pass with full parser set.
- [ ] TUI syntax highlighting degrades gracefully to plain code blocks
      when a language parser is unavailable.

## Relationship To Other Requirements

| Requirement | Relationship |
|---|---|
| CODE-001 | Tree-sitter research: parser loading architecture |
| CODE-002 | Symbol tools: must work with feature-gated parsers |
| DIST-001 | Phase 3 requires optional asset distribution |
| PLUGIN-001 | Phase 3 reuses WASM runtime for parser module loading |
| TOOL-007 | Tool set audit: code intelligence tool relevance |

## Required Reads

- `crates/talos-tools/Cargo.toml` — arborium feature flags
- `crates/talos-tools/src/symbol.rs` — parser usage
- `crates/talos-tui/src/highlight.rs` — TUI syntax highlighting
- `docs/decisions/020-tree-sitter-code-analysis.md`
