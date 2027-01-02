# Talos — Agent Coding Guide

> Next-generation agent runtime in Rust. Safety-first, minimal core, maximum extensibility.

## Project Overview

Talos is a Rust-based agent runtime, starting as a CLI tool and evolving into a full agent runtime
platform.

**Language**: Rust (stable, edition 2024)
**Workspace**: Cargo workspace with crates under `crates/`; `Cargo.toml` is the source of truth for membership.
**Architecture**: See `docs/reference/ARCHITECTURE.md`

## Hard Constraints

These are immutable facts that every change must respect:

1. **Rust first.** No arbitrary C/C++ bindings, Python FFI, or Node.js runtime. Approved exceptions are limited to ADR-recorded system/runtime dependencies: OS ABI access via `libc` (ADR-007), bundled SQLite for local storage via `rusqlite/bundled` (ADR-008), tree-sitter for code analysis via `arborium` (ADR-020), and reviewed GPUI-internal native integration isolated to Desktop (ADR-059). The Desktop exception does not authorize native dependencies in shared runtime crates or new Talos-authored unsafe code.
2. **No `unsafe` without ADR.** Any use of `unsafe` requires a decision record in `docs/decisions/`.
3. **No secrets in build, source, or distribution.** Hardcoded credentials must never be
   committed, baked into the binary, or shipped in default/sample config files. The user's
   local `~/.talos/config.toml` is their own file — they may put an `api_key` (or any
   other credential) there for their own use. `api_key` is persisted normally (not
   `skip_serializing`) so it survives load+save round-trips; display surfaces (CLI
   `config list`/`get`, `Debug` impls) mask it as `***`. See ADR-023 for the full
   boundary. Config also supports `${ENV_VAR}` substitution for users who prefer
   env-var-based credentials.
4. **All write-capable tools gated by permissions.** No tool can modify files without going through the permission pipeline.
5. **Sandbox code requires security review.** All changes to `talos-sandbox`, `talos-permission`, or process-hardening code must be reviewed against escape vectors.
6. **Crate public APIs are semver-bound.** Breaking changes require a decision record and a migration plan.
7. **No speculative features.** Only implement what the current iteration scope defines. Record ideas in `docs/proposals/`.
8. **Tests must pass before merge.** `cargo test --workspace` must exit 0. No `#[ignore]` without a tracking issue.
9. **External dependencies must not crash the process.** Any call into a dependency that involves native/C code (tree-sitter, SQLite, `libc`, process spawning) or that may panic must be wrapped so failures degrade gracefully to a safe fallback, never a silent process exit. `catch_unwind`, timeout guards, and error propagation are mandatory at the integration boundary.
10. **Build and release validation is standardized.** Agents must use the repository-pinned toolchain
    from `rust-toolchain.toml`, keep `Cargo.lock` tracked, and use `--locked` for workspace checks,
    tests, and release builds. Before creating or pushing a release tag, run
    `./scripts/release_preflight.sh vX.Y.Z`; do not substitute an ad-hoc command set. A failed tag
    is immutable: fix the source and publish a new patch tag instead of moving or force-pushing it.

11. **Allocator neutrality and ownership.** Reusable library crates (including Core, SDK and
    provider interfaces) must not declare or force a global allocator, including through
    dependency features. The final executable or embedding host owns that choice. Independently
    linked modules may use different allocators; memory must be released through its originating
    allocation domain or an explicitly compatible allocation/deallocation contract, including
    layout and alignment. FFI and native plugin boundaries must use caller-owned buffers,
    opaque handles with owner-provided release functions, or explicit allocator contracts;
    never transfer Rust-owned String, Vec or Box through an unstable native ABI. Process and
    Wasm boundaries use their defined transport/guest-memory protocols. Allocator changes must
    preserve upstream and downstream compatibility and be validated for affected platforms,
    ownership, error paths and module lifetime. Native dependencies, symbol interposition and
    unsafe code remain subject to existing ADR and review requirements.

## Coding Behavior

### Accuracy Over Approval

- Accuracy beats approval. Do not flatter, praise an idea, or agree merely to satisfy the user.
- If a premise, plan, or change has a material flaw, lead with the counterargument and evidence.
- Do not fabricate facts, citations, standards, laws, APIs, release status, benchmark results, or
  named-entity claims.
- If you do not know, say "I don't know." first, then give the shortest verification path.
- For architecture, security, permissions, legal/medical/financial meaning, release status, or
  named external dependencies, make the claim basis clear: known fact, computed result, inference,
  common field knowledge, symbolic frame, or guess.
- Keep guesses visibly tentative and low-confidence. Mark any translation from symbolic frames,
  analogies, typologies, or metaphors into real-world claims.
- Watch for anti-sycophancy red flags: one elegant explanation fitting everything, agreement after
  pushback without new evidence, over-specific weak-evidence claims, and post-hoc reasoning.
  When they appear, cut unsupported specifics, mark uncertainty, or say you do not know.
- If you held a position for consistency rather than evidence, revise openly and state what changed.
- **Implementation claims require implementation.** Comments, TODOs, design notes, explanations,
  fallback promises and future plans do not implement a requirement. Anything not implemented now
  remains unimplemented; report partial coverage and unavailable behavior explicitly. Do not mark
  it delivered or close acceptance through wording. Complete the accepted scope, or obtain an
  explicit scope decision and track the remaining work honestly.

### Think Before Coding

- State assumptions explicitly before implementing. If uncertain, ask.
- If multiple interpretations exist, present them. Do not pick silently.
- If a simpler approach exists, say so. Push back when warranted.
- Classify constraints: Hard (immutable), Soft (negotiable), Assumption (unvalidated).
- **Research before compounding uncertainty.** When repeated attempts fail, platform behavior is
  unclear, or a design grows disproportionately complex, search upstream documentation, source,
  issues and comparable implementations before adding more custom machinery. Prefer primary
  sources; record relevant links, versions, applicable constraints and why the approach fits.
  A similar issue is a lead, not proof of the same cause. Validate borrowed ideas with a minimal
  reproduction or focused test, respect licensing, and never include secrets in search queries.

### Simplicity First

- No features beyond what was asked.
- No abstractions for single-use code.
- No "flexibility" that wasn't requested.
- If you write 200 lines and it could be 50, rewrite it.

### Surgical Changes

- Don't refactor things that aren't broken.
- Match existing style, even if you'd do it differently.
- Clean up only what your own changes orphan.
- Every changed line should trace to a requirement.

### Goal-Driven Execution

- Define verifiable success criteria before starting.
- For multi-step tasks, state the plan with verification checkpoints; loop until verified.
- Treat committed `Planned` iterations as published baselines. Preserve objectives, dependencies,
  exclusions, acceptance, validation, and docs targets; append execution facts instead of replacing
  the plan.
- Before selecting or activating iteration work, inventory every Active, Review, Planned, and
  Blocked iteration and record its disposition. A different objective or acceptance target uses a
  new iteration ID, even when it continues the same product area.
- Every iteration must name a runnable, testable deliverable and affected user-facing
  documentation. Infrastructure-only exceptions must be explicit and cannot claim user behavior.
- For governed work after collaboration-workflow adoption, verify an effective target-branch
  Collaboration Claim before creating the implementation branch. Pre-adoption work, bounded
  maintenance, reviewer follow-ups, and emergency overrides follow the explicit rules in
  `docs/sop/AGENT-COLLABORATION.md`.
- Use local convergence as the normal implementation loop: complete design, code, tests,
  documentation, owner synchronization, and staged-diff review locally before pushing a stable
  stage candidate. GitHub CI and review validate stages; they are not an edit-by-edit loop.
- Apply remote gates by Work Slice. Exact-head CI and authorization-specific review remain mandatory
  for relevant code, permission, sandbox, security, API, release, and evidence changes. In Talos
  CI, remote Issue-owner reconciliation must pass before project governance and claim validation.
  A failed prerequisite blocks dependent tests on both full and reduced routes. Keep unrelated
  repairs in a separate governance batch. After repair, verify the required checks on the
  candidate and treat skipped tests as unexecuted. See ADR-071 and `docs/sop/TESTING.md`.
- Keep ordinary regressions in the normal suite. Before adding a separate mainline CI command,
  including one inside a helper, name the assertion the suite cannot prove. Register its owner,
  measured cost, isolation reason and review trigger in `docs/reference/ci-checks.tsv`. Temporary
  acceptance needs a UTC expiry and an exit condition. At closeout record the disposition and
  evidence. Keep the work in Review if either is missing.
- Before consolidating native checks, compare executed names, counts, features, required output,
  isolation and time limits. Exercise missing and failing cases. Keep uncertain coverage running.
  Compare equivalent cold and exact-hit runs, including total runner time and failed attempts.
- A governance-only PR may establish claim and activation atomically. Both remain ineffective until
  that record reaches the target branch; implementation still starts from that merge or later.
- After a submitted candidate changes substantively, batch corrections locally and obtain fresh
  exact-head CI/review for the next stable candidate. Metadata-only remote actions that do not move
  the head do not invalidate evidence.
- **Completion evidence is mandatory.** An iteration, backlog Story, or long-task phase may be
  marked `Complete` only in its owner document and only with a `Completion Commit:` field naming
  one or more already-existing implementation commit SHA(s). A commit that merely changes status
  cannot serve as its own evidence. Without a verifiable SHA, use `Review`, `Partial`, or
  `Blocked`; the Board must mirror, never substitute for, owner evidence.

### Dependency Discipline

- Prefer self-contained capabilities over host environment assumptions. Default to Rust-native or
  library-backed implementations when available.
- Host utilities (`git`, `find`, `grep`, shell features, platform tools) are compatibility
  fallbacks, temporary bridges, or explicit escape hatches only. Record rationale,
  unavailable-host behavior, and replacement trigger.
- If a primary implementation depends on host capabilities, record the Soft constraint tradeoff in
  the relevant ADR, backlog story, or iteration note before coding.

## Rust-Specific Rules

- **Windows cross-checks:** Before selecting a Windows target on macOS/Linux, read
  `docs/sop/LOCAL-DEV.md` and use `cargo xwin` with `x86_64-pc-windows-msvc` and
  `--locked`. Do not substitute GNU/MinGW or report missing MinGW as a project
  blocker. Cross-check tests with `--tests` when changing Windows tests; native
  Windows execution remains a separate required gate.

- **Error handling**: Use `thiserror` for library crates, `anyhow` for binary crates only. Never `unwrap()` in library code.
- **Async**: Talos-authored business async uses `tokio`; do not directly introduce `async-std` or `smol`. ADR-059 permits GPUI-internal scheduling and asynchronous primitives only in the isolated Desktop dependency boundary. Use GPUI scheduling for presentation-local work, and `CancellationToken` for Talos business shutdown; UI task disposal does not imply durable business cancellation.
- **Traits**: Prefer `impl Trait` for arguments, `dyn Trait` only when dynamic dispatch is required (tool registry, provider abstraction).
- **Types**: Use `serde` + `schemars` for all config/protocol types. JSON Schema validation on load.
- **Crates**: Each crate has a single responsibility. No circular dependencies. `talos-core` depends on nothing; other crates depend on `talos-core`.
- **Testing**: Unit tests in `#[cfg(test)] mod tests`. Integration tests in `tests/`. Property tests with `proptest` for protocol parsing.
- **Documentation**: All public items must have `///` doc comments. No `#[allow(missing_docs)]` on public APIs.

## Git Rules

1. **Review staged diff** before committing: `git diff --cached`
2. **Conventional commits**: `feat:`, `fix:`, `refactor:`, `docs:`, `test:`, `chore:`
   Format: `type(scope): description (#story-id) [model:<model-name>]`
   Scope = crate name (`core`, `agent`, `cli`, `tui`, `provider`, `session`, `tools`, etc.) or `workspace`.
   `[model:<model-name>]` is required for Agent-authored or Agent-assisted commits.
3. **One logical change per commit.** No mixed concerns.
4. **Never commit secrets.** Check for API keys, tokens, passwords.
5. **Never force-push to main.**
6. **Commit messages reference iteration/story IDs** when applicable: `feat(agent): implement turn loop (#I1-S3)`
7. **Use executable collaboration governance.** For governed work, follow
   `docs/sop/AGENT-COLLABORATION.md`: `Claim Pending` is open-PR metadata only; a proposed atomic
   `Claimed`/`Active` record becomes effective only on the target branch; backfill the actual claim
   PR number, run both governance validators, repeat merge-time CAS checks, and use an allowed
   authorization path. Converge implementation locally before pushing a stable stage candidate.
   Do not apply the normal path retroactively to grandfathered work or use it to block bounded
   maintenance or emergency response outside the SOP's applicability rules.

### Standard Build And Release Flow

All agents follow this sequence for compile, merge, and release work:

1. Read `rust-toolchain.toml` and use the pinned Rust/Clippy toolchain.
2. Run `./scripts/release_preflight.sh` for workspace-level validation. It includes project
   governance and Collaboration Claim validation.
3. Use `--locked` for workspace checks, Clippy, tests, and release builds; do not delete
   `Cargo.lock` to bypass a failure.
4. For a release, synchronize the workspace version and all internal path dependency versions,
   run `./scripts/release_preflight.sh vX.Y.Z`, review `git diff --cached`, commit, then create and
   push an annotated tag. Never reuse a tag whose workflow failed.
5. Record the commit, tag, validation evidence, and any blocked external workflow in the owner
   release task and Board.

## Task Router

| Task Type | Route To |
|-----------|----------|
| "I want to add a new feature" | `docs/sop/REQUIREMENT-INTAKE.md` → `docs/sop/NEW-FEATURE.md` |
| "Claim a GitHub Issue, claim an existing task, coordinate agents, use bounded maintenance, or handle an emergency" | `docs/sop/AGENT-COLLABORATION.md` |
| "Start the next iteration" | `docs/sop/START-ITERATION.md` |
| "How do I implement during an iteration?" | `docs/sop/ITERATION-WORKFLOW.md` |
| "A requirement changed mid-iteration" | `docs/sop/CHANGE-CONTROL.md` |
| "How do I set up local dev?" | `docs/sop/LOCAL-DEV.md` |
| "What's the testing strategy?" | `docs/sop/TESTING.md` |
| "Add, change or retire a CI check" | `docs/sop/TESTING.md` → `docs/reference/ci-workspace-validation.md` → `scripts/validate_ci_checks.py` |
| "Audit or upgrade external dependencies" | `docs/sop/DEPENDENCY-UPGRADE.md` |
| "How do I commit my work?" | `docs/sop/GIT-WORKFLOW.md` |
| "How do I compile or publish a release?" | `docs/sop/RELEASE.md` → `docs/sop/RELEASE-WORKFLOW.md` |
| "Run an unattended / overnight / long-running task" | `docs/sop/LONG-RUNNING-TASK.md` |
| "Where is the architecture documented?" | `docs/reference/ARCHITECTURE.md` |
| "What are the reference projects?" | `docs/reference/REFERENCE-PROJECTS.md` |
| "I have a technical tradeoff to decide" | `docs/decisions/README.md` (then create a new ADR) |
| "I need to fix an architecture/design/security review finding" | `docs/backlog/PRODUCT-BACKLOG.md` → "ARCH: Architecture Review Remediation" (`#ARCH-S1..S4`) |
| "Should we add a global message bus / unified event bus / pub-sub?" | `docs/decisions/006-event-architecture-boundary.md` (decided: no global pub/sub) |
| "Should the splash/logo render inside the viewport / as an overlay?" | `docs/decisions/019-tui-splash-scrollback-boundary.md` (decided: scrollback-only, no viewport overlay) |
| "Where is `unsafe` allowed and why?" | `docs/decisions/007-process-hardening-unsafe.md` |
| "Why is bundled SQLite allowed?" | `docs/decisions/008-sqlite-bundled-storage.md` |
| "What is the inline api_key security boundary?" | `docs/decisions/023-inline-api-key-boundary.md` (persisted in TOML, masked in all display surfaces) |
| "How do I keep docs in sync with code?" | `docs/sop/DOC-CHECK.md` |
| "Governance drift, repair, or skill upgrade" | `docs/sop/DOC-CHECK.md` → refresh audit against current `agent-project-governance` skill, then run both governance validators and `scripts/assess_project_scale.sh .` |
| "A session exposed a reusable lesson, failed validation, or user correction" | `docs/sop/EVOLUTION-FEEDBACK.md` → `EVOLUTION.md` |
| "I have an idea for later" | `docs/proposals/` |
| "What's the implementation plan?" | `docs/roadmap/IMPLEMENTATION-ROADMAP.md` |
| "What work is planned?" | `docs/backlog/PRODUCT-BACKLOG.md` |
| "What is active right now?" | `docs/BOARD.md` (derived view only; verify state in owner docs before editing) |

## Session End Checklist

Before ending a session, verify:

1. **Status sync**: Update owner status first, then backlog/iteration indexes and Board. Before
   Complete, record `Completion Commit: <SHA>` for already-pushed implementation evidence.
2. **Claim sync**: For post-adoption governed work, does the owner contain one valid Collaboration
   Claim with current Work Slice, actor, authorization, implementation PR, and lifecycle state?
3. **Verification evidence**: Did locked checks and required runtime validation pass?
4. **Residual work**: Record incomplete items in the owner or declared residual destination.
5. **Lessons / decisions**: Follow `docs/sop/EVOLUTION-FEEDBACK.md` for non-obvious failures or user
   correction; record Soft/Assumption choices in ADRs when required.
6. **Commit readiness**: Staged diff reviewed? No secrets? Conventional message? No orphaned changes?
7. **README / Board sync**: Update user-facing docs; update Board only after owners.
8. **Issue sync**: Comment with new status, commit, and summary; close only at Complete/Cancelled.
9. **Governance / recovery**: If governance files changed, run
   `scripts/validate_project_governance.sh .` and
   `bash scripts/validate_collaboration_claims.sh .`; run scale assessment when profile/branch/
   worktree assumptions change. For a long task, append validation, state, next item, and resume
   instructions.
10. **CI changes**: Review affected commands, nested helpers and costs before refreshing inventory
    signatures. Run project governance and `python3 -B scripts/test_ci_workflows.py`. Expired or
    unregistered checks block validation. Never disable the check to clear the failure.

## Current Known Traps

- **Crate boundary coupling**: Do not collapse responsibilities into one crate.
- **Premature async abstraction**: Get the simplest turn loop working before abstracting.
- **Reference project translation**: Reimplement TypeScript patterns idiomatically in Rust.
