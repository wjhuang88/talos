# I435 Offline Search host parity

> Document status: Complete
> Published plan date: 2026-12-29
> Planned objective: Compare applicable synthetic host guarantees with both built-in Search paths.
> Baseline rule: Preserve this objective. Different work requires a new iteration.
> MVP deliverable: Offline Rust regressions on both paths and a vector applicability matrix.

[SEARCH-001-M2-F](../backlog/active/SEARCH-001-M2-F-host-parity.md) · [#1392](https://github.com/wjhuang88/talos/issues/1392)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SEARCH-001-M2-F offline prepared router and guarded BingDual conformance tests |
| Claimed At | 2026-12-29 |
| Source Issue | #1392 |
| Governance Claim PR | #1587 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | On 2026-12-29 the maintainer authorized independent review, governance merge and offline development after CI and branch checks. The maintainer separately authorized #1588 and I435 closeout on 2026-12-30. |
| Implementation PR | #1588 |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Record reproducible offline results and evidence limits, or document the blocker and successor scope. Keep live delegation NO-GO. |

Claim #1587 activated I435 at `2bc2d9fa`.

## Acceptance

- Map the 39 I414 vectors to applicable built-in behaviors or explicit gaps. Do not equate simulated parser negotiation with installed-host support.
- Exercise both the prepared router and guarded BingDual through existing host code with synthetic inputs. Verify denied and revoked authority, exhausted budgets and error propagation. Check observable dispatch counts and absence of unauthorized fallback. Include an authorized control that terminates at an injected offline boundary.
- Use only test code and offline fixtures. If a case needs a production seam, stop that case and report the gap. No real DNS, sockets, provider requests, credentials, public API, dependencies, CI edits, syscall auditing, Auto changes or M3.
- Record commands and evidence by route. Keep M2, #1392 and #624 open. No proof of runtime confinement or revocation inside CONNECT. Live delegation remains NO-GO.

## Selection and dependencies

At talos 00916697, I428 closed in #1582. Keep I164 and I404 paused, I249 deferred, I277/I302/I318 in review and I324 blocked. Preserve I363, I424, I433 and I434 ownership and existing published plans. No overlapping Search PR identified in talos or talos-plugins (2fcaa842). No receiving assignment. Recheck shared indexes before merge.

## Execution after activation

Follow the [required reads](../backlog/active/SEARCH-001-M2-F-host-parity.md#required-reads). Inspect existing authority and resolver doubles before adding tests. Run `cargo test --locked --offline -p talos-tools --lib i435`, I414 host and Kit targets and I423 dispatch. Require independent technical, API and security review, CI and final branch checks. No user-facing behavior change. Revert only the new tests and evidence through review to roll back.

## Offline acceptance on 2026-12-30

Completion Commit: `4036237099a3cdfddfbd7164f849dc7810c99ad6`

[Implementation #1588](https://github.com/wjhuang88/talos/pull/1588) merged after independent technical, API and security review of `50c3e6ad252284e7a23a4fcfd09b775efd279c91`. CI #6433 reported a formatting difference. After rustfmt corrections [CI #6436](https://github.com/wjhuang88/talos/actions/runs/52519272487) passed all 12 executed jobs. The [Windows log](https://github.com/wjhuang88/talos/actions/runs/52519272487/job/162486088872) records the three I435 tests passing.

The [matrix](../reference/SEARCH-001-M2-F-OFFLINE.md) maps 39 synthetic cases. The tests cover deadline precedence, invalidated authority and guarded fallback before DNS. They do not establish guest compatibility, runtime confinement or revocation inside CONNECT. Only I435 / M2-F closes. M2, #1392 and #624 remain open. Live delegation stays NO-GO.
