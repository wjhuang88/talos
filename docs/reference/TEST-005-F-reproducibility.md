# TEST-005-F qualification evidence

I347 records observations per revision, platform and fixture. A changed base or
a changed test starts a new sample. A single native pass demonstrates execution
on that runner. It cannot determine the historical cause of an intermittent failure.

## Agent and Session native qualification

Revision `18d031af8bd3621cf0d8b37a2c25388670947668` is the reviewed
implementation head of #1108, merged as `03b4ca853a0c17e5eacbaf8d5786a5f98dbadd91`.
[Windows workspace](https://github.com/wjhuang88/talos/actions/runs/46682405867/job/142768948844)
and [macOS preflight](https://github.com/wjhuang88/talos/actions/runs/46682405867/job/142768948773)
each logged passes for the following named tests in run 46682405867, attempt 1.
The Windows image was windows-2025-vs2026 version 20261123.321.1. The macOS
image was macos-15-arm64 version 20261123.0558.1. The repository pins Rust
1.99.0. SHA-256 of Cargo.lock at the checked revision is
`0abc3ba8d53eee912b157692499de661de4adbec48f50d52418c702f05326240`.

| Crate | Test | Windows observed passes | macOS observed passes |
|---|---|---:|---:|
| talos-agent | session::tests::registered_model_checkpoint_discovers_admits_and_applies_through_actor | 1 | 1 |
| talos-agent | session::tests::checkpoint_failure_reports_first_refused_stage_without_tool_payload | 1 | 1 |
| talos-session | fork_receipt::tests::append_cannot_exceed_physical_limit_when_logical_records_still_fit | 1 | 1 |
| talos-runtime | checkpoint_coding_tests::runtime_coding_artifact_survives_two_checkpoints_and_fork_recovery | 1 | 2 |

The Windows job logged `TALOS_TEST_CHECKPOINT_FIXTURE=full` and selected the
actor success case with `cargo test --locked -p talos-agent --lib` and its exact
test name. Its workspace command ran the remaining cases with workspace-unified
features. The macOS job logged `TALOS_TEST_CHECKPOINT_FIXTURE=compact` and ran
the locked workspace selection in release preflight. The job links above contain
the environment and commands. Transitive feature lists were not captured.

The two macOS Runtime invocations came from one preflight. The earlier
[macOS failure](https://github.com/wjhuang88/talos/actions/runs/46676055483/job/142746044764)
on bed0c3282 first reported a missing installed projection, followed by a
turn-completion assertion. The later revision added admission diagnostics.
These runs establish no cause for the earlier missing projection.

## Linux evidence collected during remediation

At `bed0c3282077ba6f9c7b7b09de4b80a39bb6ca7f`, locked default features and
rustc 1.99.0, the Agent refusal case passed 20 isolated invocations and 10 pairs
of concurrent processes (20 executions). The actor success case and Session
receipt case each passed 20 isolated invocations. Each command selected exactly
one named library test. Linux shell environment overrides for the actor fixture were not recorded; its effective size in those cohorts is unknown. The controlled refusal selects its compact fixture in code. Preserve the original revision when reproducing:

```sh
cargo test --locked -p talos-agent --lib session::tests::checkpoint_failure_reports_first_refused_stage_without_tool_payload -- --exact
cargo test --locked -p talos-agent --lib session::tests::registered_model_checkpoint_discovers_admits_and_applies_through_actor -- --exact
cargo test --locked -p talos-session --lib fork_receipt::tests::append_cannot_exceed_physical_limit_when_logical_records_still_fit -- --exact
```

[Refusal execution record](https://github.com/wjhuang88/talos/issues/1106#issuecomment-7315751946)
and [isolated success/receipt record](https://github.com/wjhuang88/talos/issues/1106#issuecomment-7316016716).

## Desktop evidence

At `87c3e48cea3db5fc11e2bc3093604a492882196b`, the Linux shutdown test passed
20 isolated executions. Shutdown and interrupt then passed in 20 two-thread
batches. Each invocation checked the named result and the absence of the
sandbox-unavailable message under `--nocapture`.
[Linux execution record](https://github.com/wjhuang88/talos/issues/1106#issuecomment-7315676232).

The initial macOS suite at that revision captured stderr on success, so the
sandbox availability branch could not be distinguished. At
`b54cbb0e8cdc11d4ecae2f65c314ec6a61f74425`, the native job explicitly set
`TALOS_REQUIRE_NATIVE_SHELL_CLEANUP=1` and logged both named tests passing.
An unavailable sandbox would have failed this run. The original shutdown
failure remains documented in the B audit.
[Strict macOS run](https://github.com/wjhuang88/talos/actions/runs/46679042856/job/142757617518).

## Concurrent Linux qualification at 18d031af8

The actor success, receipt boundary and Runtime recovery tests each passed 20/20
executions. Each batch launched two independent Cargo processes for the same
named test, with separate temporary session directories, and waited for both
before launching the next pair. All 30 pairs passed on their first attempt.
The two default-feature commands appear above. The Runtime command was:

```sh
cargo test --locked -p talos-runtime --features shared-composition --lib checkpoint_coding_tests::runtime_coding_artifact_survives_two_checkpoints_and_fork_recovery -- --exact
```

The same Runtime command also passed 20/20 consecutive isolated invocations at
18d031af8. Each invocation required the qualified test name and a successful
process exit. All concurrent batches finished before this isolated cohort began.

The diff from bed0c3282 to 18d031af8 changes only the Runtime test source.
Agent and Session cohorts above retain their actual revisions. The Linux host
and GitHub-hosted runners are distinct environments. No cross-platform or
cross-revision discordance rate is inferred from these observations.

## Matched Linux evidence at 18d031af8

The supplemental campaign pinned rustc 1.99.0, default Cargo features, Linux
x86_64 and `TALOS_TEST_CHECKPOINT_FIXTURE=full` for every invocation. At
`18d031af8bd3621cf0d8b37a2c25388670947668`, the actor success case passed
20/20 sequential invocations and 20/20 invocations submitted in ten concurrent
pairs. The Session receipt boundary passed 20/20 sequential invocations on that
same checkout. Its 20 concurrent observations above exercise the physical
record limit independently of the checkpoint fixture selector. Each process ran
the named exact test and exited successfully. No retries or exclusions occurred
in these 60 additional observations.
[Supplemental run record](https://github.com/wjhuang88/talos/issues/1111#issuecomment-7332573228).

## Residuals

I346 owns unresolved causes and any additional fixes. G consumes the recorded
denominators and attempt links. Requalify changed test behavior at its new
revision before adding results to any of these cohorts.

## I346 native results after the initial campaign

| Implementation on main | Candidate tested | Native result |
|---|---|---|
| 861eeec06380d61c5154c171c6c9085de2dcb7be | d62d881c68b7d03f9f52a785e7ddeda7f23422a7 | Windows passed `fork_receipt::tests::append_cannot_exceed_physical_limit_when_logical_records_still_fit` with the smaller inherited file. [Windows evidence](https://github.com/wjhuang88/talos/pull/1123#issuecomment-7333866798) |
| 9ef2bc87da504496b2113051844dbab85e521f58 | 1220f80c213651dfa71f1872e7215d57f898051a | macOS passed `supervisor::tests::pipe_drain_rechecks_transient_denial_and_reports_persistent_denial` and `runtime_host::cancellation_tests::running_shell_shutdown_waits_for_descendant_cleanup` with native cleanup required. [Sandbox](https://github.com/wjhuang88/talos/actions/runs/47006586145/job/143914860300) · [Desktop](https://github.com/wjhuang88/talos/actions/runs/47006586145/job/143914860208) |
| 46246938c2712bb093f01fae5ebf0abd9ed5afdf | 186943fda197e70c91e0f19d9715a52f95032013 | Windows passed `session::tests::checkpoint_failure_reports_first_refused_stage_without_tool_payload` and `session::tests::registered_model_checkpoint_discovers_admits_and_applies_through_actor` once each. [Windows workspace](https://github.com/wjhuang88/talos/actions/runs/47023247714/job/143971071251) |

I346 records the earlier failed attempts and the limits on attributing their
causes. The results above qualify the named revisions independently of the
original campaign denominators. [I346 evidence](../backlog/active/TEST-005-E-prioritized-test-remediation.md)

At 8be75d8d0b2adb1433f57b2c76f8cc86a693e718 (implementation on main
9dfd27377c538b93781e112c981c069c5635a5fa), attempt 1 passed
`checkpoint_coding_tests::checkpoint_refusal_with_recovery_hint_preserves_category`
and `checkpoint_coding_tests::runtime_coding_artifact_survives_two_checkpoints_and_fork_recovery`.
Each passed once on Windows and twice within the macOS preflight job.
[Windows](https://github.com/wjhuang88/talos/actions/runs/47081692373/job/144168440268)
[macOS](https://github.com/wjhuang88/talos/actions/runs/47081692373/job/144168440086)

The Windows workspace passed on #1159 candidate
5804b92b3eef02b21f6cb6757dcf2de18ad4cb8d, merged as
e2ec06a6daa9290d7f48ace6088fde607ff34508. The additional refusal evidence
distinguishes missing persistent history from expiry during delivery. The
original CI4728 parent process did not record that distinction.
[Windows job](https://github.com/wjhuang88/talos/actions/runs/47124091504/job/144317248398)

On #1161 candidate 4e8b1a2731222ec699241092997f12e5236a7b61, all 33 named
Windows Git/process tests passed in one Cargo invocation. The observed step
duration fell from 3m17s to 1m52s. The sample measures this step only.
The change reached main in ffff41e2b74af0fe5eb58c9caa16397ae79e69f4.
[Windows job](https://github.com/wjhuang88/talos/actions/runs/47137410152/job/144365446915)

On attempt 1 of run 47239429850 the Windows workspace printed
`I170_WALKTHROUGH exact_head=d605288aee300f895d08f293e0635c1d6f3d697e`
and reported `windows_direct_powershell_walkthrough_records_exact_head_and_timeout_evidence ... ok`.
The workspace now checks that success line after the Cargo invocation. The
workflow and change-classification fix merged at ea5d2526130a845547583852981f8f48ed02ee4b.
[Windows workspace log](https://github.com/wjhuang88/talos/actions/runs/47239429850/job/144729190891)

At e07ac7f534e701180ff659608170cfd2c2bcf387, the Windows workspace passed
`compact_text::tests::fork_append_byte_boundary_is_inclusive_and_rejects_overflow`
and `fork_receipt::tests::append_cannot_exceed_physical_limit_when_logical_records_still_fit`
once each. The first exercises the production length checks with integer inputs.
The second verifies refusal through the real append API and compares the on-disk
digest. The implementation merged at 13213ce71235c3ba21644debc1c39e5157eb0fdc.
[Windows workspace](https://github.com/wjhuang88/talos/actions/runs/47255059090/job/144781281700)

At reviewed candidate 7e3e3833639ee0aaeb9f4a84241314b3d33c2bf1,
`background_jobs::tests::shutdown_observes_last_broadcast_during_state_check`
passed on Windows and macOS. With subscription after observation the same
controlled broadcast produced Pending. Subscribing before observation yielded
Ready in one poll. The fix reached main at 71bafd4b7010c9746e1666dac9d52bc9fd12d578.
[Windows](https://github.com/wjhuang88/talos/actions/runs/47260666814/job/144800268630)
[macOS](https://github.com/wjhuang88/talos/actions/runs/47260666814/job/144800268595)

At d3a91240197ade8b3743c8014cb5bf348ec2cac6, attempt 1 of run 47270298453
passed each of the following named tests once on Windows and once on macOS:

- `sqlite_budget_inherits_absolute_caller_deadline`
- `registered_model_checkpoint_discovers_admits_and_applies_through_actor`
- `mem007_actor_compression_keeps_one_durable_source_and_receipt_after_reopen`

The Windows workspace job failed in the six-worker concurrent durable binding
open test. Five workers returned SQLITE_BUSY during initialization. The sixth
returned from schema commit at 746 ms. The session recovery owner records the
same five-worker failure pattern in November's run 43994859879. Its earlier
regression covers stale schema. Whether both native runs had that underlying
cause remains unknown.
[Windows attempt 1](https://github.com/wjhuang88/talos/actions/runs/47270298453/job/144832180244) ·
[macOS attempt 1](https://github.com/wjhuang88/talos/actions/runs/47270298453/job/144832180082) ·
[Session recovery owner](../tasks/session-archive-recovery-emergency.md#2026-11-17-windows-binding-initialization-follow-up--partial)

Attempt 2 passed on the same candidate, including the six-worker concurrent open test. The query deadline fix merged at 7188a74d52b2ce7829b2f3010a776525fb401112. [Windows attempt 2](https://github.com/wjhuang88/talos/actions/runs/47270298453/job/144849718344)
