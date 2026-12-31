# PROVIDER-010 Recover malformed streamed tool arguments

Status: Complete / Closed

Source: [GitHub Issue #1641](https://github.com/wjhuang88/talos/issues/1641)

Type: Product and API Story

Parent Epic: None

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PROVIDER-010 / I448, bounded correction of undispatched native Chat Completions calls and safe SDK evidence |
| Claimed At | 2026-12-31 |
| Source Issue | #1641 |
| Governance Claim PR | #1644 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer delegated unattended delivery. [Independent technical, API and security reviews](https://github.com/wjhuang88/talos/pull/1646#issuecomment-8248048468), [CI](https://github.com/wjhuang88/talos/actions/runs/52926398966) and [separate merge decision](https://github.com/wjhuang88/talos/pull/1646#issuecomment-8250075602) for #1646. |
| Implementation PR | #1646 |
| Last Updated | 2026-12-31 |
| Handoff / Release Condition | Verify the offline SDK, CLI, history, permission and failure cases on main before closure. |

## User and scope

A Windows host lost a long turn after earlier tools had returned
receipts. The parser reported invalid JSON. The original stream is
unavailable, so its cause remains unknown. Let a host finish a turn
when the model can correct an undispatched call safely.

Use the existing Chat Completions index and identity checks. Classify
each assembled call before execution. Separate provider evidence in
talos-provider and talos-core from correction policy in talos-agent.
Expose safe events through the runtime SDK. Keep the normal validation,
permission, cancellation and durable session paths. Changes to public
types require compatibility review and a documented migration for
any break. No JSON guessing, replay of a turn, fabricated tool results,
new credentials, other protocols or changes to global retry policy.

## Acceptance

- Given a successful side effect and then invalid JSON with a tool
  finish, when the model corrects just the failed call in the same
  turn, the first effect occurs once, the invalid call never runs and
  the corrected call undergoes normal validation and approval.
- Given interleaved calls and split UTF-8, when one argument fails,
  preserve valid pairs and earlier receipts across reopen. Reject
  ambiguous identities and replay attempts. Stop for verification if
  delivery is uncertain. Cancel promptly and bound repeated failures
  with an actionable structured outcome.
- Given malformed JSON, explicit length, missing terminal frame,
  transport failure or insufficient evidence, when the host observes
  the stream, distinguish those observations without inferring cause.
  Include available finish reason, index, byte and fragment counts,
  parse category and position, dispatch and correction count. Keep
  raw arguments, bodies and credentials out of feedback, diagnostics
  and logs. Test with sensitive sentinels.

## Required reads

Read [PROVIDER-009](PROVIDER-009-openai-sse-tool-call-identity.md),
[ADR-021](../../decisions/021-tool-call-protocol-architecture.md),
[ADR-039](../../decisions/039-runtime-event-semantic-single-flow.md),
[ADR-062](../../decisions/062-typed-provider-retry-progress.md),
[ADR-130](../../decisions/130-tool-failure-feedback.md) and
[ADR-135](../../decisions/135-consecutive-tool-calls.md).
Check [the parser](../../../crates/talos-provider/src/openai_sse.rs)
and [public stream fixture](../../../crates/talos-provider/tests/openai_chat_tool_calls.rs).
Update [protocols](../../reference/PROVIDER-PROTOCOLS.md),
[terminal outcomes](../../reference/PROVIDER-TERMINAL-OUTCOMES.md)
and [SDK guidance](../../reference/RUNTIME-SDK-CONTRACT.md).

Use [I448](../../iterations/I448-streamed-tool-recovery.md) for the
offline validation matrix and execution evidence. Keep unmet criteria
here and in #1641. Update derived views only after the owners.

## Implementation candidate

[ADR-177](../../decisions/177-streamed-tool-recovery.md) and the
[I448 checks](../../iterations/I448-streamed-tool-recovery.md#local-verification)
cover `0bddea74ccfa86ac6ea99262760d21f0090842e9` including the changes in `c49e2dd1a`.
The adapter classifies complete native calls by index. The agent
requests only the failed set and rejects replays. The SDK exposes
bounded progress evidence. Completion awaits reviewed integration,
current main and the closure record. No paid provider or user data.

The [second review](../../iterations/I448-streamed-tool-recovery.md#second-independent-review)
led to `f850eb022fe38f9da7157590b96938a0602a6682`. It preserves the
per-batch image limit and rejected outcome evidence and rechecks
the operation actually entering the permission pipeline.

## Verified merge

Completion Commit: 58d7e2a92a00d80c89a0b8bf60e5567c7eb92391

[PR #1646](https://github.com/wjhuang88/talos/pull/1646) delivered the corrected native path, the SDK
event and the offline CLI and Rust fixtures. See the [verified
results](../../iterations/I448-streamed-tool-recovery.md#verified-merge)
and [ADR-177](../../decisions/177-streamed-tool-recovery.md).
The recovery budget is one model request for at most 16 calls in the
affected batch. A missing outcome still requires operator verification.
The Windows incident lacked its original stream. Its cause remains
unknown. No outstanding acceptance item in #1641.
