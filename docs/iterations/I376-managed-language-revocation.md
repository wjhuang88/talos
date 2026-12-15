# I376 Remember local language revocation

Status: Complete

Completion Commit: e805d3f57a74ecaa755e71204035ca3d61e87caf

[PLUGIN-002-M](../backlog/active/PLUGIN-002-M-managed-language-revocation.md) under #1189 and [ADR-127](../decisions/127-managed-language-revocation.md) took effect at `ae4ef683` on main. An operator must be able to revoke one managed language between calls and later clear the exclusion without reviving previously approved work.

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

## Selection and dependencies

Inventory on `505e3f824cf66c5fe766f1235f7dffec95c63720` on 2026-12-15 found I164 paused, I249 Planned and deferred, I277, I302 and I318 in Review pending visual, Windows or physical evidence. Keep I324 blocked on its production decision. No separate Blocked header was present. Retain I334 for CLI and SDK parity and I340 for provider authorization under #1089. Leave I359, I360 and I362 with Computer, I363 with Git and I364 with hosted MCP under #1330. No new owner for their cases.

[I373](I373-bundle-policy.md), [I374](I374-managed-language-session.md) and [I375](I375-managed-bundle-uninstall.md) supply the policy, session checks and removal path. The [reproduction](../backlog/active/PLUGIN-002-M-managed-language-revocation.md#baseline-and-ownership) can run with local candidates. Retain B in Review for the published Kit and H and I at intake for production policy. Open PRs #1324, #1327 and #1328 concern Kit and language validation. #1331 concerns the BrowserHost example. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) and [#50](https://github.com/wjhuang88/talos-plugins/issues/50) own producer and author work. None claims local revocation.

## Delivery and verification

1. Confirm the merged claim and read the [owner and required context](../backlog/active/PLUGIN-002-M-managed-language-revocation.md#required-reads). Keep an earlier executable for compatibility. Add failing tests for the two timings, queued calls, cloned contexts and approval reuse before implementing the policy change.
2. Extend the checked policy reader, approved editor, uninstall plan and guarded language binding in `talos-plugin`. Exercise `talos bundle policy`, `bundle session`, `--use-language` and `bundle uninstall` in private stores. Test [every acceptance row](../backlog/active/PLUGIN-002-M-managed-language-revocation.md#acceptance) from both the library and the applicable clients. Check the independent language, new approval, actual dispatch and absence of file changes after denial.
3. Update [README](../../README.md), [Chinese README](../../README.zh-CN.md), [local management](../reference/LOCAL-BUNDLES.md), [language selection](../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md), [architecture](../reference/ARCHITECTURE.md), both owners and derived indexes. Document old-reader refusal, manual maintenance, the limits of local revocation and [recovery](../decisions/127-managed-language-revocation.md#compatibility-and-recovery).

Use the pinned toolchain, locked plugin, CLI and TUI tests, reduced features, strict Clippy, formatting, [MSVC test checks](../sop/LOCAL-DEV.md), both governance validators and `./scripts/release_preflight.sh`. Require independent security and API review, applicable native CI, five platform Kit checks and file verification, plus a separate maintainer decision for the implementation. Record both repository inputs, actual hashes, validation and recovery evidence before closure. No changes to the production root, release, startup selection, routing or permission rules.

## Review on 2026-12-15

[Candidate verification](../backlog/active/PLUGIN-002-M-managed-language-revocation.md#candidate-verification-on-2026-12-15) records both binaries, the two producer downloads, actual dispatches, old-client refusal and competing writers. Use the [local guide](../reference/LOCAL-BUNDLES.md#recover-an-interrupted-edit) for interrupted writes or recovery. No live store was migrated.

On Rust 1.99.0 the locked tests passed for `talos-plugin --all-features` (194), CLI and TUI (1,321), signed bundles without the optional execution features (124), and the separate real guest test. Formatting, strict all-target Clippy including the reduced feature set and `cargo xwin check --locked --tests -p talos-plugin -p talos-cli -p talos-tui --target x86_64-pc-windows-msvc` passed. Record governance and workspace preflight, independent security and API review, native CI, five Kit jobs, downloaded files and the implementation decision with the PR. Backfill the PR number at closure. Keep the claim until then.

The first local preflight stopped in two `checkpoint_tools` history tests while preparing a host context and a replacement scope. All 26 history tests passed with one thread and again with four. The full single-thread preflight passed 6,094 top-level tests, four standalone runtime SDK checks and the external SQLite fixture. The Git sentinel parent ran its isolated child. No failing test was disabled. The cause of the initial history failures is unconfirmed. The later [#1339 baseline](https://github.com/wjhuang88/talos/commit/b91e2f01efd1ec2609408686fba485f3d32ffa91) adds documentation only. The code and test diff is unchanged.

## Acceptance on 2026-12-15

[PR #1340](https://github.com/wjhuang88/talos/pull/1340) merged `a7722581` into `b91e2f01`. The resulting tree `50e197358ac331ae5e97fb682cd692147700b361` matched the reviewed preview and local application. The candidate passed 12 CI checks and five Kit jobs. See the [owner](../backlog/active/PLUGIN-002-M-managed-language-revocation.md#acceptance-on-2026-12-15) for both repositories and the [repeat exercise](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7726579440) for the exact inputs.

The subsequent [main run](https://github.com/wjhuang88/talos/actions/runs/49484427114/job/152335554360) stopped at remote Issue reconciliation because the matrix lacked newly opened #1341. [#1343](https://github.com/wjhuang88/talos/pull/1343) tracks that separate registration. No production release or user store migration took place.
