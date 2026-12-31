# OBS-003 Trace automation steps and preserve failure evidence

Status: Intake / Unclaimed

Source: [GitHub Issue #1632](https://github.com/wjhuang88/talos/issues/1632)

A Rust host runs an automation script without an agent, model,
provider, API key or chat session. A submit action times out. Before
a retry, navigation or cleanup changes the page, the host needs to
record the original error and what it knows about delivery. A missing
response alone cannot tell the operator whether submission succeeded.

## Scope to refine

- Accept direct reports and optional plugin hook events. Correlate a
  versioned event with its run, step, parent, attempt, sequence, timing
  and cancellation. Allow independent sinks and optional links to
  session diagnostics without requiring a chat history entry.
- Distinguish unsent actions, uncertain outcomes after dispatch,
  confirmed success and explicit failure. The recorder must never
  retry or replay an operation.
- Record the error first. Give an authorized asynchronous collector a
  bounded interval before retry, navigation or cleanup. If collection
  stalls, fails or lacks permission, record the reason for missing
  evidence and preserve the original failure.
- Limit retained steps, bytes and age. Preserve recent failure evidence,
  clean up temporary data on success and isolate runs and accounts.
  Optional persistence should recover committed steps after interruption
  and identify gaps. Use typed references for large evidence.
- Redact before storage and skip anything that cannot be handled
  safely. Keep credentials, screenshots, page contents and request or
  response bodies out of default collection. No automatic uploads,
  model disclosure or copying evidence into ordinary logs.

The host controls browser integration, authorization, interpretation,
display and export. Keep the requested SDK independent of any particular
browser or GUI framework. This entry records the request only. API,
storage and permission decisions, assignment and scheduling remain open.

## Requested checks

1. Use an offline external Rust example. Fail a lookup, collect evidence
   before cleanup, then let the host retry successfully. Inspect each
   attempt separately.
2. Lose the reply after one submission. Keep the result uncertain and
   the application counter at one. A stalled or failing collector must
   preserve the original timeout and allow a bounded exit.
3. Interrupt and restart the process. Read committed steps, exercise
   retention and account isolation, check that sensitive fields never
   reach disk and verify that disabled collection creates no extra files.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Intake for step tracing and failure evidence in standalone automation |
| Claimed At | Not applicable |
| Source Issue | #1632 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-31 |
| Handoff / Release Condition | Refine the lifecycle, authorization and retention contract before selection. |

## Required reads

Read the [request](https://github.com/wjhuang88/talos/issues/1632),
[SDK contract](../../reference/RUNTIME-SDK-CONTRACT.md),
[hook events](../../../crates/talos-plugin/src/event.rs),
[event boundary](../../decisions/006-event-architecture-boundary.md) and
[structured diagnostics intake](OBS-002-structured-diagnostics-contract.md).
Compare [MCP recovery](MCP-004-remote-transport-recovery.md) and
[command output retention](TOOL-036-command-output-retention.md)
for delivery uncertainty and retention. Both keep their existing scope.
