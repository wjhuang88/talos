# CI-001 workspace validation

Status: Review / Claimed

This task owns only [W1–W6](../backlog/active/CI-001-ci-reliability-follow-up.md#workspace-validation-work-items)
under [#1543](https://github.com/wjhuang88/talos/issues/1543). The umbrella stays open.
The assignment and activation took effect in #1656 at `a842a3376`.

## Selection and limits

At `02948dafdc4b`, 442 numbered iteration files leave I164 and I404 paused,
I249 deferred as planned, I277, I302 and I318 in Review, and I324
decision-blocked. Leave I363, I446, I447 and I450 with their owners.
PRs #1652, #1654 and #1655 do not edit the workspace workflow. Keep the
closed #1528 and TEST-005-G records intact. This infrastructure task
activates no product iteration.

The maintainer authorized the full W1–W6 cycle on 2027-01-01 (Shanghai).
Use Standard mode, no deferred tracker. Work in isolated checkouts.
Use the existing public repository runners within the available allowance.
No paid resources, rule changes, releases, deployments, destructive operations
or plugin changes. Keep Desktop scheduling, Action pinning, general script
extraction and other #1543 work separate. Do not alter product behavior.

## Checkpoints

Use the linked work items for dependencies, thresholds and acceptance. Freeze
W1 measurements and review the W2 coverage map before migrating regressions
in W3. Preserve isolation when the evidence is incomplete. Measure W4 trials
against comparable inputs. W5 protects future additions and is required for
W6. Keep the workflow, scripts, operator testing guide, closeout SOP and
fixtures in sync. No end-user interface changes.

1. Establish this claim on main. Check the Issue and conflicts again before
   each merge. Record responsibility here before updating the backlog, Board,
   Issue matrix and #1543.
2. Start the implementation branch from that merge or later. Record each
   checkpoint here, including commands, results, failures and next check.
   Validate locally with the pinned locked preflight and focused fixtures.
   Push stable candidates only. Require both governance checks, independent
   Agent review, exact-head CI and a separate maintainer merge decision under
   the shared account. Never represent a shared identity as human approval.
3. Check the merged tree, first five eligible full runs per platform and
   the approved comparison cohorts. Do not generate unrelated commits or
   treat retries as independent samples. Keep incomplete samples in Review
   with run IDs and resume instructions. Record existing evidence commits
   before closing this task. Synchronize #1543 without closing it.

Retain failed samples. Diagnose before retrying. If coverage regresses,
restore the original command through a reviewed change. Record unachieved
budgets and insufficient native observations here with the responsible actor,
next check and recovery command. No pass by timeout or missing data.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | CI-001 W1–W6 · Talos workspace validation cost, acceptance coverage and lifecycle |
| Claimed At | 2027-01-01 |
| Source Issue | #1543 |
| Governance Claim PR | #1656 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer authorized #1543 W1–W6 PRs and merges after independent Agent review and passing exact-head checks. Only the shared maintainer identity is available. |
| Implementation PR | Not started |
| Last Updated | 2027-01-02 |
| Handoff / Release Condition | Verify W1–W6 or document remaining measurements and the exact resume gate. |

## W1 and W2 checkpoint · 2027-01-01

The [protocol and coverage review](../reference/ci-workspace-validation.md)
freeze the proposed thresholds. At claim merge `a842a3376` the crates tree
is `0bb270b05984`, workspace lock `4ffeb28d8058`, SDK lock `4b143f8e0629`
and SQLite lock `f19e80f9e03d`. A measurement branch can exercise the existing
full push job set manually without publishing caches to main. Use the same
workflow inputs on both sides. Its runs cannot substitute for required PR CI.

Nine CI quality tests passed. An independent read-only Agent reproduced all
six historical job counts and approved the migration map. Run 52982266520
carried both native jobs through two retries after a Linux failure. Keep it
as diagnostic evidence only. Its Windows parent Tools, Plugin, CLI and Agent
suites took 243.80, 113.98, 71.50 and 69.93 seconds respectively. Tools
printed 19 summaries. The reporter attributes only the final one.

On Linux Rust 1.99.0, after locked workspace prebuild with timings, adding
explicit Runtime shared composition left the resolved workspace feature
tree unchanged. Reusing the workspace libraries took 1.57 seconds and zero
compile lines. Separate Agent, Runtime Pull, MCP Pull and Session library
preparation took 59.95, 43.31, 54.72 and 16.85 seconds respectively
(163, 140, 94 and 20 lines). These local diagnostic builds used debug info
off, six Cargo workers and a separate target. They cannot establish native
speedups. All 45 named SDK cases passed in each historical workspace before
the extra invocation. Keep 25 isolated Runtime cases, distinct Tools graphs
and actual denial evidence. Require all eight native Pull cases by name.

The initial baseline preflight saw an Agent cancellation fixture exceed its
five-second budget at tests.rs:5043 during concurrent builds. Three isolated
replays with the same workspace binary passed in 0.86, 0.99 and 1.04 seconds.
The cause is unconfirmed. Retain the failure and retry without concurrent
compilation. Next, compare positive and negative transcripts before W3 removal.

## W3 local checkpoint

[W1/W2](../reference/ci-workspace-validation.md) defined the migration at
`25c5ee7a3`. The replacement verifier accepted the correct Cargo binaries
in all six original logs before removing calls. All 45 original SDK names
match the previous selector. Missing, renamed, failed, duplicate, misplaced
and zero-case fixtures fail. A nonzero Cargo exit propagates. The Linux
workspace replay selected the permission case once with real PermissionDenied
and no compiles. Explicit shared composition on the full workspace reused
the same Agent test binary in 0.34 seconds. Keep the actual Windows and
macOS results pending. Next, measure the isolated and full paths with the
unchanged preflight and the updated job commands.

## W4 trials selected

The CLI stand-alone graph omits workspace-only text backends. Keep the
default builds and the explicit Windows check and Clippy gates. Test debug
information off on macOS CI as on Windows. Keep debug assertions and
standalone and tagged release profiles unchanged. Both optimize the existing
job directly without fanning out. Windows Tools, Plugin and CLI execution
costs remain visible. Do not parallelize timing-sensitive tests or weaken
their deadlines.

The Actions cache storage limit endpoint reported 10 GB. At 17:38 UTC on
2026-12-31 the five #1652 Test Kit PR archives occupied about 4.7 GiB.
The main Windows cache visible at 17:21 was absent. The reason for that
specific eviction is unknown. Stop saving PR-only Kit caches, retaining
restores, release behavior and complete Kit checks. See GitHub's
[cache scope and size limits](https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching)
and the [cache action inputs](https://github.com/Swatinem/rust-cache/blob/d1527c8f67ef9af357290475d4af4b0fab8f12e0/action.yml).
The measurement branch alone can prime its own isolated cache. Compare
unchanged product sources and the same set of jobs before accepting savings.

## W5 checkpoint and W3 recheck

The [inventory](../reference/ci-checks.tsv) registers 65 rows. Both routes
run its tests in the existing governance job. The [testing guide](../sop/TESTING.md#standalone-checks-and-delivery-acceptance)
and [iteration closeout](../sop/ITERATION-WORKFLOW.md#completion) require
review of the assertion, owner, cost and exit decision. Static discovery
follows local helpers. Review generated commands and job conditions directly.
Fifteen workflow tests passed, including changes under a script subdirectory,
Python imports, a helper assigned before invocation, expired checks, duplicate
or incomplete entries and comment-only edits. The independent reviewer's
Test Kit mutation against `plugin_testkit_required.sh` first escaped detection.
After adding a failing fixture and fixing discovery it invalidates only the
Kit row. A code change to the Computer host script reaches its three callers.

Both untagged locked preflights passed on Linux with Rust 1.99.0, two test
threads, no incremental compilation and debug data off. The baseline result
is the retry described above. The standalone SDK command ran all 45 cases.
Replaying Linux Cargo output through the macOS and Windows selectors checked
the 20 shared passes, eight Pull cases and checkpoint, plus real isolated
Runtime and notebook host executions. The full checkpoint used the workspace
Agent executable, prepared in 0.41 seconds and executed in 14.53 seconds.
The six historical jobs also passed the stricter summary checks at
`7a531da12`. These local results do not count as native samples.

First baseline [cold run](https://github.com/wjhuang88/talos/actions/runs/53011211620)
passed. The earlier [prime](https://github.com/wjhuang88/talos/actions/runs/53011179307/job/164142233278)
failed on macOS at `language_identity.rs:196`, Swift returned plain text.
Cause unknown. Keep it outside the cohorts and retain the original assertion.
The controlled comparison uses the product tree at `a842a3376` on both
sides. Reconcile #1652 separately before submitting the implementation.
Next, verify native measurements, exact-head CI and independent review.

## Integration and cache recovery checkpoint

Integrated main at `79afac936` without changing its product tree. The only
conflict was adjacent lesson entries in EVOLUTION.md. Kept both. The
controlled [comparison command](../reference/ci-workspace-validation.md#repeat-the-performance-check)
at `5cd4487e4` rejects different source trees, omitted jobs, retries,
incomplete cohorts and changed runner inputs. The CI-only preflight and
real permission denial passed on Linux. In PowerShell 7.7.1 on Linux the
actual prebuild, isolated checkpoint and filtered workspace pipeline passed
with all required names. Native Windows remains a separate gate.

The cache action includes Cargo profile environment variables in its
[restore key](https://github.com/Swatinem/rust-cache/blob/d1527c8f67ef9af357290475d4af4b0fab8f12e0/src/config.ts#L95-L135).
A reduced push cannot warm a new key. Add one operator entry point to the
existing workflow for full validation of the merged tree. No benchmark
inputs, timer or extra jobs. Keep main-only cache writes and separate
manual runs from PR evidence and automatic traffic. The fixture executes
the classifier with an empty dispatch context and verifies the full
selection. A dispatch cannot prove a PR for either release or push reuse.
Next, verify the first five full executions after merge, using authorized
main dispatches where automatic pushes reuse existing PR evidence.

## Interleaved output checkpoint

[Cold baseline](https://github.com/wjhuang88/talos/actions/runs/53063530521/job/164314817204)
passed, but replaying its macOS log first lost the three-case replay
summary. The next Cargo header preceded it. The verifier now waits for
the next libtest banner. A failing fixture reproduced this order. All
17 workflow tests now pass, including rejection of missing banners,
lost summaries and names in the wrong binary. The six historical jobs,
four full baseline runs and Linux PowerShell transcripts passed replay.
Freeze a new candidate revision for W4 before taking the comparison.
Keep the earlier [warm-up](https://github.com/wjhuang88/talos/actions/runs/53067687158)
and [cold trial](https://github.com/wjhuang88/talos/actions/runs/53069727047)
as separate observations regardless of outcome. Their builds and coverage
requirements are unchanged.

## Native pilot failures

The earlier [Windows pilot](https://github.com/wjhuang88/talos/actions/runs/53067687158/job/164328489796)
passed the workspace, checkpoint and eight Pull cases. Printing captured
Cargo output failed on the Unicode arrow in the model compression warning.
Redirected Python 3.12 defaulted to CP1252. A fixture with that encoding
failed before the fix. UTF-8 output now preserves the diagnostic and the
failure from a nonzero Cargo result. On Linux with
`PYTHONIOENCODING=cp1252`, the standalone selector and the Windows selector
using the PowerShell transcript both passed, including the arrow. Keep
[71095d46d's trial](https://github.com/wjhuang88/talos/actions/runs/53070412790)
outside W4 too. It started before this encoding fix.

The same pilot's [macOS job](https://github.com/wjhuang88/talos/actions/runs/53067687158/job/164328489749)
failed `uninstall_cancellation_before_and_after_each_commit_preserves_recoverability`
at `uninstall_tests.rs:186`. The log lacks the returned variant and step.
The same test previously reported [Busy](https://github.com/wjhuang88/talos/actions/runs/50100011404/job/154471513941)
and a [different assertion](https://github.com/wjhuang88/talos/actions/runs/52713935691/job/163143985217)
at line 189. The test and uninstall sources match the latter revision.
Ten exact Linux executions and three four-thread runs of all 14 uninstall
tests passed. Do not infer the cause or weaken the assertion. Use the
same-SHA macOS job retry for diagnosis only. Keep the separate
[I404 investigation](../iterations/I404-signed-store-locks.md#evidence-before-activation)
with its owner. Next, require native confirmation on the corrected revision.

## W4 first comparison and next trial

The [first measurements](../reference/ci-workspace-validation.md#results-by-run)
cover six eligible runs per revision. At `031dd13c1` both cold jobs and
both runner totals meet the original limits. Exact macOS Cargo and elapsed
medians fell 19.19% and 20.31%. Windows fell 9.61% and 2.48%, short of
15% and 10%. The comparator returned 1. Keep these results and all failures.
The Windows prebuild alone still took a median 363 seconds in Cargo on
an exact hit. Keep Tools, Plugin, CLI and Agent deadlines unchanged.

Test one additional variable at the same product revision. Use the
Rust 1.99.0 bundled `rust-lld.exe` in the Windows workspace job only.
The [compiler selects MSVC mode](https://github.com/rust-lang/rust/blob/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/compiler/rustc_target/src/spec/mod.rs#L308-L346)
and [supplies its bundled tools and native library paths](https://github.com/rust-lang/rust/blob/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/compiler/rustc_codegen_ssa/src/back/linker.rs#L54-L138).
Keep the same native target, compiler, SDK, feature graphs, test harness
and all assertions. The default linker remains in the independent Windows
Desktop, Computer, Kit and release builds. A missing linker must fail
the experiment. Require a fresh paired comparison against `e10fbc3d8`,
including three first successes for each cache state. Drop the trial
if it loses coverage or fails to improve cost. Check native failure
signatures and follow up on recurring cases before closing.

## W4 Windows linker results and macOS trial

At [0111f36ac](../reference/ci-workspace-validation.md#windows-linker-trial)
Windows passed both hot targets. The same Windows test executable ran
the isolated checkpoint and the ordinary cases. Coverage matched in
all six accepted pairs. Cold and runner costs passed. The macOS commands
did not change between trials. Its exact Cargo median was 690.55 s, over
the original 687.616 s ceiling. The comparator returned 1. Retain the
miss, all three non-priming failures and the baseline reproductions.
Preserve the Windows configuration for another paired comparison.

The largest macOS exact-hit build was still workspace testing at 312 s
median. At [0415db6e9](https://github.com/wjhuang88/talos/commit/0415db6e936cf45ca5aa05a1001008cf1fb54e00)
change only the macOS workspace linker, including its configuration
record. Retain Apple Clang as the driver. Direct invocation with
`-C linker=rust-lld` would use the deployment target to represent the
[SDK version](https://github.com/rust-lang/rust/blob/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/compiler/rustc_codegen_ssa/src/back/link.rs#L3888-L3932).
Rust 1.99.0 rejects `-C linker-features=+lld` on stable. Instead,
[Clang selects the linker and its flavor](https://github.com/llvm/llvm-project/blob/release/21.x/clang/lib/Driver/ToolChain.cpp#L1083-L1107)
using `--ld-path` and `-fuse-ld=lld`. Select the [bundled ld64.lld](https://github.com/rust-lang/rust/blob/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/src/bootstrap/src/core/build_steps/dist.rs#L586-L610)
before cache restore. Require the tool to exist. No new installer,
default target, test setting, release change or unpinned download.

Linux Clang 23.1.7 with Rust's LLD 23.1.1 linked an empty arm64 Mach-O
library with `-nostdlib` and rejected a missing linker. A direct Rust
cross-link could not find Apple's SDK on Linux. Require the macOS SDK,
actual processes and all prior coverage on the hosted runner. Reuse
the same baseline, fresh independent first attempts and unchanged limits.
Stop if the driver loses coverage. Roll back by restoring the affected
job's linker setting and inventory to the previous reviewed version.

The [first Apple Silicon setup](https://github.com/wjhuang88/talos/actions/runs/53139552910/job/164554681754)
exited 134 before any workspace build. The Rust 1.99.0 linker could
not load `@rpath/libLLVM.dylib`. See [rust-lang/rust#163947](https://github.com/rust-lang/rust/issues/163947)
and the [later upstream fix](https://github.com/rust-lang/rust/pull/163954).
At [9a16d2466](https://github.com/wjhuang88/talos/commit/9a16d24669e40f1a316d577d1616349c8ce56afa)
use the pinned toolchain's [llvm-tools component](https://github.com/rust-lang/rust/blob/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/src/bootstrap/src/core/build_steps/dist.rs#L2706-L2711).
Its 26,789,148-byte Apple Silicon xz archive matched the Rust channel
manifest checksum and contained the library under `lib/rustlib/aarch64-apple-darwin/lib`.
Include component setup in elapsed and total runner time. Review this
dependency again on the next toolchain update. Keep this failed warm-up
separate and use only the corrected revision for the next comparison.

## Timing replay during the macOS trial

The [late Windows header](../reference/ci-workspace-validation.md#coverage-comparison-method)
led to two CLI results being assigned to the wrong suite in the initial
offline comparison. Verified both test sources and parent totals. Retain
all names and the strict native gate. At `e86cdf569` the timing reporter
pairs ordered headers with parent counts, excluding the custom MCP
harness and echoed summaries. Its new fixture failed on the older code.
All 11 CI quality tests, six other fixture suites, actionlint and both
governance validators passed. Across 44 successful native jobs so far
the only untimed binaries were list calls and the custom harness. The
earlier budget results remain unchanged. Preserve failed attempts and
require the outstanding full paired samples before accepting either
linker setting.

## Cache recovery and Windows budget checkpoint · 2027-01-02

[The third trial](../reference/ci-workspace-validation.md#macos-linker-trial)
exposed cold Desktop caches despite exact workspace hits. Main dispatch
could warm only the workspaces. Allow the same saves as a full push on
main, including the three Desktop jobs and the registry-only language
cache. Keep the Computer and Kit policies, branch boundary, tests and
scheduling unchanged. The new cache fixture failed on macOS Desktop before
the change and passed after it. All 20 workflow tests, six other fixture
suites, actionlint and both governance validators passed with the two
existing Search claim warnings. Review actual restores after warm-up.

The 20-minute Windows test timeout in 53159031174 retained diagnostics.
The baseline also reports the last slow-test notice on successful jobs.
Keep both deadlines and require a further successful cold pair on the same
revision. Continue to report failed and incomplete attempts.

## W4 dual linker result and Windows symbol experiment

The [six pairs](../reference/ci-workspace-validation.md#macos-linker-trial)
passed coverage and the cold limits. Hot macOS met both targets. Windows
elapsed fell 3.70% and Cargo 12.54%. Total hot runner time increased
8.71%. The original comparator rejected the trial. Retain the failure.

For [the next comparison](../reference/ci-workspace-validation.md#windows-pdb-trial)
measure the remaining Windows link writes in isolation. Only this workspace
job may suppress unused PDBs. Reducing symbol information can make native
stack traces less informative. Keep the ordinary SDKs, libtest output,
process observations, control flow and all uploads. Restore the PDB option
if it loses required evidence. At `8622747c9` production dispatch already
allows cache recovery on main. Verify the measurement prime and repeat
all paired checks at `ae84f56ea` before accepting the settings.

## Failure evidence and ordered transcript replay

The [Windows checkpoint failure](../reference/ci-workspace-validation.md#windows-pdb-trial)
occurred before ordinary workspace execution. A controlled delay at the
second index build on the unmodified Linux baseline reproduced both
assertions and their diagnostic sequence. Keep the exact full fixture.
Include its log in the existing failure artifact even if the ordinary
workspace never starts. Keep the WAL trigger tied to ordinary execution.

In a PowerShell 7.7.1 replay, a short test printed its pass and summary
before the redirected Cargo header. The previous verifier rejected that
valid result. Pair ordered binary headers and completed parent summaries,
including doctests and the known harness-free MCP exception. Require all
boundaries, correct source and name, one passing result and the original
exit status. Real failures must still stop the step. Offline fixtures
cover both stream orders, swapped binaries, nested summaries and gaps.

The workflow's checkpoint block with a synthetic Cargo process passed
the full and compact controls on Linux. A failing test propagated 101
and retained the diagnostic. Incomplete evidence failed verification.
Neither failure marked the ordinary tests started. Replayed six historical
jobs and all three relevant jobs on each of the first five eligible
`ae84f56ea` runs. All earlier identity and dependency reports matched.
All 21 workflow tests, 11 quality tests, remaining suites, actionlint and
both governance validators passed. Check the next native run and exact
implementation head separately.

## W4 fourth comparison · 2027-01-02

At `ae84f56ea` the [fourth comparison](../reference/ci-workspace-validation.md#windows-pdb-results)
preserved the coverage and passed six of eight limits. Hot Windows
elapsed rose 1.87% and Cargo fell 12.89%. The respective ceilings are
1,776.60 s and 644.912 s. Keep this outcome, the six failed attempts
and the separate priming run. Retain `256b208d0`'s checkpoint diagnostics.
W4 remains open. Before any further native comparison, measure the cost
of a targeted dependency profile in an independent local target directory.
Preserve pinned inputs, debug assertions, CLI and SDK isolation, test
concurrency and all timeouts. Keep experimental settings out of the
implementation until validated.

## Late summary timing replay

A short PowerShell test can finish before Cargo's stderr header reaches
the log. The ordered acceptance verifier handles this case. An offline
cost fixture then reproduced a separate error in the reporter. It credited
the next suite and doctest to the preceding two executables. Queue complete
parent times as well as headers within the Cargo command. All 11 quality
tests passed. Replaying all 60 successful native job records through
`ae84f56ea` preserved every executable, summary count, duration, Cargo and
parent total. The four comparison results stand.

## W4 Windows dependency trial

The [two local pairs](../reference/ci-workspace-validation.md#windows-dependency-profile-trial)
showed consistent CPU savings on the same 288 Plugin cases. In PowerShell
7.7.1 on Linux, the workflow prebuild took 25.01 s after both library
builds. The full checkpoint used the same Agent `453236e70b4821a1`,
prepared in 0.34 s with zero compiles and passed in 14.32 s. The default
CLI smoke passed after a 23.86 s build without compiling the signature
dependency again. The compact, full, failure and missing-evidence
PowerShell controls passed. Two focused workflow fixtures failed before
passing the setting on all four builds and registering it in the cache key.
The measurement branch passed all local suites and both validators.
Compare `502b32c50` to the original baseline under unchanged limits.
Do not relax a slow or failing Windows process assertion.

## W5 nested command recheck

Two fixtures changed only the contents of a nested helper. The original
inventory missed a command built from multiple assignments and a sibling
import from a script subdirectory. Follow the simple assignments once
per referenced name and include sibling modules in the signature. Keep
dynamic calls under manual review. Both failing fixtures now pass. All
22 workflow tests, 11 quality tests, remaining fixture suites, actionlint
and both governance checks passed with the two existing Search warnings.
The only inventory signature that changed belonged to the governance
fixture itself. This changes no native invocation or measurement input.

## Integrated profile replay

The [Cargo metadata check](../reference/ci-workspace-validation.md#windows-dependency-profile-trial)
initially assumed one optimized **target**. Cargo also optimized that
package's own build script. Checking package IDs and both target names
confirmed that only the intended package changed. All 777 records were
fresh on the second invocation of each library build.

On Linux, replay the two Windows PowerShell test commands and selector
at `502b32c50` with the checkpoint in full mode, changing only the log
locations. Preparation took 0.31 and 0.34 s with zero compiles, the same
Agent executable and one successful checkpoint. Only that test was
removed from the second command. The remaining workspace, all 45 SDK
contracts and eight Pull checks passed. Windows native CI and the exact
implementation candidate remain separate gates.

## W4 decision and W6 entry · 2027-01-02

The [fifth comparison](../reference/ci-workspace-validation.md#accepted-comparison)
returned zero for the first three comparable paired successes per cache
class. Both platforms kept the same test identities and dependencies.
Across the six pairs all 18 Desktop jobs reported exact cache hits.
Keep the five excluded failures visible. The failures have prior
occurrences. The native causes of the lock and timing symptoms remain
unconfirmed. Preserve Desktop scheduling and its [separate follow-up](../backlog/active/CI-001-ci-reliability-follow-up.md).

| Median change | macOS | Windows | Whole route |
|---|---|---|---|
| Exact Cargo | -24.25% | -22.15% | — |
| Exact elapsed | -22.91% | -16.31% | -13.02% |
| Cold elapsed | -16.27% | -25.64% | -17.76% |

Adopt the measured workspace settings. Keep missing LLVM support fatal
on the full macOS route. The Windows-only flags leave Test Kit's existing
static CRT flag unchanged. Three new or extended workflow tests failed
on the pre-adoption configuration. The initial isolation fixture also
rejected Kit's existing setting. Check for the specific PDB flag and
retain a positive Kit assertion. All 24 workflow tests passed. The
[inventory](../reference/ci-checks.tsv) now has 66 contracts. Refresh
costs for 26 steps from measured runs. The test commands, selector,
preflight and Kit workflow match `502b32c50`. Keep the production
triggers, manual classifier, cache write boundary and actionlint check.
Neither measurement branch is a merge candidate.

## Implementation checks

Use [main 53129369193](https://github.com/wjhuang88/talos/actions/runs/53129369193)
at `4eed5e9ea` for a second coverage comparison. Its product sources
match this implementation (`crates` tree `bb91df294a44`). Since the
controlled comparison, #1652 and #1655 added seven macOS and six Windows
cases. The [old macOS](https://github.com/wjhuang88/talos/actions/runs/53129369193/job/164523106392)
and [old Windows](https://github.com/wjhuang88/talos/actions/runs/53129369193/job/164523106448)
jobs passed 6,666 and 6,455 parent cases respectively. Neither platform
lost a name. Check the two Pull executables separately from Cargo's
listing-only headers in the old Windows Git step. All named contracts
and five dependency reports per platform were present. This single cold
push is outside the performance cohorts.

With the workflow and scripts at `bb2c6616d`, the local Linux
`./scripts/release_preflight.sh` passed on Rust 1.99.0. This included
locked workspace check, Clippy, tests, SDK and SQLite consumers. Use
the same two test threads, six build workers, separate target directory
and debug data off as above. The seven CI suites passed (24 workflow,
11 quality, 19 classifier, 4 verified PR, 5 governance document, 5
maintenance and 4 release tests). The six remote owner fixtures,
actionlint, inventory, project and claim validators passed with two
existing Search claim warnings. A fresh comparison of all twelve
qualifying runs reproduced the eight budget results. The classifier
selected full validation, full checkpoint, Kit and Computer.

Submit one stable candidate from `fix/ci001-workspace-validation`.
Require the exact PR head, both governance checks, both PR matrices,
independent Agent review and the
authorized maintainer decision. Record the actual implementation PR
in the separate closure. Keep W1–W6 in Review until then.

For W6, list main runs in creation order after the merge with
`gh run list -w ci.yml --branch main`. Check the push and the first five
eligible full runs per platform, using `gh workflow run ci.yml --ref main`
individually if needed. Run `python3 -B scripts/report_workspace_cost.py`
with those IDs. Keep automatic and manual traffic, cache populations,
hits, failures and retries separate. Inspect failed attempts too. Verify
the assertions and exact source of every counted job. Recheck the W1
limits on comparable medians. Distinguish the updated main tree from the
controlled product tree. If evidence is missing, @wjhuang88 retains
Review and checks the outstanding runs on 2027-01-03. Restore any lost
gate immediately. A sustained budget miss requires a reviewed correction
with owner and date or a revert.

## W5 project governance request · 2027-01-02

The maintainer requested project-level enforcement while #1660 was in
review. Accept this under the existing W5 prevention requirement. Keep
all published performance and coverage gates. At `de7496771` the testing
and iteration SOPs describe the rule, but the Agent guide, governance
manifest and both project validators lack a direct CI policy gate.

A focused refresh against agent-project-governance 2.0.0 confirms the
high-risk profile, release-managed branches and isolated worktrees.
Route CI changes from the Agent guide, declare the policy and inventory
in the manifest, and enforce the same inventory from both project
validators. Use the existing Python dependency. Missing tooling or
evidence must block validation. Retain the existing workflow jobs and
test the wiring, expiry, nested changes and valid inventory. Refresh
the local preflight, independent review and PR checks before merging.
Keep #1543 open for the separate follow-ups.

The new wiring test failed on the original project validators. After
connecting them, the inventory rejected all four changed callers. Review
the governance check, its fixtures, the Windows PowerShell validator
and the preflight's transitive invocation together. The CI preflight
still reuses governance. The live inventory runs once per project
validator. Its separate Linux process took a median 197 ms (193–200 ms,
seven runs including interpreter startup). The inventory keeps the
measured native step costs until new native timings are available.

In a separate local clone with spaces in its path, invoke both validators
from outside the checkout. Linux Shell and PowerShell 7.7.1 accepted
66 rows and each rejected a missing row, expired row, changed nested
Test Kit helper, missing Agent guide route and missing inventory file.
All twelve scenarios returned the expected status and diagnostic.
The seven CI fixture suites, actionlint and both governance validators
passed. The manifest retains the existing testing policy capability.
The original PR [review](https://github.com/wjhuang88/talos/pull/1660#issuecomment-8296942374)
applies only to `de7496771`. Recheck the new head on native Windows
and verify the inventory runs in both governance jobs.

The untagged Rust 1.99.0 Linux `./scripts/release_preflight.sh` passed
again with the governance hook. It logged one inventory success, then
passed locked workspace checks, Clippy, tests, the six Runtime SDK
configurations and the SQLite consumer. The final Shell and PowerShell
project validations passed independently. No new jobs, Cargo commands,
product or release changes accompany this policy update.
