# I349: Embedded Runtime Auto review

Status: Active on claim publication.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | #623 / I349 host-configured embedded Auto review under ADR-109 |
| Claimed At | 2026-12-02 |
| Source Issue | #623 |
| Governance Claim PR | Pending |
| Authorization Mode | Independent review |
| Authorization Evidence | Requires exact-head independent API/security review and CI before merge. |
| Implementation PR | Pending |
| Last Updated | 2026-12-02 |
| Handoff / Release Condition | Activate only after ADR-109 and this claim reach main. Record implementation SHA and published SDK version separately. |

## Selection and acceptance

Retain active I324, I334, I339, I340 and I346, review I277, I302 and I318,
planned I249, blocked I329 T3b and paused I164. I342–I345 and I347–I348
are complete. These iterations retain their existing owners.

Deliver the public builder and session controls in talos-runtime and reuse the
shared assessor and final permission admission. Exercise an SDK consumer with
a fake model and counting tool. Verify timeout, budget, invalid output and
manual fallback, zero execution on stale identity or denial, single execution
under duplicate delivery and both revocation orderings. Compare interactive and
embedded semantics and check redaction. Ship a runnable example and update
docs/reference/RUNTIME-SDK-CONTRACT.md with migration and release evidence.
