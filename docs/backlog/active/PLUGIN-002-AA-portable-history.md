# PLUGIN-002-AA Keep portable installations within the uninstall inventory limit

Status: Refinement / Unclaimed

An operator can install 65 versions of one signed portable Bundle and then lose access to the [uninstall preview](PLUGIN-002-L-managed-bundle-uninstall.md). [Official delivery](PLUGIN-002-official-bundle-delivery.md#remaining-stage-3-ownership) under [#1189](https://github.com/wjhuang88/talos/issues/1189) owns the installer and recovery rules.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | PLUGIN-002-AA enforce the per-ID retained directory limit before adding a portable version |
| Claimed At | Not applicable |
| Source Issue | #1189 |
| Governance Claim PR | Pending |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-19 |
| Handoff / Release Condition | Check the last available slot, refusal of an additional version, retained choices, rollback, removal and interruption recovery with isolated stores. |

## Reproduction

On 2026-12-19 the [published preview](https://github.com/wjhuang88/talos/releases/tag/v0.12.0-preview.2) and the Linux CLI built during [#1431](https://github.com/wjhuang88/talos/pull/1431) reproduced the same failure. Create a disposable repository using the Python guest from [plugin CI](https://github.com/wjhuang88/talos-plugins/actions/runs/50453461875), synthetic manifest versions 0.3.1 through 0.3.65 and one test root. Install in order with fresh approvals. At counts 63 and 64, `talos bundle uninstall talos-language-python` returned a preview. At 65 it exited 1 with `bundle operation exceeded its resource limits`. No deletion was requested.

## Acceptance

- Allow the 64th distinct version. Refuse a new 65th at preview and recheck under the writer lock. Cover offline and HTTPS installation, a removed selection, stale consent and a retained directory before the first selection. Verify the rejected request leaves persistent state unchanged.
- Count retained directories, including receipts without payloads. Preserve ordinary checks for reinstall, explicit rollback, uninstall, refresh and unrelated IDs. Keep the native profile intact.
- Exercise the CLI with a real test index. Document capacity and safe recovery for a store that an earlier build already filled. Leave historical evidence intact. Any expansion, migration or pruning needs a separate design.

## Required reads

Read the [signed workflow](../../decisions/117-signed-offline-bundle-installation.md), [uninstall contract](../../decisions/126-managed-bundle-uninstall.md), [native storage](../../decisions/137-native-offline.md), [selection code](../../../crates/talos-plugin/src/signed/store.rs) and [operator recovery instructions](../../reference/LOCAL-BUNDLES.md). Follow the repository's collaboration and testing procedures.
