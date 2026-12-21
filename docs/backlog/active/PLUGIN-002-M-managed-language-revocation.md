# PLUGIN-002-M Remember a language exclusion across session calls

Status: Complete

Completion Commit: e805d3f57a74ecaa755e71204035ca3d61e87caf

[PLUGIN-002](PLUGIN-002-official-bundle-delivery.md#remaining-stage-3-ownership) / [#1189](https://github.com/wjhuang88/talos/issues/1189) requires revocation to prevent new work. An operator can disable a managed language in a second process, then clear the exclusion before the next request. The original runtime should stay retired for that language. Using the same package again requires a fresh explicit session decision.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-M retain per-language revocation across local policy changes and session admission |
| Claimed At | 2026-12-15 |
| Source Issue | #1189 |
| Governance Claim PR | #1333 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Claim #1333](https://github.com/wjhuang88/talos/pull/1333) took effect at `ae4ef683`. [Implementation #1340](https://github.com/wjhuang88/talos/pull/1340) passed [security and API review](https://github.com/wjhuang88/talos/pull/1340#issuecomment-7726428883), [native CI](https://github.com/wjhuang88/talos/actions/runs/49479365688) and [five Kit jobs](https://github.com/wjhuang88/talos/actions/runs/49479365784). The [maintainer decision](https://github.com/wjhuang88/talos/pull/1340#issuecomment-7726629506) applied to `a7722581`. |
| Implementation PR | #1340 |
| Last Updated | 2026-12-15 |
| Handoff / Release Condition | Local revocation and explicit readmission accepted. Keep remote withdrawal, automatic loading and release under #1189. |

[ADR-127](../../decisions/127-managed-language-revocation.md), this claim and [I376](../../iterations/I376-managed-language-revocation.md) took effect together on main at `ae4ef683`.

## Baseline and ownership

The [Linux reproduction](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7722658352) used Talos `25dc0907` with the same application sources and lock as main `505e3f82`. In eight private stores, install both [0.3.0 candidates](https://github.com/wjhuang88/talos-plugins/actions/runs/49456177045) in either order. Approve each through `talos bundle session`. In a print invocation with both `--use-language` choices, request symbols three times per language, alternating the languages with equivalent files at different paths. After the first pair, apply `disabled` or `removed` to the first language through `bundle policy` in another process. Clear that exclusion just before or just after the second pair. Review and approve each edit separately.

When the second pair sees the exclusion, the affected provider denies both further requests. When both edits finish before the second pair, all six requests reach the guests. Both session approvals are identical before and after the edits. The control language always works. The result matches [ADR-125](../../decisions/125-managed-language-session.md#lifetime-and-local-revocation). Keep [I374](../../iterations/I374-managed-language-session.md) and [I375](../../iterations/I375-managed-bundle-uninstall.md) closed.

Talos owns local policy, session admission, guarded dispatch and recovery. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) retains the producer, signed files and distribution. No guest, ABI, public repository, TBND or producer change. [LANG-004](LANG-004-language-provider-composition-migration-closure.md) retains routing. Leave startup, installation defaults, automatic activation, remote withdrawal notification, process supervision and collection outside this work.

## Acceptance

1. With both approved language providers running, disable or mark one removed and clear it before its next call. Require denial before new guest dispatch, including through queued work, retained handles, diagnostics and runtime replacement. Preserve already admitted work under its existing limits. Keep the other provider usable in the active runtime. Never fall back from a denied call to a different provider.
2. Reject the prior approval for that language in a new invocation even after the exclusion is cleared. A newly reviewed preview must work if the package remains eligible. The other language's approval stays valid. Keep the initial batch all-or-nothing. No new source data, paths, policy or approvals in logs or model messages.
3. Test missing and schema 1 policy, changed and unchanged settings, older readers, unsupported or ambiguous records, interrupted writes, exhausted counters, unrelated edits and simultaneous processes. An edit to an unrelated ID must preserve both approvals. Keep recovery and manual maintenance explicit.
4. Check upgrade, rollback, uninstall and approved reinstall including the same version. Preserve the trust history, exclusion rules and version leases. Test signed API consumers, both CLI installation orders and TUI runtime replacement with actual guest calls. Reproduce the baseline under isolated homes. Check file identity and dispatch counts, including at least one positive call after new approval.

## Required Reads

Read the [delivery contract](../../proposals/PLUGIN-002-official-delivery-contract.md#installation-and-startup), [local guide](../../reference/LOCAL-BUNDLES.md), [discovery](../../decisions/120-local-bundle-discovery.md), [policy](../../decisions/124-bundle-policy.md), [session](../../decisions/125-managed-language-session.md), [removal](../../decisions/126-managed-bundle-uninstall.md), [editor](../../../crates/talos-plugin/src/signed/policy/edit.rs), [selection](../../../crates/talos-plugin/src/signed/session.rs) and [guarded provider](../../../crates/talos-plugin/src/signed/session/provider.rs).

## Candidate verification on 2026-12-15

Reproduced the original failure in the signed API before implementing the fix. The policy editor and uninstaller now use a common revisioned plan. A managed binding checks the revision from its reviewed preview on each admission. See the [operator instructions](../../reference/LOCAL-BUNDLES.md#record-exclusions) for the one-way format change, old-client behavior and recovery.

The Linux x86_64 source build used Rust 1.99.0 on [main after #1334](https://github.com/wjhuang88/talos/commit/f494972fbf1f7c1723a345d00aa6f41a0fc986e4) with this candidate. Its executable SHA-256 was `2c7aa9acc97a700a35cf7d6dd2723e7794bd64c2738b4f540b55a8813e2280f1`. The earlier [25dc0907](https://github.com/wjhuang88/talos/tree/25dc0907705b7d95a06dc37c98e1063d97386c21) executable had SHA-256 `5bc682b637e0e8cabaecfaf4a996e0847215da3e6e1c42f4f46e534ffd328038`. Both used temporary homes. [Plugin CI](https://github.com/wjhuang88/talos-plugins/actions/runs/49466902595) at `1fb0d57ffde381e74fe76979a4fa598c5f553873` supplied both independently checked repositories. Each uses a disposable test root.

| Language | Initial root SHA-256 | TBND 0.3.0 SHA-256 | Synthetic 0.3.1 SHA-256 |
|---|---|---|---|
| Rust | `39dc8e49a368ac5b74f18425f816ee69c4bca0a7d34c33e860e10d5842a366ae` | `c1c3d33fd89709ded2a67e18caf2bff66b175f92565afb18e58c6dac91e28210` | `d3e8b39221c1fa188e564752acfcfd592a0594c10351e30aaaecd492dea39167` |
| Python | `e0b8ccee9e4e6dde055b54b42bf96d225b06957648ca3cd08c5efbbbf284cf81` | `fb58f4a4f41b1cdb7b45379abe00cfcd1ad79979577e21f7a0a074a67d9ef645` | `434183dead130701d085b9e2975703b949248f762a2f1a7367828ec25e695cb8` |

- Repeat the [baseline](#baseline-and-ownership) in both orders. The eight runs made 48 symbol requests. Traces showed 32 guest dispatches, one for each revoked language and three for each control per run. The remaining 16 returned an unavailable provider. No managed paths or approval values appeared in the checked print output or loopback requests. The policy was the only changed store file.
- Retry each old batch. All eight failed before a model request. Replacing just the revoked digest let both guests answer again, with 16 further verified dispatches. The earlier binary agreed with both zero-revision previews before migration. On schema 2 it refused session, edit and uninstall previews for both IDs in every run, leaving all store files unchanged.
- Race two CLI writers with approvals based on the same document across 24 pairs of edits. Only one writer succeeded per pair. Previewing again before retry preserved both counters. An unrelated exclusion preserved both approvals. Uninstall for each language migrated a schema 1 file, kept trust and required a separate clear after reinstall. Upgrade and rollback preserved the revisions and the other language's files.
- The [TUI replacement test](../../../crates/talos-cli/src/bundle/transport/tests.rs) uses two signed WASM fixtures and the real runtime transition. Prepare a replacement, disable Rust and clear it before publication. A new preparation with stale choices fails. In the already prepared replacement, Rust cannot answer and Python still returns its own symbol. The signed library tests cover queued and cloned handles, diagnostics, unchanged writes, malformed documents, exhausted counters and version leases.

## Acceptance on 2026-12-15

[PR #1340](https://github.com/wjhuang88/talos/pull/1340) merged at [e805d3f5](https://github.com/wjhuang88/talos/commit/e805d3f57a74ecaa755e71204035ca3d61e87caf). The [download check](https://github.com/wjhuang88/talos/pull/1340#issuecomment-7726428883) covered all five Kit archives and ten members. The Linux x86_64 Kit verified 19 inputs offline against the [plugin main build](https://github.com/wjhuang88/talos-plugins/actions/runs/49477609321) at `37fc4744`. All 20 producer files matched the build record.

The [second host exercise](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7726579440) used that build's own test roots. In eight isolated stores the unaffected language answered all 24 requests. The revoked language answered the first request in each store and refused the following 16. Replacing only its approval restored both providers. The earlier executable refused all 48 policy, session and uninstall previews after migration. Both installation orders passed 24 writer races, removal, reinstall, upgrade and rollback.

The [iteration](../../iterations/I376-managed-language-revocation.md#acceptance-on-2026-12-15) records the merge and CI evidence. Follow the [operator guide](../../reference/LOCAL-BUNDLES.md#record-exclusions) before changing policy. Keep #1189 open for the remaining delivery stages.
