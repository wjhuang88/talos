# I402 Preserve tool identity in Chat Completions streams

Status: Active

[PROVIDER-009](../backlog/active/PROVIDER-009-openai-sse-tool-call-identity.md) / [#1427](https://github.com/wjhuang88/talos/issues/1427) has no parent Epic. The deliverable is a working Chat Completions turn in Talos when a gateway uses empty placeholders while streaming a tool's arguments. Claim and activation take effect together on merge to `main`.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PROVIDER-009 preserve native Chat Completions tool identity and reject ambiguous continuations |
| Claimed At | 2026-12-21 |
| Source Issue | #1427 |
| Governance Claim PR | #1439 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer authorized [#1439](https://github.com/wjhuang88/talos/pull/1439) after CI, both governance checks and a final ownership and feedback check. A separate implementation PR requires review. |
| Implementation PR | Not started |
| Last Updated | 2026-12-21 |
| Handoff / Release Condition | Verify event order, redacted failures, two completed results and one execution per approved tool. Keep #1427 open through implementation review. |

## Inventory and scope

The 393 numbered iteration documents at `a4846cde` leave I164 paused and I249 Planned and deferred. Keep I277, I302 and I318 in Review for visual, Windows and keyboard evidence. I401 remains with the plugin owner for closeout in #1438. Keep I324 active with its Git decision blocked. Retain I334 (#1381) with the SDK owner, I340 (#1089) with provider authorization, I359, I360 and I362 with Computer and I363 with Git. No separate Blocked header. None owns this parser correction.

The maintainer selected this independent fix after the [intake](https://github.com/wjhuang88/talos/pull/1428). [Ashish Dhillon's #1429](https://github.com/wjhuang88/talos/pull/1429) identified the empty-value checks during comparison, storage and tool start. That PR closed unmerged to consolidate the full acceptance cases here. #1089 edits other diagnostics in the same file. Preserve its separate authorization and retry scope. Keep text protocols, other wire adapters, permissions, public APIs and release work unchanged.

## Acceptance and validation

1. Use the [story cases](../backlog/active/PROVIDER-009-openai-sse-tool-call-identity.md#验收条件) with a local `POST /chat/completions` and `LanguageModel::stream`. Check the full event sequence for empty, absent, null and repeated identities, interleaved calls, single-call index omission and the existing synthetic IDs. Exercise both `finish_reason=tool_calls` followed by `[DONE]` and `[DONE]` alone.
2. Reject conflicting nonempty IDs or names and ambiguous index omissions before dispatch. Distinguish these errors without logging wire values. Verify two approved mock tools each run once and both results survive a subsequent conflict or interrupted stream. Never replay a turn. The original Windows incidents lack raw frames and remain unattributed.
3. Exercise the rebuilt CLI against an isolated fixture. Update [provider protocols](../reference/PROVIDER-PROTOCOLS.md) and [terminal outcomes](../reference/PROVIDER-TERMINAL-OUTCOMES.md). Run locked Provider and Agent tests, strict Clippy, the [Windows MSVC cross-check](../sop/LOCAL-DEV.md) with tests, both governance validators, `./scripts/release_preflight.sh` and native CI. Record implementation evidence in the story and iteration before updating the derived views.
4. If attribution proves unsafe, stop the affected response and revert the parser change. Keep completed results and the existing permission and recovery boundaries. Hold the implementation PR for review.
