# OBS-003 Trace automation steps and preserve failure evidence

Status: Complete / Closed

Type: Product and API Story

Parent Epic: None

Source: [GitHub Issue #1632](https://github.com/wjhuang88/talos/issues/1632)

A Rust host runs an automation script without an agent, model,
provider, API key or chat session. A submit action times out. Before
a retry, navigation or cleanup changes the page, the host needs to
record the original error and what it knows about delivery. A missing
response alone cannot tell the operator whether submission succeeded.

## Scope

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
browser or GUI framework. Keep the protocol types in talos-core, the
standalone facade in talos-runtime and the optional event adapter
compatible with talos-plugin. No changes to existing hook dispatch.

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

## Acceptance and boundaries

Select all three [requested checks](#requested-checks) for
[I449](../../iterations/I449-automation-traces.md). Use an independent
Rust entry point in talos-runtime. Accept direct events and correlate
actual proposal and observation hooks without trusting either as proof
of delivery. A closed, versioned event records only typed facts. Keep
optional diagnostic links separate from chat. No provider, API key,
session, model, browser or running Agent is required.

Given a failed attempt, when the host calls the failure barrier,
record its cause before collection. Return control within the budget.
Given one submission with a lost response, when the collector fails,
preserve the original timeout and an unknown outcome. Given an
interrupted process, when a new reader opens the same scope, show
committed steps and gaps. Verify each case offline.

The host keeps the original error, delivery judgment, authorization,
retry and cleanup. Record the failure before starting any authorized
asynchronous collection. Bound the wait and report missing evidence on
refusal, unsafe input, stall, crash or storage error. Never initiate an
operation or infer its success. Exclude free text, credentials, raw
images, payloads, automatic uploads, model disclosure and routine logging.
Use typed references for separately authorized, redacted objects.

Bound retained steps, encoded bytes and age, including failure evidence.
Prefer recent failure context under pressure. Report gaps and clean up
temporary data on success. Persistence requires an explicit host-approved
private location. Isolate accounts and runs, reject ambiguous records
and recover committed events after real process interruption.

Update the [SDK guide](../../reference/RUNTIME-SDK-CONTRACT.md) and the
[external Rust consumer](../../../tests/fixtures/runtime-sdk-external/src/main.rs).
Keep residuals here and in #1632 until verified closeout. Leave
MCP-004, TOOL-036, OBS-002 and existing hook dispatch unchanged.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | OBS-003 / I449, standalone Rust automation tracing, failure collection, bounded retention and local recovery |
| Claimed At | 2026-12-31 |
| Source Issue | #1632 |
| Governance Claim PR | #1647 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer delegated unattended delivery. [Independent technical, API and security reviews](https://github.com/wjhuang88/talos/pull/1649#issuecomment-8256908306), [CI](https://github.com/wjhuang88/talos/actions/runs/52982806800) and [separate merge decision](https://github.com/wjhuang88/talos/pull/1649#issuecomment-8258581018) for #1649. |
| Implementation PR | #1649 |
| Last Updated | 2026-12-31 |
| Handoff / Release Condition | Verify all three external acceptance cases on main, review data boundaries and record the delivery SHA. |

## Required reads

Read the [request](https://github.com/wjhuang88/talos/issues/1632),
[SDK contract](../../reference/RUNTIME-SDK-CONTRACT.md),
[hook events](../../../crates/talos-plugin/src/event.rs),
[event boundary](../../decisions/006-event-architecture-boundary.md) and
[structured diagnostics intake](OBS-002-structured-diagnostics-contract.md).
Compare [MCP recovery](MCP-004-remote-transport-recovery.md) and
[command output retention](TOOL-036-command-output-retention.md)
for delivery uncertainty and retention. Both keep their existing scope.

## Implementation candidate

The [SDK guide](../../reference/RUNTIME-SDK-CONTRACT.md#trace-a-script-without-an-agent)
and [external example](../../../tests/fixtures/runtime-sdk-external/src/automation.rs)
cover all three scenarios. See [I449](../../iterations/I449-automation-traces.md#local-verification)
for the commands and checks. The host retains its original error,
authority, application logic and responsibility for stored objects.
Only the latest update of each retained attempt is in the snapshot.
The bounded receiver can observe earlier updates.

The host must revisit inactive archives for expiration. Blocking
native extensions require process isolation for forced termination.
No browser integration, release, automatic export, permission or
default changes.

## Verified merge

Completion Commit: 20c1d8b6e6edb8dcc9ad648f4dc47284ee05c7fd

[PR #1649](https://github.com/wjhuang88/talos/pull/1649) delivered the standalone Rust recorder and
[offline consumer](../../../tests/fixtures/runtime-sdk-external/src/automation.rs).
The consumer verified capture before a host retry, one submission with
an uncertain outcome and recovery of the committed steps after process
termination. See the [mainline evidence](../../iterations/I449-automation-traces.md#verified-merge)
and [ADR-179](../../decisions/179-automation-traces.md).

All three checks passed. A diagnostic alone cannot confirm delivery.
The host keeps the original error, authorizes collectors, redacts
evidence and controls access to artifacts. See the
[SDK guide](../../reference/RUNTIME-SDK-CONTRACT.md#trace-a-script-without-an-agent)
for timing, recovery and retention limits.
