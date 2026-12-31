# I449 Standalone automation traces and failure evidence

> Document status: Active
> Published plan date: 2026-12-31
> Baseline: 58d7e2a92a00d80c89a0b8bf60e5567c7eb92391
> Planned objective: Let a Rust host keep failure evidence before changing the scene.
> MVP deliverable: An offline external Rust example records independent attempts, a lost response and recovery after process termination.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | OBS-003 / I449, standalone Rust automation tracing, failure collection, bounded retention and local recovery |
| Claimed At | 2026-12-31 |
| Source Issue | #1632 |
| Governance Claim PR | #1647 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer delegated unattended completion. Require independent review, CI and a separate decision for #1647. |
| Implementation PR | Not started |
| Last Updated | 2026-12-31 |
| Handoff / Release Condition | Verify all three external acceptance cases on main, review data boundaries and record the delivery SHA. |

## Selection and dependencies

Select [OBS-003](../backlog/active/OBS-003-automation-traces.md)
and its [three external checks](../backlog/active/OBS-003-automation-traces.md#requested-checks).
The claim and activation take effect together on main after merge.
Follow [the required reads](../backlog/active/OBS-003-automation-traces.md#required-reads).
Keep ADR-006's local event boundary and the existing hook and permission
semantics. No dependency on a provider, plugin release, user data,
browser implementation, session actor or a global event bus.

At `58d7e2a92`, checked all 440 numbered iteration files,
the historical index, open PRs, remote branches and #1632. Keep I164
and I404 paused, I249 deferred in Planned, and I277, I302 and I318 in
Review. Preserve active I324 with its Git decision blocked. No separate
Blocked header. Leave I363 in progress, I446 on Search and I447 on
Bedrock with their owners. Close I448 first using the verified #1646
merge. No competing recorder implementation, claim or dependency.

## Unattended execution

Work mode: Standard. Deferred validation tracker: None.

Use the sole maintainer's unattended authorization for isolated local
work, commits, pushes, Issue updates, CI and separately reviewed merges
within this session and shared workstation limits. Use pinned Rust
1.99.0, offline fixtures and disposable directories. No deployments,
tags, release, root guide edits, new native dependencies or changes
to real user data. Use existing Rust libraries and an explicitly
selected local directory with suitable access controls. If a local
capability cannot be obtained, report the gap and preserve the
application's result. Never fall back to an ambient storage root.

1. A. After the effective claim, branch from that commit or newer main.
   Establish the API, privacy and lifecycle decision. Exercise direct
   and hook reports, ordering, correlation, parent, duration, explicit
   delivery, cancellation and optional local receivers. Validate the
   versioned representation and absence of implicit collection or I/O.
2. B. Build on A. Preserve the original failure before bounded,
   authorized collection. Exercise cleanup order, host retry, exactly
   one submission with unknown outcome, denial, unsafe evidence, stalled
   and failed collectors and a failed receiver. Preserve separate
   attempts and verify safe typed evidence. Do not perform a retry.
3. C. Build on A and B. Test limits on retained steps, bytes and age,
   failure retention, successful cleanup, storage failure and private
   account and run separation. Interrupt a real process and recover
   committed records, identifying gaps without replay or disclosure.
4. D. Update [the SDK contract](../reference/RUNTIME-SDK-CONTRACT.md)
   and a standalone mode in the independent external Rust fixture.
   Run all three scenarios without a provider, locked focused tests,
   the SDK feature matrix, Windows MSVC cross-check, governance and
   claim validators and the full locked workspace preflight. Require
   independent technical/API and security review, exact candidate CI,
   separate authorization and verified main before closure.

Record results and next steps here. Sync the Story, indexes, Board,
matrix and Issue in order. Retry transient infrastructure failures
on unchanged inputs. Stop the affected path on ambiguous authority
or invalid state. Keep failed criteria in OBS-003. Resume at the first
unmet gate using the recorded revision. Roll back the slice as a unit
without touching host evidence or replaying business actions.
