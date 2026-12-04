# I350: External native-program trust boundary research

Status: Review / Claimed (proposed on research publication).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | ChatGPT / GPT-6.2 |
| Work Slice | HOST-TRUST-001 / #1154 / I350 documentary research only: source/authority map, platform comparison, explicit threat-model alternatives and falsifiers, non-operative decision proposal and #919 handoff; no code, new probes, policy or runtime change |
| Claimed At | 2026-12-03 |
| Source Issue | #1154 |
| Governance Claim PR | #1157 |
| Authorization Mode | Independent review |
| Authorization Evidence | Maintainer continuation selects research only; requires independent exact-head security/API scope review and both governance validators/CI before merge; single-maintainer merge decision recorded separately. |
| Implementation PR | #1162 |
| Last Updated | 2026-12-03 |
| Handoff / Release Condition | Effective only on #1157 merge; deliver reviewed documentary evidence and decision/handoff to #919, then owner-first closeout. Explicit accepted security decision and separate effective implementation claim required before runtime changes. |
Story: HOST-TRUST-001 / #1154.
Baseline: `a2e4648dd9bb630582ca3e94621f59686efab8d0` (merged intake #1155).

## Objective and deliverable

Produce a bounded, independently reviewed documentary decision candidate
for external native-program trust, with source-grounded threat/asset/
guarantee matrix, platform evidence, falsifiers, migration impact and
explicit disposition of alternatives. The outcome may be a viable
conditional proposal or a documented no-route decision. This is a
research-only infrastructure exception: no runnable product behavior,
new trust grant or accepted policy change is delivered by this iteration.

## Selection and existing owners

Retain I324 (targeted Git compatibility, production decision-blocked),
I334 (CLI/SDK host composition), I339 (bounded MCP search), I340 (provider
authorization), I346 (test remediation) and I349 (embedded Auto) in their
existing scopes. Preserve Review I277, I302, I318, deferred Planned I249,
blocked I329 T3b, Paused I164 and all other owner dispositions; the
iteration index is a derived view and historical wording is not a claim
transfer. I342–I345 and I347–I348 have separate completion records.
ARCH-034-R04-AG6, MCP-002/#1033, TOOL-024, browser #452, search #624 and
permission owners remain separate. No concurrent I350 branch/PR or
HOST-TRUST-001 claimant found during selection.

## Research slices (one owner, no parallel claims)

| Slice | Evidence deliverable | Acceptance |
| --- | --- | --- |
| T1 | Source and authority map | Exact baseline references for structured Git, shell/direct execution, stdio MCP; distinguish operation admission, program provenance, namespace integrity, effect equivalence, and lifecycle ownership. |
| T2 | Windows/macOS/Linux feasibility matrix | Primary platform sources and actual implementation constraints; identify enforcer, trust origin, validity interval, observation vs enforcement and unknowns. No equivalence inferred across OSes. |
| T3 | Threat-model alternatives and falsifiers | Explicit assets/attacker capabilities, repository-controlled namespace vs independently mutable host, strict A vs different operator trust model vs controlled deployment vs supported-query-only; assess differential static/native source semantics and negative cases. |
| T4 | Exact non-operative decision and handoff | Proposed text, migration/compatibility impact, separately owned future slices, #919 original Scoop/newer native acceptance requirements, independent security/API disposition and evidence. |

## Acceptance and validation

- Trace actual selected call paths and retain exact code/ADR/primary source
  references; mark uncertainty and unsupported mechanisms.
- No declaration of executable trust based solely on permission, root
  digest, package signature, lifecycle supervision or user-owned ACL.
- Explain how each alternative preserves or explicitly changes the
  existing threat model, which protections remain and which are excluded,
  and whether source/effect equivalence can be falsified.
- Negative-case matrix covers repository-influenced namespaces, changed
  dependency/source/absence, stale plan, denial, cancellation, replay,
  unsupported context and unapproved child/effect.
- No new runtime probes or native execution under this documentary
  iteration; define reproducible future native acceptance and note any
  unverified assumptions. Existing #919 fixtures are evidence, not a
  proof of the actual selected writer.
- Documentary source candidate in docs/proposals/ plus owner/iteration
  evidence, exact-head applicable docs CI, both governance validators,
  independent security/API review and merge-time expected-head check.
  Local container lacks native Windows/macOS execution and pinned Rust;
  no local full runtime validation claimed. No runtime gate waived for
  future implementation.
- Record real evidence commit before marking research complete. Separate
  explicit maintainer decision and new effective implementation claim
  required for any operative security/permission/API change. A retained,
  B1/runtime NOT APPROVED; #919 stays Open. #4657 deferred.

## Required reads and user-facing documentation

Use the full required-read list in the HOST-TRUST-001 owner. No user
behavior changes; future accepted policy requires applicable security,
architecture, CLI/SDK/MCP and Git compatibility documentation. This
iteration does not publish or accept an operative ADR.


## I350 consolidated research candidate — 2026-12-03

[Consolidated T1–T4 proposal](../proposals/i350-external-native-program-trust-boundary.md) records the source/authority matrix, platform mechanisms and limitations, threat-model alternatives, non-operative decision text, future falsifiers and #919 handoff. Source baseline `72be3c4d9714dac4ca58de43b340394a68473d1a`; candidate preparation base `e2ec06a6daa9290d7f48ace6088fde607ff34508`. Issue evidence: [T1](https://github.com/wjhuang88/talos/issues/1154#issuecomment-7380953096), [T2/T3/T4](https://github.com/wjhuang88/talos/issues/1154#issuecomment-7382115201). Research content consolidated, local governance checks and independent security/API review pending. A retained, B1/runtime NOT APPROVED; #919 remains Open, #4657 deferred. No production code, new probes, operative ADR or policy changes. Completion evidence pending; do not mark Complete. This is a proposed draft only, not an effective status transition until valid publication.
