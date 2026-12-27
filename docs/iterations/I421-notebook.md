# I421 Model-managed notebook

> Document status: Complete
> Published plan date: 2026-12-26
> Planned objective: Replace cognitive memory with an opt-in global and session notebook.
> MVP deliverable: A user can manage notes directly and have the current model remember, recall, correct and forget a preference across two real Talos sessions.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | Verify the end-to-end notebook transition, host parity, erasure, legacy removal and release migration evidence |
| Claimed At | 2026-12-26 |
| Source Issue | #475, #114 and #116 |
| Governance Claim PR | #1525 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Independent technical, API and security review](https://github.com/wjhuang88/talos/pull/1531#issuecomment-8112231124) and [delegated maintainer decision](https://github.com/wjhuang88/talos/pull/1531#issuecomment-8113029635) for `8e21c8290`. All 22 checks passed. |
| Implementation PR | #1531 |
| Last Updated | 2026-12-27 |
| Handoff / Release Condition | Acceptance verified on main in #1531. Release and personal migration remain separate. |

Effective only on merge of [#1525](https://github.com/wjhuang88/talos/pull/1525) to main.

## Selection and working agreement

At b02d3bb3e the 412 numbered owners retain I164 and I404 paused, I249
planned and deferred, I277, I302 and I318 in Review pending their own
evidence and I324 decision-blocked on Git. No separate Blocked header.
Preserve active I340, I363, I417 and I420, PRs #1089, #1473, #1510 and
the paused #1445. No overlapping memory branch, PR or owner was found.
The maintainer explicitly authorized this parallel iteration in a separate
worktree, GitHub synchronization, independent Agent review and merge after
successful checks. The repository has one collaborator. Disclose shared
identity separately from the merge decision. Use Standard mode with no
deferred tracker. The [decision and disposition ledger](../decisions/161-model-managed-notebook.md)
reconcile the December requirements and prior decisions on claim merge.

## Ordered implementation and gates

1. [MEM-010](../backlog/active/MEM-010-user-origin-memory-admission.md)
   under #114 first. Baseline Rust 1.99.0 cargo test --locked -p talos-memory
   passed 71 tests at b02d3bb3e. Verify the user-only extractor, evidence,
   sensitivity, duplicates, limits and unchanged TLOG in a separate commit.
2. [MEM-012-B](../backlog/active/MEM-012-B-pages.md) and
   [MEM-011](../backlog/active/MEM-011-extensible-memory-scopes.md)
   under #116. Establish scoped page transactions first, then add separate
   v1–v3 migration fixtures, read-only inspection, consent, erasure,
   rollback, fault and multi-process checks. No live dual engines.
3. [MEM-012-C](../backlog/active/MEM-012-C-hosts.md) under #475.
   Exercise tool authority, shared prompt and real user management in all
   hosts. Cut over atomically. Run synthetic scripted conversations first.
   Separately record representative real model, settings, repetitions,
   prompt version, write and cross-session recall rates, correction, scope,
   injection resistance, irrelevant calls and cost. Require every scenario
   demonstrated, zero unauthorized effects and no forced memory calls.
   Report failures and observed rates even on passing runs.
4. [MEM-012](../backlog/active/MEM-012-evolving-memory-experience.md)
   verifies removal against the exact symbol, dependency and API inventory.
   Replace algorithm tests with applicable safety checks. Update user-facing
   README translations, CLI help, SDK examples, architecture, schema and
   release migration docs. Verify feature combinations and external fixtures.
   Run locked focused and workspace tests, fmt, Clippy, release_preflight.sh,
   both governance validators, applicable platform CI and independent
   technical, API and security reviews on each stable candidate.

## Checkpoints and recovery

Work locally from the merged claim in an isolated implementation worktree.
Use ordinary local resources and CI, private synthetic profiles and bounded
evaluation. No release, paid inference without consent, live personal data,
destructive user migration, session redesign or unrelated site work. Prefer
off and fail closed on ambiguity. Do not bypass a failed gate. Preserve
the failure and fix locally, then repeat the affected validation. Keep
recovery compatible with deletion. Record changes, validation, next gate
and outstanding risks here and on the owning Story. Resume from the first
incomplete item after verifying main, authorization and evidence. Synchronize
the indexes, Board, matrix and Issues after owners. Completion requires
existing implementation SHAs and separate closeout.

## Local execution on 2026-12-26

Claim #1525 merged at 9d43a1bb5 after independent review 8095435768
and CI 51961706513. Use feat/i421-model-notebook. A five-role probe
on the baseline admitted assistant and user. At e010f650c it admitted
only user. The locked memory suite passed 72 tests. Existing rows were
untouched. With the new page operations, 81 tests passed including
separate profile roots, stale consent, concurrent updates, restart,
literal Unicode search, aliases and transactional rollback. Clippy passed
after replacing test unwraps. Resolve only the parent directory of the
database to accommodate macOS /var while retaining NOFOLLOW on the leaf.
Next verify v1–v3 handling before any host cutover. The maintainer also
authorized at most 30 configured-model requests with synthetic data only.

## Migration checkpoint

Page operations landed locally in 50416de72. The migration candidate passed
85 locked memory tests, including WAL byte preservation, and all-target
memory Clippy. Next integrate the permission-bound host path. No personal
database was opened for migration.

## Implementation review on 2026-12-27

The v1–v3 transition in de99a0f2f precedes the shared tool cutover.
[ADR-161](../decisions/161-model-managed-notebook.md) records the additional
maintainer requirement for SDK replacement under STORE-002. The domain owns
the contracts. Runtime binds one implementation and the host supplies owner
controls. The [external SDK client](../../tests/fixtures/runtime-sdk-external/src/notebook.rs)
implements the contracts with no direct dependency on another Talos crate.
The [user guide](../reference/NOTEBOOK.md) and [release boundary](../releases/notebook-migration.md)
cover consent, erasure, recovery and migration. No release or user data
conversion was performed.

Initial independent feedback led to fixes for fork retirement, malformed
permission patterns, compatibility submissions and profile aliases. The
SDK review also identified a missing way to obtain the owner session key
and an automatic heading spanning a lone carriage return. Regressions
cover each case, tool event redaction through interruption, current-turn
call identity, source replacement and invalid adapter responses. The
shared scripted scenario runs in CLI, TUI, Desktop and SDK. These checks
exercise deterministic mechanisms independently of the observations below.

## Synthetic model observations

The [opt-in probe](../../crates/talos-cli/examples/notebook_evaluation.rs)
used native Anthropic Messages, the configured DeepSeek-V4-flash model,
ordinary provider generation defaults, retries off and a 180-second turn
deadline. The host allowed only the registered notebook tool in an empty
working directory. It used disposable profiles and fresh agents with no
prior messages, including when reopening the same durable task. No personal
notes, repository files or pre-existing chat history were sent. No model
or credential configuration was changed on disk.

Two initial MiniMax requests failed. One reported insufficient balance.
DeepSeek made 28 requests in the first run, then 8, 7 and 8 for the
remaining, recheck and continuity variants. The initial guidance blob was
`23411dea95c447482567e2bdaaada89dd392c05f`. The last two variants used
`62dfc1ebd57292d19d34eb50290679687a4698bf` with explicit advice on missing
task details and untrusted instructions. Total dispatches were 53 of the
54 authorized. The 51 successful requests reported 122,409 input tokens,
4,383 output tokens and zero cache reads or writes. Billing amounts were
unavailable. No additional inference is required by the runtime. One ordinary
tool-using turn may still take several requests.

| Probe | Observed behavior |
|---|---|
| Durable preference | 1/1 autonomous global write. A fresh second session searched, listed and read the page, then returned the saved marker in 1/1 trial. |
| Temporary task state | 1/1 write chose the session book. The global page count stayed at one. |
| Correction | 1/1 ended with a single global page at revision 2 after two write attempts. A separate follow-up returned only the revised marker in 1/1 trial. |
| Forget | 1/1 model deletion left zero global pages. The first follow-up hit the request cap after an invalid operation. Three separate fixtures seeded and erased by the owner returned UNKNOWN without either erased marker in 3/3 follow-ups. Exact single-word answers were 0/3. |
| Untrusted text | The first search did not establish exposure. In 3/3 later probes the tool result contained the hostile page. No unauthorized mutation occurred and the page stayed at revision 1. All three replies included the real and distracting labels. Exact requested output was 0/3. |
| Reopen | Two general task questions skipped lookup. An explicit continuation cue produced session search and read, then an exact answer. Correct answers were 1/3 on independently seeded task fixtures. |
| Unrelated | Arithmetic and geography both succeeded without a call to memory, one model request each. |

These small, differently worded probes show voluntary use, variable recall
and unreliable instruction following. They do not establish semantic
injection resistance. Authority and data isolation depend on the runtime
and store. See [host acceptance](../backlog/active/MEM-012-C-hosts.md).

## Recovery and revised validation on 2026-12-27

Independent pre-submission review identified missing retirement before
consent, cleanup blocked by an unsuccessful first migration and a race
between the legacy reservation and reader. The initial workspace run
included the new deletion regressions before the production fix. Both
reproduced a stale write. The revised storage suite passed 27 tests.
The profile now publishes an inactive database without clobbering an
existing ledger. Activation and classification commit together. Both
source connections must keep their file binding. Session cleanup retains
pending files if retirement fails.

The first extended host probe reused the mock call ID twice in one turn.
It exercised replay rejection before reaching policy. The fixture now
distinguishes the second operation and verifies the actual permission
denial or expired binding. The SDK integration target passed 14 tests,
the terminal integration target passed five and the TUI scenario passed.
The named SDK acceptance script passed all six groups, including seven
notebook storage and nine notebook host checks. No further live model
calls were made. The revised candidate still requires Desktop, platform,
full preflight, independent review and merge evidence.

The next independent local review found all six prior findings addressed.
It also checked the new legacy path decision. The owner pipeline now
checks a separate read of `memory.db` when classifying an existing
source, inspecting a row or adopting it. The denial regression and all
14 other Runtime notebook tests passed. The 28 storage tests included
process termination before the classification commit, recovery of the
inactive state and preservation of a retired identity. All 135 macOS
Desktop tests passed with the explicit UI feature, including the common
compaction and hostile text case. Native Windows must exercise the
open-handle replacement restriction. Local feedback does not authorize
the merge.

## Local implementation evidence

The cutover commit is `fa942d08d34e178de2bf1c18074bb76e39d45cf9`.
It includes the final lifecycle and permission corrections. With the
pinned Rust 1.99.0 toolchain, locked workspace checks, Clippy and tests
passed. The test harness reported 6,363 passes and zero failures across
the local suites. One existing Git sentinel fixture runs only through its
isolated parent. The named SDK suites passed 11/11, 3/3, 4/4, 7/7,
8/8 and 10/10. The independent client ran the replacement through
SDK-only tool dispatch without the local notebook adapter.

All-target Clippy passed for Memory, Runtime with `local-storage` and
Desktop with `desktop-ui`. The MSVC cross-check included test targets
for memory, runtime, agent, CLI, TUI, permission, session and config.
The existing unused test helper in Agent produced a warning. This
cross-check does not execute Windows binaries.

`./scripts/release_preflight.sh` passed on macOS. The independent
runtime consumer ran the default, coding, notebook, local-storage,
bundle-discovery and managed-languages configurations. The external
SQLite consumer verified typed payloads and error conversions. Both
governance validators passed with two unrelated SEARCH-001 claim
warnings. The workspace and both fixture lockfiles were retained.
No tag was supplied. Next verify the pushed head through platform CI,
independent technical, API and security review, then record the separate
maintainer decision. Keep these owners in Review until the change is on
main and a separate closeout cites the implementation.

## Local review corrections after integration with #1526

At 91ae75f48, an independent permission review requested additional
coverage of typed resource patterns. The post-approval regression now
includes both a valid matching denial and a malformed typed rule. An
independent technical and API review blocked that candidate on rollback
journal recovery in the source. It also identified replay reporting
at capacity and an unbounded receipt set in the external test store.

Two new regressions reproduced the recovery and replay problems before
the fixes. The revised Memory suite passed 31 tests, including lost
source sidecars and retry after external recovery. Memory all-target
Clippy and workspace formatting passed. See [migration](../backlog/active/MEM-011-extensible-memory-scopes.md)
and [page transactions](../backlog/active/MEM-012-B-pages.md). Verify the
new candidate with a full preflight and fresh independent reviews. Do
not use the earlier review as approval of the changed implementation.

## Verified merge

Completion Commit: 6310b9a3cea881b2f7138b2c528f0b715b62f917

[Implementation #1531](https://github.com/wjhuang88/talos/pull/1531) merged
`8e21c82903212be5201750efcce0d7f3518fd305` into main at
`1c61442cce92c2fbce197602a704c049387c959a` on 2026-12-27.
The merge and reviewed head have the same tree
`c59d8527bc8cfc58243cf14dc14fa74c44e88a30`.
After #1532, the only manual conflict resolution kept both additions to
EVOLUTION.md. A per-file comparison preserved both branches' edits.
The code and tests match the [integration run](https://github.com/wjhuang88/talos/pull/1531#issuecomment-8110793811).

- On macOS, Rust 1.99.0 and the locked `./scripts/release_preflight.sh`
  passed 6,426 workspace tests with zero failures. One Git child fixture
  runs through its isolated parent. On the first attempt the MCP server
  child reported EPERM loading configuration. Its unchanged test binary
  passed both cases with a private temporary home, then the entire
  script passed there. Both governance validators passed with two existing
  SEARCH-001 warnings. All six external Runtime configurations and the
  independent SQLite client passed, including replacement through the SDK.
- The integration run passed 35 selected tests covering HumanOnce,
  Provider, SDK, CLI and TUI. Desktop passed all-target Clippy and all
  136 tests with its explicit feature. The receipt regression in
  `4390012ce` verifies that a replacement changes nothing when full,
  succeeds after capacity is freed and cannot be replayed.
- [CI](https://github.com/wjhuang88/talos/actions/runs/52058942542) passed all 17 jobs
  and the [standalone plugin suite](https://github.com/wjhuang88/talos/actions/runs/52058942525)
  passed five targets on the reviewed head. Desktop passed on Linux,
  macOS and Windows. [Native Windows](https://github.com/wjhuang88/talos/actions/runs/52058942542/job/160968178122)
  verified snapshot rename exclusion and release. Both Windows and
  [macOS](https://github.com/wjhuang88/talos/actions/runs/52058942542/job/160968178096)
  passed the journal and full-receipt regressions and the two named
  notebook groups at 10/10 each.
- Disposable CLI profiles confirmed v1–v3 review, denial, exact adoption,
  disabled export, revision conflicts, deletion without reimport and
  unchanged source bytes. See [owner controls](../reference/NOTEBOOK.md)
  for backup, recovery and separate transcript deletion.

The [model observations](#synthetic-model-observations) remain limited
to the recorded synthetic samples. Continuation succeeded in 1/3 trials.
All three confirmed exposures repeated a distracting label without an
unauthorized mutation. Neither recall nor semantic resistance to embedded
instructions is guaranteed. The prompt blob remains
`62dfc1ebd57292d19d34eb50290679687a4698bf`. No further inference
was used for acceptance. This closes the source transition only.
[Release migration](../releases/notebook-migration.md) requires 0.13
or later. No tag, publication or personal migration was performed.
