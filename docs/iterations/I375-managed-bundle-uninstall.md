# I375 Uninstall one managed Bundle

Status: Active upon claim merge

[PLUGIN-002-L](../backlog/active/PLUGIN-002-L-managed-bundle-uninstall.md) under #1189 owns this outcome. The proposed [decision](../decisions/126-managed-bundle-uninstall.md), assignment and activation take effect together only after a reviewed governance merge to main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-L operator-approved uninstall of one signed Bundle with version leases and retained trust |
| Claimed At | 2026-12-14 |
| Source Issue | #1189 |
| Governance Claim PR | #1321 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1321](https://github.com/wjhuang88/talos/pull/1321) requires independent security and API review, exact checks and a separate maintainer decision. No effect before merge. |
| Implementation PR | Not started |
| Last Updated | 2026-12-14 |
| Handoff / Release Condition | Verify removal of only approved payloads, cross-process leases, interrupted recovery and safe reinstall. Keep publication and default loading with #1189. |

## Selection and dependencies

At `a7e654679054986ecb16bab7eeb6fd1f04b9a059`, close [I374](I374-managed-language-session.md#acceptance-on-2026-12-14) first. [I366](I366-signed-offline-installation.md), [I367](I367-tbnd.md), [I368](I368-language-download.md), [I369](I369-local-discovery.md), [I373](I373-bundle-policy.md) and I374 supply the installer, archive, download, inspection, policy and session boundaries. Select L from the [remaining stage 3 work](../backlog/active/PLUGIN-002-official-bundle-delivery.md#remaining-stage-3-ownership) because the [retained files](../backlog/active/PLUGIN-002-L-managed-bundle-uninstall.md#baseline-and-ownership) and cross-process lifetime can now be tested. Keep B in Review for the deferred release. H and I still need approved source, trust and consent decisions. LANG-004-D requires qualified distribution.

Retain I164 paused, I249 Planned and deferred, and I277, I302 and I318 in Review for visual, Windows and physical evidence. I324's production decision remains blocked. No separate Blocked status header was found. Keep I334 with CLI and SDK parity under #1319, I340 with provider authorization under #1089, I359, I360 and I362 with Computer, I363 with Git approval and I364 with #1293. These three open PRs do not claim signed Bundle removal. The plugin project has no open implementation PR or active numbered iteration. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) retains producer validation and independent release. Its [handoff documentation](https://github.com/wjhuang88/talos-plugins/pull/49) is separate.

## Ordered delivery

1. Reproduce retained payloads and absent uninstall with disposable stores. Establish failing CLI and library tests. Verify [Rust file locking](https://doc.rust-lang.org/std/fs/struct.File.html#method.try_lock_shared) on separate handles and in another process, including upgrade while in use, queued calls, exit and a final retained context. Keep the installation lock short.
2. Deliver `talos bundle uninstall ID [--root PATH] [--approve SHA256]` before model setup and a matching signed library API. Publish removal intent and a non-executable selection record before deleting eligible payloads. Verify discovery, status, changed and interrupted states, reinstall and rollback boundaries against the [full acceptance matrix](../backlog/active/PLUGIN-002-L-managed-bundle-uninstall.md#acceptance). Capture both real signed languages in either order and independent, controlled failure fixtures.
3. Update [README](../../README.md), [Chinese README](../../README.zh-CN.md), [local management](../reference/LOCAL-BUNDLES.md), [offline installation](../reference/OFFLINE-BUNDLES.md), [language distribution](../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md), [architecture](../reference/ARCHITECTURE.md), both owners and derived records. Include operator recovery, previous-reader limits, retention and scope of deletion.

## Validation and recovery

Run pinned formatting, locked CLI and plugin tests, reduced feature checks, strict Clippy, an external Rust consumer, [MSVC test compilation](../sop/LOCAL-DEV.md), the governance and claim validators and `./scripts/release_preflight.sh`. Require independent security and API review, native CI, five standalone Kit jobs with downloaded file verification and a separate exact implementation decision. Record inputs, commits, digests, commands, failures and evidence under #1189.

Stop on unapproved deletion, mutation of foreign files, changed trust, broken leases, accidental rollback, implicit activation, healthy unrelated installs becoming unusable after removal or lost concurrent edits. Withdraw the writer, keep the reader for the removed state and retain evidence for operator-led recovery. Restrict destructive tests to fresh test data. No background cleanup, new trust, distribution changes, release or permission expansion.
