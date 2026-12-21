# I400 Keep portable upgrades within the removal inventory limit

Status: Complete

Completion Commit: cee0b435ea7a59019a6cf891eca54f8017e19bd3

[PLUGIN-002-AA](../backlog/active/PLUGIN-002-AA-portable-history.md) addresses the [65-version reproduction](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7862501353) under [#1189](https://github.com/wjhuang88/talos/issues/1189). A new portable version must fit within the existing removal inventory. The assignment and [ADR-149](../decisions/149-portable-history.md) took effect in #1432.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-AA enforce the per-ID retained directory limit before adding a portable version |
| Claimed At | 2026-12-19 |
| Source Issue | #1189 |
| Governance Claim PR | #1432 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1432](https://github.com/wjhuang88/talos/pull/1432) established this claim and activation at `f488d71b`. [#1433](https://github.com/wjhuang88/talos/pull/1433) records independent technical, security and API review of `ddb48300` and the maintainer decision after all 17 checks passed. |
| Implementation PR | #1433 |
| Last Updated | 2026-12-19 |
| Handoff / Release Condition | Check the last available slot, refusal of an additional version, retained choices, rollback, removal and interruption recovery with isolated stores. |

## Inventory and dependencies

At `336ff24c` the inventory covered 391 numbered iterations. Retain paused I164 and deferred I249. Leave I277, I302 and I318 in Review for visual, Windows and keyboard evidence. Keep I324 active with the blocked Git decision. No separate Blocked header was present. Retain I334 (#1381), I340 (#1089), I359, I360, I362 and I363 with their SDK, provider, Computer and Git owners. #1429 covers a separate provider issue. I399 in Review has merged its implementation in #1431 and closes here. No other active work or open PR owns portable history.

The [roadmap](../roadmap/IMPLEMENTATION-ROADMAP.md) and [required reads](../backlog/active/PLUGIN-002-AA-portable-history.md#required-reads) place the shared installer in Talos. [I375](I375-managed-bundle-uninstall.md) defines removal. [I388](I388-native-offline.md) already guards new native versions. Neither needs a lifecycle change. Check the effective assignment on main before creating the implementation branch.

## Delivery and verification

1. Reproduce growth beyond the 64th version using a signed fixture. Test the last slot, rejection before repository access, two competing approvals, interruption before the first selection, removal retaining receipts, explicit rollback, reuse of an existing version and independent IDs. Preserve native validation and test cancellation. Cover a local repository and the shared HTTPS path.
2. Apply the bounded rule at preview and at the locked state check. Compare the complete isolated store before and after each rejected change. Exercise the CLI with 65 synthetic releases. A full inventory must still allow a valid uninstall preview within the other inspection budgets.
3. Document the limit and safe handling of existing stores in [offline installation](../reference/OFFLINE-BUNDLES.md), [language downloads](../reference/LANGUAGE-DOWNLOAD.md) and [local management](../reference/LOCAL-BUNDLES.md). Run locked tests and Clippy, the [MSVC cross-check](../sop/LOCAL-DEV.md) including tests, both governance checks and the pinned release preflight. Require independent technical, security and API review and applicable native CI. Record the exact implementation and acceptance.

Preserve stores created by older hosts. Automatic pruning, changing the inspection budget and migration of already overfull stores need separate review. On regression withdraw the guard before release and keep operator data intact.

## Candidate on 2026-12-19

A Linux CLI built with the [shared check](../../crates/talos-plugin/src/signed/store.rs) repeated the [65-version case](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7862501353) in a fresh private store. The test used the same Python guest, 65 synthetic versions, a temporary signing root and an empty PATH. Installs through 0.3.64 succeeded. The 0.3.65 preview returned the resource limit error with no stdout. All stored file digests matched the snapshot taken before the request. Previews of 0.3.64 reuse, rollback and uninstall succeeded without a write.

The [regression cases](../../crates/talos-plugin/src/signed/tests/history_tests.rs) cover a previous selection at the last slot, competing approvals during HTTPS metadata retrieval, a retained receipt after interruption, removal and reuse, cancellation and an older overfull store. Only the winning writer adds a directory. The other request leaves the winner and pending file intact. An overfull store still needs separate recovery. The current preview release predates the check.

## Acceptance on 2026-12-19

[Implementation #1433](https://github.com/wjhuang88/talos/pull/1433) merged [`ddb48300`](https://github.com/wjhuang88/talos/commit/ddb4830024a6fac68c79b29b128fb31ec74bd135) at [`cee0b435`](https://github.com/wjhuang88/talos/commit/cee0b435ea7a59019a6cf891eca54f8017e19bd3). The reviewed tree `bc1d52d3a75f99084e5ff3478ae267ea6793cc14` matched the merge. The local locked preflight passed 6,250 tests with one existing ignored test. All 250 plugin tests passed, as did strict Clippy, the MSVC cross-check including tests and both governance validators. The independent review confirmed the last slot, the locked recheck, the existing receipt checks and the unchanged public API and file format.

All 12 [workspace checks](https://github.com/wjhuang88/talos/actions/runs/50458241843) and five [standalone Kit builds](https://github.com/wjhuang88/talos/actions/runs/50458241893) passed. The five downloaded ZIP digests, executables and qualification records matched the candidate. In a network-isolated environment with an empty PATH the Linux x86_64 musl Kit with SHA-256 `69fb9e4dd74e4f7f933e01489f3aae2bce61ac0799f51ccd3d0d10124bdaa7e3` validated, cancelled and verified both versions of each language from [the plugin build](https://github.com/wjhuang88/talos-plugins/actions/runs/50454743580). All four input digests were unchanged.

The published v0.12.0-preview.2 predates the guard. A store that already exceeds the limit still needs a separate recovery decision under [ADR-149](../decisions/149-portable-history.md#consequences-and-recovery). Keep the directory and its receipts intact.
