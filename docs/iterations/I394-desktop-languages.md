# I394 Choose installed Rust and Python for one Desktop task

Status: Active on merge of #1407

[PLUGIN-002-U](../backlog/active/PLUGIN-002-U-desktop-languages.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) connects live Desktop tasks to the embedded SDK. [ADR-142](../decisions/142-desktop-languages.md) and the claim take effect only on the reviewed governance merge.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-U explicit language selection and consent for a new or resumed live Desktop task |
| Claimed At | 2026-12-18 |
| Source Issue | #1189 |
| Governance Claim PR | #1407 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | #1407 requires independent UI, security and API review, applicable checks and a separate maintainer decision. Implementation requires its own review and decision. |
| Implementation PR | Not started |
| Last Updated | 2026-12-18 |
| Handoff / Release Condition | Verify both live entry points, signed guests, permission denial, local recovery and shutdown. |

## Inventory and dependencies

The 385 iteration files at `ebd0f6bb` include I393 in Review. Record its [merged SDK acceptance](I393-sdk-languages.md#acceptance-on-2026-12-18) from #1406 before activating this work. Keep I164 paused and I249 Planned and deferred. Retain I277, I302 and I318 in Review for visual, Windows and physical keyboard checks. Keep the I324 production Git decision blocked. No other Blocked header surfaced. I334 and #1381 retain CLI and SDK parity, I340 and #1089 retain provider work, I359, I360 and I362 retain Computer and I363 retains Git. Keep these owners active on their own scopes. Recheck shared host files and the latest main before implementation.

[The Desktop plan](../roadmap/IMPLEMENTATION-ROADMAP.md#current-desktop-four-week-plan-2026-09-22) places live startup, tool permissions and durable sessions in the existing host. [I369](I369-local-discovery.md) provides Settings inspection. [I392](I392-saved-languages.md) excludes Desktop from saved CLI authority. [I393](I393-sdk-languages.md) supplies the one-session SDK entry point. Use its actual merged revision before activating this slice. Keep production release, first setup, desktop automation, publisher approval and final producer switch with their current owners.

## Deliverable

In the live Desktop binary, select a language set for a new task or choose packages when resuming a saved task. Review and accept each exact version in the task context. Verify the [acceptance cases](../backlog/active/PLUGIN-002-U-desktop-languages.md#acceptance) through the real builder and ordinary symbol tools. Keep tool approvals independent. Exercise default startup, pending selection, cancellation, failure, termination, resumption and stale results after a switch. Use the existing signed artifacts without requiring sibling sources or an interpreter at runtime.

## Validation and recovery

1. Check the actual live window in isolated profiles with both locales and a narrow layout. Exercise real producer packages in both orders with a local model fixture. Compare harmless known function names, a denied call and a built-in language. Inspect model inputs, durable history and diagnostics for private review data. Verify shutdown and lease release. Keep platform CI, local live-window evidence, manual device acceptance and production evidence distinct.
2. Update the [Desktop guide](../../crates/talos-desktop/README.md), both top-level READMEs, [local package guide](../reference/LOCAL-BUNDLES.md), [architecture](../reference/ARCHITECTURE.md) and [SDK contract](../reference/RUNTIME-SDK-CONTRACT.md). Run pinned formatting, locked default and Desktop feature tests, strict Clippy and relevant MSVC test compilation per [local development](../sop/LOCAL-DEV.md), workspace preflight and both governance validators. Require independent UI, API and security review, applicable native CI, Test Kit verification where triggered, and a distinct maintainer decision.
3. On a problem stop the affected session. Preserve workspaces, installed versions and receipts. Offer repair and a new deliberate choice. Withhold the feature if binding to the correct host or discarding a late decision cannot be demonstrated.
