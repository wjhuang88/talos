# I426 Continue a long tool turn after compaction

> Document status: Complete
> Published plan date: 2026-12-28
> Planned objective: Recover a full request within the current turn after a completed tool batch.
> MVP deliverable: One TUI or Runtime SDK submission finishes through a verified checkpoint without replaying tools.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | MEM-013 / #1550 automatic and manual recovery of completed tool batches in one TUI or SDK turn |
| Claimed At | 2026-12-28 |
| Source Issue | #1550 |
| Governance Claim PR | #1553 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer authorized isolated parallel work and closeout on 2026-12-28. See the [claim decision](https://github.com/wjhuang88/talos/pull/1553#issuecomment-8141463498), independent Agent [SDK](https://github.com/wjhuang88/talos/pull/1559#issuecomment-8145885868) and [safety](https://github.com/wjhuang88/talos/pull/1559#issuecomment-8145886707) reviews and [delegated merge decision](https://github.com/wjhuang88/talos/pull/1559#issuecomment-8147548935). |
| Implementation PR | #1559 |
| Last Updated | 2026-12-28 |
| Handoff / Release Condition | All five acceptance rows verified in #1559. No release or permission change. |

Ownership and activation take effect together only on the finalized claim
merge into main. Start the implementation branch from that merge or later.

## Selection

At `eb3e4a11b`, checked 417 numbered iteration files. Retain I164 and
I404 paused, I249 deferred, I277, I302, I318 and I422 in Review and
I324 decision-blocked. Keep I363 with its actor. Leave I423 Search,
I424 Vertex and I425 Go to their owners. No separate Blocked header
or competing #1550 branch or PR. Recheck overlap, including shared
files, before merge. Select only [MEM-013](../backlog/active/MEM-013-single-turn-compaction.md#required-reads)
after its predecessor MEM-005. Keep its exclusions and all five
[acceptance rows](../backlog/active/MEM-013-single-turn-compaction.md#acceptance).

## Execution

Standard mode, no deferred validation. Each step depends on the previous
one. Work in an isolated checkout with the pinned Rust toolchain, bounded
build concurrency, local synthetic providers and temporary data. Use
GitHub for this issue and its PRs. No paid calls, profile changes, data
migration, destructive operations or release.

| Step | Deliverable and verification | Recovery |
|---|---|---|
| A | Establish failing controls for source binding, both result orders and admission. Verify selection, complete pairs, deadline and privacy boundaries in talos-agent. | Preserve canonical messages and original limits. |
| B | Verify automatic and manual checkpoint reuse, rejection, bounded fallback and host feedback in Agent and Runtime. Exercise multi-turn, image, steering, write and reopen cases. | Retain the verified projection or refuse an oversized request. |
| C | Drive the built talos binary with a local provider, including a TUI terminal. Update both READMEs, architecture and SDK contract. Run locked focused tests and full preflight including external fixtures. | Reproduce failures locally, correct and revalidate the full candidate. |
| D | Synchronize owners before indexes and Board. Review the staged diff, run both governance validators and obtain exact-head CI and independent technical, API and privacy/security review. Recheck target, scope and feedback before merge. | Record failures here and resume at the last verified step. Prior behavior can be restored without touching raw history. |

Use up to six local build jobs within the approved task window. Use
`./scripts/release_preflight.sh` for the full workspace check.
Keep work in Review until a reachable implementation commit supports
closeout. Record each verified stage and outstanding checks here. Retry
transient infrastructure failures on the same head. Revalidate substantive
corrections and keep any unmet acceptance with #1550.

## Baseline observations

On Linux with Rust 1.99.0 at `eb3e4a11b`, a disposable copy with only the
five probes from #1550 reproduced the defect. Ran
`cargo test --locked -p talos-agent -p talos-runtime --lib -- _probe --nocapture --test-threads=1`.
With 85 successful calls in both cases, short results first stopped at
38,046 / 36,500 and long results first continued after two omissions.
Neither applied a checkpoint. Live binding failed at 2,166,390 bytes
while recovered binding succeeded. Manual preparation failed at
31,697 / 33,017. These measurements describe the baseline only.

## Verification

The claim reached main in [#1553](https://github.com/wjhuang88/talos/pull/1553)
at `88c945e86`. Used a separate checkout and Cargo target for this candidate.
Linux x86_64, Rust 1.99.0, default features, temporary sessions and loopback
or synthetic models. These checks exercise behavior and persistence. They
do not measure live model quality or provider billing.

- **A and B** — `cargo test --locked -p talos-agent -p talos-runtime --lib -- checkpoint request_plan compaction::source ordinary_auto prepared_execution execution_ledger single_turn_compaction`
  passed 183 Agent and 9 Runtime tests. The SDK cases crossed 36,500
  tokens in both reported orders and completed the 86th request without
  omissions. The longer run applied multiple checkpoints during 201
  successful calls. Resending the completed write produced an error with
  exactly one approval and one execution. Changed command and memory inputs
  still reach Auto assessment and fail the final identity check.
- **Coverage and failure controls** — verified manual reuse, reversed parallel
  results, twelve steering inputs, a pending image, protected replay, partial
  batches and mixed history. A longer loop now extends the earlier fold.
  The 36-result binding crossed 2 MiB and matched recovered identities.
  Cancellation, oversized records and stale sources preserve the previous
  binding. Invalid replacement retains the verified view. Tests count
  suppression, the 64-omission ceiling, insufficient capacity and rejection
  of interior submissions and discovery. The older 50-turn restart test passed.
- **Review correction** — a prior checkpoint spanning old and current
  exchanges could lose the current batches when extending it. With 360
  older parallel batches, the second request failed at 44,631 / 36,500.
  The planner now accounts for every verified prior position once before
  selecting additional batches. The regression checks both manual and
  automatic extension, full retention of the prior set, ordered unique
  sources and zero omissions in the sealed requests.
- **C** — `cargo build --locked -p talos-cli --bin talos` followed by
  `python3 scripts/test_compact_cli.py "$CARGO_TARGET_DIR/debug/talos"`
  with and without `--tui`. Each mode reached `LOCAL_READ_TURN_OK` after
  44 real reads, four summary calls and 31 requests using the checkpoint.
  Reopening rebuilt the projection from the original records. The PTY
  waits for the final answer in the transcript before shutdown. Waiting
  only for streamed text had raced persistence. Three consecutive PTY
  repeats passed after this correction.
- **History and privacy** — `python3 scripts/test_checkpoint_history_cli.py "$CARGO_TARGET_DIR/debug/talos"`
  passed on the unchanged claim merge and the revised CLI. The original
  fixture expected legacy refusal for a selected UUID TLOG. Both binaries
  already permitted its user-text search under [ADR-105](../decisions/105-selected-session-history-recovery.md).
  The corrected test distinguishes durable and checkpoint references,
  verifies legacy JSONL refusal and checks both original byte prefixes.
  See the [read snapshot lesson](../../EVOLUTION.md#2026-12-28---measure-checkpoint-reuse-with-real-read-snapshots).

During workspace validation the SQLite busy-database test once timed
out on its one-second retry during another build. It passed three isolated
reruns with its original deadline. No Session code or test limits changed.

## Verified merge

Completion Commit: 3173bdbc9308cc7a8b2514f313dab0b0b0c3b125

Step D completed on 2026-12-28. [PR #1559](https://github.com/wjhuang88/talos/pull/1559)
merged `60eb0fc160595ab9cf71c6d27a42a64c0b9fc82e` after independent Agent
review and the separate maintainer decision above. The merge retained
the parallel Go closeout in #1563. No acceptance item was deferred.

- Linux x86_64, Rust 1.99.0, `RUST_TEST_THREADS=1` and
  `./scripts/release_preflight.sh` passed with 6,508 workspace tests,
  zero failures and one existing child fixture invoked by its parent.
  Six external SDK configurations and the SQLite consumer passed.
  Rebuilt the standalone CLI and repeated both terminal modes and history
  checks. The local-storage feature check, all-target Clippy, 118 library
  tests, one vector test and all six named SDK acceptance groups passed.
- [CI attempt 2](https://github.com/wjhuang88/talos/actions/runs/52267064074/attempts/2)
  passed all 17 selected jobs, including both governance checks, the
  [Windows workspace](https://github.com/wjhuang88/talos/actions/runs/52267064074/job/161636000400)
  and [macOS preflight](https://github.com/wjhuang88/talos/actions/runs/52267064074/job/161654676550).
  Both native logs confirm the two SDK cases, the 360-batch extension
  and recovery from a fork. The first macOS run reported a
  [busy language bundle](https://github.com/wjhuang88/talos/pull/1559#issuecomment-8146900900). The unchanged test passed on retry.
- Earlier local runs saw a search timeout, a notebook writer conflict
  assertion and a command-output deadline. The original tests passed
  in isolation and during full preflight. A later [focused run](https://github.com/wjhuang88/talos/pull/1559#issuecomment-8146054988)
  saw one rejected history query after two successful checkpoints.
  Three isolated repeats and the full focused command passed on the same
  head. The causes remain unconfirmed. No deadlines or assertions were
  relaxed. The two existing Search claim warnings belong to separate owners.

### Additional recovery checks

An [external SDK test](https://github.com/wjhuang88/talos/pull/1564#issuecomment-8148750066)
with one write and 550 distinct reads delivered 2,200,014 bytes in a
single turn. All 67 checkpoints applied, with zero omissions. Resending
the write ID left one approval and one execution. Count the bytes delivered
to the model after the ordinary 4,000-byte preview limit. Each 301-call
probe finished with only 1,200,014 bytes of tool results.

The fork fixture also reported one incomplete shutdown after a correct
answer and another rejected history search. Eight diagnostic runs each
before and after #1559 passed. All 104 discovery boundaries per revision
matched the earlier prefix rule. These runs did not establish a cause.
The uninstrumented focused suite passed again. A repository search timed
out during an extra preflight and passed five isolated repeats. A later
check detected a [shared build directory](../../EVOLUTION.md#2026-12-28---isolate-cargo-builds-for-copied-sdk-fixtures).
With a fresh target at `3393470ea`, preflight passed 6,508 workspace
tests including the original fork and search tests. All six SDK
configurations and the SQLite consumer passed. This run used the
sources from before the I427 merge.
