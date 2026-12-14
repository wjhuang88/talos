# I370 Explicit language providers in a mixed project

Status: Complete

Completion Commit: d48d7c44132285d8b56117e7c8a03ef9f29f8bf9

[LANG-004-A](../backlog/active/LANG-004-A-explicit-language-routing.md) owns this work under #616, contributing to the first milestone of #1189. This document mirrors that assignment. [Claim #1309](https://github.com/wjhuang88/talos/pull/1309) established both assignment and activation at `ce956d24`.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | LANG-004-A deterministic routing for explicitly selected TUI language providers and symbol tools |
| Claimed At | 2026-12-14 |
| Source Issue | #616 |
| Governance Claim PR | #1309 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Claim #1309](https://github.com/wjhuang88/talos/pull/1309) merged at ce956d24. Require independent API and security review, exact-head CI and a separate maintainer decision for this implementation. No managed activation or release. |
| Implementation PR | #1310 |
| Last Updated | 2026-12-14 |
| Handoff / Release Condition | Verify selection, session replacement, revocation and real mixed-language use under both explicit orders. Retain managed activation and production acceptance with #1189. |

## Selection and dependencies

Preflight on main `4dd31d295f30640f95c7f0184275ab814cbecedf`, 2026-12-14. Retain I164 paused and I249 deferred. Keep I277, I302 and I318 in Review pending visual, Windows and physical evidence. I324 remains decision-blocked. I334 retains CLI and SDK parity work, including #1306. Preserve I340 provider authorization, I359, I360 and I362 Computer work, I363 Git approvals and I364 hosted search contracts with their current owners. No separate Blocked iteration header was present. Keep PLUGIN-002-B in Review for deferred publication. I369 is active on the target and in Review on [#1308](https://github.com/wjhuang88/talos/pull/1308). Sequence this work after the I369 decision and reconcile the shared CLI files, indices and ownership before activation.

Rechecked on main `bd79e39e08c9915116fc7cc78b4519f791abf0a4` after [#1308](https://github.com/wjhuang88/talos/pull/1308). [I369](I369-local-discovery.md#acceptance-on-2026-12-14) met its read-only acceptance. Close that claim in this governance change. The other dispositions above still apply, including I249 as Planned and deferred. Keep the existing CLI and SDK conformance work with I334. Preserve its receipt, lease and permission behavior. I370 will use the existing published session identity and diagnostics in the CLI. The open provider, Git and search PRs cover separate work. No other effective claim covers this explicit TUI routing.

The scope uses the existing explicit loading path delivered by I278 and the unchanged language operations. The parent keeps TOOL-008 and #317 as coordination dependencies for feature removal and semantic changes. Both remain excluded from this child. The independent guest producer remains with [plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4).

## Outcome and work mode

Standard. No deferred validation tracker. In one TUI session a user can explicitly load the Rust and Python development directories in either order. Verify both guests in the same session alongside unrelated built-in languages. Do not assume a successful highlight or symbol result identifies which provider handled it.

## Ordered delivery

1. A1. After the assignment and [routing decision](../decisions/121-explicit-language-routing.md) take effect, establish a single typed selection using the existing text and plugin contracts. Prove stable duplicate rejection, unsupported states and revocation before using it in the CLI. Stop if the existing compatible API surface is insufficient and review any extension before proceeding.
2. A2. Give the TUI renderer and existing symbol contributions the same selection. Exercise the [replacement cases](../backlog/active/LANG-004-A-explicit-language-routing.md#session-replacement). Retain the old binding only while its runtime is still active. After retirement, failed publication leaves both selections unavailable until successful recovery. Preserve permission decisions and unrelated tools. Disable the integration on any mismatch and retain the user's files.
3. A3. Run the [acceptance scenarios](../backlog/active/LANG-004-A-explicit-language-routing.md#acceptance) with independently built and digest-checked guests. Record pins, commands, actual outcomes and the separate comparison with no plugins. Check both CLI and SDK compatibility. Synchronize the owner, iteration, parent, derived views and user guidance before submitting a stable implementation. Preserve partial evidence if any gate fails.

## Validation and delivery

Use pinned Rust and the tracked lockfile. Run focused and locked workspace tests, strict Clippy, both governance checks, `./scripts/validate_language_plugins.sh` and `./scripts/release_preflight.sh`. Run native CI, applicable Kit checks and independent API and security review at the submitted commit. Use LOCAL-DEV for MSVC test compilation. Update `README.md`, `README.zh-CN.md`, `docs/reference/LANGUAGE-PROVIDER-DISTRIBUTION.md`, the architecture guide and the explicit plugin instructions. Use an isolated branch based on the effective claim or a later main. Check the staged diff before every commit and log any failed evidence. Rerun only after understanding failures. Keep the last known-good inputs for reproduction. Require a separate maintainer decision for the implementation merge.

## Boundaries and recovery

Use local test roots, bounded fixtures and existing CI. Record the target and branch, commands, result, outstanding gate and next step in this iteration after each stage. Keep normal build and CI limits. No paid resources or unattended retries. No service provisioning, spending, production keys, destructive migration, default parser removal, automatic installation or activation, managed-store execution, permission changes, native helpers or releases. No mandatory dependence on another checkout or unpublished branch. Revert both consumers and their new composition together on regression. Record residuals in LANG-004 for the other CLI modes, metadata, capture normalization, migration and size. PLUGIN-002 retains acquisition, signed-store activation, version lifetime, source cutover and release. Completion requires pre-existing implementation evidence after merge. Keep #616 and #1189 open.

## Local execution on 2026-12-14

[Claim #1309](https://github.com/wjhuang88/talos/pull/1309) reached main at `ce956d24f2929d3966cbb640f0a8257ea1a4d475`. Verified both owner pairs on that target before creating `feat/i370-explicit-language-routing` from the merge. Use pinned Rust 1.99.0 with an isolated home and target.

A1. `cargo test --locked -p talos-text --features code-intelligence` passed 22 tests. `cargo test --locked -p talos-cli --bin talos language_routing::` passed both initial selection tests. Verified canonical declarations, duplicate order, unrecognized languages, built-in controls, retained handles, queued admission and late output. The selection uses the existing shared contract. Next connect both consumers, exercise real guest identities and check publication at retirement and recovery.

A2. One explicit selection now serves both consumers. The [replacement checks](../backlog/active/LANG-004-A-explicit-language-routing.md#replacement-and-stop) passed all eighteen routing and transition tests. Keep preparation private across retirement and revoke both the session and its language instances when the old runtime stops. The conversation loop owns the only command receiver. A second receiver could mask failed publication.

A3. The [mixed project](../backlog/active/LANG-004-A-explicit-language-routing.md#mixed-project) and [lifecycle comparison](../backlog/active/LANG-004-A-explicit-language-routing.md#replacement-and-stop) passed 195 tool requests on one isolated Linux binary. Observe provider calls separately from text, colors and diagnostic lists. Keep the installation and production release gates open under #1189.

See [build checks](../backlog/active/LANG-004-A-explicit-language-routing.md#build-checks-and-remaining-gates) for the search test failure and successful repeats, toolchain and feature checks. Continue on `feat/i370-explicit-language-routing` with the workspace preflight and governance checks. Review the staged diff and candidate, then require independent review, native CI, Kit checks and a maintainer decision before merging. A later closeout records the implementation PR and existing merge SHA.

Independent security review stopped the initial local candidate `03a158c4`. The [mixed-package correction](../backlog/active/LANG-004-A-explicit-language-routing.md#mixed-package-review-follow-up) reproduced both failure and cancellation, unified language revocation with tool stop and repeated the real guest and terminal checks. Use only the new head for independent review, full preflight, native CI and the Kit.

## Acceptance on 2026-12-14

[Implementation #1310](https://github.com/wjhuang88/talos/pull/1310) delivered both explicit languages to one TUI session at `d48d7c44`. The [owner acceptance](../backlog/active/LANG-004-A-explicit-language-routing.md#acceptance-on-2026-12-14) records the verified tree, independent review, separate maintainer decision, locked preflight, all 17 candidate checks and the download receipts. The mixed-package failure and cancellation regressions passed after correction. This closes only I370. Preserve the remaining composition and distribution work under #616 and #1189.
