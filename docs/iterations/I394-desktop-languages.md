# I394 Choose installed Rust and Python for one Desktop task

Status: Complete

Completion Commit: 98a4322b9f1365ab241d16b24b508369a9e83abd

[PLUGIN-002-U](../backlog/active/PLUGIN-002-U-desktop-languages.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) connects live Desktop tasks to the embedded SDK. [ADR-142](../decisions/142-desktop-languages.md) and the claim take effect only on the reviewed governance merge.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-U explicit language selection and consent for a new or resumed live Desktop task |
| Claimed At | 2026-12-18 |
| Source Issue | #1189 |
| Governance Claim PR | #1407 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1407](https://github.com/wjhuang88/talos/pull/1407) took effect at [664dc8fe](https://github.com/wjhuang88/talos/commit/664dc8fe079a1280051eb475da945a03808e806d). [#1409](https://github.com/wjhuang88/talos/pull/1409) passed [independent UI, security and API review](https://github.com/wjhuang88/talos/pull/1409#issuecomment-7826506524) and all [12 checks](https://github.com/wjhuang88/talos/actions/runs/50198371378). The [maintainer decision](https://github.com/wjhuang88/talos/commit/98a4322b9f1365ab241d16b24b508369a9e83abd) records the reviewed commit and tree. |
| Implementation PR | #1409 |
| Last Updated | 2026-12-18 |
| Handoff / Release Condition | Accepted both live entry points in [#1409](https://github.com/wjhuang88/talos/pull/1409). Keep #1189 open for release and migration. |

## Inventory and dependencies

The 385 iteration files at `ebd0f6bb` include I393 in Review. Record its [merged SDK acceptance](I393-sdk-languages.md#acceptance-on-2026-12-18) from #1406 before activating this work. Keep I164 paused and I249 Planned and deferred. Retain I277, I302 and I318 in Review for visual, Windows and physical keyboard checks. Keep the I324 production Git decision blocked. No other Blocked header surfaced. I334 and #1381 retain CLI and SDK parity, I340 and #1089 retain provider work, I359, I360 and I362 retain Computer and I363 retains Git. Keep these owners active on their own scopes. Recheck shared host files and the latest main before implementation.

[The Desktop plan](../roadmap/IMPLEMENTATION-ROADMAP.md#current-desktop-four-week-plan-2026-09-22) places live startup, tool permissions and durable sessions in the existing host. [I369](I369-local-discovery.md) provides Settings inspection. [I392](I392-saved-languages.md) excludes Desktop from saved CLI authority. [I393](I393-sdk-languages.md) supplies the one-session SDK entry point. Use its actual merged revision before activating this slice. Keep production release, first setup, desktop automation, publisher approval and final producer switch with their current owners.

## Deliverable

In the live Desktop binary, select a language set for a new task or choose packages when resuming a saved task. Review and accept each exact version in the task context. Verify the [acceptance cases](../backlog/active/PLUGIN-002-U-desktop-languages.md#acceptance) through the real builder and ordinary symbol tools. Keep tool approvals independent. Exercise default startup, pending selection, cancellation, failure, termination, resumption and stale results after a switch. Use the existing signed artifacts without requiring sibling sources or an interpreter at runtime.

## Validation and recovery

1. Check the actual live window in isolated profiles with both locales and a narrow layout. Exercise real producer packages in both orders with a local model fixture. Compare harmless known function names, a denied call and a built-in language. Inspect model inputs, durable history and diagnostics for private review data. Verify shutdown and lease release. Keep platform CI, local live-window evidence, manual device acceptance and production evidence distinct.
2. Update the [Desktop guide](../../crates/talos-desktop/README.md), both top-level READMEs, [local package guide](../reference/LOCAL-BUNDLES.md), [architecture](../reference/ARCHITECTURE.md) and [SDK contract](../reference/RUNTIME-SDK-CONTRACT.md). Run pinned formatting, locked default and Desktop feature tests, strict Clippy and relevant MSVC test compilation per [local development](../sop/LOCAL-DEV.md), workspace preflight and both governance validators. Require independent UI, API and security review, applicable native CI, Test Kit verification where triggered, and a distinct maintainer decision.
3. On a problem stop the affected session. Preserve workspaces, installed versions and receipts. Offer repair and a new deliberate choice. Withhold the feature if binding to the correct host or discarding a late decision cannot be demonstrated.

## Local verification on 2026-12-18

Started from the effective #1407 merge at `664dc8fe`. The [live window](../../crates/talos-desktop/README.md#choose-installed-languages-for-a-task) keeps the initial prompt until its own host reports successful admission. One private reply channel per SDK preview expires after five minutes. Host interruption discards the pending batch. An in-flight blocking read may finish later.

Used the 20 checked files from [plugin main](https://github.com/wjhuang88/talos-plugins/actions/runs/50141232770) and disposable trust only. Exercised the live Linux binary on a private X11 display with software rendering, isolated networking, an empty application PATH, separate profiles and a loopback model. No sibling checkout or interpreter is required by the application.

- Saw the English and Chinese UI including the 640 × 480 layout. Checked both language orders, a resumed task without a model call on restore, 0.3.0 first use, two function names and the Go built-in. A denied out-of-workspace symbol query left both guests waiting for first use. Later permitted queries initialized them. Checked model requests, workspace history and process output for private evidence.
- Declining the second package withheld the first submission. Changing Rust policy during review invalidated the batch. After admission, upgrading Rust to 0.3.1 retained the 0.3.0 lease. Disabling Rust and clearing the exclusion retired its route on the next query. Python and Go still worked. Switching released the previous leases and a new approval pinned 0.3.1. Closing released that lease.
- With an absent package, holding Enter on Send originally triggered a later ordinary submission under X11. Moving focus before review kept both Enter and Space at zero model requests. A held approval advanced to only the next package. Checked keyboard scrolling and cancellation. Changing the policy during restore left the transcript area empty. Choosing again sent only the new message.
- The X11 checkbox also changed repeatedly on keydown. Delegating its keyboard click to GPUI kept a held key from changing the selection before release.
- Ran locked Desktop feature tests, strict Clippy and the MSVC test cross-check with the pinned toolchain. The cross-check uses the pinned GPUI crate directory as an extra include root for the resource compiler. This evidence covers isolated Linux operation and compilation. Native CI, independent review and merge confirmation remain separate. No manual device, production signer or release acceptance is claimed.

## Acceptance on 2026-12-18

The reviewed commit `121693ff` in [#1409](https://github.com/wjhuang88/talos/pull/1409) merged at [`98a4322b`](https://github.com/wjhuang88/talos/commit/98a4322b9f1365ab241d16b24b508369a9e83abd). The tree and both parents matched. All [12 checks](https://github.com/wjhuang88/talos/actions/runs/50198371378) passed. Local preflight passed 6,224 tests with one existing ignore. The explicit Desktop build passed 128 tests, strict Clippy and the MSVC test cross-check.

Eleven isolated Linux window exercises covered the [cases above](#local-verification-on-2026-12-18), including held keys and failed restoration. The [producer run](https://github.com/wjhuang88/talos-plugins/actions/runs/50141232770) supplied the signed test inputs. The model ran on loopback. This host work leaves the producer, published Test Kit, first setup and Computer device acceptance with their existing owners.
