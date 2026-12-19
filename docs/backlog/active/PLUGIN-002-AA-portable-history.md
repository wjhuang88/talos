# PLUGIN-002-AA Keep portable installations within the uninstall inventory limit

Status: Complete

Completion Commit: cee0b435ea7a59019a6cf891eca54f8017e19bd3

An operator can install 65 versions of one signed portable Bundle and then lose access to the [uninstall preview](PLUGIN-002-L-managed-bundle-uninstall.md). [Official delivery](PLUGIN-002-official-bundle-delivery.md#remaining-stage-3-ownership) under [#1189](https://github.com/wjhuang88/talos/issues/1189) owns the installer and recovery rules.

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

## Reproduction

On 2026-12-19 the [published preview](https://github.com/wjhuang88/talos/releases/tag/v0.12.0-preview.2) and the Linux CLI built during [#1431](https://github.com/wjhuang88/talos/pull/1431) reproduced the same failure. Create a disposable repository using the Python guest from [plugin CI](https://github.com/wjhuang88/talos-plugins/actions/runs/50453461875), synthetic manifest versions 0.3.1 through 0.3.65 and one test root. Install in order with fresh approvals. At counts 63 and 64, `talos bundle uninstall talos-language-python` returned a preview. At 65 it exited 1 with `bundle operation exceeded its resource limits`. No deletion was requested.

## Acceptance

[I400](../../iterations/I400-portable-history.md) and [ADR-149](../../decisions/149-portable-history.md) took effect in [#1432](https://github.com/wjhuang88/talos/pull/1432).

- Allow the 64th distinct version. Refuse a new 65th at preview and recheck under the writer lock. Cover offline and HTTPS installation, a removed selection, stale consent and a retained directory before the first selection. Verify the rejected request leaves persistent state unchanged.
- Count retained directories, including receipts without payloads. Preserve ordinary checks for reinstall, explicit rollback, uninstall, refresh and unrelated IDs. Keep the native profile intact.
- Exercise the CLI with a real test index. Document capacity and safe recovery for a store that an earlier build already filled. Leave historical evidence intact. Any expansion, migration or pruning needs a separate design.

## Required reads

Read the [signed workflow](../../decisions/117-signed-offline-bundle-installation.md), [uninstall contract](../../decisions/126-managed-bundle-uninstall.md), [native storage](../../decisions/137-native-offline.md), [selection code](../../../crates/talos-plugin/src/signed/store.rs) and [operator recovery instructions](../../reference/LOCAL-BUNDLES.md). Follow the repository's collaboration and testing procedures.

## Candidate on 2026-12-19

The [installer](../../../crates/talos-plugin/src/signed/store.rs) checks space for a new directory at preview and under the writer lock. [I400](../../iterations/I400-portable-history.md#candidate-on-2026-12-19) records the CLI reproduction. See [offline installation](../../reference/OFFLINE-BUNDLES.md#upgrade-and-roll-back), [downloads](../../reference/LANGUAGE-DOWNLOAD.md#compatibility-and-recovery) and [full history](../../reference/LOCAL-BUNDLES.md#when-the-version-history-is-full) for the operator limits.

## Acceptance on 2026-12-19

[Implementation #1433](https://github.com/wjhuang88/talos/pull/1433) merged [`ddb48300`](https://github.com/wjhuang88/talos/commit/ddb4830024a6fac68c79b29b128fb31ec74bd135) at [`cee0b435`](https://github.com/wjhuang88/talos/commit/cee0b435ea7a59019a6cf891eca54f8017e19bd3). [I400](../../iterations/I400-portable-history.md#acceptance-on-2026-12-19) records all 17 checks, the downloaded Kit qualification and the 65-version exercise. The guard applies to new installs in source builds. Recovery of older overfull stores remains open.
