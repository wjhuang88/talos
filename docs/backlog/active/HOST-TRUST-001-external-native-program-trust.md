# HOST-TRUST-001: External native-program trust boundary feasibility

**Status**: Complete / Closed
**Type**: Architecture / Security Spike
**Parent Epic**: None
**Source Issue**: #1154
**Selected Iteration**: I350

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | ChatGPT / GPT-6.2 |
| Work Slice | HOST-TRUST-001 / #1154 / I350 documentary research only: source/authority map, platform comparison, explicit threat-model alternatives and falsifiers, non-operative decision proposal and #919 handoff; no code, new probes, policy or runtime change |
| Claimed At | 2026-12-03 |
| Source Issue | #1154 |
| Governance Claim PR | #1157 |
| Authorization Mode | Independent review |
| Authorization Evidence | Maintainer continuation selects research only; requires independent exact-head security/API scope review and both governance validators/CI before merge; single-maintainer merge decision recorded separately. |
| Implementation PR | [#1162](https://github.com/wjhuang88/talos/pull/1162) — merged |
| Last Updated | 2026-12-04 |
| Handoff / Release Condition | Closed on owner-first closeout publication; reviewed #919 handoff delivered; #919 remains Open, no operative change. |

## Identity / Goal / Value

The maintainer authorized continued design research after I324's production
decision blockage. A Talos operator needs a clear, practical distinction
between permission to invoke a selected local native program, confidence
in its code and dependency selection, process ownership, and assurance
that a prepared operation's reviewed effects match actual effects.

Git 2.36.1 on ordinary Scoop is the first concrete falsification case.
A successful research outcome may be a viable reviewed policy or an
explicitly rejected alternative and a decision request; it is not automatic
compatibility or a universal loader/sandbox implementation.

## Scope

- At baseline `bfc0c317850b2a1851ab14684bc7580eedb50a4f`, map actual
  authority, process ownership, executable selection and retained identity
  across structured Git, shell/direct execution and local stdio MCP.
  Compare Windows/macOS/Linux; record unsupported/missing evidence.
- Keep four distinct guarantees: operation admission, code/provenance,
  dependency and namespace integrity, and effect equivalence; process
  ownership is an independent lifecycle guarantee. Do not infer any one
  from another. Record assets and attacker classes separately, including
  repository/model/configuration inputs, cwd/environment and aliases,
  concurrent same-user code, installation owner and OS administrator.
- Compare independently enforced code/namespace closure (I324 A),
  an explicitly different operator-selected native-code trust contract
  with named exclusions, a separately provisioned controlled deployment,
  and unchanged supported-query-only behavior. For each, identify
  enforcement versus observation, responsible component, validity period,
  residual effects, false-acceptance counterexamples and migration impact.
  Do not assume ordinary Scoop can establish independent enforcement.
- Draft an exact decision candidate, not an operative ADR. Determine if
  the differential between supported native queries and static replacement
  can be justified under the proposed attacker model. Reuse I324
  evidence, not another generic loader reconstruction. Map any necessary
  production changes to independently claimable slices and return
  a reviewed decision/handoff to #919.

## Exclusions / non-overlap

This is a separate cross-cutting research requirement, not a new I324
implementation or an expansion of its claim. #919 owns targeted Git query
compatibility; ARCH-034-R04-AG6 owns Git containment/deadline adapters;
MCP-002/#1033 owns stdio lifetime cleanup; TOOL-024/ADR-068 owns process
supervision. #452 browser, #624 search, #897 host composition and active
permission/Auto work remain with their owners. No code, public API,
dependency, config format, process policy, budget, OS setting or permission
change. No new native execution, network download, provider or trust
grant follows from intake. No global external program registry selected.
Do not mark #919 complete, reopen #1007, or transfer #4657.

## Dependencies / decision constraints

AGENTS.md hard constraints and current accepted ADRs remain in force.
ADR-007 resource/env hardening, ADR-068 Windows ownership and ADR-089
operation authorization/application-level revalidation are not proof of
complete loader integrity. Source inspection of stdio MCP transport
shows configured command/args/env/cwd and kill-on-drop; it is not a
general cross-family security guarantee. Preserve existing supported
native execution until a separate accepted change. The I324 D1 gate
is proposed and conservative; existing accepted missing-query refusal
remains. #1153 independent disposition A, B1/runtime NOT APPROVED.
A package checksum/signature, root EXE identity, Job Object, user
approval or same-user ACL alone does not establish independent
enforcement of a dependency/search boundary.

## Uncertainty and validation path

Research must distinguish explicit operator trust (a changed security
claim) from actual independently enforced separation. Obtain primary
platform documentation, actual current source/call-site evidence and
controlled negative-case evidence where authorized by a subsequent
research claim. If platform coverage or an enforceable mechanism is
unknown, label it unresolved; do not infer from another OS or a
release archive. No evidence of a reproduced malicious-DLL exploit
is asserted here. Review each alternative against a repository-influenced
namespace, changed dependency/source/absence, stale plan, replay,
denial/cancel and extra-process/effect falsifier. Define bounded native
validation on all relevant platforms; do not run unapproved probes.

## Acceptance for technical/governance work

- [x] Publish independently reviewed source-grounded attacker/asset/
  guarantee/call-family matrix, including explicit unknowns and the
  distinction between lifecycle ownership and code/effect trust.
- [x] Compare alternatives and give specific proof obligations or
  counterexamples; identify actual enforcing components and constraints,
  or explicitly reject unsupported routes. No hypothetical trust receipt.
- [x] Produce exact non-operative decision text and migration/negative
  test plan, including #919 original Scoop and newer native Git
  acceptance implications; isolate further work in separate owners.
- [x] Review security/API boundaries independently; pass exact-head
  applicable CI/governance gates. Record evidence SHA and owner status
  only after the research deliverable exists.
- [x] Preserve current refusal and #919 Open. No operative security policy or
  implementation is accepted; a separate explicit maintainer decision remains
  required before any future operative change.

## State/status owners and documentation

Historical intake was unclaimed. Owner first, backlog/Board mirrors second,
Issue third. I350 activation and claim proposed in #1157, ineffective until
merge; no committed research deliverable before activation.
Future accepted changes must update applicable security/architecture,
CLI/SDK/MCP and Git compatibility docs; no user behavior delivered here.

## Required Reads

- [Issue #1154](https://github.com/wjhuang88/talos/issues/1154)
- AGENTS.md; docs/sop/REQUIREMENT-INTAKE.md; docs/sop/CHANGE-CONTROL.md;
  docs/sop/AGENT-COLLABORATION.md
- docs/decisions/007-process-hardening-unsafe.md
- docs/decisions/068-windows-job-object-process-ownership.md
- docs/decisions/089-structured-git-effect-authorization.md
- docs/proposals/i324-loader-source-equivalence-feasibility.md
- docs/proposals/i324-b-source-specific-trust-contract.md
- docs/backlog/active/GIT-COMPAT-001-gix-preflight-host-git-compatibility.md
- docs/backlog/active/ARCH-034-R04-AG6-git-operation-containment.md
- docs/backlog/active/MCP-002-stdio-process-supervision.md
- crates/talos-tools/src/git_write/prepared_add.rs
- crates/talos-tools/src/git_write/auxiliary_paths.rs
- crates/talos-mcp/src/client/transport.rs
- [#1153 review](https://github.com/wjhuang88/talos/pull/1153#issuecomment-7372492726)


## I350 research selection — 2026-12-03 (proposed)

Intake #1155 merged `a2e4648dd9bb630582ca3e94621f59686efab8d0`
with exact-head #5091 attempt 2, six applicable jobs successful, six
scope-skipped, and independent [publication approval](https://github.com/wjhuang88/talos/pull/1155#issuecomment-7374439326).
Select I350 for the bounded research deliverable, not a production
security decision. The governance PR will finalize the proposed claim
and activation together; neither is effective before main merge.
No accepted ADR change, runtime implementation or new trust grant.


## I350 consolidated research candidate — 2026-12-03

[Consolidated T1–T4 proposal](../../proposals/i350-external-native-program-trust-boundary.md) records the source/authority matrix, platform mechanisms and limitations, threat-model alternatives, non-operative decision text, future falsifiers and #919 handoff. Source baseline `72be3c4d9714dac4ca58de43b340394a68473d1a`; candidate preparation base `e2ec06a6daa9290d7f48ace6088fde607ff34508`. Issue evidence: [T1](https://github.com/wjhuang88/talos/issues/1154#issuecomment-7380953096), [T2/T3/T4](https://github.com/wjhuang88/talos/issues/1154#issuecomment-7382115201). Research content consolidated, local governance checks and independent security/API review pending. A retained, B1/runtime NOT APPROVED; #919 remains Open, #4657 deferred. No production code, new probes, operative ADR or policy changes. Completion evidence pending; do not mark Complete. This is a proposed draft only, not an effective status transition until valid publication.


## Completion — 2026-12-04

The independently reviewed documentary research [#1162](https://github.com/wjhuang88/talos/pull/1162) merged at `aeb65a55d338649edb2e851e61c55ea94a03ffba`. Exact publication Head `792c4a9b496398bc8b7a5aaf83eaf6c30a444bb7`; [CI #5187](https://github.com/wjhuang88/talos/actions/runs/47315520446) six applicable jobs passed, six scope-skipped, both governance validators and remote reconciliation passed. The [independent security/API Agent APPROVE](https://github.com/wjhuang88/talos/pull/1162#issuecomment-7414590038) binds the exact head/base and discloses shared GitHub identity and session/role independence; zero blocking content findings. Three Copilot COMMENTED reviews retained with limits, not formal APPROVED or human certification. [Maintainer authorization and remote validation disposition](https://github.com/wjhuang88/talos/pull/1162#issuecomment-7414485989), [final CAS preflight](https://github.com/wjhuang88/talos/pull/1162#issuecomment-7414774020). Local validator execution was not established; remote evidence explicitly accepted for this documentary candidate. No runtime/native test or deployed security guarantee claimed.

The research outcome is the bounded no-route disposition: A retained; B1/runtime NOT APPROVED. The published proposal distinguishes admission, provenance, dependency/namespace integrity, effect equivalence and process lifecycle; compares alternatives without accepting a new policy; records explicit unknowns, future native falsifiers and migration obligations. [Final reviewed #919 handoff](https://github.com/wjhuang88/talos/issues/919#issuecomment-7414801054) delivered; #919 remains Open / decision-blocked; #4657 deferred. Future production changes require separate accepted security decision, effective claim, actual platform/native evidence and independent security review. This closure is only for I350 research, not #919 compatibility or any implementation. Claim closure and Issue #1154 closure take effect only after owner-first administrative publication; close the Issue after the closeout merges.

Completion Commit: aeb65a55d338649edb2e851e61c55ea94a03ffba
