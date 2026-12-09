# COMPUTER-001-B: Versioned desktop executor contract

Status: Complete

Completion Commit: f7da92e72326eeafc3a47d4d4c81d86dfa2d0f2c

Validation: independently reviewed implementation and passing CI in [#1214](https://github.com/wjhuang88/talos/pull/1214).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | I356 desktop domain ADR, strict request/result schema, injected executor SPI and external mock conformance |
| Claimed At | 2026-12-08 |
| Source Issue | #1192 |
| Governance Claim PR | #1213 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested design and delivery of #1192; effective upon target-branch merge. |
| Implementation PR | #1214 (merged) |
| Last Updated | 2026-12-08 |
| Handoff / Release Condition | Independently review API/security boundaries and merge verified public conformance before C and D. |

## Deliverable and acceptance

Use the [I355 findings](../../proposals/I355-desktop-backend-feasibility.md) and [Epic operation list](COMPUTER-001-managed-computer-use.md). Record a reviewed ADR for the operation vocabulary, session and observation identities, typed effect outcomes, bounds, version negotiation and ownership of domain fixtures versus the shared PLUGIN-002 carrier.

An external Rust consumer must be able to supply a mock executor and exercise the versioned domain API. Test valid operations and target kinds, malformed and oversized inputs, unknown operations, duplicate and unknown fields at every nesting level, version mismatch, stale identity, unsupported capability and indeterminate effect. Parse original bytes before a lossy map conversion. Document how SDK authors inject an executor and how C and D consume the same fixtures. Check default composition exposes no computer tool and starts no helper. Production admission, transport, real desktops and release remain with the parent slices. Validate using locked conformance tests, exact-head CI and independent security/API review.

Before B acceptance, compare versioned request, success and typed-error fixtures with PLUGIN-002 stage 0. List which fields belong to the domain and which belong to the shared carrier. Record the same fixture revision and compatibility conclusion or outstanding conflicts in both owners. Resolve incompatible assumptions before freezing the domain fixtures; stage 5 transport implementation remains separately owned.

## I356 domain payload compatibility

Fixture revision `d1df3c93` contains the [v1 payloads](../../../crates/talos-core/tests/fixtures/computer/v1). The domain owns the version, operation, session/window tokens, completed result and stale-target error. Stage 0 retains correlation, framing, authentication and transport negotiation; none of the three fixtures carries these fields. The external executor test consumes the same request with live and replaced mock targets. This establishes compatibility with the documented ownership split. Byte-level carrier interoperability remains pending its implementation and stage 5 tests.
