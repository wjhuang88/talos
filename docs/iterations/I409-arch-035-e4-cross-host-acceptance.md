# I409 ARCH-035 E4 cross-host acceptance

Status: Active

[ARCH-035](../backlog/active/ARCH-035-behavior-preserving-host-composition.md) / [#897](https://github.com/wjhuang88/talos/issues/897). I409 E4 Active / Claimed under #1466 on merge only. Cross-host acceptance for #897. Keep #897 open until verified closeout.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | ARCH-035 E4 only. Cross-host conformance tests, dependency audit, public contract documentation and acceptance evidence for #897. |
| Claimed At | 2026-12-22 |
| Source Issue | #897 |
| Governance Claim PR | #1466 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1466](https://github.com/wjhuang88/talos/pull/1466) proposes atomic activation after #1465. Effective only on main after independent review, CI, CAS and the maintainer’s merge decision. |
| Implementation PR | None |
| Last Updated | 2026-12-22 |
| Handoff / Release Condition | Require all #897 gates, independent API and security review, native exact-head evidence and owner-first closeout. Keep unresolved cases open. No Server work or Desktop extraction. |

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
