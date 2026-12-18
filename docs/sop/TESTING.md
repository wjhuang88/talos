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

Pull requests containing only `README.md`, `README.zh-CN.md`, `CHANGELOG.md`, `AGENTS.md`, Markdown
beneath `docs/` (including SOPs), `plugins/README.md`, `crates/talos-plugin/README.md`, HTML beneath
`site/` (including `site/zh/`), workflow YAML, or the plain-text `.agent-governance/manifest.yaml` use the reduced
documentation route. That route keeps whitespace,
public-site, governance, Collaboration Claim, remote Issue-owner, and Windows installer checks,
while the Unix and Windows Rust workspace steps are skipped.

Every other path or change type uses full validation. This includes Rust and Cargo files,
scripts (including site installers and JavaScript), stylesheets, schemas, fixtures, generated or binary assets, mixed code/document changes,
renames, copies, deletions, type changes, and any missing or malformed comparison input. The
workflow loads `scripts/classify_ci_changes.py` from the pull request base commit so a change cannot
relax its own route. Reproduce the classifier fixture matrix with:

```bash
python3 scripts/test_ci_change_classifier.py
```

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
