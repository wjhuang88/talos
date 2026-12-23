# I409 ARCH-035 E4 cross-host acceptance

Status: Complete

Completion Commit: dd6813099600c525086cf223555e174a80cd5d43

[ARCH-035](../backlog/active/ARCH-035-behavior-preserving-host-composition.md) / [#897](https://github.com/wjhuang88/talos/issues/897). I409 E4 and ARCH-035 Complete / Closed at `dd681309` (#1474). No dependent activation or Desktop extraction.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | ARCH-035 E4 only. Cross-host conformance tests, dependency audit, public contract documentation and acceptance evidence for #897. |
| Claimed At | 2026-12-22 |
| Source Issue | #897 |
| Governance Claim PR | #1466 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | #1466 activated E4 at `a4e9ac0d`. Maintainer decisions and exact-head evidence are recorded in #1467, #1471 and #1474. |
| Implementation PR | #1467 grant lifetime, #1471 integrated replay, #1474 dependency and storage checks |
| Last Updated | 2026-12-23 |
| Handoff / Release Condition | E4 delivered. Synchronize #897 after merge. Separate decisions remain required for Server and Desktop extraction. |

## Selection and dependencies

Baseline [d819944e](https://github.com/wjhuang88/talos/commit/d819944e19e8dd839b93188584547a0c7212dd0b) includes I320 [ADR-104](../decisions/104-host-composition-ownership-boundary.md) and source inventory, I330 E2 #979, I334 E3a #1455 and I407 E3b #1465. Consume [STORE-002](../backlog/active/STORE-002-storage-capability-contracts.md) A–F via #1205, #1206 and #1207. Recheck owners, open PRs and main after activation. Start implementation only from the merged claim or later.

Carry forward the [I408 inventory](I408-reopen-parallel-tools.md) with I407 complete. Leave I164 and I404 paused, I249 planned and deferred, I277, I302 and I318 in review, and I324 with its blocked Git decision. Keep I340 provider authorization, I359/I360/I362 Computer and I363 Git separate. Open PRs #1089, #1445, #1446 (I405 proposal) and #1450 do not own E4. I408 retains #1463 parallel tool replay. Coordinate any shared fixture or SDK guide edits. No existing plan is repurposed.

## Deliverable and acceptance

Deliver runnable offline conformance checks and a traceable result for every #897 checkbox. A user reopening a supported local session must retain its identity, history and settled results without replaying completed work. Compare the accepted source baselines with the integrated head. Record precise commands, features, test names, assertions and limitations per path. Preserve intentional differences between hosts.

| Area | Required evidence |
|---|---|
| Ownership and API | Refresh the E0 source matrix against ADR-104 and #670. Trace contracts, domain authority, concrete adapters and host assembly. Verify the legacy durable_session API and feature-gated custom profile using the external SDK fixture. Check public signatures for vendor or transaction leakage. |
| Host composition | Exercise CLI/TUI selection and actor binding, SDK direct, profile and unbound paths, Desktop Create, Existing and unbound modes. Preserve default startup reconciliation, lazy optional stores, session-scoped Todo, history and lease behavior. TUI remains a renderer. |
| Identity and recovery | Verify Session, Turn and Submission IDs, duplicate submission, first terminal wins, lost acknowledgments, receipts, lock races, generation fences, restart and cancellation. Compare committed messages, tool IDs and results across reopen without new side effects. |
| Permission lifetime | Verify ApproveOnce is consumed at one adapter admission. AlwaysApprove grants remain in memory on the originating runtime only. A new runtime around the same transcript must start with an empty grant store. Require fresh approval for a new action that needs it under unchanged policy. |
| Negative paths | Require before/after assertions for injected failure, unsupported capability, denial, stale permission binding, cancellation, concurrency and redaction. Use synthetic sentinels and assert no sensitive output or unauthorized writes. |
| Local compatibility | Check existing SQLite schema, SQL, FTS5 ranking, transactions, TLOG and JSONL paths, prior-format reads, migration and recovery ordering. Report native dependency trees for supported feature sets and distinguish optional APIs from compiled SQLite linkage. |
| Replay boundary | Check [#1463](https://github.com/wjhuang88/talos/issues/1463) against I408 evidence for long arguments and subsequent parallel results. Record the tested revision and impact. Do not substitute I407 text-only history or take over the reader fix. Withhold acceptance if required replay evidence is missing or fails. |

## Verification and handoff

Run locked workspace tests and release preflight, the external SDK fixture, named CLI/SDK and desktop-ui tests, both governance validators and native Linux, macOS and Windows CI. Reject zero-match filters and record skips. Require independent API/security review and exact-head CI. Review [SDK contract](../reference/RUNTIME-SDK-CONTRACT.md), CLI help and Desktop guide against the observed behavior. Document supported boundaries and compiled dependencies without claiming an unverified SQLite-free build.

Add focused tests or documentation for gaps. Stop for separate owner decisions on production semantics, public API changes, storage migration, new dependencies or security policy. No second backend, duplicate Session engine, ServerHost, #361 implementation, AG-UI or Desktop extraction. If an assertion fails, withhold closeout and record the owner and reproducer. Only after acceptance cite an existing implementation commit, update ARCH-035 and I409 before mirrors, and reconcile #897 separately.

## Final acceptance matrix for #897 — 2026-12-23

The numbers follow the Issue checklist. This decision covers the supported local hosts. The published plan above records the original gates.

| # | Decision and evidence |
|---|---|
| 1 | Retain [ADR-104](../decisions/104-host-composition-ownership-boundary.md) and [E0 inventory](../reference/ARCH-035-I320-E0-CODE-TRUTH-2026-11-10.md). Core defines capabilities in storage_capability. Session owns durable identity, receipts and recovery in durable.rs and pending_submission.rs. Session, Memory, Evolution and Exploration retain their concrete adapters under #670 A–F (#1207). RuntimeBuilder and the CLI actor compose these owners. |
| 2 | CLI mode_runners.rs selects history under the session lease and binds AppServerSession. TUI renders. No new server persistence or parallel Session engine. #1455 covers selection, identity, optional stores and default versus custom startup. |
| 3 | CLI --continue retains workspace selection. Desktop Resume uses Existing and must fail on absence. Create can open or create. Unbound remains optional. #1465 covers display versus model history, hook and Todo isolation, cancellation and first-attempt release. The CLI entry-point guidance, README and Desktop guide remain consistent with these paths. |
| 4 | No ARCH-035 schema, transaction, migration, search algorithm or format change. Session tests cover TLOG/JSONL atomic replacement, malformed input and binding upgrade with cleanup triggers. Memory tests cover provenance, lexical bookkeeping and graph behavior. Windows and macOS also passed sqlite::tests::test_full_text_search_bm25. That checks ordered results for its fixture, not all ranking inputs. |
| 5 | Preserve Session, Turn and Submission identities. SDK receipt checks, lost_ack_reconciles_committed_custody_without_duplicate_execution, partial_finalization_conflicting_retry_preserves_original_state, generation fencing, terminal marker rejection and atomic_turn_is_idempotent_and_redacts_credentials cover retries, first settlement and redaction. #1467 verifies ApproveOnce versus in-memory AlwaysApprove, then fresh denial after reopen in both binding directions. |
| 6 | #979 adds opt-in custom profile delegation to durable_session. Keep the existing signature and default startup reconciliation. The independent SDK fixture ran default, coding, local-storage, bundle-discovery and managed-languages on macOS. [SDK contract](../reference/RUNTIME-SDK-CONTRACT.md) documents absence handling and grant lifetime. |
| 7 | The added builder method takes a LocalStorageProfile and external ID, returns a builder or SessionError and delegates to the domain manager. No new SQL, vendor handle or transaction parameter. Existing local adapter internals remain outside the supported facade. |
| 8 | All four native configurations below resolve rusqlite 0.43.0 and libsqlite3-sys 0.40.0. Runtime and CLI reach Memory through Agent. Desktop reaches that path through Runtime. Session also declares bundled SQLite. No external database service is required. Cargo resolution does not establish final linker contents. |
| 9 | #1471 integrates [I408](I408-reopen-parallel-tools.md) / #1463. Both SDK bindings restore reversed parallel results with recorded IDs and error flags. Only the new request prompts, denial executes zero writes. The selector also checks page boundaries, injected provider faults, corrupt stores without replacement, unsupported capability selection, lease races and interruption. No general crash guarantee or TUI positional-label fix is claimed. |
| 10 | No second backend, Server network work, AG-UI or Desktop extraction. Before dependent activation synchronize #142, #361 and #360 and obtain separate ownership. |
| 11 | #1467, #1471 and #1474 received Copilot review. The native evidence requested in review is recorded below and in the merge commits. This closeout requires independent API/security review, governance CI and a separate maintainer decision. |

### Reproduction and evidence limits

[CI #6133](https://github.com/wjhuang88/talos/actions/runs/51209960697) on `a709eb0c51c545d492d01c1e5a330ed784e7b311` finished 12/12 after retry, including locked workspace checks and both governance validators. [First macOS preflight](https://github.com/wjhuang88/talos/actions/runs/51209960697/job/158175720739) failed a plugin signature regression. The same head passed on retry without a waiver. Cause unknown. No plugin fix is claimed.

Run `python3 scripts/validate_i334_sdk_acceptance.py` from the repository root. The [selector](../../scripts/validate_i334_sdk_acceptance.py) supplies exact names, rejects missing or duplicate passes and runs locked Cargo trees with normal edges for default Runtime, local-storage Runtime, CLI and desktop-ui. Each native job below reported SDK 11/11, replay 3/3, profile 4/4, Session 7/7 and Memory 2/2. Desktop counts are separate.

| Platform | SDK and storage | Desktop with desktop-ui |
|---|---|---|
| Linux | [27 passes](https://github.com/wjhuang88/talos/actions/runs/51209960697/job/158175720873) | [5 I407 and 3 regressions](https://github.com/wjhuang88/talos/actions/runs/51209960697/job/158192457848) |
| Windows | [27 passes](https://github.com/wjhuang88/talos/actions/runs/51209960697/job/158175720756) | [5 I407 and 3 regressions](https://github.com/wjhuang88/talos/actions/runs/51209960697/job/158192457898) |
| macOS | [27 passes](https://github.com/wjhuang88/talos/actions/runs/51209960697/job/158192455751) | [5 I407 and 3 regressions](https://github.com/wjhuang88/talos/actions/runs/51209960697/job/158192458059) |

Desktop regressions cover approved artifact evidence, bound Todo dispatch and interrupted resume without replay. Windows and macOS workspace logs also show CLI actor rebind fencing, receipts, startup reconciliation, Memory first query and Todo callback timing. These checks supplement [I334](I334-arch-035-e3a-cli-sdk-host-parity.md) and [I407](I407-arch-035-e3b-desktop-host-parity.md). Linux counts above do not imply an identical full workspace job.
