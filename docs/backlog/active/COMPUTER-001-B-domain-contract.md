# COMPUTER-001-B: Versioned desktop executor contract

Status: Active on claim merge

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | I356 desktop domain ADR, strict request/result schema, injected executor SPI and external mock conformance |
| Claimed At | 2026-12-08 |
| Source Issue | #1192 |
| Governance Claim PR | Pending |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested design and delivery of #1192; effective upon target-branch merge. |
| Implementation PR | Pending |
| Last Updated | 2026-12-08 |
| Handoff / Release Condition | Independently review API/security boundaries and merge verified public conformance before C and D. |

## Deliverable and acceptance

Use the [I355 findings](../../proposals/I355-desktop-backend-feasibility.md) and [Epic operation list](COMPUTER-001-managed-computer-use.md). Record a reviewed ADR for the operation vocabulary, session and observation identities, typed effect outcomes, bounds, version negotiation and ownership of domain fixtures versus the shared PLUGIN-002 carrier.

An external Rust consumer must be able to supply a mock executor and exercise the versioned domain API. Test valid operations and target kinds, malformed and oversized inputs, unknown operations, duplicate and unknown fields at every nesting level, version mismatch, stale identity, unsupported capability and indeterminate effect. Parse original bytes before a lossy map conversion. Document how SDK authors inject an executor and how C and D consume the same fixtures. Check default composition exposes no computer tool and starts no helper. Production admission, transport, real desktops and release remain with the parent slices. Validate using locked conformance tests, exact-head CI and independent security/API review.
