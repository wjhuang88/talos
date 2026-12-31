# ADR-177 Correction of undispatched Chat Completions calls

Status: Accepted on merge of #1646 for [I448](../iterations/I448-streamed-tool-recovery.md) / [#1641](https://github.com/wjhuang88/talos/issues/1641)

## Decision

The native Chat Completions adapter supplies this evidence. Other trusted
adapters need the same guarantees before opting in. Preserve [the tool protocol](021-tool-call-protocol-architecture.md)
and I402 index rules. At a tool finish or bare end marker, separate
invalid JSON from valid siblings before dispatch. Keep rejected routing
fields private. Never complete, execute or persist a guessed call.
A length limit, transport error, ambiguous identity or missing terminal
frame must stop the affected batch. An incomplete JSON string alone
cannot identify the cause.

Allow one correction request per user turn. This bounds additional
model cost independently of [HTTP retries](062-typed-provider-retry-progress.md).
Use a temporary budgeted instruction and the failed tools' definitions.
Keep valid tool results paired in ordinary history. Reject unrelated
calls, duplicate executions, changed authority or an uncertain prior
effect. Recheck any replacement through normal admission, including
original-byte checks on protected tools. A model response cannot
authorize execution. Cancellation remains available through the session.

## Cost and uncertainty

Limit the affected batch to 16 calls to bound temporary feedback,
comparisons and the number of cancellation snapshots. Serialize
dispatch within these batches. Record each completed pair before the
next approval. Share the single image quota across the whole response.
Keep mixed Computer responses ineligible even if only one valid call
survives. Do not split private signed continuations. This local policy
leaves the ordinary turn count unchanged. Apply normal context admission
after adding the report.
Require fresh IDs and preserve the order of the rejected indices.
Reject hook redirection or skipping during the bound batch.

Use the existing execution ledger with the repetition key for the actual
admitted input. Check again after final normalization before approval
and atomically during reservation. If a result hook rejects a receipt
after dispatch, retain only a fixed statement of the tool's reported
success or uncertain outcome. Stop before admitting another sibling.
Mark all operations admitted through correction as protected
for the rest of that turn. Fresh IDs cannot bypass this check. This is a
narrow exception to [ADR-135](135-consecutive-tool-calls.md). A new turn
or unrelated call retains its ordinary repetition rules. A semantically
equivalent request with different inputs may look different to the ledger.
The tool interface cannot prove that an admitted error had no external
effect. Stop automatic correction when such an error is present and
ask for verification. Never infer the original Windows incident's cause
from an offline reproduction.

## API and rollback

Use additive variants of the non-exhaustive invocation and Agent
event enums. Only adapter evidence can initiate correction. Project
numeric facts and closed classifications on the existing
[ordered event stream](039-runtime-event-semantic-single-flow.md).
Exhaustive readers of serialized events must tolerate a new progress
type before upgrading. No persisted message, configuration, credential
or approval migration. Revert the slice together to restore terminal
failure on invalid arguments without reissuing requests.
