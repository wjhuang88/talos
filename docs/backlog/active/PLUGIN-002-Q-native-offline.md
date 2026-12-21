# PLUGIN-002-Q Install a signed native Bundle offline

Status: Complete

Completion Commit: 7b5bf2e8af9a7cc5ff2ad7f1341f56cbb1f0f1ed

[PLUGIN-002 / #1189](PLUGIN-002-official-bundle-delivery.md#bundled-executable-resources) calls for automatic target selection at installation. [I388](../../iterations/I388-native-offline.md) covers an explicit offline native profile under [ADR-137](../../decisions/137-native-offline.md). This assignment took effect on the reviewed merge of [#1387](https://github.com/wjhuang88/talos/pull/1387).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-Q signed offline installation and rollback of inactive native TBND archives |
| Claimed At | 2026-12-17 |
| Source Issue | #1189 |
| Governance Claim PR | #1387 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1387 review](https://github.com/wjhuang88/talos/pull/1387#issuecomment-7798579364) and [maintainer decision](https://github.com/wjhuang88/talos/pull/1387#issuecomment-7798823889) cover the claim at 95ebd8f5. [#1388](https://github.com/wjhuang88/talos/pull/1388) passed [independent security and API review](https://github.com/wjhuang88/talos/pull/1388#issuecomment-7799965694), [native CI](https://github.com/wjhuang88/talos/actions/runs/50009967649) and [five Kit jobs](https://github.com/wjhuang88/talos/actions/runs/50009967798). The separate [maintainer decision](https://github.com/wjhuang88/talos/pull/1388#issuecomment-7800890438) covered `13230ee8`. |
| Implementation PR | #1388 |
| Last Updated | 2026-12-17 |
| Handoff / Release Condition | Verify exact host selection, inactive storage, withdrawal, rollback and portable isolation with signed fixtures. |

## Operators

For an offline repository carrying one release for several systems, let operators verify the matching file, preview and approve an inactive installation, upgrade it and explicitly return to an eligible previous version. Use `talos bundle verify`, `install` and `rollback` with `--native`. Select automatically from the running build. Keep the full signed file intact. Expose the selection and local eligibility in `status`. Preserve exclusions and explicitly approved removal. Keep native components out of language sessions and all execution paths.

## Acceptance

| Given | When | Required result |
|---|---|---|
| One repository, version and several native targets | The operator verifies the version on a supported host | Read only the exact signed file matching OS, CPU and ABI. Reject a missing, mixed, ambiguous or unknown target and a target override. Keep verification read-only. |
| A valid archive or signed index alone | The profile, pin, signature, link, ID, version, triple, executable, asset, entry or digest disagrees | Reject before selecting anything. Do not substitute a portable archive or another platform. Keep existing language requests portable-only. |
| A reviewed preview | Approve, replay after a change, or switch between native and portable | Bind the exact profile and operation including the destination, bytes, publisher and prior state. Require fresh approval after a change. Preserve separately authorized trust progress on failure. |
| A verified version in an isolated store | Repeat the request, race another installer, interrupt publication, or change a retained artifact or target | Preserve immutable receipts, fail closed on conflict, recover staging and leave no partial selection. Only intact TBND files are installed. |
| Two eligible versions | Upgrade and approve rollback, then repeat with expired, withdrawn, altered, missing or foreign previous bytes | Consume the rollback slot exactly once on success. Never lower trust. A failure keeps the old selection. |
| Native and portable packages coexist | Inspect inventory, choose both distinct languages, apply policy, uninstall and reinstall | Report helpers as inactive and unavailable to language sessions. Retain conflict and resource limits, trust and exclusion history. Removal and reinstallation require their own approvals. |
| The previous host or the current Kit sees native content | Check earlier records, language commands and static inspection | Earlier hosts refuse native records. Existing portable records and approvals retain their meaning. Static inspection still conveys no authority. |

## Boundaries and required reads

Read [ADR-137](../../decisions/137-native-offline.md), [ADR-136](../../decisions/136-native-tbnd-inspection.md), [ADR-118](../../decisions/118-tbnd.md), [ADR-117](../../decisions/117-signed-offline-bundle-installation.md), [removal](../../decisions/126-managed-bundle-uninstall.md), [native targets](../../proposals/PLUGIN-002-native-bundle-targets.md), [host trust](HOST-TRUST-001-external-native-program-trust.md) and [I388 validation](../../iterations/I388-native-offline.md#validation-and-documentation).

[Computer #10](https://github.com/wjhuang88/talos-plugins/issues/10) owns its producer, notices and platform qualification. [Browser #9](https://github.com/wjhuang88/talos-plugins/issues/9) owns its future implementation. Talos retains contracts, permissions, supervision and installed-host acceptance. Use disposable signed fixtures with a private test store. Do not change existing user data, language distribution, Test Kit publication, production trust, automatic installation, activation, materialization, execution or the original producers. Revert new admission on regression and preserve stored versions and recovery under ADR-137.

## Candidate checks on 2026-12-17

The [claim](https://github.com/wjhuang88/talos/pull/1387) reached main at `95ebd8f5efe79f7e65bb7dd0a11071e1a64965e6`. The [CLI](../../../crates/talos-cli/src/bundle.rs) and [native Rust entry points](../../../crates/talos-plugin/src/signed/native.rs) share the signed offline transaction. The [operator guide](../../reference/OFFLINE-BUNDLES.md#store-a-native-bundle) covers platform choice, consent, storage, compatibility and recovery. [Local validation](../../iterations/I388-native-offline.md#local-validation-on-2026-12-17) includes an actual plugin archive and two independently installed languages.

[#1388](https://github.com/wjhuang88/talos/pull/1388) reached main at [7b5bf2e8](https://github.com/wjhuang88/talos/commit/7b5bf2e8af9a7cc5ff2ad7f1341f56cbb1f0f1ed). See [acceptance](../../iterations/I388-native-offline.md#acceptance-on-2026-12-17) for the reviewed candidate and actual merge. Keep #1189 open for the producer, production trust, online delivery, activation, process supervision, hardware acceptance and release.
