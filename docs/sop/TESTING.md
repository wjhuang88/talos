# SOP: Testing

## Purpose

Define the testing strategy and requirements for the Talos project.

## Allocator Compatibility

For allocator-related changes, test affected executable targets and a downstream SDK consumer
with its own supported allocator. Where native module boundaries exist, test heterogeneous
allocation domains, alignment, empty buffers, error/cancellation cleanup and module lifetime.
For process and Wasm plugins test the existing transport or guest-memory ownership contract.
Use native platform execution where required and memory diagnostics where supported; do not
claim unexecuted combinations passed. No new allocator dependency or unconditional CI matrix
is required by this documentation alone.

## Testing Layers

### Unit Tests

- Location: `#[cfg(test)] mod tests` within each source file.
- Purpose: Test individual functions, methods, and type behavior.
- Run: `cargo test -p talos-{crate}`

### Integration Tests

- Location: `tests/` directory at workspace root or per-crate.
- Purpose: Test cross-crate interactions and end-to-end flows.
- Run: `cargo test --workspace`

### Property Tests

- Use `proptest` for:
  - Protocol message parsing and serialization
  - Config file parsing and validation
  - Session storage read/write roundtrips
- Property tests verify invariants hold for arbitrary valid inputs.

### Async Tests

- Use `#[tokio::test]` for async test functions.
- `current_thread` selects a single-thread scheduler. For an operation that can hang, apply an explicit watchdog and report the last completed stage on expiry. A Tokio timeout requires the runtime to make progress; use a process-level watchdog for blocking native work.
- Use `CancellationToken` for graceful test cleanup.
- For L1 and L2 tests, use test doubles for dependencies outside the contract under test. Exercise the actual native dependency when its behavior is the L3 contract.

## Contracts and review criteria

Classify each new or changed test by the behavior its assertions establish. A mixed integration
fixture may exercise several layers. Name its primary contract and identify the native or timing
dependencies separately.

| Layer | Contract | Required evidence |
|---|---|---|
| L1 deterministic logic | A parser, policy decision or state transition maps controlled inputs to an expected result. | Exercise positive and negative cases. Assert the decision, typed rejection or state transition. |
| L2 deterministic component | Cooperating actors honor ordering, expiry, cancellation and publication rules. | Establish ordering with a barrier, channel or explicit poll point. Control time and inspect the resulting state and side effects. |
| L3 native integration | The real OS, Git, filesystem, database or transport satisfies its platform contract. | Isolate resources per test. Record platform, features, reached stage and cleanup outcome. Check the externally visible effect on the target platform. |
| L4 performance or stress | A documented resource or elapsed-time budget holds for a specified workload. | Record the budget source, native platform, load, fixture size, sample count and measurement method. Report watchdog expiry separately from a measured SLA violation. |

For logic deadlines, inject a clock or use paused Tokio time and advance it at a known stage.
System time, blocking I/O and child processes use their own time sources. Use a readiness signal
before interrupting an operation; sleeping for an estimated duration cannot establish readiness.
Validate the required partial order when several event orders satisfy the contract.

Isolate the resources a test uses, including its workspace, database, port allocation or subprocess environment. Pass
HOME, PATH and Git configuration to the child when possible. Document and guard unavoidable
process-wide mutations, restore them on failure, and verify cleanup before disposing of the
fixture. Record the seed and minimized input for a randomized failure.

### Reviewing assertions and failures

1. Identify the operation, the stage under test and its prerequisites. Trace how the fixture
   reaches that stage. For negative cases, provide a coherent fixture and assert the specific
   rejection plus the relevant unchanged state, absent side effect or invocation count.
2. Check that the test would detect removal of the target behavior. For a high-risk refusal or
   race, retain a red-first regression, a bounded mutation check or equivalent direct evidence.
   In the Git attributes fixture, matching bytes and object IDs lets the malformed input reach
   the parser. In the producer deadline fixture, a controlled clock crossing and an empty cache
   together establish that a late credential was refused.
3. On failure, preserve the original run, attempt, checkout, command, features, platform and
   earliest abnormal stage. Record sanitized typed reasons and the assertions left unreached.
   A failed prerequisites summary adds no independent failure. A same-head rerun is diagnostic;
   compare inputs and environment before classifying discordance.
4. Route an exception to the fixture or subsystem owner with rationale, evidence, residual risk
   and a condition for removal. Security and permission cases retain independent security review.
   Route proposed CI classifier, native gate or release changes through their own authorized work
   slice with regression evidence.

For reviewed examples and sampling limits, see the [CI failure census](../reference/TEST-005-A-ci-failure-census.md),
the [workspace oracle audit](../reference/TEST-005-B-workspace-oracle-inventory.md)
and the [revision-specific qualification report](../reference/TEST-005-F-reproducibility.md).

### CI quality reporting

The CI quality report workflow collects attempts of `ci.yml` for the two previous
complete UTC days. Its summary compares first-attempt success counts and eligible
denominators. Download the dated JSONL artifacts to inspect individual attempts
and job steps. For a local report, authenticate `gh` with read access to Actions
and run from the repository root:

```sh
python3 scripts/collect_ci_attempts.py 2026-11-04T13:36:31Z 2026-11-04T13:36:31Z > attempts.jsonl
python3 scripts/report_ci_attempts.py attempts.jsonl
```

After a CI rerun completes, the workflow also archives all available attempts for
its run ID, including runs created before the daily window. Each retry artifact
contains a snapshot. Identify unique attempts by run ID and attempt number.
Scheduled and retry reports load `docs/reference/TEST-005-G-reviewed-inputs.json`.
To record reviewed job attribution, add a `jobs` map under the run/attempt entry,
keyed by job ID. Link the evidence in `url` and record the sanitized `signature`,
`owner`, `layer` and `disposition` where established. Record a verified root cause in `confirmed_cause` with an evidence URL. An observed signature alone keeps the job in the unattributed count and age series. The stage fingerprint
groups observations of the same step. The signature groups reviewed failures.

For audited reruns, pass `--evidence reviewed-inputs.json` to the reporter.
Key each entry by `run/attempt`. Supply an `input_evidence_url` linking the
supporting record and a `verified_inputs` object with explicit string values for
`checkout`, `runner_image`, `toolchain`, `features`, `fixture`, `jobs` and
`command`. Describe the entire executed job set in stable order. Document
inapplicable features or fixtures in the supporting record. Omit the entry when
inputs cannot be established. Adjacent attempts require matching values and run
SHA to enter the comparable denominator. The report links both evidence records.

For new or changed L1/L2 tests, the reviewer records the layer, controlled inputs,
observable assertion and cleanup in the PR. Follow “Reviewing assertions and
failures” above to record any exception and its owner.

## Coverage Requirements

| Component | Minimum | Rationale |
| --- | --- | --- |
| `talos-core` (protocol types) | High | Foundation types, must be correct |
| `talos-agent` (turn loop) | High | Core logic, hard to debug in production |
| `talos-permission` | High | Security-sensitive |
| `talos-sandbox` | High | Security-sensitive, platform-specific |
| `talos-session` | Medium | Persistence correctness |
| `talos-provider` | Medium | API compatibility |
| `talos-tools` | Medium | Per-tool correctness |
| Other crates | Standard | Best effort |

## Test Naming

```rust
#[test]
fn {unit}_{scenario}_{expected_result}() { ... }

// Examples:
#[test]
fn turn_loop_with_tool_call_produces_tool_result() { ... }

#[test]
fn permission_deny_rule_overrides_allow_rule() { ... }
```

## Running Tests

```bash
# All tests
cargo test --workspace

# Specific crate
cargo test -p talos-agent

# Specific test
cargo test -p talos-agent turn_loop_with_tool_call

# With output
cargo test --workspace -- --nocapture

# Ignored tests (only run explicitly)
cargo test --workspace -- --ignored
```

## Governance Checks

Run these when governance documents, status owners, profile, branch mode, worktree mode, or
process rules change:

```bash
scripts/validate_project_governance.sh .
scripts/assess_project_scale.sh .
```

## Pull Request CI Routing

[Talos CI](../../.github/workflows/ci.yml) starts change classification and remote Issue-owner
reconciliation in parallel on pull requests and pushes to `main`. Both validation routes use
the same prerequisites.

1. `remote-governance-reconciliation` checks open Issues, owner records and synchronization
   comments. A failure skips `governance` even when another work slice owns the repair.
2. `governance` validates project governance and collaboration claims. The dependent jobs,
   including the Windows installer fixture, require both governance and classification to
   succeed. An uncertain diff or missing proof selects full validation within the classifier.
   If the classification job itself fails, dependent tests stay skipped.
3. Read the first failing prerequisite before interpreting downstream results. The macOS and
   Windows summary jobs can still report failure when a dependency was skipped. A skipped
   test provides no execution evidence. After a fix, check the required jobs on the current head.

A PR can use a newer workflow from GitHub's merge ref while the job checks out the
PR head. If a required script is missing, compare the workflow and script paths at
both revisions. When the head predates the script, integrate the current target
branch, run the affected checks locally and validate the new head. Retrying the old
head cannot supply a missing file. Keep the prerequisite in place.

A failed step in the Windows workspace blocks subsequent tests and builds. Independent
matrices keep their platform results. The Windows test step records when it starts the
workspace command. Only then can the WAL probe run, even on failure. The observer stops
in the test step's cleanup block. The summary jobs report skipped or failed prerequisites.
See [ADR-071](../decisions/071-local-convergence-and-scoped-remote-gates.md#current-enforcement-2026-12-26).

Only the Windows Desktop job runs its entire test suite with `--test-threads=1` to
separate the PowerShell and durable session fixtures. The tests retain their internal
concurrency and deadlines. macOS and Linux Desktop use normal harness parallelism.
See the [Windows observations](../tasks/2026-12-26-ci-workflow-gates.md#windows-desktop-scheduling-on-2026-12-27).

The reduced PR route accepts only additions or modifications to regular UTF-8 text on the
[allowlist](../../scripts/classify_ci_changes.py). It covers `README.md`, `README.zh-CN.md`,
`CHANGELOG.md`, `EVOLUTION.md`, `AGENTS.md`, Markdown under `docs/`, `crates/talos-plugin/README.md`,
HTML under `site/` and `.agent-governance/manifest.yaml`. Ubuntu checks the workflow inventory,
whitespace, site, installers, routing, reports, evidence and governance. The native Windows
installer fixture still runs. Workflow edits require full validation and a checksum-pinned
[actionlint 1.7.12](https://github.com/rhysd/actionlint/releases/tag/v1.7.12) check on Ubuntu.
A missing download or checksum mismatch blocks dependent checks.

The trusted base also selects the Computer and [Test Kit](../../.github/workflows/plugin-testkit.yml)
matrices for PRs. Each depends on governance. The Kit workflow has one caller per event, either
CI for relevant PRs or Release for a selected tag. Missing selection data requests both matrices.
The stable **Format + Check + Clippy + Test** summary checks the selected matrices, Linux Desktop,
language, preflight, macOS Desktop and the Windows installer. **Windows Rust workspace** checks
the two Windows Rust jobs on the full route.

For a single merge or squash to `main`, [PR evidence](../../scripts/verified_pr_ci.py) must match
the repository, PR, head tree, base, CI workflow, completed run and required successful jobs.
The previous tip must be the first parent. A reduced PR can qualify only when the previous
policy confirms the entire push contains allowlisted Markdown additions or edits. A retry uses
its own job results. For a carried classifier, check its matching execution and runner-generated
PR source log within the same run. Missing proof, direct pushes and multi-merge pushes select full
validation. Release can reuse only full PR evidence.

To verify the merged tree or repopulate CI caches after a profile or
lockfile change, use `gh workflow run ci.yml --ref main` with authorization
for a full run. Manual validation always selects the full push job set and
full checkpoint. It runs actionlint without a diff when the event lacks a
base. It uses the same prerequisites and a separate concurrency
group, so it cannot cancel a push. A successful job on main can save the
same workspace, Desktop or registry-only cache as on a push. Check actual
hits in subsequent job logs. The PR-only Computer and Kit matrices stay
on their existing routes. Manual results cannot authorize evidence reuse
on a push or release. Report these runs separately from automatic traffic.

Every other PR path or change type uses full validation. This includes Rust and Cargo files,
scripts (including site installers and JavaScript), stylesheets, schemas, fixtures, generated or binary assets, mixed code/document changes,
renames, copies, deletions, type changes, and any missing or malformed comparison input. The
workflow loads `scripts/classify_ci_changes.py` from the pull request base commit so a change cannot
relax its own route. Run the classifier fixtures with the following command.

```bash
python3 scripts/test_ci_change_classifier.py
python3 scripts/test_ci_workflows.py
python3 scripts/test_verified_pr_ci.py
python3 scripts/test_ci_quality.py
python3 scripts/test_governance_documents.py
python3 scripts/test_actions_maintenance.py
python3 scripts/test_release_artifacts.py
```

### Workspace build settings

For native reproduction use the pinned toolchain in a fresh shell.
Copy the affected workspace job's environment and command from
[CI](../../.github/workflows/ci.yml). In both jobs
`CARGO_INCREMENTAL`, `CARGO_PROFILE_DEV_DEBUG` and
`CARGO_PROFILE_TEST_DEBUG` are zero. Keep the original feature graph,
debug assertions, overflow checks, fixture and deadlines.

- On Apple Silicon install the pinned `llvm-tools` component. Set
  `linker="$(rustc --print sysroot)/lib/rustlib/aarch64-apple-darwin/bin/gcc-ld/ld64.lld"`,
  verify `"$linker" --version`, then
  `export CARGO_TARGET_AARCH64_APPLE_DARWIN_RUSTFLAGS="-C link-arg=-fuse-ld=lld -C link-arg=--ld-path=$linker"`.
  Apple Clang still handles the SDK and deployment target. The matching
  library is required by [Rust 1.99.0](../reference/ci-workspace-validation.md#macos-linker-trial).
- In native MSVC PowerShell set
  `$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER = 'rust-lld.exe'` and
  `$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = '-C link-arg=/DEBUG:NONE'`.
  Omit the second setting when diagnosing a failure that needs PDBs.
  Set `$env:TALOS_WINDOWS_CARGO_CONFIG = 'profile.dev.package.curve25519-dalek.opt-level=2'`.
  Pass `--config $env:TALOS_WINDOWS_CARGO_CONFIG` before Cargo's `--` on
  the prebuild, checkpoint, ordinary tests and default CLI smoke only.
  Keep the cache input in sync with [the dependency setting](../reference/ci-workspace-validation.md#windows-dependency-profile-trial).

Close that shell before local preflight or release. For rollback restore
the affected environment, setup, commands, fixtures and inventory together
in a reviewed change. Recheck native coverage with a fresh cache key.

### Standalone checks and delivery acceptance

Put ordinary regressions in the existing suite. A separate invocation in
mainline CI needs a specific assertion the suite cannot prove, such as
an isolated feature graph, real process, platform or timeout boundary.
Check the exact test identities, outcomes and required output. A successful
empty filter, a skipped job or a missing transcript cannot replace evidence.

Register each exception in the [CI inventory](../reference/ci-checks.tsv)
using the [review procedure](../reference/ci-workspace-validation.md#reviewing-a-standalone-check).
Include nested calls, owner, isolation reason, measured cost and review
trigger. Temporary checks need an expiry and a disposition at iteration
closeout. Updating a signature requires checking both the assertions and
the cost of the affected calls. Both project governance entry points run
`scripts/validate_ci_checks.py`. This covers local preflight, full and
reduced CI and the Windows governance check. An unregistered, changed
or expired check fails validation. Run `python3 -B scripts/validate_ci_checks.py`
for a focused check, then run project governance and the workflow fixtures
before submitting. Keep failed prerequisites blocking downstream jobs.

### Maintenance and publication checks

[Actions Maintenance](../../.github/workflows/actions-maintenance.yml) retains retry archives
and daily comparisons. Manual dispatch on `main` defaults to a read-only preview. Only an explicit
`dry_run=false` on main permits removing completed, unreferenced runs of the retired Windows
installer trial. Check the preview before applying. Current workflows, unknown paths, earlier
CI failures and repository evidence remain available.

[Pages](../../.github/workflows/pages.yml) validates the site before upload.
[Release](../../.github/workflows/release.yml) keeps downloads separate and verifies five
nonempty CLI archives and their single executable before generating checksums. When selected,
the Kit requires all five binary and record pairs plus their existing qualification checks.
Run these tests with fixtures. Publication and the manual cancelled-tag recovery procedure
require separate authorization.

## Rules

- `cargo test --workspace --locked` must exit 0 before merging any full-validation change. A
  mechanically reduced documentation-only pull request follows the routing contract above.
- No `#[ignore]` without a tracking issue reference in a comment.
- No deleting failing tests to "pass". Fix the code or fix the test.
- New public APIs must have at least one test demonstrating usage.
- Security-sensitive code (sandbox, permission) must include adversarial test cases.

### Shared fixtures for HTTP tool tests

The network-enabled unit tests in `talos-tools` share
`http_test_support::read_request_headers`. Use it when a loopback server must
receive a complete request before sending a response or injecting a recovery
action. It consumes through the first header terminator and leaves the body for
the caller. Its errors distinguish premature EOF, the 16 KiB limit and the
five-second watchdog. Validate the helper with in-memory streams and Tokio's
paused clock. Run the consumers over loopback to exercise reqwest and framing.

```sh
cargo test --locked -p talos-tools --features network,file-write --lib http_test_support
cargo test --locked -p talos-tools --features network,file-write --lib
```

The I345 fixture inventory determined the following reuse boundaries.

| Capability | Existing consumer and boundary |
|---|---|
| Time and ordering | Tokio's dev-only `test-util` supports paused time. The chunked-body tests in `http_request/body_limit_tests.rs` and `save_url/tests.rs` release the server with a oneshot after observing the reader result. |
| Workspace and environment | Tools tests use the existing `tempfile` dev dependency. The CLI's `test_support::HOME_ENV_MUTEX` coordinates process-wide changes within its test binary. #316 owns HOME isolation. |
| Process lifetime | CLI `i255_plugin_e2e` starts the built CLI executable. Agent checkpoint tests spawn their own test binary. Each owns a distinct child protocol. #717 retains its existing scope. |
| Transport and faults | HTTP request, save and recovery tests share the bounded header reader. The recovery fixture invokes its action after receiving headers. Socket behavior and recovery callbacks remain local to their callers. |
| Events and diagnostics | Agent scheduler tests observe typed events through their queue receiver. HTTP fixtures report I/O error kinds with operation-specific context at the caller. |

The shared module compiles under `cfg(all(test, feature = "network"))`. Save
consumers also require `file-write`. The fixture uses the existing Tokio
dependency and exposes no production API.
