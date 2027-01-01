# Workspace validation contracts and measurements

[CI-001](../tasks/2027-01-01-ci-workspace-validation.md) covers the macOS and
Windows workspace jobs and the Linux SDK consumer. The [platform map](TEST-005-B-platform-coverage.md)
covers the other jobs. Keep [CI routing](../sop/TESTING.md#pull-request-ci-routing),
both aggregate checks and release eligibility unchanged.

## Reproduce a measurement

From the checkout with authenticated read access to Actions, run the following.
The reporter reads job metadata and streams only derived records to stdout.
It needs the GitHub CLI for the same reason as the existing attempt collector.
Offline, use the synthetic fixtures. If access or logs are unavailable, retain
the gap. Use a repository API client instead if the attempt collector migrates.

```sh
python3 -B scripts/test_ci_quality.py
python3 -B scripts/report_workspace_cost.py 52982806800 52982266520 52964666463 > costs.jsonl
git ls-tree HEAD crates Cargo.lock tests/fixtures/{runtime-sdk-external,sqlite-api-external}/Cargo.lock
cargo tree --locked --workspace --edges normal,build,dev --prefix none --format '{p}|{f}'
cargo test --locked --workspace --timings --no-run
cargo test --locked --workspace --features talos-runtime/shared-composition --lib --timings --no-run
cargo test --locked -p talos-agent --lib --timings --no-run
```

Run the last commands on the native host at the selected revision. Keep the
same target directory. Compare Cargo timing files, feature trees and the
emitted test executable hashes. Repeat with the package and flags of a
suspected rebuild. A repeated package/version line alone proves no waste.

**Frozen protocol.** Compare successful first attempts only. Hold the crates
tree, three lockfiles, toolchain, architecture, image, route, checkpoint mode
and coverage constant. Use the [W1 thresholds](../backlog/active/CI-001-ci-reliability-follow-up.md#performance-and-release-gates)
unchanged. Collect at least three samples on each side for each native job in
each cold and exact-hit group. A restored prefix, missing metadata, a partial
retry, a skipped check or a failed route cannot fill a group. Retain them in
the attempt report. Repeated job names with identical start and end on a
retry can be carried over under new job IDs. Charge their runner time once.

- Queue seconds run from job creation to start. Elapsed seconds cover the
  runner job, including setup and teardown. Sum distinct jobs for the entire
  route. Compare like job sets, record PR-only matrices separately.
- `cargo_s` is elapsed time Cargo reports in finished dev/test profiles.
  This includes checks, linking and Cargo preparation, even for a warm launch.
  Cargo rounds long timings. Raw rustc CPU time is unavailable. Each element
  in `builds` gives the profile, package counts and end time. Subtract seconds
  for approximate start. Correlate it with `steps` timestamps and the workflow
  at the reported SHA. `suites[].artifact` identifies the test executable.
  A trailing list of unfinished compiles excludes the sample.
- `test_s` sums the last libtest summary per execution. Child summaries in
  uncaptured output overlap the parent. A list command or custom harness can
  have no summary. Unknown suites have null times. `other_s` includes those
  gaps, doctests, audits, process startup and setup. A negative residual
  indicates overlap. Do not use that sample for comparisons.
- Keep run, attempt, job, SHA, cache classification, restore time, fixture,
  host, image version and command set with the report. Review the route's
  queue and elapsed distributions using the wider attempt window. Report
  medians and ranges for small cohorts. Keep raw logs out of the repository.

### Repeat the performance check

Retain the full attempt ledger. Prepare one JSONL file per revision with
the reporter above, selecting all comparable, successful first attempts
from the declared window. Keep priming runs, mixed cache states, retries
and exclusions in the ledger with their reasons. Confirm equivalent commands
and required coverage in the workflow diff. With both revisions available
in the local Git checkout, run the following.

```sh
python3 -B scripts/compare_workspace_cost.py baseline.jsonl candidate.jsonl
```

Each side needs at least three full paired cold runs and three full paired
exact hits. Each numeric triple is minimum, median and maximum in seconds.
The check compares the held source trees, runner inputs, job sets and
budgets. Invalid inputs and missed budgets return nonzero. The report
cannot establish test coverage or approve a merge or release.

## Initial coverage review

[Original workflow](https://github.com/wjhuang88/talos/blob/a842a3376c46c390393460bb485178dd6d9bf018/.github/workflows/ci.yml)
and [preflight](https://github.com/wjhuang88/talos/blob/a842a3376c46c390393460bb485178dd6d9bf018/scripts/release_preflight.sh)
are the rollback sources. For any row, restore the affected invocation and
associated selector from that revision in a reviewed change. Re-run the
affected native positive path and missing-case or failure fixture. Stop a
migration if the original failure signal cannot be reproduced.

Unless marked reduced or conditional, rows run on the full native route after
both prerequisites. The workflow owner is @wjhuang88. The area in each row
identifies the contract reviewer. Every ordinary or isolated command must
exit successfully. Timings in seconds are observations from the first attempt
of [macOS](https://github.com/wjhuang88/talos/actions/runs/52982266520/job/164045444664)
and [Windows](https://github.com/wjhuang88/talos/actions/runs/52982266520/job/164045444693).
These two jobs passed. Linux language checks failed that attempt, so it is
excluded from paired route comparisons.

| Scope and area | Prior checks and elapsed seconds | Disposition and required signal |
|---|---|---|
| Both, CI | Checkout, pinned toolchain, Rust cache (6/7/96 Mac, 10/13/86 Windows) | Retain setup. Require selected SHA and toolchain. A cache miss must allow a cold build. |
| Mac, CI | Diff whitespace (1), reduced docs (skipped here) | Keep base diff on both routes. On reduced Ubuntu run site, installer and classifier fixtures only. |
| Mac, release | Preflight (1221 including the next two rows) | Keep locked metadata and version sync, site and installer checks, offline installer fixture, text boundary, classifier and Azure/provider audits. Reuse both upstream governance checks only through the CI flag. |
| Mac, workspace | Format, check, Clippy denying warnings, workspace tests | Keep all. Check named results against their own suite. Never accept a filtered or empty required case. |
| Mac, external consumers | SDK metadata, three notebook feature trees, six independent cargo runs, SQLite consumer | Retain independent locks, one direct SDK dependency, default, coding, notebook, local-storage, bundle-discovery and managed-languages, including disabled-feature checks. Keep external SQLite API execution. |
| Mac, Runtime | Isolated local-storage (121) | Retain check, all-target Clippy, library and vector_source tests. Reuse library results for 15 named cases and preserve the isolated notebook host. |
| Mac and Windows, SDK | I334 selector (51 and 142), five normal-edge dependency reports and six named groups | Reuse workspace Session, replay and Memory results (7/3/10). Require Runtime SDK/profile/host (11/4/10) on the isolated local-storage graph. Keep dependency reports for default Runtime, notebook, local-storage, CLI and Desktop UI. |
| Mac, Session | Pending permission regression (1) | Run the exact case with uncaptured output on the workspace library graph. Require one pass and PermissionDenied. NotFound alone must fail. |
| Mac, CLI | Default build and locale, TUI and search override processes (137) | Keep real default build, all three consumers and 15-minute limit. Unified features differ. |
| Both, dependencies | Locked fetch (9/14), offline audits (217/4) | Keep all-feature fetch, Unix JSON, version, registry and cross-shell parity fixtures, PowerShell mapping, failure, baseline, snapshot, candidates, real locked workspace and immutability assertions. |
| Windows, diagnostics | Native Git paths, shell, writable mapping probe (1/0) | Retain executable and mapping checks. Propagate discovery and probe failures. |
| Windows, workspace | Format, check, Clippy (9/51/28) | Keep pinned locked checks and deny warnings. |
| Windows, Tools | Model lifecycle, Git, PowerShell (15/132/18) | Keep exact 7/33/5 serial selections, inventory, Git preparation and PowerShell child tests. Minimal features differ from the Desktop observer graph. |
| Windows, Runtime and MCP | Independent native Pull and prepared transport (included in Git) | Require shared-composition explicitly and all four cases per binary in the workspace. Preserve actual native cancellation, approvals, transport and disconnect outcomes. |
| Windows, Agent | Separate full checkpoint build, discovery and execution (included below) | Keep the full case isolated in time with exact selection and restart assertions. Reuse workspace libraries. Skip only that executed case in the following suite. Compact runs it ordinarily. |
| Windows, workspace | Prebuild (363), execution (987) | Retain both 20-minute budgets, uncaptured output, module identity, process observer cleanup, workspace failure summary and walkthrough pass. |
| Windows, Session | WAL concurrency probe and upload (3/1), failure upload (conditional) | Keep probe after workspace start even on failure. It can fail independently. Preserve original failure, both upload conditions and retention. |
| Windows, governance and CLI | Native governance (16), default mock process (61) | Keep PowerShell validation and default CLI invocation. No workspace feature substitution. |
| Linux, SDK | [Desktop job](https://github.com/wjhuang88/talos/actions/runs/52982266520/attempts/1) SDK selector (173) | No workspace transcript. Keep five trees and all 45 names via isolated invocations. Retain native packages, Bubblewrap, lease exclusion and Desktop checks. |

No historical delivery-only check earns a permanent exception. Keep separate
evidence for different feature graphs, real processes and platform behavior.
An iteration number in a Rust test identifier remains part of its exact name.

## Reviewing a standalone check

The [inventory](ci-checks.tsv) covers every named step in CI. The checkout,
toolchain, Python setup and cache actions form one setup row per job. The
five-target Kit has one reusable workflow row. A row binds a contract to
its job and command sources. Commands supporting the same assertion share
the row and its cost. A new independent contract gets its own named step,
even if its implementation lives in a helper. Do not bury a separate
delivery check in an existing step.

1. Start with the ordinary native suite. For a proposed exception record
   the missing evidence, exact assertion, configuration, expected failure
   and rollback in the owner document. Link a measurement with runner,
   route, cache state and elapsed seconds. Compare the entire route when
   work changes jobs. Use a local measurement with its platform stated
   until comparable CI evidence is available.
2. Run `python3 -B scripts/validate_ci_checks.py --list` and inspect the
   diff in every affected caller, including helpers. Update only reviewed
   rows. Use the exact job ID and step name, responsible GitHub handle,
   integer seconds, reason for isolation and event requiring another review.
   Record `permanent` and `-` for a durable contract, or a future UTC
   `YYYY-MM-DD` and concrete exit condition for a temporary one. The
   `signature` is the short digest shown by the command.
3. Run `python3 -B scripts/validate_ci_checks.py` and
   `python3 -B scripts/test_ci_workflows.py`. The latter runs on both
   routes before native jobs. Missing, changed, duplicate, stale or expired
   rows block validation. No check is disabled by expiry. Restore the last
   reviewed command and row together if a change loses coverage.

Signatures include step bodies, literal paths under `scripts/`, local Python
imports, `Path.with_name` and literal subprocess arguments. They ignore blank lines and whole-line
comments. This is a change detector for the repository's current layout.
Review job-level conditions and dynamically constructed calls manually.
Use literal paths for new helpers. Extend discovery and a negative fixture
before introducing a new indirection. Reviewers check the assertion and
measurement themselves, including the cost of a helper used by several jobs.

Initial whole-second observations come from
[52982806800](https://github.com/wjhuang88/talos/actions/runs/52982806800/attempts/1),
[reduced docs](https://github.com/wjhuang88/talos/actions/runs/53007213185) and
[the Windows failure upload](https://github.com/wjhuang88/talos/actions/runs/52046864537/job/160929187946).
Use the Actions step timestamps, sum setup actions per runner and take
the maximum for matrices. The Kit uses the longest job. Zero means both
timestamps fell within the same second. Migrated rows retain predecessor
timings for comparison. These figures are review references, not budgets.
