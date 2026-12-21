# I402 Preserve tool identity in Chat Completions streams

Status: Complete

Completion Commit: 4bb0c800e15eac5643222c4503324d734ee3b929

[PROVIDER-009](../backlog/active/PROVIDER-009-openai-sse-tool-call-identity.md) / [#1427](https://github.com/wjhuang88/talos/issues/1427) has no parent Epic. The deliverable is a working Chat Completions turn in Talos when a gateway uses empty placeholders while streaming a tool's arguments. Claim and activation take effect together on merge to `main`.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PROVIDER-009 preserve native Chat Completions tool identity and reject ambiguous continuations |
| Claimed At | 2026-12-21 |
| Source Issue | #1427 |
| Governance Claim PR | #1439 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer authorized [#1439](https://github.com/wjhuang88/talos/pull/1439) and [the implementation merge](https://github.com/wjhuang88/talos/pull/1440#issuecomment-7901848586) after checking [CI](https://github.com/wjhuang88/talos/actions/runs/50719216216/attempts/3), both governance validators, ownership and feedback. No second maintainer was available. |
| Implementation PR | #1440 |
| Last Updated | 2026-12-21 |
| Handoff / Release Condition | #1440 merged after verification of event order, fixed diagnostics, saved results and one execution per approved tool. |

## Inventory and scope

The 393 numbered iteration documents at `a4846cde` leave I164 paused and I249 Planned and deferred. Keep I277, I302 and I318 in Review for visual, Windows and keyboard evidence. I401 remains with the plugin owner for closeout in #1438. Keep I324 active with its Git decision blocked. Retain I334 (#1381) with the SDK owner, I340 (#1089) with provider authorization, I359, I360 and I362 with Computer and I363 with Git. No separate Blocked header. None owns this parser correction.

The maintainer selected this independent fix after the [intake](https://github.com/wjhuang88/talos/pull/1428). [Ashish Dhillon's #1429](https://github.com/wjhuang88/talos/pull/1429) identified the empty-value checks during comparison, storage and tool start. That PR closed unmerged to consolidate the full acceptance cases here. #1089 edits other diagnostics in the same file. Preserve its separate authorization and retry scope. Keep text protocols, other wire adapters, permissions, public APIs and release work unchanged.

## Acceptance and validation

1. Use the [story cases](../backlog/active/PROVIDER-009-openai-sse-tool-call-identity.md#验收条件) with a local `POST /chat/completions` and `LanguageModel::stream`. Check the full event sequence for empty, absent, null and repeated identities, interleaved calls, single-call index omission and the existing synthetic IDs. Exercise both `finish_reason=tool_calls` followed by `[DONE]` and `[DONE]` alone.
2. Reject conflicting nonempty IDs or names and ambiguous index omissions before dispatch. Distinguish these errors without logging wire values. Verify two approved mock tools each run once and both results survive a subsequent conflict or interrupted stream. Never replay a turn. The original Windows incidents lack raw frames and remain unattributed.
3. Exercise the rebuilt CLI against an isolated fixture. Update [provider protocols](../reference/PROVIDER-PROTOCOLS.md) and [terminal outcomes](../reference/PROVIDER-TERMINAL-OUTCOMES.md). Run locked Provider and Agent tests, strict Clippy, the [Windows MSVC cross-check](../sop/LOCAL-DEV.md) with tests, both governance validators, `./scripts/release_preflight.sh` and native CI. Record implementation evidence in the story and iteration before updating the derived views.
4. If attribution proves unsafe, stop the affected response and revert the parser change. Keep completed results and the existing permission and recovery boundaries. Hold the implementation PR for review.

## Implementation and local validation

On 2026-12-21, #1439 established the claim at `a4fe9760`. The implementation worktree advanced to `7d0d89e8`. The [parser](../../crates/talos-provider/src/openai_sse.rs) accumulates sparse indices independently, verifies the whole frame before announcing starts and shares one native call emission path across both terminal signals. A three-way merge of this file with #1089 at `fd3f82c6` was clean.

| Check | Result |
|---|---|
| [HTTP and session tests](../../crates/talos-provider/tests/openai_chat_tool_calls.rs) | All six passed. The original empty continuation failed on the baseline. Both terminal paths now emit one complete call per index. Two approved mock operations each ran once and both results survived conflict and EOF in separate runs. |
| `cargo test --locked -p talos-provider` and `cargo test --locked -p talos-agent` | 408 and 846 tests passed. The indexed fragment property also passed with `PROPTEST_CASES=1024`. |
| `cargo clippy --locked -p talos-provider --tests -- -D warnings` and `cargo xwin check --locked -p talos-provider --tests --target x86_64-pc-windows-msvc` | Both passed using Rust 1.99.0. Native Windows execution is a separate CI check. |
| [Rebuilt CLI and terminal fixture](../reference/PROVIDER-TERMINAL-OUTCOMES.md#deterministic-verification) | `RUST_LOG=error scripts/verify_i168_provider_terminal.sh "$CARGO_TARGET_DIR/debug/talos"` reported `completed_tool_result_seen=true` for OpenAI after checking the original `call_fixture` ID. |
| Linux workspace in `./scripts/release_preflight.sh` | Format, check and strict Clippy passed. The locked suite passed 6,264 tests on rerun. The existing isolated Git helper runs through its parent. The first attempt reported a sandbox stdin broken pipe in the Agent output preview test. The same test binary passed three isolated repeats and the full rerun without changes to the code or test settings. The cause is unconfirmed. |

An isolated `talos --print --provider fixture --model fixture --no-context` run read a temporary file. Both terminal paths returned one result for `call_a` and printed `two-step-ok`. ID conflict, name conflict and ambiguous index each stopped after one POST with a fixed diagnostic. In six more runs, two interleaved reads at indices 7 and 0 returned the correct file contents for both IDs. Normal completion, ID conflict and EOF in the second response each took exactly two requests under both terminal paths.

## Acceptance on 2026-12-21

[#1440](https://github.com/wjhuang88/talos/pull/1440) merged as [`4bb0c800`](https://github.com/wjhuang88/talos/commit/4bb0c800e15eac5643222c4503324d734ee3b929) with the same Git tree as `fbc326e1`. [All 12 checks](https://github.com/wjhuang88/talos/actions/runs/50719216216/attempts/3) passed. The [Windows](https://github.com/wjhuang88/talos/actions/runs/50719216216/job/156508909163) and [macOS](https://github.com/wjhuang88/talos/actions/runs/50719216216/job/156508909230) logs confirm all six stream and session tests and the indexed fragment property. The Linux sandbox and Windows Desktop tests passed on reruns of the same commit. The causes of their earlier failures remain unconfirmed.

Checking the full event sequence exposed a premature start in a mixed frame that failed later in the same frame. Buffering start notifications until validation finished fixed that case. The session test separately checked the two approved operations and their persisted results. No permission or retry policy changed.
