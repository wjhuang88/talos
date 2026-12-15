# I375 Uninstall one managed Bundle

Status: Complete

Completion Commit: 28013c37d08dd9ad1c72fb463c29bf6d9fa914de

[PLUGIN-002-L](../backlog/active/PLUGIN-002-L-managed-bundle-uninstall.md) under #1189 owns this outcome. The [decision](../decisions/126-managed-bundle-uninstall.md), assignment and activation took effect together on main through [#1321](https://github.com/wjhuang88/talos/pull/1321) at `5c464185`.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-L operator-approved uninstall of one signed Bundle with version leases and retained trust |
| Claimed At | 2026-12-14 |
| Source Issue | #1189 |
| Governance Claim PR | #1321 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Claim #1321](https://github.com/wjhuang88/talos/pull/1321) took effect at `5c464185`. [Implementation #1323](https://github.com/wjhuang88/talos/pull/1323) passed [security and API review](https://github.com/wjhuang88/talos/pull/1323#issuecomment-7706372462), [native CI](https://github.com/wjhuang88/talos/actions/runs/49337223981) and [five Kit jobs with download checks](https://github.com/wjhuang88/talos/pull/1323#issuecomment-7707013765). The [maintainer decision](https://github.com/wjhuang88/talos/pull/1323#issuecomment-7721048710) applied to `3ae97406`. |
| Implementation PR | #1323 |
| Last Updated | 2026-12-15 |
| Handoff / Release Condition | Uninstall, live version protection and recovery accepted. Keep activation, distribution and release under #1189. |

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

## Review on 2026-12-15

See the [consumer and input record](../backlog/active/PLUGIN-002-L-managed-bundle-uninstall.md#review-on-2026-12-15). The first tests found no CLI or library operation. Subsequent regressions covered cancellation after the last unlink, a redundant policy staging write on repeat removal and a receipt claiming a future root. The candidate checks cancellation before committing, skips all staging on a completed no-op and validates receipts against retained authority. It also stops before deselection if releasing the policy writer fails. The bounded subprocess test holds the old version across an upgrade, checks contention and exits without destructors. Retired handles and queued calls keep their leases. Separate process exits cover policy and selection staging, both publications and each of two deletions.

Independent review of the first local commit found that a selection could cite an older root than its immutable receipt. The regression failed before the fix. Both current and rollback slots now use the same release and root ordering checks as the installer. An inconsistent pair blocks preview and apply without mutation. Reinstall after a legitimate root rotation remains supported.

The [claim merge push](https://github.com/wjhuang88/talos/actions/runs/49318407435) hit a macOS archive recovery failure in `legacy_noncanonical_uuid_archive_names_keep_existing_recovery_semantics`. Thirteen isolated Linux runs passed. The next main push superseded the rerun. The cause remains unconfirmed. [#1319](https://github.com/wjhuang88/talos/pull/1319) changed unrelated tests and I334 documents. Both claims remained intact at `f19d5125`. Require the candidate's own native jobs, downloaded Kits, independent security and API review and separate maintainer decision before merge. Record the final evidence with #1189.

## Acceptance on 2026-12-15

[Implementation 3ae97406](https://github.com/wjhuang88/talos/commit/3ae9740669ddbe7e7f82c9a8f15f318378d043a2) merged into `e42be754` at [28013c37](https://github.com/wjhuang88/talos/commit/28013c37d08dd9ad1c72fb463c29bf6d9fa914de). All 12 native checks and five standalone Kit jobs passed on the submitted commit. The [download record](https://github.com/wjhuang88/talos/pull/1323#issuecomment-7707013765) covers five executable and manifest pairs, the Linux x86_64 Kit and all twelve archive probes against two versions of each language. See [the removal record](../backlog/active/PLUGIN-002-L-managed-bundle-uninstall.md#review-on-2026-12-15) for the CLI and external Rust consumer.

The merged tree `341e02cc8090bba48a6069417810b674e5223463` passed `./scripts/release_preflight.sh` on Linux x86_64 with Rust 1.99.0. There were 6,087 passing top-level tests, four external Runtime SDK configurations and an external SQLite check. Both governance validators passed with two pre-existing SEARCH claim warnings. The [push workflow](https://github.com/wjhuang88/talos/actions/runs/49446350262) was cancelled after the next main update. The [#1189 report](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7721351933) tracks main separately. Publication, first setup and automatic activation remain open.
