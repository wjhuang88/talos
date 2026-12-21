# WEB-007: Optional Host-Executed Managed Browser Tool Core

| Field | Value |
|---|---|
| Story ID | WEB-007 |
| Type | Architecture / API / Security Intake |
| Priority | P1 |
| Status | Intake / Unclaimed |
| Source | GitHub Issue #452 |
| Selected Iteration | None |
| Implementation PR | Not started |

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Not assigned |
| Claimed At | Not applicable |
| Source Issue | #452 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-08-31 |
| Handoff / Release Condition | Resolve intake, relationship to WEB-005, public API/schema and security boundary before selecting an implementation iteration. |

## Intake Boundary

Issue #452 proposes an optional, unregistered-by-default native browser-tool core backed by a
host-supplied executor. Talos owns contract admission, permission integration and safe projection.
Hosts/executors retain credentials, browser lifecycle, process and site-policy authority; the
adapter never retries. This parent owner records V1/native intake only; it does not itself
authorize implementation, dependency, release, publication, or default-profile change. The
independently owned v2 child WEB-007-F may implement only its selected opt-in host slice after
its effective claim.

For V1 and native delivery, the relationship with WEB-005, exact crate/feature boundary, request
schema, safe projections, executor failure isolation, and downstream consumer validation remain
unresolved intake decisions. They do not block the separately negotiated v2 host contract in
WEB-007-F, whose selected I295 iteration and effective Collaboration Claim are required before
implementation. This delegation does not mark V1 or a native browser delivered.

## Required Reads

- `docs/sop/REQUIREMENT-INTAKE.md`
- `docs/backlog/active/WEB-005-browser-session-continuity-research.md`
- `docs/backlog/active/TOOL-014-conditional-tool-backends.md`
- `docs/sop/AGENT-COLLABORATION.md`

## Status Reconciliation

This owner was created solely to reconcile open Issue #452 with the project owner matrix. It does
not supersede WEB-005 or reserve an implementation owner.

## Frame-Aware Child Intake

[WEB-007-F](WEB-007-F-frame-aware-contract.md) owns #618 / #520 Request B frame identity,
origin permission, stale-reference boundaries and shared acceptance fixtures. I295 proposes an
Active / Claimed state in #669, ineffective until merge; ADR-086 remains Proposed until governance
acceptance. Process carrier and native-browser delivery must consume the accepted contract rather
than invent their own frame authorization. Parent #452 V1 is not silently expanded by this child.

## External host example

[I295](../../iterations/I295-web007f-frame-aware-browser-contract.md) delivered the opt-in
frame-aware contract in #683. [WEB-007-F1](WEB-007-F1-browser-host-lock.md#acceptance-on-2026-12-15) restored the
independent consumer in [#1331](https://github.com/wjhuang88/talos/pull/1331) at `e9b6d7cf`. This follow-up
leaves V1, process transport, real browser qualification and the receiving
[plugin task](https://github.com/wjhuang88/talos-plugins/issues/9) open.

## Interactive executor handoff

The [2026-12-16 handoff](PLUGIN-002-official-bundle-delivery.md#native-plugin-ownership-on-2026-12-16) transfers the requirements to talos-plugins #9. Select the backend and implement the official executor there in a separate iteration. WEB-007 retains host compatibility, frame and origin authorization, cancellation, projection and integrated browser acceptance. Keep [read-only retrieval](../../../crates/talos-tools/src/browser_page.rs) under #508. Neither that connector nor the external example supplies the interactive backend.
