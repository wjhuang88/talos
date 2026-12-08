# COMPUTER-001-C: Managed desktop host admission and projection

Status: Active upon claim merge after B delivery

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | I357 opt-in ComputerHost and ManagedComputerTool, permission-bound preparation, dispatch, cancellation and safe projection |
| Claimed At | 2026-12-08 |
| Source Issue | #1192 |
| Governance Claim PR | Pending |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested full #1192 delivery. Effective on main after B implementation and claim merge. |
| Implementation PR | Pending |
| Last Updated | 2026-12-08 |
| Handoff / Release Condition | Merge independently reviewed host implementation and acceptance evidence; transfer native platform and carrier qualification to D–I. |

## Acceptance

Use the reviewed B domain contract and an injected counting executor. Exercise the host through the managed tool entry point. Admission consumes bounded original bytes; legacy decoded maps cannot establish original-byte integrity. Prepare one immutable action with its exact payload, session, observation and target. Separate permission facets cover startup/probe, inventory, capture, model disclosure, semantic action, input and focus. Installation and generic workspace permission confer no grant. Consume approval at most once and recheck expiry, generation and revocation immediately before delegation. The executor remains responsible for binding the target at effect time.

Test denied, expired, stale, revoked and cancelled-before-dispatch requests with zero executor calls. Interleave competing input and revocation using deterministic synchronization; serialize input per desktop and preserve partial or indeterminate outcomes after dispatch, including disconnect. Verify no automatic replay. Apply image dimensions, encoding and byte budgets and permission for model disclosure before moving ephemeral images into PreparedExecutionOutput. Verify transcript, logs and durable projections omit image bytes and sensitive input. Require typed refusal and bounded shutdown when the injected executor fails. Default compositions remain inert.

Document host embedding, supported permission outcomes and evidence limitations in the SDK reference. Validate locked focused tests and applicable preflight, independent API/security review and exact-head CI. G owns actual product composition and E/F own device qualification.
