# I363 Legacy Git command approval

Status: In Progress

Activation and claim are effective only upon PR #1269 merge to main; until then this is a proposal.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | ChatGPT / Codex |
| Source Issue | #1268 |
| Work Slice | D2 eligibility, reviewed command authority and ordinary one-use human approval for independently eligible native Git operations |
| Claimed At | 2026-12-12 |
| Governance Claim PR | #1269 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer approved pursuing D2 and standard approval UI. Separate acceptance of security policy is required. |
| Implementation PR | Not started |
| Last Updated | 2026-12-12 |
| Handoff / Release Condition | ADR acceptance, independent security review, implementation and native acceptance required before completion; otherwise explicit governed handoff or release. |

## Selection and change control

Carry forward the I362 selection inventory. I249 retains deferred planning, I302 and I318 their review work, I329 and I339 search, I334 runtime parity, I340 provider, and I359/I360/I362 computer qualification. I350 and I361 are closed documentary predecessors. Preserve outstanding native acceptance under I324/#919. Its published objective remains the historical baseline. D2 changes the proposed acceptance target to explicitly approved command execution with uncertain transitive effects. Record final scope disposition on #919 only after publication and validation.

## Decision and delivery gates

1. Map each of the six observed unsupported query forms to affected operations, remaining inspections, and the actual command permission producer, consumer and process supervisor. Record eligibility per operation. Version alone cannot authorize dispatch.
2. Propose a narrow ADR-089 amendment for independent security/API review and separate maintainer acceptance. Until accepted, existing refusal applies. Retain explicit Deny, finer-grained policy, and existing Read boundaries.
3. For eligible requests before mutation, bind a fresh single-use human decision to executable identity, exact argv, cwd, repository and relevant configuration/environment. Fail closed on drift, ambiguous results, policy incompatibility or absence of a trusted human channel. No automatic retry after dispatch.
4. Reuse ordinary approval summaries, details, shortcuts and denial/cancellation states on supported hosts. Show one short reason, actual command and cwd, command-level scope and possible configured helpers. Only one-use approval or denial. Test denial, cancellation, replay, stale binding, headless refusal and absence of duplicate writes.
5. Validate separate 17 MiB Checkout and Commit fixtures via Talos on the original Windows installation and a capable Git comparator. Verify the selected writer and repository effects. Report partial effects accurately. Update README.md, README.zh-CN.md and compatibility documentation for the verified scope.

The activation PR contains governance only. #919 remains open. Product acceptance and production security review are pending.


## Maintainer direction checkpoint — 2026-12-12

The revised product target is command-level compatibility, not complete precise
source reconstruction. See #1272 and the proposed I363 amendment in ADR-089.
For the initial root Checkout/Commit slice, combined unsupported attribute and
configuration discovery is not by itself a refusal condition under the proposed
command-level contract. Existing command policy and mandatory restrictions,
trusted human single-use approval and supervised execution remain gates.
Original #919 precise-source evidence remains historical; revised acceptance
requires separate native 17 MiB Checkout and Commit on the original Scoop Git
2.36.1 installation, capable Git controls and negative authorization tests.
No historical acceptance is claimed. Formal scope reconciliation and closure
follow accepted amendment, independently reviewed implementation and native
validation. This checkpoint records direction only; existing runtime refusal
remains effective until separately accepted and implemented.
