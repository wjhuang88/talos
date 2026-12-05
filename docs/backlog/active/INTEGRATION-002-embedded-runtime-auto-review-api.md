# INTEGRATION-002: Embedded Runtime Auto Review API

**Status**: Complete
**Type**: Runtime SDK / Product API Story
**Parent Epic**: None

Completion Commit: 4096be765c85bf535af95d72e76b4fbc6f661932

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | #623 / I349 host-configured embedded Auto review under ADR-109 |
| Claimed At | 2026-12-02 |
| Source Issue | #623 |
| Governance Claim PR | #1141 |
| Authorization Mode | Independent review |
| Authorization Evidence | Independent API/security review passed on 765c1ceafdd1f1ea2b619b23329221c3d4001339; CI #5116 passed all 12 jobs. |
| Implementation PR | #1142 (merged) |
| Last Updated | 2026-12-05 |
| Handoff / Release Condition | Implementation merged at 4096be765c85bf535af95d72e76b4fbc6f661932. Published SDK verified: talos-runtime 0.11.5. Issue closure follows closeout merge. |

## Goal And Boundary

Expose a supported `talos-runtime` API that lets an embedding host explicitly compose the existing
model-assisted Auto review, its bounded policy/context, and an existing human `ApprovalHandler`.
The Runtime must not read CLI configuration implicitly, grant permissions by default, or require
the host to depend on `talos-cli`/`talos-tui` or construct internal actors.

## Implementation scope

- Public builder/configuration types for explicit Auto enable/disable and session state.
- Host-selected evaluator model, risk scope, budget, and restricted context.
- Fail-closed fallback to the host's human handler for uncertainty, timeout, cancellation,
  invalid/unavailable model responses, and unsupported risk classes.
- Redacted, typed review outcome events bound to the session and tool call.
- Compatibility for existing builder calls when Auto is not configured.

## Exclusions

No default authorization, CLI global-config loading, new permission policy, browser/MCP/business
operation expansion, implicit durable grants, recursive tool calls.

## Dependencies And Decisions

- Existing Runtime approval-handler and headless policy contracts.
- PERM-007 / ADR-064 and the shared bounded model-invocation contracts.
- A new ADR/API contract must define public types, lifecycle invalidation, exact-once consumption,
  redaction, and semver migration before the story becomes Ready.

## Acceptance For Refinement

- [ ] Owner identifies affected crates and public API surface.
- [ ] Given Auto is not configured, existing Runtime approval behavior remains unchanged.
- [ ] Given Auto is explicitly configured, uncertain/unsupported/error outcomes reach human approval
      or deny when no human handler exists.
- [ ] Session/account/policy changes invalidate in-flight and cached decisions.
- [ ] Typed outcome events expose no secrets or model reasoning.
- [ ] API examples, migration notes, focused tests, security/API review, and release evidence are
      listed before implementation claim.

## Required Reads

- Issue [#623](https://github.com/wjhuang88/talos/issues/623)
- `docs/backlog/active/RUNTIME-001-embeddable-agent-runtime-api.md`
- `docs/decisions/064-*.md` (ADR-064 Runtime/embedding boundary)
- `docs/backlog/active/PERM-007-F-generic-shell-effect-classification.md`
- `docs/sop/REQUIREMENT-INTAKE.md`

## Residual

This is separate from the completed I286 Desktop provider-failure evidence and from I287/H6. No
Desktop four-week status changes are implied.

## Implementation evidence

[PR #1142](https://github.com/wjhuang88/talos/pull/1142) merged after independent API/security review and [CI #5116](https://github.com/wjhuang88/talos/actions/runs/47120128350). The named CLI parity test and both embedded SDK integration tests passed with Rust 1.99.0. The SDK contract and approval example on main describe the host configuration and fallback behavior.

## SDK publication evidence (2026-12-05)

The maintainer supplied terminal evidence from direct crates.io archive downloads: 0.11.3 and 0.11.4 returned HTTP 404; 0.11.5 downloaded and extracted successfully. Its src/lib.rs contains `pub struct RuntimeAutoEvaluator` at line 700 and `pub fn auto_evaluator` at line 1526. This is maintainer-observed evidence, not an Agent-executed download or consumer build. 0.11.5 is the first confirmed published version in the checked range. Use `talos-runtime = "=0.11.5"`; downstream product integration remains separate. [Published crate](https://crates.io/crates/talos-runtime/0.11.5).
