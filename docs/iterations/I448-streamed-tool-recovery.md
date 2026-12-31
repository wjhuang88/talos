# I448 Recover an undispatched streamed tool call

> Document status: Active
> Published plan date: 2026-12-31
> Baseline: c01b1603e4a6b1481374a7e271572d5e358aee3c
> Planned objective: Preserve earlier results when a model emits malformed tool arguments.
> MVP deliverable: A local Chat Completions stream corrects the failed call in one turn with one counted side effect and a redacted SDK event.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PROVIDER-010 / I448, bounded correction of undispatched native Chat Completions calls and safe SDK evidence |
| Claimed At | 2026-12-31 |
| Source Issue | #1641 |
| Governance Claim PR | #1644 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer requested unattended completion. Require independent review, CI and separate delegated decision for #1644. |
| Implementation PR | Not started |
| Last Updated | 2026-12-31 |
| Handoff / Release Condition | Verify the offline SDK, CLI, history, permission and failure cases on main before closure. |

## Selection and dependencies

Select only [PROVIDER-010](../backlog/active/PROVIDER-010-streamed-tool-recovery.md)
and its [acceptance cases](../backlog/active/PROVIDER-010-streamed-tool-recovery.md#acceptance).
The claim and activation take effect together on main after merge.
I402 supplies identity handling. Keep its unambiguous continuation rule.
No dependency on Bedrock, Search or standalone automation tracing.

Checked 439 numbered iterations and the index at `c01b1603e`. Leave
I164 and I404 paused, I249 deferred in Planned, I277, I302 and I318 in
Review, and I324 active with the Git decision blocked. No separate
Blocked header. Keep I363 with its owner after #1636, I446 on offline
Search and I447 on Bedrock. Preserve those independent scopes.
Handle #1632 separately after this slice.

## Unattended execution

Work mode: Standard. Deferred validation tracker: None.

The maintainer requested completion of both issues. Use the standing
unattended workflow for this isolated worktree, local commits, pushes,
issue sync, CI and separately reviewed merges. Work within the session
and shared workstation limits with Rust 1.99.0 and synthetic local
endpoints. No paid requests, release, migration of user data, deployment,
destructive actions or changes to the root guides.

1. A. After the claim merge, branch from that commit or newer main.
   Review API compatibility and reproduce the failure with an offline
   stream. Require evidence per index and tests for partial endings,
   explicit length, parse errors, split Chinese and transport failure.
2. B. Use A to enforce a finite same-turn correction budget. Prove the
   execution counts, admission and refusal, cancellation, redaction,
   uncertain delivery stop and session reopening with the SDK and a
   real CLI run. Preserve completed results even if recovery fails.
3. C. Update the [required guides](../backlog/active/PROVIDER-010-streamed-tool-recovery.md#required-reads).
   Run focused locked tests, Windows cross-checks, both governance
   validators and `./scripts/release_preflight.sh` with locked workspace
   tests. Require independent technical/API and security review,
   exact candidate CI, separate authorization, current ownership and
   verified main before recording the implementation SHA and closure.

Append evidence and the next gate here. Sync the Story, inventories,
Board, matrix and Issue in order. Retry transient infrastructure faults
on unchanged inputs. On ambiguous identity, delivery or authority stop
the affected path. Keep failed gates open in PROVIDER-010. Resume from
the recorded revision and first unmet check. Roll back the change as
one unit without reissuing operations.
