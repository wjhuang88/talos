# I449 Standalone automation traces and failure evidence

> Document status: Complete
> Published plan date: 2026-12-31
> Baseline: 58d7e2a92a00d80c89a0b8bf60e5567c7eb92391
> Planned objective: Let a Rust host keep failure evidence before changing the scene.
> MVP deliverable: An offline external Rust example records independent attempts, a lost response and recovery after process termination.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | OBS-003 / I449, standalone Rust automation tracing, failure collection, bounded retention and local recovery |
| Claimed At | 2026-12-31 |
| Source Issue | #1632 |
| Governance Claim PR | #1647 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer delegated unattended delivery. [Independent technical, API and security reviews](https://github.com/wjhuang88/talos/pull/1649#issuecomment-8256908306), [CI](https://github.com/wjhuang88/talos/actions/runs/52982806800) and [separate merge decision](https://github.com/wjhuang88/talos/pull/1649#issuecomment-8258581018) for #1649. |
| Implementation PR | #1649 |
| Last Updated | 2026-12-31 |
| Handoff / Release Condition | Verify all three external acceptance cases on main, review data boundaries and record the delivery SHA. |

## Selection and dependencies

Select [OBS-003](../backlog/active/OBS-003-automation-traces.md)
and its [three external checks](../backlog/active/OBS-003-automation-traces.md#requested-checks).
The claim and activation take effect together on main after merge.
Follow [the required reads](../backlog/active/OBS-003-automation-traces.md#required-reads).
Keep ADR-006's local event boundary and the existing hook and permission
semantics. No dependency on a provider, plugin release, user data,
browser implementation, session actor or a global event bus.

At `58d7e2a92`, checked all 440 numbered iteration files,
the historical index, open PRs, remote branches and #1632. Keep I164
and I404 paused, I249 deferred in Planned, and I277, I302 and I318 in
Review. Preserve active I324 with its Git decision blocked. No separate
Blocked header. Leave I363 in progress, I446 on Search and I447 on
Bedrock with their owners. Close I448 first using the verified #1646
merge. No competing recorder implementation, claim or dependency.

## Unattended execution

Work mode: Standard. Deferred validation tracker: None.

Use the sole maintainer's unattended authorization for isolated local
work, commits, pushes, Issue updates, CI and separately reviewed merges
within this session and shared workstation limits. Use pinned Rust
1.99.0, offline fixtures and disposable directories. No deployments,
tags, release, root guide edits, new native dependencies or changes
to real user data. Use existing Rust libraries and an explicitly
selected local directory with suitable access controls. If a local
capability cannot be obtained, report the gap and preserve the
application's result. Never fall back to an ambient storage root.

1. A. After the effective claim, branch from that commit or newer main.
   Establish the API, privacy and lifecycle decision. Exercise direct
   and hook reports, ordering, correlation, parent, duration, explicit
   delivery, cancellation and optional local receivers. Validate the
   versioned representation and absence of implicit collection or I/O.
2. B. Build on A. Preserve the original failure before bounded,
   authorized collection. Exercise cleanup order, host retry, exactly
   one submission with unknown outcome, denial, unsafe evidence, stalled
   and failed collectors and a failed receiver. Preserve separate
   attempts and verify safe typed evidence. Do not perform a retry.
3. C. Build on A and B. Test limits on retained steps, bytes and age,
   failure retention, successful cleanup, storage failure and private
   account and run separation. Interrupt a real process and recover
   committed records, identifying gaps without replay or disclosure.
4. D. Update [the SDK contract](../reference/RUNTIME-SDK-CONTRACT.md)
   and a standalone mode in the independent external Rust fixture.
   Run all three scenarios without a provider, locked focused tests,
   the SDK feature matrix, Windows MSVC cross-check, governance and
   claim validators and the full locked workspace preflight. Require
   independent technical/API and security review, exact candidate CI,
   separate authorization and verified main before closure.

Record results and next steps here. Sync the Story, indexes, Board,
matrix and Issue in order. Retry transient infrastructure failures
on unchanged inputs. Stop the affected path on ambiguous authority
or invalid state. Keep failed criteria in OBS-003. Resume at the first
unmet gate using the recorded revision. Roll back the slice as a unit
without touching host evidence or replaying business actions.

## Local verification

Implementation: `b3d1938ee5fcb18945c29f6fe65e528da2d19d33`

The [claim](https://github.com/wjhuang88/talos/pull/1647) took effect
at `0212aadfb0663700b38be9e00126467d3462856f`. The separate
implementation worktree started there. The baseline passed the locked offline
Runtime test build and the standalone SDK consumer before edits.

### A · Direct and plugin events

[ADR-179](../decisions/179-automation-traces.md) defines the versioned
projection in [Core](../../crates/talos-core/src/automation.rs).
The [Runtime entry](../../crates/talos-runtime/src/automation.rs)
uses no agent, provider, session, key or browser. The host supplies
the scope, optional session link and delivery facts. A bounded receiver
can observe each update. A slow or closed receiver loses its own
updates. The adapter checks the call ID and name in memory. No tool
name, call ID, input or output goes into an event. The same error
observation accompanied both local refusal and a lost reply.

### B · Failure before cleanup

The [external consumer](../../tests/fixtures/runtime-sdk-external/src/automation.rs)
recorded a failed lookup with a zero match count before cleanup, then
retried under host control. Both attempts were readable separately.
Each simulated lost reply caused one submission. A stalled collector
and a collector error both left the original timeout and uncertain
delivery intact. Unit tests exercised a blocking poll, panic, dropped
barrier, mismatched evidence permissions, cancellation and a definite
negative result. The SDK does not dispatch or retry.

### C · Limits and interruption

After four successes, an independent writer marked step 12 dispatched
and recorded its timeout before entering the collector. The parent
killed that process during collection. A fresh reader recovered steps
3, 4 and 12, two evictions, uncertain delivery and an interrupted
capture. The fixture checked the files for private markers, queried
another account and verified no files in memory-only mode.

Additional tests exercised concurrent runs and accounts, age and encoded
size, failure context, clean success and inaccessible staging. Three
new assertions failed on the first draft. An empty lock remained after
cleanup, a staging directory prevented reading a valid previous commit,
and a second attempt with no predecessor or eviction passed validation.
All three passed after the corrections. A contender that opened the old
lock cannot acquire the replacement writer's scope.

The first independent reviews identified gaps in interruption
sequences, decoding, expiry and initial staging. Five regressions
failed on the earlier draft. Finalization now publishes an update,
and recovery marks the projected interruption exactly once, preserving
the original timestamp. Inspection prunes the live window. An expired
entry cannot return after a clock change. The live handoff and retry
number survive. Orphaned private staging is never treated as committed.

A second review caught an inconsistent retry. A retained success at
step 1, attempt 2 could be read as attempt 1 after changing just that
field. Three negative checks reproduced impossible gaps at step 1,
after a confirmed predecessor and beyond the last possible step.
All eight regressions passed after correction. Legal gaps after failure
and between nonconsecutive steps remain readable. The Runtime tests use
the workspace's pinned proptest revision as a dev dependency. An extra
2,048 generated histories exercised retries, byte and count limits,
round trips and refusal of truncated JSON.

On Linux a disposable Rust consumer recorded a handoff. Its parent
then set a 32-byte file limit on that child alone using `RLIMIT_FSIZE`.
The partial write reported a storage gap in memory. The original timeout
and uncertain delivery survived. After the parent restored the limit,
the child recovered the previous handoff with an interrupted tail.
This exercised a real write failure without exhausting the disk.

With the same isolated debug consumer, filling 1,024 slots then recording
a failure took about 8.08 s including setup of those steps when every
update encoded the whole window. Tracking encoded lengths incrementally
brought the latest run to about 95 ms. A 64 KiB window retained 195
of 1,024 steps in 65,498 bytes. These are individual local measurements.
The byte limit and its eviction test are the contract.

### D · Commands and gates

These Linux x86_64 checks used Rust 1.99.0, separate Cargo targets,
a private network and locked dependencies.

```sh
PROPTEST_CASES=2048 cargo test --offline --locked -p talos-runtime --lib automation::tests::generated_histories_round_trip
cargo test --offline --locked -p talos-core -p talos-runtime --lib automation::
cargo run --offline --locked --manifest-path tests/fixtures/runtime-sdk-external/Cargo.toml --target-dir "$CARGO_TARGET_DIR" -- --automation-trace
cargo xwin check --locked -p talos-runtime -p talos-core --tests --target x86_64-pc-windows-msvc
cargo clippy --offline --locked -p talos-runtime -p talos-core --all-targets --no-deps -- -D warnings
cargo clippy --offline --locked -p talos-runtime --features local-storage --all-targets -- -D warnings
cargo test --offline --locked -p talos-runtime --features local-storage --lib --test vector_source
cargo fmt --all -- --check
python3 -B scripts/validate_runtime_sdk_fixture.py --check-only
```

One Core schema test, 29 Runtime trace tests and all three external
cases passed. The local-storage configuration passed 148 library tests
and one integration test. Both Clippy commands and formatting passed.
The MSVC test cross-check passed with existing dead code warnings for
`start_state` and `execute_with_start_evidence` in talos-tools.
Native Windows execution is a separate gate.

Two existing local-storage tests timed out during a two-thread run.
The coding fixture completed both checkpoints before hitting its
30-second recovery deadline. The I334 permission test reached its
15-second turn deadline. Cleanup of prior build artifacts overlapped
the run. The cause is unconfirmed. With unchanged sources and
`RUST_TEST_THREADS=1`, both tests passed together in isolation and
then in the full 148-test suite. No deadlines or assertions changed.

On the implementation tree, `RUST_TEST_THREADS=1 ./scripts/release_preflight.sh`
exited 0 in 18 min 40 s. The locked suites reported 6,701 passes and
no failures. The existing Git child fixture runs under its isolated
parent. All six external SDK configurations ran the automation cases.
The independent SQLite consumer passed. Both governance validators
passed with two existing Search claim warnings.

Two more isolated Linux consumers exercised the public API. One ran
the Rust example copied from the SDK guide and kept the original error
message out of JSON. Another held eight collectors in 30-second blocking
polls. Further captures returned `Busy` both before and after the
two-second waits expired. A separate persistent run completed and
removed its files. All eight timeouts preserved the original cause
and uncertain delivery. The host process exited in 2.004 seconds under
a seven-second external watchdog.

### E · Integration

The [verified merge](#verified-merge) records the independent reviews,
CI, separate authorization and offline mainline acceptance. The first
candidate and subsequent target change are recorded below.

### Integration on the refreshed target

The first [candidate](https://github.com/wjhuang88/talos/commit/ae4a22fd1c0426bcb6502fb3450e107c81863eab)
passed the full Linux preflight again. The
[review](https://github.com/wjhuang88/talos/pull/1649#issuecomment-8254393641)
and [combined checks](https://github.com/wjhuang88/talos/pull/1649#issuecomment-8254981159)
covered the intervening #1645 change. The combined tree passed
6,702 tests, including the new HumanOnce case. The first candidate's
[Windows workspace](https://github.com/wjhuang88/talos/actions/runs/52967109438/job/163994991763)
passed all 28 portable trace checks. The
[macOS workspace](https://github.com/wjhuang88/talos/actions/runs/52967109438/job/163994991579)
also passed both Unix-only checks and the external fixture in all
six configurations.

[PR #1651](https://github.com/wjhuang88/talos/pull/1651) recorded the
Computer decision as ADR-178 on main at
`82d890bccde5174751d954458ae2156f89539629`. Use ADR-179 for the recorder.
The integration update preserves both owner chains. The only change
to the recorder source is the decision reference in a module comment.
The revised candidate received fresh independent reviews and CI.

## Verified merge

Completion Commit: 20c1d8b6e6edb8dcc9ad648f4dc47284ee05c7fd

[PR #1649](https://github.com/wjhuang88/talos/pull/1649) merged `873399c4499c56b37d998f6ae38725c28fb0cf8c` into
`82d890bccde5174751d954458ae2156f89539629`. Both parents and the file tree
`544bd889b503ada0526ae63a3de78930efd57d74` matched the reviewed test merge.
The effective claim from #1647 remained in force.
[PR checks](https://github.com/wjhuang88/talos/actions/runs/52982806800) and
[mainline checks](https://github.com/wjhuang88/talos/actions/runs/52993186575) were verified separately.

All 22 selected PR jobs passed on the first attempt.
The [Windows workspace](https://github.com/wjhuang88/talos/actions/runs/52982806800/job/164047182580)
ran all 28 portable trace tests. The
[macOS workspace](https://github.com/wjhuang88/talos/actions/runs/52982806800/job/164047182048)
ran all 30, including two Unix-only tests. All six external SDK
configurations exercised the three automation scenarios on macOS.
The [independent reviews](https://github.com/wjhuang88/talos/pull/1649#issuecomment-8256908306)
covered the revised head and its baseline. The
[delegated decision](https://github.com/wjhuang88/talos/pull/1649#issuecomment-8258581018)
was recorded separately.

On the refreshed target the first serial workspace run stopped in two
existing Agent tests. The large receipt query returned no result
(checkpoint_history.rs, line 1729). The output-page permission
recheck hit its 15-second deadline (command_output.rs, line 962).
System I/O pressure was high. The cause is unconfirmed. The same
test executable passed both checks in three consecutive isolated runs.
Both passed in the next 863-test Agent run. That preflight later
reported `Unavailable` once in the Runtime case for clean success and
retention after a retry. The log did not identify the failing I/O
operation. Its cause remains unknown. On the same filesystem the
unchanged Runtime test executable passed 20 isolated repetitions
and all 29 trace tests. A separate Rust consumer ran 100 more cycles of
creation, cleanup, retry, recovery and expiry. All 1,500 timed
operations passed. The longest took 520 ms. No assertion or
deadline changed.

All 165 Runtime tests passed in isolation and in the unchanged
`RUST_TEST_THREADS=1 ./scripts/release_preflight.sh` run. The full run
reported 6,702 passes and zero failures. The existing Git child fixture
ran through its isolated parent. The six external SDK configurations,
the SQLite consumer and both governance checks passed. Two pre-existing
Search claim warnings remain. The [integration record](https://github.com/wjhuang88/talos/pull/1649#issuecomment-8256942277)
identifies the verified tree and patch.

The six selected mainline jobs passed. In a clean Linux x86_64
checkout of this merge, I used Rust 1.99.0 with a new, separate
Cargo target directory and a private network. The locked offline
`--automation-trace` command from section D exercised all three
cases. The default independent SDK consumer repeated them and
passed its existing checks. The Core schema test and all 29 Runtime
trace tests passed. Their names matched the Linux candidate.
The checkout stayed clean.

Recovery reads only committed state and never starts a business
action. The host retains authority over capture, retries, cleanup
and private storage. A blocked collector can outlive the bounded wait.
Forced termination requires process isolation. No release, browser
implementation or changes to permission defaults. Synchronize #1632
after this closeout reaches main.
