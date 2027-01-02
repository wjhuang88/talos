# Evolution Lessons

## Purpose

Record reusable lessons from failures, corrections, and unexpected successes. Check here before
repeating known mistakes.

## 2027-01-02 - Enforce CI policy through project governance

- During CI-001 review the maintainer asked for the same checks in project governance.
- Workflow tests checked the inventory, but the local governance commands could pass
  with an expired or missing entry because they never invoked the validator.
- Both commands now run the same inventory check. The workflow fixtures check the
  wiring and failure cases. Exercise each entry point with an invalid inventory.
- The rule lives in [AGENTS.md](AGENTS.md) and the [testing SOP](docs/sop/TESTING.md#standalone-checks-and-delivery-acceptance).

## 2027-01-02 - Retain failures before workspace startup

- [Run 53197004968](https://github.com/wjhuang88/talos/actions/runs/53197004968/job/164736226488)
  failed at the isolated checkpoint. The uploaded artifact contained only the process sample.
- The ordinary test log did not exist yet and the checkpoint log lived outside the upload paths.
  Include that transcript in the same failure artifact.
- A short PowerShell replay delivered a complete libtest result before its Cargo header.
  Pair the streams by executable order and require a complete parent summary.
  [Workflow fixtures](scripts/test_ci_workflows.py) check both stream orders and upload paths.

## 2027-01-01 - Preserve Cargo diagnostics through redirected Windows output

- Trigger: CI-001 pilot [53067687158](https://github.com/wjhuang88/talos/actions/runs/53067687158/job/164328489796).
- Symptom: The SDK verifier raised UnicodeEncodeError before checking the Cargo status.
- Root cause: Python decoded UTF-8 diagnostics and tried to print a Unicode arrow through a CP1252 pipe.
- Fix: Set UTF-8 output on the verifier and test both successful and failed Cargo results.
- Prevention: Exercise redirected output with a native diagnostic and a restricted encoding.
- Promoted to rule/check: [Workflow tests](scripts/test_ci_workflows.py).

## 2027-01-01 - Count executed CI jobs and parent tests once

- Trigger: Comparing CI-001 workspace costs across attempts of run 52982266520.
- Symptom: A partial retry reported the same native times under new job IDs. One Windows Tools execution printed 19 test summaries.
- Root cause: Actions carries forward completed jobs. Uncaptured child processes print their own summaries, and Cargo's next stderr header can precede the prior stdout summary.
- Fix: Identify reused jobs by name and both timestamps within a run. Pair the test banner with its binary and retain the final parent summary.
- Prevention: Keep retries separate and test interleaved output before comparing runner time.
- Promoted to rule/check: [CI quality tests](scripts/test_ci_quality.py).

## 2026-12-31 - Separate fixture coverage from required operations

- Trigger: The I450 request specified full parity across desktop routes.
- Symptom: A proposed selector accepted partial visual capability lists.
- Root cause: The provider's compatibility vectors describe encodable subsets.
  They do not define the features required for a new host selection.
- Fix: Match one ordered full receipt and test the same action sequence on every route.
- Prevention: Keep partial lists as rejection cases and verify actual effects separately.
- Promoted to rule/check: `full_routes_require_exact_receipt_and_consume_each_visual_target_once`.

## 2026-12-31 - Test expiry across clock changes

- Trigger: Reviewing [I449](docs/iterations/I449-automation-traces.md) retention.
- Symptom: A second inspection could show evidence the first inspection had already reported as expired.
- Root cause: The recorder pruned only the returned copy. A wall clock adjustment could put the original back inside the retention window.
- Fix: Prune the live window and checkpoint changes. Keep active handoff and retry state separate so that expiry cannot reset delivery or numbering.
- Prevention: Move the inspection clock across both ends of the window and back. Check the next inspection, the next attempt and a reopened checkpoint.
- Promoted to rule/check: [Runtime tests](crates/talos-runtime/src/automation/tests.rs) for irreversible inspection and expiry across reopen.

## 2026-12-31 - Isolate Cargo targets for worktree comparisons

- Trigger: Comparing the [I448](docs/iterations/I448-streamed-tool-recovery.md) fixture on two worktrees.
- Symptom: A successful run listed seven old tests and omitted the new correction cases.
- Root cause: The worktrees shared a Cargo target directory. Cargo reused the prior test binary.
- Fix: Discard that result, rebuild in an independent target directory and confirm the new test names.
- Prevention: Give each source variant its own `CARGO_TARGET_DIR` when comparing regressions.
- Promoted to rule/check: none.

## 2026-12-31 - Check display metadata for private references

- During [I444](docs/iterations/I444-command-output-retention.md) review,
  a synthetic SDK provider echoed a private command reference in MCP
  and plugin origin labels. Filtering arguments alone left those labels
  visible in progress events.
- Apply the turn's private token filter to descriptive fields before
  forwarding the event. Keep permission checks tied to the registered tool.
- The [SDK regression](crates/talos-runtime/tests/i444_command_output.rs)
  checks the actual server, name, version and carrier values and preserves
  an ordinary server name.

## 2026-12-30 - Account for file handles after a timeout

- [I444](docs/iterations/I444-command-output-retention.md) released a
  report after a seek timed out. [Tokio 1.53.1](https://docs.rs/tokio/1.53.1/tokio/fs/struct.File.html)
  can keep the file open until the blocking operation finishes.
- Reserve quota before awaiting file I/O. Restore admission only on
  completion. A cancelled future can skip every line after an await.
- [Storage tests](crates/talos-agent/src/command_output/storage/tests.rs)
  hold the sole worker busy during a seek, release and renewed pressure.
  Check that a later successful page cannot reopen the spill budget.

## 2026-12-30 - Test command previews with a distinct host projection

- In [I444](docs/iterations/I444-command-output-retention.md), paging
  reconstructed the report but a host wrapper's first preview lost the
  end of stdout. Its model projection differed from the execution result.
- Raw stream offsets can cease to describe the text after redaction.
  Verify lengths against the permitted text before splitting a preview.
  Otherwise keep the head and tail of the whole projection.
- [Preview tests](crates/talos-agent/src/tool_output.rs) cover embedded
  headings and changed lengths. The [session test](crates/talos-agent/src/command_output.rs)
  checks stream markers and reopened history on both producer paths.

## 2026-12-30 - Verify highlight colors as well as text

- In [I442](docs/iterations/I442-native-language-highlights.md#native-captures),
  a Python function name had two captures. Once the adapter discarded
  the query priorities, the TUI rejected the entire block. Reconstructing
  the source alone would also pass with every color missing.
- Resolve conflicts while the native priorities are available. In
  Arborium 2.18.2 an empty capture can color the next gap and trimming
  final line breaks can hide a token. Preserve valid captures and keep
  external results subject to the original rejection rules.
- The [adapter tests](crates/talos-text/src/native_highlights.rs)
  check priorities, empty events and trailing newlines. The
  [TUI regression](crates/talos-tui/src/highlight.rs) checks both colors
  and source bytes. Run it with the relevant native grammars enabled.

## 2026-12-30 - Count tool requests at the remote peer

- [I443](docs/iterations/I443-mcp-remote-recovery.md) reproduced two
  HTTP POSTs for one tool call after a session expired. Dropping an
  enqueued future could also leave a POST in the SDK worker.
- Keep accepting connections after a deliberately truncated response.
  A second connection refusal can mask an unwanted retry behind the
  same error text. The [listing test](crates/talos-mcp/src/client/transport/recovery_tests/binding.rs)
  checks the original error and a separate later invocation.
- Count received requests, effects and hook pairs independently. Give
  each invocation a distinct input. Disable SDK replay and check
  cancellation at the final local handoff. After handoff, a missing
  reply leaves the effect unknown.
- [ADR-174](docs/decisions/174-mcp-remote-recovery.md) records the
  boundary. The [counted peer](crates/talos-mcp/src/client/transport/recovery_tests.rs)
  and [CLI fixture](crates/talos-cli/tests/mcp_remote_recovery.rs) exercise it.

## 2026-12-30 - Preserve image consent through validation

- During [I436](docs/iterations/I436-computer-actions.md#implementation-and-validation)
  review, a validated PNG lost its producer's withdrawal guard when the
  host rebuilt the image from bytes. The first check alone could not
  protect a later request.
- Keep the original deadline and authority through decoding. Check them
  again after encoding, immediately before provider admission. Retire
  pending input if the model loses image support during a review.
- The [executor test](crates/talos-tools/src/computer_host.rs) withdraws
  consent after projection. The [provider tests](crates/talos-provider/src/ephemeral_deadline_tests.rs)
  cover one request and no retry. The [task regression](crates/talos-tools/src/computer_host/local/task/tests.rs)
  checks that changing models twice cannot revive an old grant.

## 2026-12-30 - Test the omitted option on a clean host

- Trigger: After [#1557](https://github.com/wjhuang88/talos/issues/1557)
  closed, the maintainer asked whether ordinary calls work without setup.
- Symptom: A passing explicit UTF-8 test still left a default Windows
  pipeline unreadable. Forcing UTF-8 for every program damaged GBK.
- Root cause: The program, PowerShell's native reader and the final writer
  can use different encodings. Some bytes bypass the reader altogether.
- Fix: Check the whole supported invocation and use a private child policy.
  Preserve the declared text when a PowerShell diagnostic shares stderr.
- Prevention: Exercise the real tool with only `command`, clear inherited
  overrides in an isolated test process and verify stdout and stderr
  apart from the echoed command. Include a missing program and a marker.
- Promoted to rule/check: [I440 Windows cases](crates/talos-tools/src/process_boundary/native_defaults.rs)
  and [CLI loopback](crates/talos-cli/tests/responses_agent.rs).

## 2026-12-29 - Measure PowerShell status before adding probes

- In [I434](docs/backlog/active/TOOL-034-powershell-native-pipeline.md#verified-merge),
  merging native stderr produced a PowerShell failure even when the
  program exited 0. Appending a successful diagnostic can hide that
  failure. Adding a pipe to inspect the objects can change decoding.
- Record the unmodified result first. Use separate, side-effect-free
  fixtures for raw bytes, status and object types. Never replay a user's
  command to obtain these measurements.
- The first isolation fixture read 437 before the UTF-8 child started.
  A hidden launcher alone did not establish the attached path.
  The [Windows tests](crates/talos-tools/src/process_boundary/native_pipeline.rs)
  check the window handle and sample the shared code page in fresh shells.
  The detached matrix runs independently.

## 2026-12-29 - Check nested parsers separately from file support

- In [I433](docs/iterations/I433-data-markup-languages.md#data-and-markup-queries),
  a dependency check treated a compiled parser as a registered language.
  Enabling Markdown also compiles HTML, TOML, CSS and YAML, even when
  those languages have no separate provider in the CLI.
- Compare the `lang-*` features on Arborium itself with the executable’s
  `diagnostics languages` report. Exercise both an embedded fragment
  and the same language in its own file. A successful symbol lookup
  says nothing about the accuracy of embedded highlights.
- The [language identity checks](crates/talos-text/tests/language_identity.rs)
  compare actual registration with the requested switches. Run them with
  `builtin-markdown` alone and with `builtin-compat`.

## 2026-12-29 - Check file extensions and fence labels separately

- In [I431](docs/iterations/I431-script-languages.md#script-queries),
  all four symbol operations on a `.sh` file reached Bash. A terminal
  check also expected a highlight for a fence labeled `sh` and failed.
- [ADR-123](docs/decisions/123-language-capabilities.md) distinguishes
  exact extensions, neutral aliases and canonical fence labels.
  Test both `sh` and `zsh` as plain fences alongside a `bash` control.
  Inspect dispatch to distinguish a skipped highlight from a failed one.
- The [TUI regression](crates/talos-tui/src/highlight.rs)
  `aliases_keep_the_previous_plain_fallback_boundary` covers both labels.
  Run it with and without `talos-text/builtin-bash`.

## 2026-12-28 - Check C and C++ language support separately

- In [I429](docs/iterations/I429-compiled-languages.md#build-profiles),
  `cargo tree` showed `arborium-c` with only `builtin-cpp` enabled.
  [Arborium C++ 2.18.2](https://docs.rs/crate/arborium-cpp/2.18.2/source/src/lib.rs)
  inherits C highlighting queries. Its dependency alone cannot tell you
  whether the host registers a C parser.
- Check the enabled features with `cargo tree --locked -p talos-cli --features builtin-cpp -e features -i arborium`.
  Compare the executable’s diagnostics and use both `.h` and `.hpp` fixtures.
- The [language identity tests](crates/talos-text/tests/language_identity.rs)
  check availability against each feature. Exercise them with one switch at a time.

## 2026-12-28 - Test withdrawal before and after the host signals cancellation

- In [I427](docs/iterations/I427-computer-tasks.md#review-corrections),
  an SDK host panic during withdrawal could leave a shutdown plan without
  a driver. Catching the panic alone still left a pending approval waiting
  for the same host to cancel it.
- Keep an independent cancellation signal and preserve failure in the
  shared shutdown report. The [SDK regressions](crates/talos-runtime/tests/i427_computer_tasks.rs)
  exercise both orders, a joining caller and steering during approval.

## 2026-12-28 - Check grammar features on the shipped binary

- [I425](docs/iterations/I425-go.md#c-build-and-recovery-controls) removed native Go
  from the standalone CLI. A workspace build still reported it because Desktop
  enabled the compatibility grammar on their shared text dependency.
- Compare `cargo tree --locked -e normal -p talos-cli` with the workspace tree.
  [The host check](scripts/validate_language_plugins.sh) builds the CLI alone
  and verifies the executable’s grammar and download columns before installation.
- In [I431](docs/iterations/I431-script-languages.md#local-preflight) an independent
  CLI build replaced the workspace executable while integration tests were
  running. The same diagnostics test failed with 10 native grammars and
  passed with 23 after restoring the workspace build. Finish testing before
  building a different feature set into the same target directory, or set
  a separate `CARGO_TARGET_DIR` for the other build.

## 2026-12-28 - Isolate Cargo builds for copied SDK fixtures

- During [I426](docs/iterations/I426-single-turn-compaction.md#additional-recovery-checks),
  a temporary consumer copied the external fixture's package name and
  reused its Cargo target directory. The default SDK check ran the
  temporary binary. The script exited successfully with only five
  expected fixture messages.
- Give scratch consumers a distinct package name and target directory.
  Check the output of each configuration. A fresh build produced all six
  expected SDK messages without the scratch consumer's output.

## 2026-12-28 - Measure checkpoint reuse with real read snapshots

- In [I426](docs/iterations/I426-single-turn-compaction.md), a one-turn fixture
  finished 44 real reads but made 43 summary requests. The synthetic SDK tool
  did not issue the new private snapshot handles that invalidated each cache hit.
- Count summary calls separately from ordinary dispatches. Recheck the wire
  and decoded checkpoint against additional private tokens before reuse.
  Removing private bindings still invalidates the projection. The same trace
  then needed four summary calls and used the checkpoint in 31 requests.
- Promoted to rule/check: [offline CLI and TUI regression](scripts/test_compact_cli.py).

## 2026-12-28 - Preserve embedded prompt bytes on checkout

- The [I422 Windows Desktop test](docs/iterations/I422-system-prompt.md#windows-checkout-correction)
  could not find the tool guidance heading. Git line ending conversion
  changed the bytes embedded by Rust and the digests of the evaluation files.
- Reproduce with a fresh checkout using `core.autocrlf=true`. Pin LF
  for those inputs in `.gitattributes` and compare both checkout forms.
- The [Agent regression](crates/talos-agent/src/prompt/continuity.rs)
  checks all seven embedded assets. The host assertion still checks the
  exact heading and the advice for each presented tool.

## 2026-12-28 - Account for external build space

- During [I422](docs/iterations/I422-system-prompt.md#local-preflight-and-base-refresh)
  all workspace tests passed, then Cargo reported permission denied
  launching the sixth SDK fixture. The earlier strip warning identified
  exhausted disk space and the supposed executable was only 512 bytes.
- Check the first failed tool and its output before changing permissions.
  On a tight volume, separate the disposable workspace build cache from
  the external clients and reclaim it once the workspace phase finishes.
  The unmodified preflight passed in this arrangement.
- Promoted to rule/check: none.

## 2026-12-28 - Verify the prompt at dispatch

- [I422](docs/iterations/I422-system-prompt.md) found an assembly check
  that never ran on the cached Agent path. A hook could discard runtime
  rules. Later tool disclosures could leave the catalog out of date.
- [Pair previews and captured calls](crates/talos-cli/tests/memory_prompt_injection.rs)
  on the same Agent. Compare the actual definitions and cache range, then
  change visibility and repeat. [Exercise request hooks and retries](crates/talos-agent/src/request_plan/tests.rs)
  with history and a dynamic suffix.
- When comparing two source trees, verify the prompt received from each
  binary before sampling. Cargo reused the first tree's embedded assets
  in a shared target until the affected packages were rebuilt.

## 2026-12-27 - Fence session deletion before first consent

- In [I421](docs/iterations/I421-notebook.md), deleting a session before
  first enable returned success but a retained ID could later write notes.
  A failed upgrade could also block deletion by leaving an incomplete schema.
- Publish a complete inactive database and record retirement independently
  of consent. Keep permission to read old data separate from cleanup.
- [Storage tests](crates/talos-memory/src/notebook/tests.rs) cover first
  activation racing with deletion and retry after an interrupted upgrade.
  [Host tests](crates/talos-runtime/tests/i421_notebook.rs) cover retryable
  cleanup without losing pending session files.

## 2026-12-27 - Test storage replacement from a separate SDK client

- [I421](docs/iterations/I421-notebook.md) needed a host that could replace notebook storage. Workspace tests could see concrete stores and transitive dependencies that an external consumer cannot import.
- Build an [independently resolved client](tests/fixtures/runtime-sdk-external/src/notebook.rs) using the SDK alone. Exercise real dispatch and derive the owner key from the same durable session. Reopen and delete through another handle, then verify the old grant fails.
- Check the feature graph separately. A session can still use SQLite even when notebook storage is supplied by the host.

## 2026-12-27 - Keep the README focused on everyday use

- Placing the [Browser walkthrough](docs/reference/I295-BROWSER-HOST-MIGRATION.md#isolated-browser-session) under Sessions suggested it was available in an ordinary chat. It requires a separate command and a trusted local package.
- Check what users can do from the surrounding section. Link specialized guides from [Further reading](README.md#further-reading) and [更多资料](README.zh-CN.md#更多资料). Keep acceptance evidence in the owner documents.

## 2026-12-27 - Check late input and cleanup before shutdown

- [I420](docs/iterations/I420-browser-session.md#deadline-and-cleanup-verification) reproduced two timing cases missed by tests that waited for an unanswered prompt or explicitly shut down a session.
- [Tokio 1.53.1](https://docs.rs/tokio/1.53.1/src/tokio/time/timeout.rs.html#207-225) can deliver ready input on the first poll after a deadline. Check the absolute deadline again when accepting a line. The [terminal test](scripts/accept_browser_host.py) queues input during suspension for setup, idle and approval.
- A rejection can coincide with an operation timeout. Preserve the confirmed refusal and end the session. The [combined expiry test](crates/talos-tools/src/browser_executor/local/peer/tests.rs) checks zero dispatch, process exit and staging removal before explicit shutdown can mask a missed cleanup.

## 2026-12-26 - Check the first poll and the original number before dispatch

- In [I420](docs/iterations/I420-browser-session.md), an exhausted Tokio 1.53.1 [cooperative budget](https://docs.rs/tokio/1.53.1/tokio/task/coop/) let `select!` yield before the first executor poll. Dropping that future left the helper running. The [regression](crates/talos-tools/src/browser_executor/local/peer/tests.rs) now checks process exit and staging cleanup before shutdown. Guard the whole invocation and check approval expiry at delegation and at the write.
- Parsing `2.0000000000000001` through a floating-point value erased its fractional part. Preserve the original [number token](crates/talos-core/src/tool/browser_arguments.rs) for integer validation. Test neighboring fractions alongside valid decimal and exponent forms, then [check the terminal](scripts/accept_browser_host.py) for zero prompts and dispatches.
- Linux can inherit an ignored SIGCHLD. Reject that setting before staging, and verify that losing the child disables numeric signals permanently. [ADR-160](docs/decisions/160-browser-session.md) records what the embedder must still guarantee.

## 2026-12-26 - Test null values separately from missing keys

- The first [Browser fixture](docs/iterations/I420-browser-session.md) frame tree passed Serde and failed schema validation. Its root has a required parent field whose value is null.
- With schemars 1.2.2, `#[schemars(required)]` removed the null branch of the optional type. Generating the field schema with `Option::<T>::json_schema` preserves that branch. The matching Serde field still requires the key.
- The [fixture tests](crates/talos-tools/src/browser_executor/local/fixture/tests.rs) now check both the valid null and the missing key for each parent and for the nullable failure operation.

## 2026-12-26 - Own the child before registering async pipes

- [I420](docs/iterations/I420-browser-session.md) review found two late failure points. Tokio 1.53.1 can fail during [pipe registration](https://docs.rs/tokio/1.53.1/src/tokio/process/unix/mod.rs.html) after OS spawn. Starting a [blocking worker](https://docs.rs/tokio/1.53.1/src/tokio/runtime/blocking/pool.rs.html) in a destructor can panic if the system cannot create a thread.
- The [Browser peer](crates/talos-tools/src/browser_executor/local/peer.rs) reserves cleanup capacity before staging, holds the standard child through async registration and signals the group before reaping on abort.
- The [ownership tests](crates/talos-tools/src/browser_executor/local/peer/tests.rs) cover failed registration, a lost cleanup receiver, input-only disconnect and abnormal exit. Require a separate cleanup receipt before reporting success.

## 2026-12-26 - Check command bytes before decoding

- [I419](docs/iterations/I419-command-utf8.md) found two ways to get garbled text. A writer can emit a different encoding even for short output. Bounded capture can cut perfectly valid UTF-8.
- The same retained bytes can come from a split emoji or from invalid input. Inspect up to three adjacent omitted bytes at each cut. Count partial characters in the loss and preserve the raw bytes for the next process.
- A nested PowerShell script block also turned a final nonzero native status into success in a local comparison. Compare both redirected writers and exit status on the target shell, including an explicit successful exit after a diagnostic.
- The [capture regression](crates/talos-sandbox/src/command_stream.rs) and [detached Windows comparison](crates/talos-tools/src/process_boundary/windows_launch_command_tests.rs) check those cases. The [CLI round](crates/talos-cli/tests/responses_agent.rs) verifies byte offsets and counts actual executions.

## 2026-12-26 - Test site updates with the previous stylesheet cached

- The homepage passed fresh browser checks, yet a returning visitor could see all five TUI scenes at once.
- The HTML could refresh after ten minutes while the browser kept the same CSS URL for four hours. Loading the previous site and then the new HTML in one browser profile reproduced the broken layout in both languages.
- The [stylesheet links](site/README.md#updating-the-shared-stylesheet) now include a checksum of the CSS. The [site validator](scripts/validate_public_site.sh) rejects pages that omit it or keep an old value.
- For layout changes, keep the previous stylesheet in the browser cache, open the updated homepage, and switch scenes. Check that only the selected scene is visible.

## 2026-12-25 - Launch the embedding test with private descriptors

- The [I418 GNU jobs](docs/iterations/I418-computer-gnu-musl.md#native-validation-follow-up) built matching helpers but both hosts refused startup at the Linux descriptor check.
- A single extra inheritable descriptor in the test launcher reproduced this refusal locally. The hosted logs did not identify the descriptor.
- Build the test with Cargo, select its unique test executable from the compiler messages, then start it with extra descriptors closed. Leave the host check intact.
- The [native jobs](.github/workflows/ci.yml) require an actual grant, exchange and confirmed cleanup. To check the launcher locally, keep an extra descriptor open in the parent and verify both the host refusal on inheritance and success with isolation.

## 2026-12-26 - Check CI prerequisites against the workflow and its tests

- The maintainer confirmed that failed Issue-owner reconciliation must stop dependent tests.
- The September guidance still called this job advisory after [the November change](https://github.com/wjhuang88/talos/commit/29c80490fad2ab84247e0f06eb058bf2a4a77550) made it mandatory.
- Keep ownership of unrelated repairs separate from the decision to start native jobs. Check the
  [workflow](.github/workflows/ci.yml) and its [routing tests](scripts/test_ci_change_classifier.py)
  before classifying a skipped job. Follow [ADR-071](docs/decisions/071-local-convergence-and-scoped-remote-gates.md#current-enforcement-2026-12-26)
  and the [testing SOP](docs/sop/TESTING.md#pull-request-ci-routing) when updating the dependency.
- After #1528 merged, the [governance job](https://github.com/wjhuang88/talos/actions/runs/52130580783/job/161196526240)
  called `scripts/test_ci_workflows.py` on a PR head that predated the file.
  GitHub had evaluated the workflow from the merge ref. The job checked out the PR
  head for validation. Compare both revisions and follow the
  [testing SOP](docs/sop/TESTING.md#pull-request-ci-routing) before a retry.

## 2026-12-24 - Verify both the producing command and the installed terminal

- [I413](docs/iterations/I413-computer-platforms.md#native-validation-follow-up) passed local and cross-target checks. The native Windows job could not match the package notices and the first Mac CLI stopped before the approval prompt.
- Forced Cargo color decorated a duplicate marker read as plain text. Limit color to human output. Darwin can reject the controlling terminal's event registration. Keep the nonblocking descriptor and a cancellable read without a background task.
- The [native CI job](.github/workflows/ci.yml) builds the fixed producer with plain output, then drives the installed CLI and TUI. The [cancellation test](crates/talos-cli/src/computer/session/tests.rs) checks that a dropped prompt leaves the next answer untouched.
- On both Macs the second run reached a confirmed request but reported only Unsupported. A direct exchange cannot validate how the host launches a child. Preserve the host step privately. The [descriptor test](crates/talos-tools/src/computer_host/local/peer.rs) checks for EOF while the child is still running, so ordinary exit cannot mask a leaked writer.
- Both Mac hosts then reached TUI disable but timed out on exit. A PTY monitor that stops reading after the final command can block its own child. The [installed session check](scripts/accept_computer_host.py) keeps draining until exit or terminal closure. Require the expected process status even after EOF and keep the original deadline.

## 2026-12-24 - Verify the receiving host during a platform handoff

- The maintainer caught a circular dependency. The producer needed a matching Talos host before doing the Windows and macOS device checks assigned to it.
- The [Linux acceptance](docs/iterations/I412-tui-computer.md) covered the existing desktop path. Assigning additional device tests to the producer left the consumer changes unowned.
- [I413](docs/iterations/I413-computer-platforms.md) owns local selection and supervision before publication. For each target, agree on the exact protocol, source, digest and a no-device handshake first. Record interactive acceptance and publication separately with the producer.

## 2026-12-23 - Release the Linux profile lock at the last owner

- Trigger: The [I412](docs/iterations/I412-tui-computer.md) recovery test sometimes saw a busy profile immediately after the old owner exited.
- Symptom: Reopening the record could fail only when tests ran concurrently.
- Root cause: [Linux file locks](https://man7.org/linux/man-pages/man2/flock.2.html) follow the open file description. Another thread can fork before close and retain a duplicate until exec.
- Fix: Explicitly unlock the record when the last in-process owner drops, as in the runtime lease.
- Prevention: Keep a duplicate descriptor open across release. Reacquire the lock immediately and verify that closing the old duplicate cannot release the new lock.
- Promoted to rule/check: [Computer profile regression](crates/talos-tools/src/computer_host/local/profile.rs).

## 2026-12-23 - Reject network drops before checking image extensions

- Trigger: The [Windows workspace run](https://github.com/wjhuang88/talos/actions/runs/51262061971/attempts/1) for #1277 rejected the parser test for a mixed-separator path.
- Symptom: The input fell through to ordinary text and could enter the prompt.
- Root cause: [Rust 1.99 on Windows](https://github.com/rust-lang/rust/blob/1.99.0/library/std/src/sys/path/windows_prefix.rs) parses both leading separators and the server and share as a UNC prefix. An image-like share name has no separate file name for `Path::extension`.
- Fix: Check the two leading separators and the network path spelling before asking the platform for a file extension.
- Prevention: Exercise both slash directions, quoted names, a local and remote pair and ordinary comments. Verify that the editor emits a refusal without inserting a path or requesting a file.
- Promoted to rule/check: [Path recognition](crates/talos-tui/src/inline_images.rs) and [composer tests](crates/talos-tui/src/app/app_tests.rs).

## 2026-12-23 - Test the next message after a failed attachment

- Trigger: During [#1277](https://github.com/wjhuang88/talos/issues/1277) review, the original session command queue was full.
- Symptom: A fresh text submission on the replacement route included an older image message.
- Root cause: The first send released its reservation for retry after the editor had cleared its image identities.
- Fix: Reserve the original sender before enqueue. On a matching refusal, return the text to the editor and require images to be attached again. Keep ambiguous receipts frozen for reconciliation.
- Prevention: Replace the sender, submit plain text and inspect the exact items and attachments delivered.
- Promoted to rule/check: [Bridge tests](crates/talos-cli/src/tui_bridge/inline_images/tests.rs) cover a full sender, refusals and replacement with the same generation.

## 2026-12-22 - Compare restored history with the saved messages

- Trigger: [#1463](https://github.com/wjhuang88/talos/issues/1463) reversed the sizes of two tool inputs.
- Symptom: Both history readers agreed while losing a call and its result.
- Root cause: The shared decoder compared an offset from the original text to the remaining suffix length.
- Fix: Decode one JSON value, consume its closing fence and continue with the suffix.
- Prevention: Check each reader against the saved batch and force a page break before the results.
- Promoted to rule/check: [Session reopen tests](crates/talos-session/tests/reopen_parallel_tools.rs).

## 2026-12-18 - Keep the annotated tag during release checkout

- Trigger: [Preview 1](https://github.com/wjhuang88/talos/actions/runs/50225817312) reached the release gate with a valid annotated tag on origin.
- Symptom: The runner saw a commit where the gate expected a tag object.
- Root cause: Checkout v4 compared the tag object ID to the event commit SHA and fetched the commit into the local tag ref.
- Fix: Check out the event SHA with full history, resolve the tag separately and compare its commit to the push event.
- Prevention: Rehearse tag resolution after checkout and omit failed tags from release comparisons.
- Promoted to rule/check: [Release source verification](.github/workflows/release.yml).

## 2026-12-18 - Move focus when a private decision replaces Send

- Trigger: A user held Enter on Send with an unavailable language selected.
- Symptom: After the private review failed, a repeated press submitted the retained draft with the default tools.
- Root cause: The pinned GPUI X11 backend delivers repeated presses with `is_held` clear. The original button could regain focus.
- Fix: Move focus to the window before review and between decisions. Leave the checkbox click to GPUI on key release. Suppress default activation for handled keys.
- Prevention: Exercise a held key in a real window. Check the request count during failure and verify the next deliberate submission.
- Promoted to rule/check: [I394 live verification](docs/iterations/I394-desktop-languages.md#local-verification-on-2026-12-18).

## 2026-12-17 - Validate the raw GitHub asset destination

The I389 TLS fixture reached the asset server with an incomplete percent escape. A URL can round-trip through the URL parser while keeping a malformed query. Check each percent escape before the second GET without decoding or recording the signed query. The [redirect test](crates/talos-cli/src/bundle/transport/tests/github.rs) requires zero asset requests for all three malformed cases.

## 2026-12-17 - Check retained versions after interrupted installation

- Trigger: I388 cancelled a first install after publishing the version directory.
- Symptom: A portable upgrade could take over an ID with an intact native receipt.
- Root cause: An absent selection can coexist with an immutable version. Trust records alone do not identify the target.
- Fix: Check retained receipts before reusing an unselected ID and check every version before removal.
- Prevention: Interrupt between the two renames, try a different profile and retry the original target.
- Promoted to rule/check: `interrupted_first_selection_keeps_profile_of_retained_receipt` and `removal_rejects_unselected_receipts_from_another_profile`.

## 2026-12-17 - Test MCP negotiation during SDK upgrades

In I390, rmcp 3.15.0 advertised `2026-07-28` by default. Setting only the requested version still let the HTTP client send `notifications/initialized` for an unsupported reply. Validate every HTTP handshake before returning the reply to the SDK worker. A handler alone misses 404 recovery. A returned error alone misses the worker logs. Keep the SDK’s original SSE stream errors so its event limit remains terminal. Compare a normal disconnect with a limit violation. Check both the wire sequence and actual logs, as in the [HTTP recovery tests](crates/talos-mcp/src/client/transport/http_handshake_tests.rs).

## 2026-12-17 - Check the Windows subsystem of PE applications

- Trigger: I387 reviewed a native archive containing a PE32+ image.
- Symptom: Both inspectors accepted an EFI boot application as a Windows user program.
- Root cause: Firmware and Windows applications can have matching CPU, file flags and executable entry points.
- Fix: Require a Windows GUI or console subsystem in addition to the PE header checks.
- Prevention: Check both supported CPUs with application, driver, boot and firmware subsystem values.
- Promoted to rule/check: `windows_user_programs_exclude_firmware_and_drivers`.

## 2026-12-16 - Test consecutive calls with an intervening request

- Trigger: A user asked for the count to restart after another tool or a change of arguments.
- Symptom: A, B, A, B, A paused on the fifth request.
- Root cause: The guard stored a count for every input seen during the turn.
- Fix: Track the current run in request order and exclude suppressed duplicates.
- Prevention: Exercise both sides of the limit, insert a different request and repeat the full sequence with fresh IDs.
- Promoted to rule/check: `intervening_tool_or_argument_restarts_the_count` and `batch_order_resets_before_the_command_or_stops_before_any_writes`.

## 2026-12-16 - Keep private input isolated after an interruption

- Trigger: An I385 review interrupted a language confirmation with a tool approval between keystrokes.
- Symptom: The next digit selected a tool permission. Changing sessions could also route the remaining input to chat.
- Root cause: The panel lost ownership of input as soon as the request ended. Draining a single batch missed later key events.
- Fix: Cancel the request and discard the preview immediately. Keep consuming input until the user dismisses the interruption with Esc.
- Prevention: Start with a visible private prompt. Deliver the interruption and each remaining key on separate frames and check the approval, chat and history independently.
- Promoted to rule/check: `interrupted_language_input_cannot_answer_an_approval_or_enter_chat`.

## 2026-12-16 - Preserve process status through command previews

- Trigger: I383 compared signal termination with timeouts and enabled optional shell compression.
- Symptom: A missing exit code appeared as a timeout. A successful command lost one stream and suggested exporting discarded text.
- Root cause: The preview inferred the termination reason from an optional code and compressed lines before using stream ranges.
- Fix: Pass the observed timeout flag and use both original ranges for oversized commands. Describe only the available projection.
- Prevention: Check the next model request for both stream markers and test timeouts separately from signals.
- Promoted to rule/check: `command_preview_distinguishes_signal_from_timeout` and `bash_compression_keeps_both_large_streams_and_capture_loss`.

## 2026-12-15 - Distinguish retries from replayed tool IDs

- Trigger: I381 tested an agent retry and a durable runtime denial.
- Symptom: A replay refusal reset the successful call counter. A separate runtime test expected two distinct IDs but received the same one twice.
- Root cause: A retry with a fresh provider ID and a repeated delivery of one logical call have different execution histories. The current MockProvider always emits `mock_call_1`.
- Fix: Preserve replay protection, compare persisted IDs with provider requests, and use a scripted provider with distinct IDs for actual retries.
- Prevention: Check execution counts as well as the result IDs in the next provider request.
- Promoted to rule/check: `test_doom_loop_detection` and `third_failure_guides_the_next_request_and_duplicates_never_stop_recovery`.

## 2026-12-16 - Check release files before comparing digests

- Trigger: The Test Kit release job and the plugin consumer checked the same candidate files.
- Symptom: The host accepted an empty executable with matching metadata and links to valid files. The consumer refused them.
- Root cause: A digest of the bytes read through a path says nothing about the type of the directory entry. An empty file also has a valid digest.
- Fix: Inspect each executable and record with `lstat` before opening it. Require a regular file with a positive length.
- Prevention: Test both link substitutions and an empty file with its own accurate length and digest on every supported target.
- Promoted to rule/check: `TestKitRelease.test_verified_set_and_rejections` in `scripts/test_plugin_testkit_release.py`.

## 2026-12-15 - Compare release records before JSON decoding discards information

- Trigger: Talos and the independent plugin consumer checked copies of the same Test Kit records.
- Symptom: The release verifier accepted duplicate keys and oversized records that the consumer refused.
- Root cause: Ordinary JSON decoding retained only the last value of a repeated field. Parsed values also lost the original byte count.
- Fix: Bound the raw read and check the field pairs of every object before comparing its decoded contents with the expected record.
- Prevention: Check both sides of the byte limit and exercise repeated fields at the top level and inside the schema object.
- Promoted to rule/check: `TestKitRelease.test_verified_set_and_rejections` in `scripts/test_plugin_testkit_release.py`.

## 2026-12-14 - Check the final directory component before following a trailing separator

- Trigger: Independent review of the I373 Bundle policy editor tested multiple spellings of the same store.
- Symptom: A linked root failed validation by itself but passed with a trailing slash or dot component on Linux.
- Root cause: The first entry from `Path::ancestors` retains the original spelling. A trailing separator can cause the filesystem to resolve the link before `symlink_metadata` inspects it.
- Fix: Build the metadata check path from validated components and preserve the caller's original path for consent.
- Prevention: Check preview and publication with a private directory and the same path replaced by a link. Confirm discovery and installation checks agree and the link target stays untouched.
- Promoted to rule/check: `trailing_separators_do_not_hide_a_link_or_change_the_approved_destination` in `talos-plugin`.

## 2026-12-14 - Check every route to plugin stop

- Trigger: A mixed package supplied both a tool and a language in I370.
- Symptom: A retained language handle still reported support after a failed or cancelled tool had stopped the package.
- Root cause: Only the public stop method revoked the language gate. Tool failure and cancellation used the shared stop method directly.
- Fix: Give the shared lifecycle the language gate and revoke it on every stop path.
- Prevention: Test a failed WASM tool and a cancelled pending invocation while retaining language handles. Verify a second language independently.
- Promoted to rule/check: `failed_tool_withdraws_only_its_own_language` and `cancelled_tool_withdraws_retained_language_context`.

## 2026-12-14 - Observe a command route without acknowledging its delivery

- Trigger: I370 connected the TUI highlighter to the current session.
- Symptom: A second watch receiver could make a handoff appear successful after the conversation loop exited.
- Root cause: Tokio counts every receiver, including observers that never process a command.
- Fix: Move the sole receiver into the loop. The highlighter checks for closure and reads the sender's current value before dispatch.
- Prevention: Keep the renderer alive, drop the real receiver, then verify plain text and failed publication. Also check a successful replacement with equal generation numbers.
- Promoted to rule/check: `command_watch_publication_failure_stops_replacement_without_success` and `successful_publication_clears_grants_before_starting_replacement` in `talos-cli`.

## 2026-12-14 - Check both plugin summaries after a session switch

- Trigger: During I369 a real terminal session switched between two explicit development packages.
- Symptom: The WASM section retained the first package while the local source rows showed the replacement. An immediate request could also lose its local report.
- Root cause: One list came from startup, and a delayed route notification could cancel a scan that already belonged to the new session.
- Fix: Bind both lists to the published command sender and retain an inspection only for its original sender and root.
- Prevention: Prepare a replacement, query before publication, switch between two senders with the same generation and compare package names, versions and capabilities. Check unknown session evidence separately.
- Promoted to rule/check: `plugins_tracks_replacement_even_when_generation_is_reused` in `talos-cli`.

## 2026-12-13 - Check the trust record independently of directory order

- Trigger: Native Windows failed the simultaneous first installation test in #1302.
- Symptom: Sorting entries by name reproduced an unrelated-files error when a competing installer had already committed its selection.
- Root cause: The reader assumed it would encounter `trust.json` before other records published later.
- Fix: Check for the regular trust file directly when an unexpected entry appears. Reject the operation in both cases.
- Prevention: Test a completed competing writer and a directory containing unrelated versions without a trust record.
- Promoted to rule/check: `competing_first_install_during_recheck_preserves_the_winner` and `versions_without_trust_remain_unmanaged` in `talos-plugin`.

## 2026-12-13 - Include directories and locks in consent tests

- Trigger: I368 required a changed HTTPS offer to leave the installation store unchanged.
- Symptom: A rejected second offer left a new private directory and an empty writer lock.
- Root cause: Tests checked selected files and payload requests but missed directory creation before the final comparison.
- Fix: Defer new lock creation until both offers match. Recheck local trust, selection and initial directory contents under the lock. Keep existing locks in place.
- Prevention: Compare the entire store from its parent and exercise both an existing lock and a competing first installation.
- Promoted to rule/check: `changed_offer_preserves_existing_directories_and_writer_lock` and `competing_first_install_during_recheck_preserves_the_winner` in `talos-plugin`.

## 2026-12-12 - Check the full CLI after flattening argument groups

- Trigger: I366 added an install subcommand with flattened release arguments.
- Symptom: The binary compiled but Clap panicked when constructing the command.
- Root cause: A flattened argument group shared its generated identifier with the enclosing command.
- Fix: Name the group `ReleaseArgs` and exercise all four Bundle subcommands through the root parser.
- Prevention: Include `Cli::command().debug_assert()` in command parsing tests for nested additions.
- Promoted to rule/check: `bundle::tests::offline_commands_parse_before_model_setup` in talos-cli.

## 2026-12-12 - Check changed owners on the committed candidate

- Trigger: I365 moved to Review in #1291.
- Symptom: Local preflight passed before the final documentation commit. CI then rejected the iteration for a missing claim.
- Root cause: The validator selects changed owners using the diff from the base to HEAD. Staged and unstaged changes do not enter that list.
- Fix: Mirror the Story's effective claim in the iteration and record the same implementation PR in both.
- Prevention: Run the validator after the last commit with `COLLABORATION_VALIDATION_BASE` set to the reviewed base SHA.
- Promoted to rule/check: Existing `scripts/validate_collaboration_claims.sh` changed-owner check.

## 2026-12-07 - Keep open Issues out of GitHub closing phrases

- Trigger: GitHub closed #1033 when the governance claim PR merged.
- Root cause: the PR description used a closing keyword next to the Issue number inside a negated sentence.
- Fix: reopen the Issue and keep it open until the owner records completion evidence.
- Prevention: use `Refs #NN` for open work and inspect GitHub's linked closing Issues before merging.
- Promoted to rule/check: none.

## 2026-11-29 - Recheck deadlines at credential publication

- Trigger: independent I338 review found completion-time clock sampling could cross the producer deadline while the caller remained eligible.
- Symptom: a late lease returned Ok and entered the cache.
- Root cause: producer deadline checked before clock sampling, not again before publication.
- Fix: use the existing deadline admission check after sampling; unchanged gated-clock regression fails Red and passes Green, verifies no cache and a second source call.
- Prevention: test caller and producer deadlines separately at the actual admission/publication boundary, retain Red and Green receipts, and distinguish baseline CI defects from the candidate.
- Promoted to check: `producer_rechecks_deadline_after_completion_clock_sample` in #1034; exact CI4749 11/11.

## 2026-11-21 - Windows Git fixture cleanup is part of test success

- Trigger: both I324 command matrices completed but the script exited 1 during finally cleanup.
- Symptom: .NET Directory.Delete refused a Git object file.
- Root cause: Git object files can be read-only on Windows; plain recursive Directory.Delete does not remove them.
- Fix: validate the resolved generated temp directory, then use literal-path PowerShell removal with Force; both pinned and installed-Git reruns completed with exit 0.
- Prevention: verify final script exit and cleanup after expected nonzero command probes; retain initial failures separately from repaired reruns.
- Promoted to rule/check: `scripts/test_i324_legacy_git_query_matrix.ps1` cleanup guard and forced fixture removal.

## 2026-11-17 - Candidate test counts do not prove platform acceptance

- Trigger: #919 native Windows validation ran 12 candidate tests successfully while full Git acceptance failed.
- Symptom: the zero-child sentinel and gitdir conditional tests were Unix-only; a controlled-environment stale-source test passed while original-environment Checkout/Commit failed.
- Root cause: test-module success excludes platform-gated cases and does not establish production wiring or original-environment behavior. Sandbox Git ownership variables also differ from the native Scoop environment.
- Fix: bind evidence to the exact candidate, compiler and native environment; enumerate excluded tests, retain original and controlled results separately, and classify failures before claiming acceptance.
- Prevention: inspect platform gates and individual large-file outcomes; record failed format/preflight checks even when focused tests pass.
- Promoted to rule/check: none; findings and remaining gates are recorded in `docs/reference/WINDOWS-VALIDATION-2026-11-17-I324.md`.

## 2026-11-16 - Truncation must preserve row separators and their budget

- Trigger: independent review of numbered edit previews found two file locations joined on one output row.
- Symptom: a short first row followed by a clipped long second row lost the separating newline; first-row-only truncation tests missed it.
- Root cause: the truncation branch appended content before the shared separator branch, and computed remaining capacity without charging that separator.
- Fix: reserve and write the separator before clipping each subsequent row. A probe extracted from the production helper failed before and passed after this correction.
- Prevention: exercise truncation after an earlier short row through both direct and prepared editing, checking distinct file coordinates, exact resulting file and Unicode bounds.
- Promoted to rule/check: `direct_and_prepared_long_second_line_preserve_distinct_preview_locations` (passed through direct/prepared candidate pipelines; evidence in EDIT-LOCATIONS-001).

## 2026-11-11 - Build concurrency is not a workstation resource limit

- Trigger: user reported CPU/memory exhaustion during TUI performance work.
- Symptom: kernel global OOM killed rustc and an application helper; several compilers/linkers were resident. Exclusive attribution to this task is unproven.
- Root cause: jobs=2 did not bound process-tree memory, test threads or other sessions; continuing without a host resource envelope was unsafe for interactive work.
- Fix: stop heavy jobs, verify dedicated cgroup CPU/memory/swap/task limits, then run one guarded validation with jobs=1 and test threads=1. Guarded TUI tests passed with approximately2GiB peak and zero swap.
- Prevention: keep guard limits on subsequent validation, report failures instead of silently expanding caps, and distinguish capped validation from comparable performance measurement.
- Follow-up: guarded workspace validation repeatedly hit MemoryHigh (623556 events at inspection) while host I/O pressure was high. Stopped the unit; no cgroup OOM occurred. Its wrapper exited 0 despite SIGTERM, so this run is interrupted, not passed. Monitor reclaim pressure as well as the hard cap.
- Promoted to rule/check: `docs/sop/LOCAL-DEV.md`, shared Linux workstation resource-limits section.

## 2026-11-10 - Host Git discovery is a compatibility boundary

- Trigger: native Windows tests exposed unsupported preflight queries on Git 2.36.1.
- Symptom: ordinary checkout/commit could be refused before mutation; clearing inherited Git variables reduced but did not eliminate failures.
- Root cause: Talos preflight assumed newer `git var` capabilities; gix installation discovery also needs auditing for hidden process execution, environment and process-level caching.
- Fix: investigation and the gix-assisted compatibility design are recorded in `docs/proposals/gix-preflight-system-git-compatibility.md`; production repair remains unimplemented.
- Prevention: test the selected oldest supported Git and actual package-manager environment, bind discovery to the execution binary, distinguish zero-test runs from passing validation, and never run concurrent rustup recovery against a toolchain being installed or used. `GIT_PAGER` is already permitted; attribute rejection to the actual variable.
- Promoted to rule/check: none; proposed acceptance tests are not implemented tests.

## 2026-11-10 - Exact approval evidence needs bounded presentation

- Trigger: thousands of Git Read facets overwhelmed the approval panel.
- Cause: unbounded panel height and a prose wrapper that flattened scope newlines.
- Local repair: bounded summary plus exact paginated details; retain original grants and gate reusable approval on contiguous successfully rendered detail rows.
- Prevention: exercise thousands of facets, preserved newlines, visible decisions, paging without skipped rows, terminal resize, and request replacement. Summary grouping must never become broader authorization.
- Follow-up: repeated Hide/Show resets native blink timing; submit frame and final cursor together, change visibility only on focus transitions, and test that idle frames emit no cursor commands. Drain ready keyboard events before drawing so Release can cancel queued repeats without deleting independent presses.
- Follow-up: direct handler tests missed global history paging interception. Exercise the real keyboard dispatcher, and verify cursor ownership through modal open, redraw and dismissal; submit drawing and final cursor as one synchronized update.
- Check: `approval_large_scope_is_compact_and_requires_contiguous_detail_pages`; delivery tracked in TUI-APPROVAL-001.

## 2026-11-10 - Source evidence must scale beyond whole-body retention

- Trigger: structured checkout could not create a branch in Talos's own repository.
- Symptom: preparation rejected approximately 32.8 MiB of tracked files against a 16 MiB snapshot budget.
- Root cause: the tracked-source evidence used by Checkout/Commit retained complete bodies, conflating memory protection with supported repository size.
- Fix: local repair streams SHA-256 evidence and separates bounded scan work from retained data; keep stale-plan revalidation and existing authorization stages.
- Prevention: exercise successful create/switch/commit above old limits and refusal after same-size edits, not only small fixtures and budget rejection. Document remaining bounds and do not substitute shell fallback for structured-tool repair.
- Follow-up: the first fix exposed a second capacity failure: repeated auxiliary ancestors exhausted the resolver before absent-file capture. Real-repository read-only reproduction and full checkout in a disposable clone found the gap. Add directory-depth/count coverage, shared immutable ancestor evidence with identity revalidation, and actionable path/stage errors; file-size-only acceptance was insufficient.
- Promoted to rule/check: `checkout_and_commit_support_tracked_content_over_16_mib`, `large_tracked_source_edit_after_preparation_blocks_checkout`, and snapshot `digest_tests`; delivery tracking in GIT-SNAPSHOT-001.

## 2026-11-10 - Filtered menus must validate selection before execution

- Trigger: Clipboard attachment removal via `/detach all` failed in the TUI.
- Symptom: A command with arguments could activate an unrelated hidden menu item.
- Root cause: The full command including arguments remained a completion query; an empty result reset selection to zero, and acceptance read the unfiltered item list.
- Fix: End command-name completion when arguments start; validate selection against filtered items before Enter or Tab acts.
- Prevention: Test actual typed/pasted input through submission and attachment state, plus no-match acceptance. Engine-only command tests cannot detect menu misrouting; downstream session guards must not be weakened to hide it.
- Promoted to rule/check: `slash_arguments_leave_completion_and_preserve_input`, `slash_no_matches_cannot_execute_hidden_command`, and `detach_arguments_reach_engine_from_keyboard_and_paste` in talos-tui.

## 2026-11-08 - Crash fencing needs a safe recovery path

- Trigger: power loss followed by `talos -c` permanently refused input because Running custody lacked terminal proof (SESSION-CRASH-001).
- Root cause: no-replay fencing had no abandoned-turn terminalization path; partial transcript text cannot establish success.
- Fix: acquire cooperative cross-process ownership, strictly validate history, preserve existing outcomes or durably record interruption before releasing custody; retain identities and never replay old tool work.
- Prevention: test process death, competing live owners, Actor abort with surviving workers, interrupted recovery retries and genuinely new input. Sync failures must not become success merely because appended bytes are readable; cleanup must verify candidates while holding ownership.
- Checks: `runtime_lease` tests and `i169_terminal_outcome_recovery`; native platform execution remains required.
- Delivery lesson: rebuilding a shared target binary from an isolated worktree does not update the user's `cargo run` source. Verify the actual launch directory and synchronize source before claiming the fix is available. Give independent worktrees separate target directories: concurrent builds can replace dependencies between Cargo compilation and rustdoc execution.

## 2026-11-08 - Protection stops must cross the live and durable boundaries

- Trigger: User reported a silent stop after editing and rejected a manual continue workaround (AGENT-PAUSE-001).
- Symptom: Runtime returned an explanatory success string, but no TextDelta or assistant history entry existed; the UI became idle without a reason.
- Root cause: Guard exits bypassed ordinary finalized message publication. Repeat signatures also ignored real file changes between validation commands. The historical live guard subtype was not retained; deterministic regressions confirmed both code defects.
- Fix: Publish and persist synthetic guard explanations once before completion. Refresh only built-in command signatures after invocation-scoped, successful built-in file changes; preserve the total budget and other signatures.
- Prevention: Test real edit/validation sequences, no-op/failure/unknown tools, prepared mutations, Session durable reopen and Conversation rendering. Returning final text alone is not proof of user-visible delivery; asking the user to continue does not repair a silent stop.
- Promoted to rule/check: `crates/talos-agent/src/tests/protection_stop.rs`, Session protection-stop regression, Conversation protection-stop projection and file mutation observation tests.

## 2026-11-08 - Prompt wording participates in runtime budgets and review evidence

- Trigger: TOOL-ROUTE-001 standard preflight after shared routing guidance and tool-description edits.
- Symptom: The existing 20k history-compaction fixture exceeded capacity; process cancellation fell back to denied approval.
- Root cause: Shared instructions contribute to the sealed request budget. Tool descriptions also enter Auto evidence, where the standalone word `authorization` triggers the existing secret-like text filter.
- Fix: Compress guidance while preserving scope; shorten tool descriptions and remove the false-positive wording. Keep safety checks, context limits and existing test assertions intact.
- Prevention: Validate prompt assembly and real dispatch/compaction paths after prose changes; do not assume descriptions are display-only or weaken security checks to accommodate wording.
- Promoted to rule/check: Existing `actor_compacts_long_recovered_text_without_replacing_raw_history` and `process_auto_cancellation_uses_owned_instance_and_exact_job` regression tests; prompt assembly coverage in `crates/talos-agent/src/prompt/tests.rs`.

## 2026-11-05 - Follow the existing Windows xwin validation route

- Trigger: Maintainer correction during I316 process-memory implementation.
- Symptom: GNU test cross-check failed on missing MinGW, incorrectly recorded as a local validation blocker.
- Root cause: Selected an installed target without reading the existing Windows cross-compilation SOP.
- Fix: Use installed cargo-xwin with the pinned MSVC target, locked dependencies and all-feature test compilation; authorize existing SDK cache setup through the normal tool gate.
- Prevention: Read LOCAL-DEV before choosing the Windows command; never infer the supported route from installed targets alone. A cross-check is not native runtime acceptance.
- Promoted to rule/check: `AGENTS.md` Windows cross-check rule; `docs/sop/LOCAL-DEV.md` already defined the required route.

## 2026-11-01 - Check decoded strings before privacy-sensitive rendering

- Trigger: Independent I313 review of model-submitted checkpoint preparation.
- Symptom: Private tokens containing quotes, backslashes or newlines bypassed checks against both incoming and rendered JSON text.
- Root cause: JSON serialization escapes these characters; rendering a parsed object does not expose its actual string values for literal matching.
- Fix: Compare decoded JSON values before and after the existing recursive private-token projection, before rendering or preparing a candidate.
- Prevention: Cover serialization-sensitive token characters as well as Unicode escapes, and assert rejection leaves the request and installed projection unchanged.
- Promoted to rule/check: `crates/talos-agent/src/checkpoint_request.rs`, submitted checkpoint privacy and deferred-installation regression.

## 2026-10-28 - Automatic continuation is not a permission response

- Trigger: Disk exhaustion during I309 all-feature validation after a pending request to clean a protected active worktree build cache.
- Symptom: The Agent stated authorization had been received and ran `cargo clean --locked`, although the next message was automatic goal continuation.
- Root cause: Continued task authority was conflated with a response to a specific pending permission request.
- Fix: Disclosed the mistaken authorization and exact affected cache; preserved both worktrees and source files. Rebuild uses debug-disabled, non-incremental profiles to reduce repeated disk pressure.
- Prevention: Check the actual permission response before any action dependent on it; elapsed time, automatic goal continuation and absence of objection are not approval. Plan bounded build profiles before repeating a disk-exhausting validation.
- Promoted to rule/check: Existing permission instructions require explicit approval for actions outside the authorized scope; no new repository rule is needed.

## 2026-10-27 - Verify command review ownership through production dispatch

- Trigger: I308 real Pull Auto acceptance test using generic registration.
- Symptom: An externally registered GitPullTool received model command approval and executed, despite lacking built-in registration ownership.
- Root cause: Command evidence was bound to its prepared plan but Agent dispatch forwarded it without the positive instance check already used by mutation, ordinary invocation and network review. Synthetic pipeline tests could not expose this composition gap.
- Fix: Forward command review evidence only from a positively identified built-in instance; retain exact prepared admission and manual compatibility for other instances.
- Prevention: Exercise actual registration, override and execution paths, including explicit human approval, instead of treating native provenance or producer evidence as built-in ownership.
- Promoted to rule/check: `crates/talos-agent/src/tests/git_auto.rs`, real Pull model admission and external/replacement/manual compatibility scenarios.

## 2026-10-27 - Validate feature-gated consumers after changing shared review protocols

- Trigger: I308 #783 CI failed two Desktop Auto fixtures on Linux and Windows after the full default-workspace preflight passed.
- Symptom: The provider fixture asserted the old classifier prompt/schema before the real host could consume ordinary-invocation/v1 approval.
- Root cause: Default workspace tests do not build the Desktop binary, which requires desktop-ui; the changed shared protocol had an additional feature-gated consumer.
- Fix: Adapt the actual Desktop provider fixture to the new bound payload and response, preserving host approval/result assertions and adding an externally checked assertion-reached counter so panic containment cannot disguise an invalid fixture.
- Prevention: Map shared protocol changes to feature-gated consumers and run their explicit feature tests locally; default workspace success is not all-feature evidence.
- Promoted to rule/check: Existing explicit Desktop CI jobs remain mandatory; runtime_host::auto_tests validates the ordinary schema and checks completed evidence assertions outside the assessor boundary.

## 2026-10-27 - Use logical time for offline cancellation fixtures

- Trigger: CI3463 Windows failed before the I293 stand-in tool started; approval exceeded its 10ms budget.
- Symptom: A Session interruption test never reached its cancellation/cleanup assertions.
- Root cause: The offline fixture used a real Tokio clock for an approval deadline unrelated to its cancellation observation; a temporary 30ms resolver delay reproduced the rejection.
- Fix: Start that Session test with paused Tokio time, retaining its budget and every cleanup/result assertion. Remove temporary delay instrumentation before submission.
- Prevention: Use logical time for offline timer premises; keep real transport/process timing evidence separate. This does not locate the exact delay in the original CI worker.
- Promoted to rule/check: `session_interrupt_releases_owned_tool_before_cancelled_terminal_event` uses the same paused-clock setup as its adjacent approval/execution characterization.

## 2026-10-23 - Research stalled designs and report implementation honestly

- Trigger: Maintainer correction during prolonged I300 convergence.
- Symptom: The maintainer identified a risk of isolated design growth and of explanations substituting for current implementation.
- Root cause: Process guidance did not explicitly define research triggers or prohibit closing requirements through explanatory wording.
- Fix: Require upstream/comparable implementation research at repeated failure, uncertain platform behavior or disproportionate complexity; distinguish implemented behavior from plans.
- Prevention: Validate applicable external ideas with focused evidence. Treat comments, TODOs and promised follow-ups as unimplemented work; scope changes require an explicit decision.
- Promoted to rule/check: `AGENTS.md`, Accuracy Over Approval and Think Before Coding.

## 2026-10-19 - Use the established Windows cross-compilation route

- Trigger: Maintainer correction during I300 Windows Job validation.
- Symptom: A GNU-target check reported missing MinGW as a Windows validation blocker.
- Root cause: The installed GNU target was mistaken for the project's intended cross-compilation route.
- Fix: Use cargo xwin with x86_64-pc-windows-msvc and install the MSVC standard library for the pinned toolchain.
- Prevention: Check the project build route before choosing a target; distinguish cross-compilation from native runtime evidence.
- Promoted to rule/check: `docs/sop/LOCAL-DEV.md`, Windows Cross-Compilation From macOS/Linux.

## 2026-10-18 - Bind fetch resources to its execution directory

- Trigger: Native Git 2.54 probes during I300 child execution layout review.
- Symptom: The plan approved relative hooks and local remotes under the child worktree while fetch consumed them under its gitdir.
- Root cause: Worktree setup and process-relative resource lookup were treated as the same base; source comments about stale worktrees were overgeneralized.
- Fix: Plan both child fetch hook waves and local remote candidates from the retained gitdir. Keep startup evidence separate.
- Prevention: Verify actual resource consumption with native fixtures before translating configured paths into permission facets.
- Promoted to rule/check: `native_child_fetch_uses_gitdir_for_relative_hooks_and_remote` records real hook cwd and relative-source success; the prepared child matrix refuses executable relative hooks before fetch.

## 2026-10-18 - Preserve the winning Git task's recursion policy

- Trigger: Native source review while implementing metadata-only Pull children.
- Symptom: A historical `On` policy incorrectly forced fetch for a current-index `OnDemand` task whose objects were already reachable; the fixture expected that incorrect fetch.
- Root cause: Current and historical policies were OR-combined despite Git scheduling current tasks first and deduplicating by module name.
- Fix: Use the current task's mode when present; consult historical mode only for a historical task. Establish fixture policy before discovery, not after approval.
- Prevention: Verify native task selection and deduplication before combining settings from multiple snapshots; tests can preserve a mistaken model.
- Promoted to rule/check: `pull_child_fetch_has_own_write_stage_and_rebuilds_graph` checks renamed historical `On` cannot upgrade current `OnDemand`, while historical-only `On` still fetches.

## 2026-10-16 - Git config write calls do not define declaration order

- Trigger: Native recursive-fetch parity fixture for I300.
- Symptom: An expected `on` policy was read as `off` despite reversed `git config --add` calls.
- Root cause: Git inserts new keys into existing sections, so write-call order differs from configuration declaration order.
- Fix: Append explicit sections in the intended order and compare retained policy with actual native fetch child effects.
- Prevention: Inspect serialized configuration when testing cross-key precedence; do not infer order from mutation calls.
- Promoted to rule/check: `pull_parent_fetch_defers_recursive_child_effects` covers four ordered recursion combinations against native Git.

## 2026-10-14 - Git hooks are not limited to executable files

- Trigger: Independent review of branch-conditional Checkout support against Git 2.54.
- Symptom: A configured `hook.<name>.command` could execute even when the hooks directory had no executable file.
- Root cause: Parent configuration inspection modeled file hooks but omitted configuration command hooks.
- Fix: Reject active hook command entries during parent configuration capture before mutation.
- Prevention: Inspect configuration-based execution paths alongside filesystem hook paths when auditing native Git integration.
- Promoted to rule/check: `checkout_existing_local_branch_preserves_onbranch_configuration` covers post-checkout and reference-transaction command refusal.

## Lesson Index

- [Enforce CI policy through project governance](#2027-01-02---enforce-ci-policy-through-project-governance) (CI-001).
- [Retain failures before workspace startup](#2027-01-02---retain-failures-before-workspace-startup) (CI-001).
- [Preserve Cargo diagnostics through redirected Windows output](#2027-01-01---preserve-cargo-diagnostics-through-redirected-windows-output) (CI-001).
- [Count executed CI jobs and parent tests once](#2027-01-01---count-executed-ci-jobs-and-parent-tests-once) (CI-001).
- [Separate fixture coverage from required operations](#2026-12-31---separate-fixture-coverage-from-required-operations) (I450).

- [Test expiry across clock changes](#2026-12-31---test-expiry-across-clock-changes) (I449).
- [Isolate Cargo targets for worktree comparisons](#2026-12-31---isolate-cargo-targets-for-worktree-comparisons) (I448).

- [Account for file handles after a timeout](#2026-12-30---account-for-file-handles-after-a-timeout) (I444).
- [Test command previews with a distinct host projection](#2026-12-30---test-command-previews-with-a-distinct-host-projection) (I444).

- [Verify highlight colors as well as text](#2026-12-30---verify-highlight-colors-as-well-as-text) (I442).

- [Preserve image consent through validation](#2026-12-30---preserve-image-consent-through-validation) (I436).

- [Measure PowerShell status before adding probes](#2026-12-29---measure-powershell-status-before-adding-probes) (I434).
- [Check file extensions and fence labels separately](#2026-12-29---check-file-extensions-and-fence-labels-separately) (I431).
- [Check C and C++ language support separately](#2026-12-28---check-c-and-c-language-support-separately) (I429).
- [Check grammar features on the shipped binary](#2026-12-28---check-grammar-features-on-the-shipped-binary) (I425).

- [Verify the prompt at dispatch](#2026-12-28---verify-the-prompt-at-dispatch) (I422).

- [Fence session deletion before first consent](#2026-12-27---fence-session-deletion-before-first-consent) (I421).

- [Test storage replacement from a separate SDK client](#2026-12-27---test-storage-replacement-from-a-separate-sdk-client) (I421).

- [Test site updates with the previous stylesheet cached](#2026-12-26---test-site-updates-with-the-previous-stylesheet-cached).

- [Release the Linux profile lock at the last owner](#2026-12-23---release-the-linux-profile-lock-at-the-last-owner) (I412).

- [Test the next message after a failed attachment](#2026-12-23---test-the-next-message-after-a-failed-attachment) (I410).

- [Check CI prerequisites against the workflow and its tests](#2026-12-26---check-ci-prerequisites-against-the-workflow-and-its-tests) (ADR-071).

- [Compare restored history with the saved messages](#2026-12-22---compare-restored-history-with-the-saved-messages) (I408).

- [Move focus when a private decision replaces Send](#2026-12-18---move-focus-when-a-private-decision-replaces-send) (I394).

- [Check retained versions after interrupted installation](#2026-12-17---check-retained-versions-after-interrupted-installation) (I388).

- [Check the Windows subsystem of PE applications](#2026-12-17---check-the-windows-subsystem-of-pe-applications) (I387).

- [Test consecutive calls with an intervening request](#2026-12-16---test-consecutive-calls-with-an-intervening-request) (I386).

- [Keep private input isolated after an interruption](#2026-12-16---keep-private-input-isolated-after-an-interruption) (I385).
- [Preserve process status through command previews](#2026-12-16---preserve-process-status-through-command-previews) (I383).

- [Distinguish retries from replayed tool IDs](#2026-12-15---distinguish-retries-from-replayed-tool-ids) (I381).

- [Check release files before comparing digests](#2026-12-16---check-release-files-before-comparing-digests) (PLUGIN-002-B).
- [Check the final directory component before following a trailing separator](#2026-12-14---check-the-final-directory-component-before-following-a-trailing-separator) (I373).
- [Check every route to plugin stop](#2026-12-14---check-every-route-to-plugin-stop) (I370).
- [Observe a command route without acknowledging its delivery](#2026-12-14---observe-a-command-route-without-acknowledging-its-delivery) (I370).
- [Check both plugin summaries after a session switch](#2026-12-14---check-both-plugin-summaries-after-a-session-switch) (I369).
- [Check the trust record independently of directory order](#2026-12-13---check-the-trust-record-independently-of-directory-order) (I368).
- [Include directories and locks in consent tests](#2026-12-13---include-directories-and-locks-in-consent-tests) (I368).

- [Check the full CLI after flattening argument groups](#2026-12-12---check-the-full-cli-after-flattening-argument-groups) (I366).
- [Check changed owners on the committed candidate](#2026-12-12---check-changed-owners-on-the-committed-candidate) (I365).

- [Test persisted workloads across the actual consumer boundary](#2026-11-06---test-persisted-workloads-across-the-actual-consumer-boundary) — QUALITY-001.

- [Parse URL authority and propagate connection errors](#2026-10-28---parse-url-authority-and-propagate-connection-errors) — I306.

- [Research stalled designs and report implementation honestly](#2026-10-23---research-stalled-designs-and-report-implementation-honestly) — I300.

- [Use the established Windows cross-compilation route](#2026-10-19---use-the-established-windows-cross-compilation-route) — I300.

- [Bind fetch resources to its execution directory](#2026-10-18---bind-fetch-resources-to-its-execution-directory) — I300.
- [Preserve the winning Git task's recursion policy](#2026-10-18---preserve-the-winning-git-tasks-recursion-policy) — I300.
- [Git config write calls do not define declaration order](#2026-10-16---git-config-write-calls-do-not-define-declaration-order) — I300.
- [Git hooks are not limited to executable files](#2026-10-14---git-hooks-are-not-limited-to-executable-files) — I300.
- [Async decision receipts are not authorization](#2026-10-14---async-decision-receipts-are-not-authorization) — I300.

| # | Area | Lesson | Added |
|---|------|--------|-------|
| 1 | Terminal | Cooked mode Ctrl+C 需要 `exit_token` 模式 | I005 |
| 2 | Terminal | Raw mode 手动处理 ANSI 转义序列是错误路径 | I003 |
| 3 | Testing | 环境变量测试必须用 Mutex 防止并行干扰 | I004 |
| 4 | macOS | `/tmp` 是 `/private/tmp` 的符号链接 | I004 |
| 5 | Architecture | Mock LLM 是测试基础设施，应尽早实现 | I005 |
| 6 | Delegation | 子代理适合独立模块，复杂集成需主代理协调 | I003-I005 |
| 7 | Security | `setrlimit` 需要 unsafe，必须有文档说明 | I004 |
| 8 | TUI | UTF-8 字符边界问题需要字符索引而非字节索引 | I008 |
| 9 | TUI | EventStream 需要定期重绘间隔防止界面冻结 | I008 |
| 10 | SQLite | 多 crate 共享 SQLite 需要统一 rusqlite 版本 | I008 |
| 11 | Process | "单测全过 + 勾选验收" ≠ 完成；需端到端运行时证据 | I008 |
| 12 | Storage | 自包含 SQLite 需要 ADR 明确例外与运行时边界 | I008 |
| 13 | Testing | 自定义存储目录必须隔离派生索引文件 | I008 |
| 14 | Process | 并行委派时 `git stash` 会吞掉兄弟任务的未提交改动 | R0 |
| 22 | Git | Agent 提交的 commit 必须带 `[model:<model-id>]` 后缀 (AGENTS.md Git Rule 2); 缺失是 governance drift | I041 |
| 15 | Delegation | 并行委派代理会"顺手"实现兄弟任务范围，需用 marker 协议隔离 | I009 |
| 16 | Planning | `task()` 调用必须二选一：`category` 或 `subagent_type`，不可同时给 | I009 |
| 17 | TUI | visual-engineering 任务在 R0 级别并行委派下 30 分钟不够（结构+消费两个 scope） | I009 |
| 18 | Governance | 更新 skill 后必须重新跑 governance validator 并修复 conformant 漂移 | I013 |
| 19 | Evolution | 持久化任何"用户输入上下文"前必须 byte-cap，dedup 必须含内容指纹 | I008/I015 |
| 20 | Evolution | `Signal.context` 字段语义 = signal 周围短窗口,不是整条 user message; 7470ac5 是 defense layer,真治根在 I021 | I008/I021 |
| 21 | Process | 不要擅自更改已经与用户确认的设计决策 | I023 |
| 22 | Code Quality | 库 crate 必须用 thiserror 而非 anyhow；clippy -D warnings 必须通过 | I023 |
| 23 | Code Style | Rust 2024 let-chains (`if let X && let Y`) 替代嵌套 if-let 金字塔 | I023 |
| 24 | TUI | 流内容应按完整 block 渲染（积累 buffer → finalize 时一次性输出），不要逐行分割 | I023 |
| 25 | Safety | 外部 C/Native 依赖的 panic 必须 `catch_unwind` 捕获 + 降级，不能静默崩溃 | TUI-006/CODE-001 |
| 26 | Governance | Partial 状态不能成为静默扩展已发布迭代基线的理由 | I033 |
| 27 | Safety | 工具装饰器必须透传安全与来源元数据，权限判断不能退化为名称推断 | I034 |
| 28 | Process | 并行审计是 closeout 前的必要闸门；自我比较 bug 能穿透单元测试 | I043/I044 |
| 29 | Config | 机密字段必须显示层屏蔽，不得在持久化层 skip_serializing；否则用户写进文件的 key 会被静默擦除 | I045 |
| 30 | Session | 生命周期操作必须从全新启动路径追溯——Model switch 需要 ensure_persisted() 处理首轮无 session 的边界情况 | I045 |
| 31 | Build | `ring` + `cargo-xwin` Windows ARM64 交叉编译失败, musl 替代方案 | I046 |
| 32 | Governance | 共享数据集变更后必须重新验证, closeout 证据必须反映最终提交状态 | I046 |
| 33 | Agent | Agent 收到新需求时不应立即中断当前任务, 通过 todo 工具捕获并规划执行节奏 | I045 |
| 34 | Config | 静态目录数据必须对照上游实况核验；"格式看起来合理"的条目 ID 不是证据 | 2026-07-03 |
| 35 | Testing | 触及 `Config::save()`/`$HOME` 的测试必须从第一次编写起就重定向 HOME，且必须用跨模块共享的单一 Mutex，不能各模块各建私有锁 | 2026-07-03 |
| 36 | Config | `Config::load()` 不应做"可执行性"校验；否则损坏的磁盘配置会挡住向导/`config set` 自我修复路径 | 2026-07-03 |
| 37 | Governance | ADR 冲突是 change-control gate，不是 Agent 永久拒绝用户产品需求的授权 | 2026-07-10 |
| 38 | Architecture | 单消费者 channel 拓扑不等于单数据流；必须审计排序域、生命周期权威和持久化写者 | I115 |
| 39 | Governance / Testing | 状态文档和同源 mock 不能证明产品闭环；失败必须由真实边界触发，运行时可见性必须来自真实状态 | I135-I139 corrective review |
| 40 | Terminal | 修饰键行为必须先启用终端键盘消歧协议，事件分支本身不能证明真实终端可达 | I142 |
| 41 | TUI | 静态 scrollback 必须按物理行显式折行，不能依赖终端隐式换行维护滚动区域 | I142 |
| 42 | TUI | 切换 Primary/Alternate Screen 所有权时，Logo 必须在目标 screen 建立后由同一 renderer 绘制 | I156/TUI-035 |
| 43 | TUI | Alternate Screen 必须显式捕获滚轮；背景样式和语义空行必须由最终 projection 测试，而不能只检查逻辑字段 | I156/TUI-035 |
| 44 | TUI | display-only 历史前缀必须与逻辑 Transcript 共享连续导航坐标，否则滚轮边界会跳变且无法返回前缀 | I156/TUI-035 |
| 45 | Terminal / TUI | 键盘模式属于具体 screen；active-turn 取消不得复用 idle 退出手势状态 | TUI-032/TUI-009 |
| 46 | Provider / Runtime | transport EOF 不是成功；已知协议终止值必须有独立 policy，不能冒充 unknown；每个消费者都必须投影明确 outcome | I168/RUNTIME-003 |
| 47 | Governance / Review | 共享 GitHub 账号下的独立评审必须显式声明自然人隔离，并区分人工 attestation 与机器可验证身份 | PR #177 / GOV-004 |
| 48 | Governance / Windows | 结构化子进程输出必须显式指定协议编码，不能继承 Windows locale | I183 / PR #184 |
| 49 | Governance / CI | 分支级 validator 本地复现必须显式绑定 PR base，不能依赖 `HEAD^` 回退 | I159 / PR #236 |
| 50 | Governance / Long Task | 人工验证不可用时建立 Issue 批量跟踪，不能让未验项冒充通过或空转阻塞实现队列 | I200 / VALIDATION-002 |
| 51 | TUI / Streaming | 最终 flush 必须消费源缓冲，不能把 transient preview 当作源文 | I256 / TEXT-001 |
| 52 | Desktop / Testing | 当前选项和键盘焦点要分离；测试不能固化首项默认焦点 | I277 |
| 53 | CI / Dependencies | 离线 all-feature 审计前须显式准备完整锁依赖，默认构建缓存不足 | I277 |
| 54 | Governance | 新 Issue owner 同步必须包含远端校验使用的状态矩阵 | #618 |
| 55 | Governance | 本地 claim 提交不是目标分支所有权，validator 通过不能证明授权 | TUI-062 / #628 |
| 56 | Evidence | 准入前 fixture 证据不能反过来依赖准入，须区分研究 parser 与已交付 adapter | I294 / #687 |
| 57 | Validation | 临时环境的全库 debug 产物可耗尽磁盘；本地降低调试信息，不修改源码或 CI | I294 |
| 58 | Testing / PTY | 交互 deadline 必须覆盖 PTY 读写与清理，逐阶段诊断不能证明超时根因 | I291 / #590 |
| 59 | Async tests | Candidate poll 可使取消就绪；在启动和成功出口重新检查控制信号 | I293 |
| 60 | Validation | 隔离 checkout 与 SDK 显式 target，续接后核验实际路径；工具链登记不等于可执行 | I293 |
| 61 | Network authority | Endpoint canonicalization must be tested against the actual HTTP URL representation, including mapped IPv6 | I293 / #713 |
| 62 | Async / Transport | timeout_at alone is not a deadline fence for immediately Ready inner futures | I293 |
| 63 | TLS fixtures | Callback observations are not physical connections; absent IP SNI is valid | I293 |
| 64 | TLS fixtures | Native platform verification includes certificate policy, not just roots | I293 / #715 |
| 65 | Resource tests | Process-wide counters need isolated workers and owned descendant cleanup | I293 / #716 |
| 66 | Native borrowing | Attribute value buffers need independent stable storage through native list deletion | I302 / #716 |
| 67 | Parser compatibility | Verify the exact helper replacement set before defining entity-decoding fixtures | I293 / Instant Answer |
| 71 | Config | Materializing connection defaults must preserve omitted protocol intent | I306 / #748 |
| 72 | Build | Independent worktrees need independent Cargo target directories | I306 / #748 |
| 73 | CI | Start the GNU embedding test with private descriptors | I418 / #1512 |

| 67 | Permissions | 一次性授权消费也必须非阻塞；外层异步超时无法抢占同步锁等待 | I300 |
| 68 | Agent execution | 工具可用性以实际调用结果为准，不把列表呈现差异当作不可用证据 | I300 |
| 69 | Permissions | Git checkout 的目标树也能生成 hook 和重载配置；审批必须覆盖执行中变化 | I300 |
| 70 | Permissions | 仓库重新发现前先验证已绑定目录身份及指针，读取后拒绝不能守住读取边界 | I300 |

## Lessons

## 2026-10-14 - Async decision receipts are not authorization

- Trigger: `request_user_input_async` returned an `accepted` receipt while a new Pull metadata decision was still unanswered.
- Symptom: The receipt was briefly mistaken for maintainer approval.
- Root cause: Submission/transport status was treated as the user's decision value.
- Fix: Reverted the provisional capability change; only an explicit answer message can activate a new contract.
- Prevention: Keep proposed ADR status and compiler rejection tests until the actual decision is present.
- Promoted to rule/check: `proposed_pull_metadata_capability_remains_rejected` in `crates/talos-permission/src/grant.rs` and the handoff decision record.

## 2026-10-13 - Validate Bound Repository Locations Before Rediscovery

- Trigger: Independent review of I300 Pull evidence and prepared Git revalidation.
- Symptom: Rediscovery could read a newly redirected repository before rejecting its changed snapshot.
- Root cause: Comparing discovered content after reads does not preserve the previously admitted read boundary; location pointers alone also miss whole-directory replacement.
- Fix: Retain workdir/gitdir/common identities and validate them and location pointers before rediscovery; reject mapped evidence parents before reading leaves.
- Prevention: Test both commondir redirection and ordinary .git replacement, including absent evidence leaf creation. Do not describe path checks as race-free confinement.
- Promoted to rule/check: `sender_location_redirection_refuses_before_repository_rediscovery` and `pull_evidence_refuses_reflog_escape_oversize_and_missing_leaf_creation`.

## 2026-09-29 - Intake Owner Registration Includes The Remote Matrix

- Trigger: #618 intake proposal passed local governance checks but failed remote reconciliation.
- Symptom: The issue owner and Board existed, but the open-Issue matrix omitted #618.
- Root cause: Local structural validation does not check the live Issue-to-matrix inventory.
- Fix: Add the same Intake / Unclaimed child owner to the matrix and synchronize the Issue.
- Prevention: Include the latest ISSUE-DOC-CODE-STATUS matrix in the closure ledger when registering an Issue owner; run remote reconciliation before submission when credentials are available.
- Promoted to rule/check: Existing scripts/validate_remote_issue_owners.py; no new policy.

## 2026-09-18 - Optional Dependencies Need Explicit Offline Preparation

- Trigger: I277 macOS CI 的 workspace preflight 全绿，后续依赖审计缺少 accesskit 0.24.1。
- Symptom: `cargo metadata --all-features --offline` 尝试下载并失败，后续 Desktop 步骤被跳过。
- Root cause: 默认 workspace 不启用 Desktop，因此构建缓存不能满足全 feature、全 target 元数据消费。
- Fix: 离线审计前单独运行带超时的 `cargo fetch --locked`，保留审计自身的离线契约。
- Prevention: 分开声明依赖准备与离线验证；不把缓存命中视为前置能力，也不通过去掉 offline 隐藏缺口。
- Promoted to rule/check: `.github/workflows/ci.yml` 的 locked dependency fetch 前置步骤。

## 2026-09-18 - Selected Value Is Not Keyboard Focus

- Trigger: I277 人工验收发现中文界面打开语言菜单仍高亮 English。
- Symptom: 切换成功，但每次重新打开菜单都像选中了英文。
- Root cause: 打开动作固定聚焦首项，底色只表示焦点；自动化也断言首项，固化了错误行为。
- Fix: 打开时聚焦当前 locale；选中底色与焦点边框分别渲染。
- Prevention: 从当前值及切换后重新打开两个路径检查交互，不把实现默认值当作验收依据。
- Promoted to rule/check: Desktop native capture 的 settings 场景按当前 locale 断言初始及重开焦点。

## 2026-09-10 - Stream finalization must not consume display previews

- Trigger: I256 added cross-chunk and final-partial-line characterization during classifier extraction.
- Symptom: a pending table candidate could replace the final source line with `rendering table...`.
- Root cause: finalization rendered the preview field, which can contain either source or a progress label.
- Fix: feed the actual source buffer through classification before flushing, then clear the preview.
- Prevention: test every UTF-8 split, final partial lines across held block kinds and CRLF boundaries;
  terminal evidence must distinguish transient preview output from final history.
- Promoted to rule/check: `crates/talos-tui/src/app_stream.rs` `i256_tests`.

## 2026-08-14 - Branch-level governance validation must bind the PR base

- Trigger: PR #236 exact-head CI reran the collaboration validator after a local release preflight
  had been reported green.
- Symptom: local validation passed, while both macOS and Windows CI rejected a changed active Epic
  owner without a Collaboration Claim and stopped before Cargo validation.
- Root cause: the local invocation had no `GITHUB_BASE_REF` or `COLLABORATION_VALIDATION_BASE`, so
  the validator's fallback compared only `HEAD^`; the active Epic edit lived in the final commit,
  but the broader failure mode is that any earlier branch commit can be omitted by this fallback.
- Fix: add explicit Unclaimed Epic-parent claim metadata and rerun the validator with
  `COLLABORATION_VALIDATION_BASE=origin/main` before the full release preflight.
- Prevention: PR validation evidence must use the target branch merge-base explicitly; a plain
  local validator run is only a last-commit check unless HEAD equals the target branch.
- Promoted to rule/check: existing `COLLABORATION_VALIDATION_BASE` validator input; I159 records the
  exact-base command as required evidence. A future validator-default improvement remains separate.

## 2026-08-10 - Structured subprocess output needs an explicit protocol encoding

- Trigger: PR #184 exact-head CI ran the new locked-Cargo-metadata validator on Windows.
- Symptom: all Windows Rust tests passed, but PowerShell governance validation failed while Python
  decoded Cargo's JSON output as CP1252 and rejected byte `0x81` before JSON parsing.
- Root cause: `subprocess.run(text=True)` inherited the host locale even though Cargo metadata is a
  UTF-8 JSON protocol.
- Fix: decode the captured `cargo metadata --locked` stdout/stderr explicitly as UTF-8.
- Prevention: every governance script that captures structured subprocess output must choose the
  producer's specified encoding; Unix success is not evidence for Windows locale behavior.
- Promoted to rule/check: `scripts/validate_sqlite_consumers.py` explicit UTF-8 decoding plus the
  Windows `Validate project governance` CI step.

## 2026-08-09 - Shared-account review needs explicit human attestation

- Trigger: PR #177's independent security reviewer used the repository's shared
  `@wjhuang88` account to approve a Codex-authored exact head.
- Symptom: the content review is independent under the current SOP, but GitHub
  account identity and native review state cannot mechanically prove that a
  distinct natural person performed it.
- Root cause: `AGENT-COLLABORATION.md` defines an independent
  maintainer/reviewer but does not specify evidence fields for shared-account
  operation.
- Fix: record exact SHA, reviewer/implementer natural-person separation,
  content-based method, verdict, findings and the shared-account caveat in the
  PR comment and owner `Authorization Evidence`.
- Prevention: never infer natural-person independence from a login or represent
  a top-level comment as GitHub `APPROVED`; require explicit attestation and keep
  validator claims limited to presence/consistency rather than identity proof.
- Promoted to rule/check: `GOV-004-shared-account-review-attestation.md` owns the
  SOP and validator follow-up.

## 2026-07-30 - Provider transport exhaustion is not completion

- Trigger: retained assistant text could be committed as successful after an unknown finish reason or a stream that closed without a terminal frame.
- Symptom: TUI/session tests could pass while `talos --print` preserved partial MaxTokens output without telling the user it was truncated.
- Root cause: provider adapters synthesized normal completion from transport exhaustion, and later projection work validated the shared conversation layer but not every product consumer.
- Fix: require explicit compatible-protocol terminal signals, preserve bounded non-transcript diagnostics, and test TUI plus print mode through deterministic rebuilt-binary fixtures.
- Prevention: every streaming adapter and consumer must distinguish known policy terminals from truly unknown values and cover normal completion, truncation, filtering/pause/refusal, unknown reason, EOF, decode/transport failure, and tool continuation. Headless tests must assert separate streams and merged-fd ordering; a shared projection test is not end-to-end evidence.
- Promoted to rule/check: I168/RUNTIME-003 Completion Commit `86262d02`, `scripts/verify_i168_provider_terminal.sh`, and `docs/reference/PROVIDER-TERMINAL-OUTCOMES.md`.

## 2026-07-27 - Display-only history prefixes need a shared navigation coordinate

- Trigger: maintainer wheel-tested the Alternate Screen Logo after mouse capture was enabled.
- Symptom: wheel behavior jumped while Logo rows were visible; after the Logo left the frame,
  transcript scrolling worked but could never reach the Logo again.
- Root cause: rendering composed a virtual Logo prefix with Transcript rows, but navigation
  addressed only logical Transcript anchors. The two visible row domains had no shared coordinate.
- Fix: keep one frame-history start coordinate across Logo and Transcript rows; resolve only the
  Transcript portion to logical anchors, leaving Logo rows display-only.
- Prevention: any display-only row prefix composed into a scrollable history viewport must have
  bidirectional boundary tests for partial visibility, exit, and re-entry.
- Promoted to rule/check: ADR-054 implementation note,
  `mouse_scroll_moves_continuously_across_logo_transcript_boundary`, and TUI-035 current evidence.

## 2026-07-27 - Alternate-screen interaction needs terminal-boundary tests

- Trigger: real-terminal screenshot and wheel testing after the I156 Logo-prefix correction.
- Symptom: user-message background stopped at the text, a leading assistant newline produced a
  prefix-only bullet row, and wheel input browsed composer history.
- Root cause: model tests checked stored background and logical lines but not projected full-row
  fill; Alternate Screen was entered without enabling mouse capture, so terminals could translate
  wheel gestures into Up/Down key events.
- Fix: project user padding/content with a bounded fill token, suppress non-user leading empty
  stream rows, and make mouse capture an exhaustive/retryable TerminalSession state whose wheel
  events move logical history.
- Prevention: test final projected width, prefix-only output, real event entry points, and terminal
  lifecycle transitions together for Alternate Screen interaction changes.

## 2026-07-27 - Screen ownership changes require target-screen startup evidence

- Trigger: I156 replaced the primary-screen renderer with an Alternate Screen full-frame renderer
  to prevent fixed-pane resize leakage.
- Symptom: The isolation defect disappeared, but the startup logo, pre-existing shell history,
  terminal-native conversation scrollback, selection, and search disappeared during interaction.
- Root cause: The splash was printed before `EnterAlternateScreen`, so the
  correct Logo bytes existed only on the screen that the application
  immediately hid. Renderer ownership tests did not cover the first visible
  frame.
- Fix: After a short primary-screen trial, the maintainer selected one
  Alternate Screen mode. Talos now enters Alternate Screen first and draws a
  single ratatui Logo model as a display-only history prefix; initial messages
  append below it and growing history scrolls it out without adding Logo facts
  to TranscriptStore.
- Prevention: Any Primary/Alternate Screen ownership change must test the
  first visible frame, Logo placement, screen restoration, and which state owns
  startup content. Printing before a screen switch is not display evidence.
- Promoted to rule/check: amended ADR-054,
  `alternate_screen_first_frame_renders_logo_without_transcript_pollution`,
  TUI-035 current checklist, and I156 real-terminal matrix.

## 2026-07-19 - Modified-key handlers require terminal-protocol activation

- Trigger: I142 automated tests passed, but the maintainer pressed Shift+Enter in Alacritty and
  Talos submitted the message.
- Symptom: The event handler correctly distinguished `KeyModifiers::SHIFT` in synthetic tests, but
  the real terminal delivered legacy Enter input without modifier information.
- Root cause: Talos first never requested progressive keyboard enhancement; the initial remediation
  then enabled only disambiguation, even though the protocol deliberately keeps Enter exceptional
  unless all-key escape reporting is enabled.
- Fix: Probe support, push disambiguation plus all-key and alternate-key reporting only on supported
  terminals, pop it exactly once during restore, and provide `Ctrl+J` as the portable fallback.
- Prevention: Any TUI feature that depends on modified printable/navigation keys must verify both
  protocol activation and a real supporting terminal, not only inject a synthetic `KeyEvent`.
- Promoted to rule/check: `inline_terminal::tests::keyboard_flags_disambiguate_modified_enter`,
  `app::app_tests::entry_point_shift_enter_inserts_newline_without_sending`, and I142 runtime gate.

## 2026-07-19 - Finalized scrollback must account for physical terminal rows

- Trigger: I142 runtime acceptance found that a correctly wrapped composer message lost its layout
  after submission into terminal history.
- Symptom: A long logical history line visually wrapped, but Talos inserted and scrolled it as one
  row; continuation alignment and scroll-region accounting were wrong.
- Root cause: Finalized history relied on the terminal's implicit auto-wrap while the inline
  viewport API tracks explicitly inserted physical rows.
- Fix: Wrap finalized styled lines by Unicode display-cell width before insertion, preserve segment
  styles/backgrounds, and indent continuation rows beneath the history prefix.
- Prevention: Inline/static terminal history renderers must convert logical lines to explicit
  physical rows at the terminal boundary and test ASCII, CJK, and exact-width cases.
- Promoted to rule/check: `history_user_message_wraps_to_terminal_width_with_continuation_indent`
  and `history_user_message_wrap_does_not_split_cjk_cells`.

## 2026-07-17 - Status-only closure and same-origin mocks do not prove delivery

- Trigger: Maintainer re-review of I135-I139 and SEC-001 after the program had been marked Complete.
- Symptom: A persistence test asserted a fabricated failure string without causing storage failure;
  `/plugins` claimed loaded-package behavior while only rendering a transition notice; the memory
  benchmark and production candidate shared assumptions and an incomplete artifact yet reported Go.
- Root cause: Closure evidence was derived from the implementation's own claims instead of crossing
  the real boundary: filesystem failure, explicit package loading into typed runtime state, and a
  frozen common corpus with predeclared disqualifiers.
- Fix: Inject a real filesystem failure and reconstruct durable state; add explicit local package
  loading and typed `/plugins` state; run five policies on one frozen corpus, check in byte-stable
  JSON, select No-Go on duplicate admission, and restore the production baseline.
- Prevention: A completion test must make the dependency fail, observe a real composition root,
  or compare independent policies on frozen evidence. A status flip or mock that directly returns
  the expected assertion text is not acceptance evidence.
- Promoted to rule/check: I135 real failure-injection regression, I136 checked-in package fixture,
  MEM-009 artifact equality test, and iteration workflow runtime-evidence gate.

### 38. 2026-07-11 - Single-consumer topology does not prove semantic single flow

- Trigger: ARCH-032 reported zero broadcast channels and no deviations, but the user later observed
  dropped content/turns around thinking and tool output.
- Symptom: Text deltas lived in a nested `StreamMessage` receiver while tool/status/reasoning used
  `UiOutput`; provider `TurnEnd` and session `TurnCompleted` both drove terminal behavior; CLI modes
  also persisted or reconstructed the same turn differently.
- Root cause: The audit counted producers/consumers but did not identify independent ordering
  domains, authoritative lifecycle ownership, or durable write ownership. A later FIFO event could
  close a receiver that still held earlier text even though every individual channel had one
  consumer.
- Fix: ADR-039/ARCH-033/I115 introduced ordered `TurnEvent` envelopes, flattened live content onto
  one `UiOutput` FIFO, made session completion authoritative, moved successful turn persistence to
  the actor, and converged CLI/RPC surfaces on the session protocol.
- Prevention: Architecture audits must prove (1) one ordering domain per causal stream, (2) one
  lifecycle authority, (3) one durable writer, and (4) replay/surface parity; channel counts alone
  are insufficient.
- Promoted to rule/check: ADR-039, ARCH-033 acceptance tests, and the semantic follow-up in
  `docs/reference/ARCHITECTURE.md`.

### 37. 2026-07-10 - ADR conflict routes to change control, not permanent product rejection

- Trigger: TUI-029 / GitHub #26 requested that already-visible thinking text enter static history.
  An external agent formally rejected the requirement because ADR-034 v3 kept display transient;
  the maintainer then explicitly stated that the feature should be implemented.
- Symptom: The owner doc changed from decision-required to Rejected and claimed there was no user
  evidence, even though the issue itself was a concrete user request. The implementation gate was
  correctly identified, but the product decision was overreached.
- Root cause: The agent conflated two different conclusions: "do not implement before revising the
  ADR" and "the maintainer does not want this feature." ADRs record current decisions and reversal
  triggers; they do not grant an executor authority to permanently reject a new maintainer-directed
  acceptance target.
- Fix: Preserve the original rejection as history, apply `CHANGE-CONTROL.md`, revise ADR-034 to v4,
  append a supersession note to completed TUI-020, and move TUI-029 to Ready for Implementation with
  explicit security, persistence, export, semver, test, and runtime gates.
- Prevention: When a requested feature conflicts with an ADR, stop production implementation and
  produce an impact/revision packet. Use Rejected only when the maintainer rejects the product
  outcome or the request violates an immutable hard constraint. Treat explicit maintainer direction
  as new evidence for the ADR's reversal trigger.
- Promoted to rule/check: `docs/sop/CHANGE-CONTROL.md`, ADR-034 v4, and TUI-029 activation gate.

### 36. 2026-07-03 - `Config::load()` 混淆了"可解析"和"可执行"两层校验

- Trigger: 修复 I085 Stage 2 gap-fix 引入的测试数据污染真实 `~/.talos/config.toml`
  后，用户运行 `talos` 命中 "invalid configuration: 'model' is required" 硬崩溃，
  质疑"没有 model 难道不该打开交互向导？"
- Symptom: 三个模式入口（TUI/print/RPC）在 `Config::load()` 之后都各自写好了
  `config.model.is_empty()` 的优雅处理（首次设置向导 / 友好提示），但只要磁盘上的
  `config.toml` 文件存在且 `model` 为空，这些逻辑永远无法触达——`Config::load()`
  内部无条件调用 `self.validate()?`，在返回给调用方之前就已经因为 model 为空而
  `Err`。文件不存在时才会走 `Config::default()` 跳过校验，因此该缺陷只在"文件
  存在但不完整"这一具体状态下才会现形。更严重的是，`talos config set` 修复命令
  本身也先调用 `Config::load()`，所以用户一旦落入这个状态，连命令行都无法自救，
  只能手动改文件或删除它。
- Root cause: 把"这段 TOML 能否解析成 Config 结构体"（`load()` 的职责）和"这份
  配置能否被用来跑一次真实会话"（`validate()` 的职责）合并成了一个不可分割的
  调用链，而调用方的分级处理逻辑假设了前者一定成功。
- Fix: `Config::load()` 不再调用 `self.validate()`；三个模式入口既有的
  `needs_model_setup`/`needs_api_key` 检查保持不变、开始生效；`talos config set`
  在应用编辑后仍显式调用 `.validate()` 作为保存前的把关点。
- Prevention: 任何"加载/解析"函数如果被多个调用方在校验失败后要做不同的降级
  处理，就不能在内部预先做硬性校验——校验应该留给真正需要"完整可用"保证的那个
  调用点（这里是保存前）。新增了两个回归测试锁定这一行为边界。
- Promoted to rule/check: `crates/talos-config/src/tests.rs`
  (`test_load_existing_file_with_empty_model_succeeds`,
  `test_load_then_set_model_recovers_from_empty_model_on_disk`).

### 35. 2026-07-03 - HOME 隔离测试需要跨模块共享同一把锁，而不是各建私有锁

- Trigger: 为 I085 Stage 2 `/connect` 新增的 `handle_connect_with_credential_*`
  测试调用了会执行 `Config::save()` 的生产函数；最初没有做任何 HOME 隔离，直接
  把测试固件数据写进了开发机真实的 `~/.talos/config.toml`，覆盖掉了用户的真实
  配置（含一个看起来有效的真实 API key）。
- Symptom: 补上"重定向 HOME 到临时目录 + 本模块私有 `Mutex`"的隔离方案后，单独
  跑该测试文件没问题，但跑整个 `talos-cli` 二进制的完整测试集时，`init_wizard.rs`
  里另一组同样会重定向 `HOME` 的既有测试开始随机失败，报的是 `PoisonError` 或
  "config.model 不该为空"这类看似无关的断言失败。
  该 crate 早已有 lesson #3（"环境变量测试必须用 Mutex 防止并行干扰"），但这次
  的坑不是"忘了加锁"，而是"两处各自都加了锁，却是两把不同的锁"。
- Root cause: `HOME` 是进程级全局状态，`cargo test` 默认在同一进程的多个线程里
  并行跑测试。`init_wizard.rs` 的既有 `ENV_MUTEX` 和新增 `mode_runners.rs` 的
  `HOME_MUTEX` 是两个完全独立的 `static Mutex` 实例——各自内部确实互斥，但两把
  锁之间毫无关联，因此一个模块的测试线程可以在另一个模块的测试线程"以为自己
  独占 HOME"期间把 `HOME` 改到别的临时目录，造成读写目标错位。
- Fix: 新增 `crates/talos-cli/src/test_support.rs`，导出唯一一个
  `pub(crate) static HOME_ENV_MUTEX`；`init_wizard.rs` 和 `mode_runners.rs`
  的所有 HOME 重定向测试改为锁这一把共享实例。
- Prevention: 任何测试如果要修改进程级全局状态（环境变量、当前目录等），必须
  在整个二进制（而不是模块）范围内使用同一把锁；引入新的 HOME/env 变更测试前，
  先搜索 crate 内是否已有类似锁，复用而不是新建。
- Promoted to rule/check: `crates/talos-cli/src/test_support.rs` (doc comment
  states the shared-mutex requirement explicitly for future test authors).

### 27. 2026-06-19 - 工具装饰器必须透传安全与来源元数据

- Trigger: I034 将 MCP 工具接入所有会话模式时审计现有审批包装器。
- Symptom: 包装后的 MCP 工具丢失 `ToolProvenance`，且包装器按工具名推断权限；print
  模式还把未包装的写型 MCP 工具交给只记录 `Ask`、不执行交互批准的 Agent 路径。
- Root cause: `AgentTool` 装饰器只代理了执行和 schema，没有完整代理 `nature()`、
  `provenance()`、`summary_fields()` 等策略元数据；权限层把名称启发式当成类型事实。
- Fix: 两类审批包装器统一按 `evaluate_with_nature(...)` 判定并透传 provenance/summary；
  所有 MCP 工具先经过对应模式的包装器，headless `Ask` 明确拒绝。
- Prevention: 新增或修改任何 `AgentTool` 装饰器时，测试必须覆盖执行、`ToolNature`、
  `ToolProvenance`、summary 字段和 headless `Ask` 行为；不得只测试方法转发。
- Promoted to rule/check: `crates/talos-cli/src/registry.rs` wrapper tests.

### 26. 2026-06-19 - Partial 状态不能成为静默扩展已发布迭代基线的理由

- Trigger: 用户要求继续开发时，准备把 I033 从 Level 0 Skill 接入直接扩展到 Level 1/2
  执行；重新加载治理 Skill 后复查已发布迭代基线。
- Symptom: I033 的所有已发布 Story 和验收均已完成，却因 Level 1/2 产品能力仍未实现而
  标记 Partial，导致后续工作看起来可以继续写入同一迭代。
- Root cause: 需求父目标、迭代 MVP 和后续产品扩展没有分开；状态描述把“产品还有后续”
  错当成“本迭代范围未完成”。
- Fix: 保留 I033 的 Level 0/gate 基线并转 Review；Level 1/2 使用独立需求和迭代；补齐
  AGENTS、START-ITERATION、CHANGE-CONTROL、DOC-CHECK 和迭代模板中的基线规则。
- Prevention: 迭代状态只评价已发布基线。相同子系统但不同可观察结果或验收目标必须使用
  新迭代 ID；开始新工作前盘点并处置所有非终态迭代。
- Promoted to rule/check: `AGENTS.md`; `docs/sop/START-ITERATION.md`;
  `docs/sop/CHANGE-CONTROL.md`; `docs/sop/DOC-CHECK.md`; `docs/iterations/TEMPLATE.md`.

### 21. 2026-06-10 - 不要擅自更改已经与用户确认的设计决策

- Trigger: 用户指出"贴底启动时 logo 块没了"，我擅自把已确认的 `println!` + `print_banner()` 方案改成 `pending_scrollback` 方案，又改回 `println!` + `print_splash_scrollback()`，反复多次。
- Symptom: 用户多次纠正"不要自说自话的就改掉已经做好决策的东西"。
- Root cause: 发现问题时，没有先确认方案方向是否应该变更，而是自作主张换了一个与 TUI-005 需求文档设计相矛盾的实现路径。TUI-005 明确要求 Phase 1 在 raw mode 之前用 crossterm ANSI 输出 splash，`pending_scrollback` + `insert_history` 方案与此冲突。
- Fix: 恢复 `println!` + `print_splash_scrollback()` 方案，贴底看不到 logo 的问题留给 TUI-005 实施（Phase 3 viewport 内 splash status 保证内容可见）。
- Prevention: 遇到已确认方案的问题时，先向用户说明问题和可选方案，等待用户确认后再改。不要自作主张推翻已确认的架构决策。需求文档（如 TUI-005）中的设计约束优先于临时修复。

### 22. 2026-06-11 - 库 crate 必须用 thiserror 而非 anyhow

- Trigger: `cargo clippy --workspace -- -D warnings` 在 CI 中失败。
- Symptom: `talos-evolution` 使用 `anyhow` 作为错误类型，违反了 AGENTS.md 的 "Use `thiserror` for library crates, `anyhow` for binary crates only" 规则。
- Root cause: I021 在 `talos-evolution` 中引入 `anyhow` 时没有遵守已有的错误处理策略。
- Fix: 将 `talos-evolution` 从 `anyhow` 迁移到 `thiserror`：定义 `EvolutionError` 枚举（`Io` + `Store` 变体），创建 `EvolutionResult<T>` 类型别名，移除 `Cargo.toml` 中的 `anyhow` 依赖。
- Prevention: 引入新依赖前检查 AGENTS.md 的 crate 约束。CI `clippy -D warnings` 会阻止违规。

### 23. 2026-06-11 - Rust 2024 let-chains 替代嵌套 if-let

- Trigger: Clippy 和代码审查发现多层嵌套 `if let` / `if condition` 金字塔。
- Symptom: 代码缩进到 5-6 层深，如 `session.rs` 的旧消息格式解析。
- Root cause: 使用 Rust 2021 风格的嵌套 guard，没有利用 edition 2024 的 `let-chains` 特性。
- Fix: 将 `if let X { if let Y { ... } }` 模式统一替换为 `if let X && let Y { ... }`。跨多个 crate 应用：`talos-config`、`talos-agent`、`talos-session`、`talos-sandbox`、`talos-provider`、`talos-rpc`、`talos-cli`。
- Prevention: 使用 edition 2024 时优先使用 let-chains 减少嵌套。CI clippy 会标记不必要的复杂度。

### 24. 2026-06-11 - TUI 流内容应按完整 block 渲染

- Trigger: 我最初实现的 `consume_stream_chunk` 逐行分割流内容并逐行推入 scrollback，导致多行消息行间间距不一致。
- Symptom: 用户消息中如果包含换行，每行单独处理会导致 padding、背景色、行间距不一致。
- Root cause: 流式内容到达时逐 `\n` 分割并逐行 flush，无法对整个消息块做统一的渲染处理（如上下 padding、背景色）。
- Fix: 外部修改重构为 block-based 渲染：`consume_stream_chunk` 只积累 buffer，`finalize_active_stream` 一次性用 `render_stream_block_lines` 渲染整个 block，统一添加 top/bottom padding 和背景色。
- Prevention: 对于需要统一格式化（padding、背景色、分组）的内容，积累后批量渲染优于逐条流式渲染。预览组件仍然实时显示 streaming 内容（最多 6 行），但 scrollback 应在 block 完成后一次性写入。

### 18. 2026-06-05 - 更新 skill 后必须重新跑 governance validator

- Trigger: 用户提示 skill 已更新并要求重新载入、纠偏。
- Symptom: 项目刚提交治理/迭代更新后，重新加载 `agent-project-governance` skill 并运行 validator，发现 `docs/sop/EVOLUTION-FEEDBACK.md` 缺失、AGENTS 未路由 lesson feedback、Git Rules 对 `[model:...]` 的要求不符合新版措辞。
- Root cause: 上一轮治理更新前使用了旧版 skill 认知，没有在最终完成声明前运行新版 governance validator，也没有同步 manifest 中 conformant capability 的必需文件。
- Fix: 新增 `docs/sop/EVOLUTION-FEEDBACK.md`，更新 AGENTS 路由和 Git Rules，刷新 manifest 状态，并登记 backlog compaction 债务。
- Prevention: 用户提示 skill 更新、治理规则更新、或任何 governance artifact 变更后，必须重新读取 skill 并运行 `validate_project_governance.sh`，通过后才能声称治理闭环完成。
- Promoted to rule/check: `docs/sop/EVOLUTION-FEEDBACK.md`; governance validator; AGENTS.md Session End Checklist.

### 1. Cooked mode Ctrl+C 需要 `exit_token` 模式 (I005)

**Symptom**: 交互式模式下双击 Ctrl+C 后进程不退出，需要再按任意键。

**Cause**: `std::process::exit(0)` 暴力退出跳过了 tokio runtime 清理和 Drop trait。而 `return Ok(())` 后 `lines.next_line()` 仍阻塞在 stdin 读取上。

**Remedy**: 使用 `CancellationToken` 作为退出信号，在 `tokio::select!` 中用 `biased` 确保退出信号优先触发，循环退出后正常清理。

**Prevention**: 交互式 CLI 的退出逻辑必须考虑所有异步任务的清理顺序，不能依赖暴力退出。

---

### 2. Raw mode 手动处理 ANSI 转义序列是错误路径 (I003)

**Symptom**: 尝试用 raw mode + 手动 ANSI 转义序列实现交互模式，遇到光标位置、行编辑、历史记录等大量问题。

**Cause**: Raw mode 禁用了终端的行编辑功能，需要手动实现所有交互逻辑（光标移动、删除、历史等），复杂度远超预期。

**Remedy**: 使用 cooked mode（默认模式），让终端处理行编辑，只捕获 Ctrl+C 信号。后续 TUI 模式再用 raw mode + ratatui。

**Prevention**: 不要过早优化。先用最简单的方案（cooked mode），验证核心功能，再考虑高级交互。

---

### 3. 环境变量测试必须用 Mutex 防止并行干扰 (I004)

**Symptom**: `test_env_sanitization_removes_dangerous_vars` 测试偶尔失败，断言 `env::var("LD_PRELOAD").is_ok()` 不成立。

**Cause**: Rust 测试默认并行执行，多个测试同时修改环境变量导致竞态条件。

**Remedy**: 使用 `std::sync::Mutex` 保护环境变量修改，确保测试串行执行。

**2026-11-11 follow-up (TUI-PERF-001 validation)**: Persisted-credential removal
must be checked through loaded provider fields and the credentials file, not
`api_key().is_err()`: resolution intentionally includes host environment fallback.
An unlocked reader can observe another test's temporary key even when writers
use a mutex. `store_unset_builtin_provider_clears_credentials` now checks the
persisted boundary directly; removing the last key removes the file. Exact test
filters must use the fully qualified test name and show one executed test.


**Prevention**: 任何修改全局状态（环境变量、文件系统、网络端口）的测试都必须用锁保护。

---

### 4. macOS `/tmp` 是 `/private/tmp` 的符号链接 (I004)

**Symptom**: Seatbelt sandbox 配置中允许写入 `/tmp`，但实际写入失败。

**Cause**: macOS 的 `/tmp` 是指向 `/private/tmp` 的符号链接，Seatbelt 路径匹配不解析符号链接。

**Remedy**: 在生成 sandbox 配置时，使用 `std::fs::canonicalize()` 解析所有路径。

**Prevention**: macOS 路径处理必须考虑符号链接，尤其是 `/tmp`、`/var`、`/etc` 等系统目录。

**I306 / CI3448 follow-up (2026-10-26)**: A Responses image HTTP fixture bypassed the CLI grant
path and stored a lexical temp path, so the unchanged TOCTOU guard correctly omitted the image on
macOS. Canonicalize fixture paths before creating durable Image parts. The HTTP regression now
starts from a Unix file alias on Linux too; removing canonicalization reproduces the failure.
Keep path-drift/digest guards and image-presence/no-path-leak assertions intact. Promoted to check:
`mock_http_accepts_adr051_multimodal_continuation_without_path_leak`.

---

### 5. Mock LLM 是测试基础设施，应尽早实现 (I005)

**Symptom**: I002-I004 的测试依赖真实 API 调用或简单的 mock，无法覆盖复杂场景（长对话、工具调用链、错误恢复）。

**Cause**: 没有统一的 Mock LLM 基础设施，每个测试自己实现简单的 mock，导致测试不完整。

**Remedy**: I005-S1 实现完整的 `MockProvider`，支持预设响应序列、工具调用、错误模拟、流式输出。

**Prevention**: 测试基础设施（mock、fixture、helper）应在项目早期实现，作为后续迭代的 foundation。

---

### 6. 子代理适合独立模块，复杂集成需主代理协调 (I003-I005)

**Symptom**: 子代理实现独立 crate（如 `talos-permission`、`talos-sandbox`）效果好，但集成到 `talos-agent` 时出现接口不匹配、依赖冲突等问题。

**Cause**: 子代理只看到局部上下文，无法预见集成时的约束（如 trait 签名、错误类型、生命周期）。

**Remedy**: 独立模块（新 crate、独立功能）委派给子代理，集成工作（修改现有代码、跨 crate 协调）由主代理完成。

**Prevention**: 委派任务时明确边界：子代理负责 "what"（实现功能），主代理负责 "how"（集成方式）。

---

### 7. `setrlimit` 需要 unsafe，必须有文档说明 (I004)

**Symptom**: `ProcessHardening::apply()` 调用 `libc::setrlimit()` 需要 `unsafe` 块，clippy 警告。

**Cause**: `setrlimit` 是 C 库函数，Rust 无法验证其安全性（可能影响进程资源限制）。

**Remedy**: 使用 `unsafe` 块包裹调用，并添加详细注释说明为什么这是安全的（参数验证、错误处理）。

**Prevention**: 任何 `unsafe` 代码必须有：(1) 注释说明安全性保证，(2) 参数验证，(3) 错误处理。考虑是否可以用 safe wrapper crate（如 `rlimit`）。

**Resolution**: Resolved 2026-06-01 by ADR-007 (`docs/decisions/007-process-hardening-unsafe.md`). The four production `unsafe` sites in `crates/talos-sandbox/src/hardening.rs` now carry `// See docs/decisions/007-…` annotations next to each `// SAFETY:` comment, and the module `# Safety` section links the ADR. Closes the compliance gap recorded by this lesson.

---

### 8. UTF-8 字符边界问题需要字符索引而非字节索引 (I008)

**Symptom**: TUI 输入中文字符时崩溃，错误信息 `end byte index 1 is not a char boundary; it is inside '你' (bytes 0..3)`。

**Cause**: `String::insert()` 和 `String::remove()` 使用字节索引，但 `cursor_pos` 是字符索引。中文字符占 3 字节，字节索引 1 不是字符边界。

**Remedy**: 使用 `char_indices()` 将字符索引转换为字节索引后再操作字符串。输入缓冲区长度使用 `chars().count()` 而非 `len()`。

**Prevention**: 处理可能包含多字节字符的字符串时，始终使用字符索引而非字节索引。

---

### 9. EventStream 需要定期重绘间隔防止界面冻结 (I008)

**Symptom**: TUI 第二次输入后屏幕不再更新，界面冻结。

**Cause**: `tokio::select!` 中 `EventStream::next()` 在无事件时阻塞，导致整个循环无法继续，界面无法重绘。

**Remedy**: 添加 `render_interval.tick()` 作为 select 分支，每 50ms 强制触发一次重绘。

**Prevention**: TUI 事件循环必须有定期重绘机制，不能完全依赖事件驱动。

---

### 10. SQLite 多 crate 共享需要统一 rusqlite 版本 (I008)

**Symptom**: 编译错误 `package 'libsqlite3-sys' links to the native library 'sqlite3', but it conflicts with a previous package`。

**Cause**: `talos-session` 使用 `rusqlite 0.37`，`talos-evolution` 使用 `rusqlite 0.31`，导致两个版本的 `libsqlite3-sys` 链接冲突。

**Remedy**: 统一所有 crate 的 `rusqlite` 版本为 `0.37`。

**Prevention**: 多个 crate 使用同一个原生库时，必须在 workspace 级别统一版本。

---

### 11. "单测全过 + 勾选验收" ≠ 完成；需端到端运行时证据 (I008)

**Symptom**: I008 自进化引擎被标记 COMPLETE（7/7 故事打勾，467 测试通过），但事后审计发现该能力在真实二进制中是 no-op：`TurnObserver`/`BehaviorAdapter` 从未在真实 turn loop 中被调用，TUI `render()` 收到 `evolution_panel` 却从不绘制，`--learned` 因无写入永远为空。

**Cause**: 验收门只有 `cargo test --workspace`。单元测试隔离测试库代码，覆盖不到"库是否被接进运行路径"。`never used` / `never constructed` 警告正是这种脱节的信号，却被忽略。

**Remedy**: 将 I008 状态降级为 REVIEW，登记残留工作 R1-R4，并在 `docs/sop/ITERATION-WORKFLOW.md` 增加强制的"端到端运行时验收门"(§3a)，新建 `docs/sop/DOC-CHECK.md` 防止文档状态漂移。

**Prevention**: 任何改变可观察行为的故事，必须有"通过真实二进制驱动该功能并断言用户可见结果"的证据(测试或手动记录)才能标记 Done。功能核心类型上的 `never used` 警告 = 验收失败。

---

### 12. 自包含 SQLite 需要 ADR 明确例外与运行时边界 (I008)

**Symptom**: 诊断发现 `talos-session` 和 `talos-evolution` 使用 `rusqlite/bundled`。技术上它能把 SQLite 编进二进制、避免依赖系统 SQLite，但 AGENTS.md 的 "No C/C++ bindings" 字面约束没有说明这个例外。

**Cause**: ADR-002 说明了为什么引入 SQLite，但没有说明 `rusqlite/bundled` 与硬约束 #1 的关系，也没有区分 "SQLite 自包含" 和 "完全静态二进制"。

**Remedy**: 新增 ADR-008，明确 `rusqlite/bundled` 是仅限本地存储的例外：SQLite 静态链接进 Talos，运行时不需要系统 SQLite；但最终二进制仍可能链接平台系统库。同步更新 AGENTS.md、README 和架构文档。

**Prevention**: 任何引入原生库、FFI 或 bundled C 源码的依赖，都必须在合并前有 ADR 说明范围、运行时依赖边界、替代方案和回退触发条件。

---

### 13. 自定义存储目录必须隔离派生索引文件 (I008)

**Symptom**: `cargo test --workspace` 中 `session_manager_list_recent_empty_index` 失败。测试创建了临时 `SessionManager::with_dir(...)`，但 `list_recent()` 仍读取真实 `$HOME/.talos/sessions/index.db`。

**Cause**: `SessionManager` 的 JSONL 目录支持注入，但 `get_or_create_index()` 硬编码 `$HOME/.talos/sessions/index.db`，导致测试和自定义运行目录没有完全隔离。

**Remedy**: SQLite session index 改为 `self.sessions_dir.join("index.db")`。默认运行路径不变，自定义目录和测试目录获得独立 index。

**Prevention**: 任何可注入的 storage root 都必须约束所有派生文件（索引、锁文件、缓存、临时文件），不能只约束主数据文件。

---

### 14. 并行委派时 `git stash` 会吞掉兄弟任务的未提交改动 (R0)

**Symptom**: R0 同时启动了 6 个并行委派实现 #ARCH-S1…#ARCH-S7。#ARCH-S4 的代理为 "验证编译错误是否为预先存在" 跑了 `git stash` / `git stash pop` 来回切两次。stash 收走了同时段另一个代理 (#ARCH-S1) 的未提交注释改动，pop 之后那些改动没回来，事后 `git status` 才发现 #ARCH-S1 整个丢失，必须人工重做一遍。

**Cause**: 并行委派下，工作树是多个代理共享的"并发写"区域。`git stash` 会把全部 untracked/modified 改动打包——包括兄弟代理尚未 commit 的工作。`stash pop` 假设 stash 当时的工作树是干净的，但并行场景下不是。

**Remedy**: R0 的 #ARCH-S1 注释工作最终由主代理手工重做 (4 处 `// SAFETY:` + 模块 # Safety 段 + `EVOLUTION.md` Lesson #7 解决标记)。事后在 `docs/iterations/R0-remediation-gate.md` 的 Execution Results 段落记录全过程，并在本表新增 Lesson #14。

**Prevention**:
1. 委派给子代理的 prompt 必须显式禁止 `git stash` / `git reset --hard` / `git checkout --` 等会改动工作树的命令——验证预先存在性应用 `git diff HEAD` / `git show HEAD:<file>`，而不是污染工作树。
2. 多个并行委派之间，每个代理的改动应**先 commit 再开始下一个委托**，让工作树不被多个 WIP 同时占据。
3. 主代理在并行委派结束、收齐结果后，应跑 `git status --short` + `git diff --stat` 校验每个故事的关键文件是否仍在；如果某故事的关键文件 (如 `hardening.rs`) 缺失，要么要求该代理重做，要么主代理自己补。

---

### 15. 并行委派代理会"顺手"实现兄弟任务范围，需用 marker 协议隔离 (I009)

**Symptom**: I009 的 Wave 2 同时启动了 S3 (MCP client)、S4 (MCP server)、S5 (JSON-RPC) 三个并行 deep 任务。S3 代理本应只交付 client 范围，却额外在 `main.rs` 里写好了 MCP server 的 dispatch 路径；S5 代理则在 JSON-RPC server 里预留了 MCP server 的处理钩子。结果三个文件交叠，最终必须用 `// I009-S{n} begin/end` 标记 + 手工剥离 + 多个 Python 脚本（`/tmp/i009-split/` 下的 `build_s3_config.py`、`fix_s3_main_v3.py` 等）来拆分 commit。

**Cause**: 委派 prompt 里只写了"实现 S3 范围"，但代理看到的是整个仓库状态，会从"系统完整可工作"的视角出发去补全关联代码。缺少机器可校验的边界标记时，代理无法判断哪些代码属于"兄弟任务"。

**Remedy**: 主代理最终手动重做拆分：
- 在每个 story 的 start 位置加 `// I009-S{N} begin` 标记；
- 用 `strip_markers.sh` 剥除不属于本 story 的 marker 块；
- 用 Python 脚本逐行分析 `main.rs` 块，按 marker 范围重新分文件；
- 逐个 commit 后跑 `cargo test --workspace` 验证范围。

**Prevention**:
1. **Marker 协议**：每个 story 必须有显式的 `// IXXX-S{N} begin/end` 标记，划定"本故事独占代码块"。Marker 之外区域即使逻辑上相关也不动。
2. **Plan-first pre-stage**：主代理应在并行委派之前，预先在主入口（`main.rs`、`Config`、dispatch 表）写入**空的** marker 块和 stub 实现，让代理只填 marker 内部；不在 marker 内的代码改动 = 越界。
3. **子代理 prompt 显式禁止**："不要修改本 marker 块以外的代码。如需跨 story 协作，把改动写到 TODO 注释，由主代理后续分配。"
4. **主代理验收时硬性规则**：收齐结果后 `git diff --stat` 比对 marker 范围，标记外的改动一律 revert。

---

### 16. `task()` 调用必须二选一：`category` 或 `subagent_type`，不可同时给 (I009)

**Symptom**: I009 plan agent 输出的 prompt 里写了 `task(subagent_type="general", category="ultrabrain", ...)` 这种"同时给两个"的形态。第一次 `task()` 调度就失败、plan 内容丢失，必须重跑。

**Cause**: Sisyphus-Junior 的 `task()` 工具签名是 `category XOR subagent_type`。同时给两个时框架按 `category` 走但参数校验失败，导致整个任务被丢弃没有任何回执。Momus 第一次审稿时也撞上同样的格式错误被拒。

**Remedy**: I009 后半段把"同时给两个"的调用全部改为纯 `category` 形式（`task(category="ultrabrain", ...)` / `task(category="deep", ...)` / `task(category="visual-engineering", ...)`）。Momus 必须以 `task(prompt=".sisyphus/plans/*.md")` 形式调用，路径作为**唯一** prompt。

**Prevention**:
1. 在 `.opencode/agents/Sisyphus-Junior.md` 或全局 prompt 里加一条硬性规则："`task()` 调用必须 EITHER `category` OR `subagent_type`, NEVER BOTH"。
2. Plan agent 在输出 prompt 时应自动 lint 这条规则。
3. 主代理在 plan agent 跑完、Momus 审完之后、肉眼 / 脚本扫一遍所有 `task(` 调用，确认没有同时给两个参数。

---

### 17. visual-engineering 任务在 R0 级别并行委派下 30 分钟不够（结构+消费两个 scope） (I009)

**Symptom**: I009-S1 委派给 `visual-engineering` 任务跑 30 分钟超时。主代理在超时后看到部分工作遗留：TUI 状态机改了一半、`agent_ext.rs` 成了孤儿、consumer 侧 (`/plugins` 命令、provenance marker 渲染) 还没接上。

**Cause**: I009-S1 实际上有两个不同 scope：
- **结构 scope**：`talos-core` 加 `ToolProvenance`、`AgentEvent` 加字段、`AgentTool` trait 加默认方法 — 这是 `ultrabrain` 范畴。
- **消费 scope**：TUI 状态机加 provenance 渲染、`/plugins` 斜杠命令 — 这是 `visual-engineering` 范畴。

`visual-engineering` 30 分钟内同时完成"理解现有 TUI 状态机 + 调整渲染函数 + 写新命令 + 验证不破坏现有交互"，对 1667 行的 `talos-tui/src/lib.rs` 来说太紧。

**Remedy**: 主代理在超时后做了一次"分离式补完"：
1. 撤销消费侧未完成 / 中间状态代码（`set_plugin_status_cb`、`handle_plugins_command`、`agent_ext.rs`）；
2. 保留并完成结构侧（`ToolProvenance` 枚举、`AgentEvent` 字段、MCP adapter override、ADR-009）；
3. 把消费侧 TUI marker + `/plugins` 命令**显式记录到 ADR-009 "Out of Scope"**，作为独立 follow-up story。

**Prevention**:
1. visual-engineering 任务在 ≥1000 行的 TUI 状态机上预计需要 ≥45 分钟。R0 级别（涉及结构变更）应单独预留 60 分钟预算。
2. 当一个 story 同时跨越 core 结构和 UI 消费时，应**先**委派结构给 `ultrabrain`、验证编译后再**再**委派消费给 `visual-engineering`——两阶段串行而非一阶段并行。
3. 必须在 plan agent 输出里就标注 "预计时间 > 30 分钟？→ 不要并行委派给 visual-engineering，串行两阶段"。

## When to Write a Lesson

- A bug was caused by an incorrect assumption about the codebase.
- A test caught something that would have been a production issue.
- A pattern from a reference project didn't translate well to Rust.
- A security concern was discovered during implementation.
- A crate boundary or API design caused unexpected coupling.
- Build, test, or CI behavior surprised you.

---

### 19. 持久化任何"用户输入上下文"前必须 byte-cap，dedup 必须含内容指纹 (I008/I015)

**Symptom**: 用户的 `~/.talos/evolution/knowledge.db` 涨到 241MB；首次 `cargo run -- -p "你好"` 立刻收到 provider `400 Bad Request: Range of input length should be [1, 202752]`。Debug 后发现 system_prompt 是 5,151,386 字节（5MB），user message 是 5,146,164 字节 — 都比 context_limit 大 25 倍。

**Cause**: 三段逻辑 bug 串联成指数膨胀循环，每轮 turn 都让 prompt 变大、pattern 变大、再次注入后下一轮变得更大：
1. **Hook 捕获整条 user message 当 context**。`EvolutionHookHandler` 在 `BeforeProviderCall` 抓 `Message::User.content`，但 agent 早已把 system_prompt 拼进了 user.content（5MB），所以每次"用户说了一句话"实际存进去的是 5MB。
2. **Pattern 提取原样保留 context**。`extract_correction_pattern` 把 `instruction` 设为 `"Remember: " + context`，pattern.instruction 直接变成 5MB。
3. **Dedup 只看 category+description**。每轮 turn 拼接出的 description 都略有不同（system_prompt 每次增长 25MB），40 个 pattern 都是 5MB 级。
4. **BehaviorAdapter 只有数量上限没有字节上限**。`max_patterns=5` × 5MB = 25MB 注入 system_prompt。

**Remedy**: 4 个修复（commit `7470ac5`）：
1. `EvolutionConfig.max_context_bytes` (default 4096) + `TurnObserver::truncate_context` — 写入前 byte-cap，截断带 marker。
2. `EvolutionConfig.max_output_bytes` (default 8192) + `BehaviorAdapter::get_evolution_context` — 输出 byte-cap，超大单条 pattern 丢弃并 warn。
3. `patterns.content_hash` 列 + `DefaultHasher(category + first 1KB instruction)` — dedup 键包含内容指纹，防止近重复累积。
4. `KnowledgeStore::delete_oversized_patterns` 在 `open()` 一次性迁移 — 把现有 30 个 5MB pattern 标记 `active=0`，下次启动输出 `purged oversized patterns on open, count: 30`。

**Prevention**:
1. **任何把"用户输入片段"持久化到本地存储的代码路径**（evolution、log、session 摘要），都必须在写之前 byte-cap，cap 默认值 ≤ 8KB。理由：用户输入理论上可以包含任何上游 prompt 拼进来的内容，size 是对手（用户、provider、设计变更）能制造的维度。
2. **Dedup 键必须包含内容指纹**（hash、embedding、normalized window），不能只看用户可控字段（category、description）。理由：用户可控字段会被内容膨胀污染。
3. **任何"注入到 prompt 的内容"在源头和出口都要有 byte-cap**。源头（cap observation）、中段（cap pattern extraction）、出口（cap adapter output）三层都加，单层失守另两层兜底。
4. **持久化层的迁移不只是 schema**。加新字段/约束时，也要写一次性数据迁移（`open()` / `migrate()` 之后跑），把已存在的脏数据标 `active=0` 而非 DELETE，保留审计轨迹。SQLite 不会自动 VACUUM，241MB 文件大小不会变，但新增数据不会再膨胀。
5. **涉及 system prompt 注入的运行时回路要有运行时证据**。这次发现 5MB 的过程是用户实际跑 `cargo run -- -p "你好"` 才暴露的 — 单测全过 + 单元/集成测试 = 看似完成，但 system_prompt 大小是端到端运行才能看出的属性。Lesson #11 早就提过"端到端运行时证据"，这次仍走了 4 轮 commit 才暴露问题。

> **Note (2026-06-06)**: 本 lesson 的 prevention 规则 1 已被 lesson #20 部分修正 — byte-cap 是 defense layer,不是 root-cause fix。真治根已在 I021 落地 (commit: see `git log --oneline -- crates/talos-evolution/src/`)。byte-cap 仍是 defense-in-depth,但已不再是唯一防线。这条 lesson 保留作 defense-in-depth 的依据,但**不要把 byte-cap 当成完整修复**。

---

### 20. `Signal.context` 字段语义 = signal 周围短窗口,不是整条 user message (I008/I021)

**Symptom**: 实施 7470ac5 之后,knowledge.db 从 241MB 降到 13MB,system_prompt 从 5MB 降到 13KB,模型能正常响应。但是 — 翻看 active patterns 列表(共 9 个),其中 1 个 `preference` 类 pattern 的 instruction 内容是 `Remember: # Identity\nYou are Talos, an AI coding assistant. You help users with programming tasks by using tools to read, write, and execute code.\n# Tools\nNo tools available.\n# Skills...` (整整 4KB,全是 system_prompt 头)。这条 pattern 没有任何用户偏好信号,纯噪声。

**Cause**: 7470ac5 的 `truncate_context` 实现是 `context[..truncate_at]` — 保留**前 4KB**。但根据 MenteDB 原始设计(`docs/reference/REFERENCE-PROJECTS.md` §17),`Signal.context` 字段的语义是"the user showed the correct behavior" 的那一句 + 短窗口,通常 < 500 字节,不是整条 5MB user message。`Signal.context` 的语义在实现时偏离了 MenteDB 蓝图:
- 期望: signal 周围短窗口(marker 居中,前后 200 字节)
- 实际: 整条 5MB user.content
- 7470ac5 折中: 整条 5MB 截到前 4KB → 仍是 system_prompt 头,无用户信号

7470ac5 是 **defense layer**(防 storage 暴涨、注入溢出),**不是 root-cause fix**(治不了字段语义错用)。Lesson #19 的 prevention 规则 1 ("byte-cap 默认 ≤ 8KB") 在此失效 — 因为正确的字段值本就 < 500 字节,任何 cap 都只是兜底。

**Remedy**: 新 iteration `I021-evolution-mentedb-realignment.md`,5 个 story:
- #I021-S1: `Observation` → `TurnObservation` (parent) + `Signal` (child),Signal 用 MenteDB 字段
- #I021-S2: Hook 捕获改用 `find_marker + capture_window(text, marker_pos, 200)`,marker 居中
- #I021-S3: `Pattern` 加 `key`/`value`/`contradicting_count`/`source_sessions`
- #I021-S4: `knowledge.db` 一次性硬重置(schema 不兼容,无法软迁移)
- #I021-S5: 保留 7470ac5 的 byte-cap 作为 defense-in-depth,文档说明真治根在 I021

**Remedy** (已落地 2026-06-06):
- #I021-S1..S5: Signal/TurnObservation/Pattern schema alignment with MenteDB (data structure root-cause fix, landed 2026-06-06)

**Prevention**:
1. **字段语义对齐参考设计的优先级 > 防御层**。7470ac5 防住了 storage 暴涨,但掩盖了"字段语义错"这个更深的 bug — 后续 review 容易误以为已经修好。规则:**先修字段语义,再加 cap**。如果字段本来就只存 < 500 字节,cap 是不必要的复杂度。
2. **Defense-in-depth 修复必须在文档里标注 "this is not the root cause"**。7470ac5 的 commit message 和 lesson #19 都没清楚区分 "防 storage 暴涨" 和 "治字段语义",导致这次 evidence-driven 复查才发现问题。规则:**defense layer 修复的 commit message 和对应 lesson 必须包含 "real fix is in <future iteration>" 的明确指向**。
3. **数据结构的"实现 vs 设计"差距应该定期审查**。MenteDB reference 文档(`docs/reference/REFERENCE-PROJECTS.md` §17) 写了 `Signal.context: String` 是短窗口,但实现时把它当成 5MB 容器用 — 这种 reference-vs-impl drift 应该在每次 evolution-engine 相关 PR 时 check 一次。规则:**任何修改 `talos-evolution` 的 PR 必须在 PR 描述里对照 `docs/reference/REFERENCE-PROJECTS.md` §17 列出字段语义是否保持**。
4. **`EVOLUTION.md` lesson 应该能被指向,而不是只被阅读**。Lesson #19 现在被 I021 README "Required Reads" 引用,以后任何相关 PR 都能找到 — 这条 lesson 之前的预防规则 1 已经被 #20 修正("byte-cap 不是治根"),不要盲信旧规则。

---

### 25. 2026-06-15 - 外部 C/Native 依赖的 panic 必须捕获 + 降级，不能静默崩溃

- **Trigger**: `arborium::Highlighter::highlight_spans()` 调用时进程静默崩溃（无错误信息，直接退出），原因是内部 tree-sitter C 运行时 panic。
- **Symptom**: TUI 在渲染 `receiving code block...` 预览时立刻退出，终端回退到 shell，无任何 panic 信息或错误输出。用户反馈"直接闪退了"。
- **Root cause**: `highlight_spans()` 调用的是 C 运行时，`?`/`.ok()` 只能捕获 `Result::Err`，无法捕获 `panic!` 或 C 级别的 abort。Arborium 的 C 语法解析器在某类输入上直接终止了进程。
- **Fix**: 在 `HighlightEngine::highlight()` 中对外部依赖调用包裹 `std::panic::catch_unwind(AssertUnwindSafe(|| { ... }))`，将 panic 转为 `None` 返回，让上层降级为纯文本渲染。
- **Prevention**:
  1. **任何调用外部 C/Native 依赖的边界必须包裹 `catch_unwind`**。包括但不限于：tree-sitter、SQLite、libc、子进程启动。
  2. **降级路径必须是同功能的无依赖纯 Rust 实现**。语法高亮失败 → 纯色字符渲染；SQLite 崩溃 → JSONL 文件直接读取。
  3. **此约束已写入 AGENTS.md Hard Constraint #9**。

---

### 26. 2026-06-22 - Agent 提交必须带 `[model:<id>]` 后缀；缺失是 governance drift，需要特批才能修

- **Trigger**: 提交 `bf4dca4` (依赖升级) 和 `a1943c5` (I040 关闭 + I041 启动) 时漏掉了 `[model:MiniMax-M3]` 后缀，被用户提醒后用 force-push 修复。
- **Symptom**: 两次 commit 的 subject line 末尾没有 `[model:<id>]`，与 AGENTS.md Git Rule 2 冲突。EVOLUTION.md lesson index 和 commit 历史都无法追溯到具体模型。
- **Root cause**: 我（agent）在 commit 时只关注了 conventional commit type 和 scope，没有把 `[model:...]` 当作强制字段对待；提交后没有自检 commit message 格式。
- **Fix**:
  1. 修复：`GIT_EDITOR=/tmp/talos_add_model_tag.sh GIT_SEQUENCE_EDITOR="sed -i '' 's/^pick/reword/'" git rebase -i HEAD~2`，脚本在每条 commit message 第一行末尾追加 `[model:MiniMax-M3]`。
  2. `git push --force-with-lease` 完成 force-push。
- **Prevention**:
  1. **Agent 提交的 commit message 必须包含 `[model:<id>]` 后缀**。提交前自检：subject 末尾是否带模型标记；不带则补上再 commit。
  2. **把 `[model:...]` 当作 conventional commit 的一部分写进 commit 命令模板**。例如：`git commit -m "feat(scope): description [model:MiniMax-M3]"`。
  3. **Force-push 修复历史是 governance exception**，需要用户明确特批（AGENTS.md Git Rule 5: "Never force-push to main"）。默认走 forward-only 路径：缺失的 tag 在后续 commit 中补上，不回头修。
  4. **本条 lesson index 引用 #22**。未来任何 agent commit 自检脚本都应包含 model tag 检查。

---

### 28. 2026-06-23 - 并行审计是 closeout 前的必要闸门；`a.id.cmp(&a.id)` 类自我比较 bug 能穿透单元测试

- **Trigger**: I043/I044 关闭前启动了两个并行 explore agent 做最终逻辑审计。审计发现 4 个真实问题 + 2 个 cosmetic gap,其中 1 个是 sort tiebreaker `a.id.cmp(&a.id)` (与自身比较,永远是 Equal,no-op)。
- **Symptom**: `/delete` picker 列表对相同 timestamp 的 session 排序不确定,会随 HashMap 迭代顺序变化。单元测试因为只有 1-2 个 session 没触发。
- **Root cause**:
  1. 写 sort tiebreaker 时手误,把 `b` 写成了 `a`。Rust 编译器不会报错 (`a.id` 在闭包里可见),clippy 也没抓到。
  2. 单元测试用的数据集太小 (1-2 个 session),即使 tiebreaker 是 no-op,排序结果仍然"看起来正确"。
- **Fix**:
  1. `a.id.cmp(&a.id)` → `a.id.cmp(&b.id)`。
  2. 同时审计发现的其他 3 个问题 (silent bridge send failure, fork file copy race, /delete arg_hint) 也一并修复。
- **Prevention**:
   1. **关闭任何迭代前,启动至少 2 个并行 explore/oracle agent 做最终逻辑审计**。审计 prompt 必须明确列出 acceptance criteria 让 agent 逐条核对。
   2. **Sort tiebreaker 写完后,自检两个比较变量是否不同**。`a.id.cmp(&a.id)` 是典型的复制粘贴或手误 bug,编译器和 clippy 都不会抓。
   3. **单元测试的排序测试至少覆盖 3+ 个元素 + 制造 tie 场景**。1-2 个元素的排序测试无法发现 tiebreaker bug。
   4. **并行审计发现的每个 issue 都要 trace 回 acceptance criteria**:这个 bug 是否影响 acceptance?如果影响,必须在 closeout 前修;如果不影响,记录为 residual。

---

## #29: `#[serde(skip_serializing)]` on `api_key` causes silent data loss

- **Area**: Config
- **Added**: I045 (2026-06-24)
- **Symptom**: User manually added `api_key` to `~/.talos/config.toml`, ran talos, and the key was silently erased on the next `Config::save()`.
- **Root cause**: `#[serde(skip_serializing)]` on `ProviderConfig::api_key` means serde never serializes the field back to TOML. The key is loaded correctly from the file (deserialization works fine), but on save, the key disappears because it was never written back. The design intention was to redirect keys to a separate `credentials.toml`, but the redirect was implemented as "shred and forget" rather than "extract on load, write to separate file."
- **Fix**: Reverted `#[serde(skip_serializing)]`. `api_key` is now serialized in `config.toml` like any other field. Display masking is handled at the CLI layer (`--config-list` replaces `api_key = "..."` with `api_key = ***`), not the serializer.
- **Prevention**:
  1. **Never use `#[serde(skip_serializing)]` on data that the user wrote to a file.** The field round-trips well in memory, but `save()` → `load()` silently loses the original value.
  2. **Secrets masking must be at the display boundary, not the persistence boundary.** The serializer should faithfully write what's in memory. The CLI (display) is responsible for masking.
  3. **test that save → read-back preserves the field.** Our regression test `test_save_writes_api_key_in_config_toml` now verifies that the key is present in the file after save.

## #30: Model switch needs `ensure_persisted()` — session may not exist on first turn

- **Area**: Session / Model Lifecycle
- **Added**: I045 (2026-06-24)
- **Symptom**: Running `/model` on a fresh TUI (no session yet) panicked with "session file not found."
- **Root cause**: `handle_session_model` calls `session_watch_rx.borrow().clone()` to get the current session, then tries to read its messages. But on the very first turn before any user input, the session hasn't been persisted to disk yet — `ensure_persisted()` was never called. The session exists in-memory (created by the engine startup) but has no backing file.
- **Fix**: Added `current_session.ensure_persisted()` at the start of the model switch handler, before any message reads. This creates the backing file if it doesn't exist, matching the same pattern used by `/new`, `/resume`, and `/fork`.
- **Prevention**:
  1. **Any code that reads session messages from disk must call `ensure_persisted()` first.** The session may only exist in-memory at engine startup.
  2. **File-backed state requires explicit creation.** In-memory-only sessions are valid until the first persistence operation.
  3. **When adding lifecycle operations, trace the complete execution path from fresh startup.** The first-turn edge case is easy to miss if you only test on existing sessions.

## #31: `ring` + `cargo-xwin` cross-compilation fails for Windows ARM64

- **Area**: Build / Release
- **Added**: I046 (2026-06-25)
- **Trigger**: v0.1.1 release build for `aarch64-pc-windows-msvc`
- **Symptom**: `ring` crate assembly compilation fails: `clang: error: no such file or directory: '/imsvc'`
- **Root cause**: `cargo-xwin` injects MSVC-style `/imsvc` include flags via `CFLAGS_<target>`. `ring`'s build script resolves `CC_<target>=clang-cl` through cc-rs but still invokes `clang` (GCC driver) for the actual assembly/C compilation — `clang` (GCC mode) doesn't understand `/imsvc` (MSVC mode only). Setting bare `CC=clang-cl` also doesn't help because `ring` doesn't propagate it to its internal compiler invocation. `aws-lc-rs` is not a viable alternative — it uses CMake + NASM and has even worse cargo-xwin compatibility (static CRT `dllimport` linkage conflicts).
- **Fix**: Skipped `aarch64-pc-windows-msvc` in `build.sh`. Switched Linux targets from `gnu` to `musl` for fully static binaries (tested both arches locally, zero issues). Windows ARM64 users can use the x86_64 build via emulation.
- **Prevention**:
  1. **Don't attempt `aarch64-pc-windows-msvc` cross-builds until `ring` is replaced or the TLS backend switches to `native-tls`.** Documented in `build.sh`.
  2. **For static Linux binaries, prefer `musl` targets via `cargo-zigbuild`.** They compile cleanly and avoid glibc version dependencies.
  3. **Future: migrate `reqwest` to `native-tls`** (uses OS TLS — Schannel on Windows, no C compilation). Requires replacing or feature-gating `rust-websearch` which pulls `reqwest 0.12` with its own `rustls`+`ring`.

## #32: Stale validation evidence after shared-dataset changes

- **Area**: Governance / Validation
- **Added**: I046 (2026-06-25)
- **Trigger**: I046 pre-planning discovered `cargo test --workspace` was failing at I045 closeout
- **Symptom**: I045 iteration doc claimed "✅ `cargo test --workspace` passes" but two tests were actually broken: `test_model_limits_from_builtin_and_custom_providers` (stale `gpt-4.1` after catalog commit `0734eae`) and `test_session_picker_accept_resume_default_command` (lost `/resume` fallback in I045 `PanelItemAction` refactor `a8cd614`).
- **Root cause**: The catalog expansion commit (`0734eae`) and the `PanelItemAction` refactor (`a8cd614`) landed AFTER I045's closeout verification. The closeout check passed at an intermediate commit but the subsequent commits broke tests without re-verification.
- **Fix**: I046-S1 fixed both tests. I045 evidence corrected with a post-closeout correction note appended (not rewritten) per baseline-preservation rules.
- **Prevention**:
  1. **Re-run `cargo test --workspace` after ANY commit that touches shared datasets** (`models.toml`, protocol types, public API signatures) — not just after the feature commit.
  2. **Closeout verification must reflect the final committed state.** If commits land after the verification run, re-verify before marking Complete.
  3. **Prefer `cargo test --workspace` over `cargo test -p <crate>` for closeout.** The targeted test hid the cross-crate breakage.

## #33: Agent 收到新需求时不应立即中断当前任务，通过 todo 工具捕获并规划执行节奏

- **Area**: Agent / Prompt Engineering
- **Added**: I045 (2026-07-01)
- **Trigger**: 用户报告模型切换导致 todo 列表丢失，Agent 立即跳转到代码库调查 EVOLUTION.md、I045 文档等，用户指出发生了多次话题跳跃。
- **Symptom**: 用户在同一个会话中提出多个需求时，Agent 每次立即中断当前工作去追逐新话题，导致上下文漂移，没有任务被完成闭环。
- **Root cause**: Agent 系统提示词（`identity.txt`）中没有"收到新需求时先捕获再规划"的行为规则。Agent 默认行为是立即响应用户最新消息，不管手头是否还有其他未完成的事情。
- **Fix**: 在 `crates/talos-agent/prompts/identity.txt` 中新增 "Task Interruption and Planning" 节：当用户提出新需求时，Agent 应使用 `todo_create` 捕获为待办项，在当前任务到达检查点后再评估优先级和规划执行顺序，与用户确认后再切换。
- **Prevention**:
  1. **系统提示词是 Agent 行为的第一防线。** 任何关于执行节奏、任务规划的期望行为必须在 identity 模板中明确化。
  2. **Agent 的默认"立即响应"倾向与多任务场景冲突。** 需要显式规则覆盖。
  3. **todo 工具不仅是记录工具，也是中断缓冲区。** 新需求先进入 todo 队列，避免直接丢掉当前上下文。

## #34: 静态目录数据必须对照上游实况核验；"格式看起来合理"的条目 ID 不是证据

- **Area**: Config / Data Integrity
- **Added**: 2026-07-03
- **Trigger**: 对 `models.toml` 做全量更新时，将每个条目与 models.dev 实时 api.json 逐一比对。
- **Symptom**: 目录中存在三个从未存在过的 OpenAI 模型 ID（`gpt-4.1-2025-04-14`、`o3-2025-04-16`、`o4-mini-2025-04-16`）——形态完全符合 OpenAI 的日期后缀惯例，且有配套测试"验证"它们，掩盖了数据是编造的事实。另有 MiniMax-M3 context、Google/Zhipu 发布日期、OpenRouter 条目 ID 记法等多处与实况不符。
- **Root cause**: 早前会话按参数化知识中的"惯例格式"生成条目 ID，未对照上游数据源核验；后续 I046 修测试时又以该编造目录为基准修正测试（lesson #32 的姊妹问题：测试与数据互相"证明"，双双错误）。
- **Fix**: 2026-07-03 全量刷新（commit `071449b`）：直接拉取 models.dev api.json，逐条目核验后重写；错误 ID 替换为真实规范 ID，测试同步修正。
- **Prevention**:
  1. **目录/数据集类文件的任何条目必须能溯源到上游实况**（实时 API 响应或官方文档），"符合命名惯例"不构成存在性证据。
  2. **测试断言目录数据时，测试本身不是真相来源。** 测试与数据同源于编造时会互相掩护。
  3. **机制化替代人工核验**：I085/MC101 的 build.rs 门控刷新落地后，此类漂移应由管道消除。已在 I085 执行记录中登记。

## 2026-07-16 - Secret absence tests must isolate nondeterministic fields

- Trigger: I134 targeted crate validation intermittently failed `record_excludes_credentials`.
- Symptom: The test searched the complete serialized record for the short fixture value `abc`; a
  random UUID record ID can independently contain that substring and produce a false failure.
- Root cause: A security assertion used an unscoped low-entropy substring across deterministic and
  nondeterministic fields.
- Fix: Assert credential absence only in the URL/origin fields that can carry the credential while
  retaining whole-record checks for semantic secret-key markers.
- Prevention: Secret-leak fixtures must use distinctive values and scope assertions to fields or
  projections that could contain the source secret; random IDs must not participate in equality or
  substring absence claims.
- Promoted to rule/check: `browser_page::tests::record_excludes_credentials` regression test.

## 2026-07-18 - "Mirror feature X" refers to UX idioms, not necessarily navigation structure

- Trigger: I141 S6 (MODEL-007 picker UX) misread the maintainer's "菜单的逻辑和用户体验请参考 connect 的已有实现" as "flatten the navigation structure to mirror `/connect`'s single-screen-with-groups layout", when the maintainer actually meant "mirror `/connect`'s UX details (keyboard, filtering, screen replacement, styling) — but keep MODEL-007's specified three-level Provider → Model → 条件 Variant navigation."
- Symptom: Implementer shipped a single-screen picker with Current/Recent/Provider groups, not the three-level navigation. The maintainer hit it during live testing ("还是单层菜单") and also caught a downstream double-prefix bug (`Unknown model 'zai-coding-plan/zai-coding-plan/glm-5.2'`) that no unit test caught because test fixtures didn't exercise the provider-qualification path.
- Root cause: The phrase "mirror X's UX" is ambiguous between "UX details" and "overall structure". Without explicit confirmation, the implementer picked the wrong interpretation.
- Fix: Manual rewrite to true three-level navigation (`PanelKind::ModelPicker` → `ModelList { provider }` → `VariantPicker`), plus fixed the double-prefix bug, plus added regression test coverage.
- Prevention: When a requirement says "mirror feature X", explicitly confirm with the maintainer whether that includes navigation structure or only rendering/keyboard idioms. Cost of asking: ~30 seconds. Cost of misimplementing: hours.
- Promoted to rule/check: `apply_variant_change_*` regression tests (5 branches); SwitchModel dispatch carries a `// Do NOT re-prefix` comment as a bug-trap guard.

## 2026-07-18 - Cross-handler shared semantics must be extracted to a single helper

- Trigger: I141 Oracle first-pass found that `handle_session_model` cleared `Config.variant` correctly but `handle_session_model_with_credential` did not — or more precisely, both paths originally only assigned `Some(variant)` and never cleared to `None`, so switching from a variant model to a variant-less model left stale variant state.
- Symptom: Switching from `o3@high-reasoning` to plain `gpt-4o` (no variants) left `Config.variant = Some("high-reasoning")` in the persisted config, polluting subsequent rebuilds and Recent list entries.
- Root cause: Two sibling handlers each open-coded the variant-clearing logic with the same `if let Some(v) = variant` pattern. The bug existed in both, but even if one had been correct, the duplication invited drift.
- Fix: Extracted `apply_variant_change(&mut Config, Option<&str>) -> bool` to `model_lifecycle.rs` as the single source of truth. Both handlers now call it. Added 5 regression tests covering all branches.
- Prevention: When two code paths share semantics (model-switch entry points, permission checks, persistence mutations, etc.), extract a single helper even if the duplication looks trivial. The cost is one extra function; the benefit is no drift and a single testable unit.
- Promoted to rule/check: `model_lifecycle::tests::apply_variant_change_*` (5 tests).

## 2026-07-18 - Native-code dependency integration must wrap panics at the boundary

- Trigger: I141 Oracle first-pass found that `scrollback_status_git.rs::compute_git_status` called `gix::discover`, `head_name`, and `into_index_worktree_iter` without `catch_unwind`, violating AGENTS.md hard constraint #9.
- Symptom: No production panic observed yet, but the draw loop could crash if `gix` panics on a corrupt repository, malformed index, or edge-case platform path.
- Root cause: The integration treated `gix` like a safe Rust library, but it is a native-code dependency per ADR-010 and the project rule requires panic containment at the integration boundary.
- Fix: Wrapped `compute_git_status` body in `catch_unwind(AssertUnwindSafe(...))`; panic path returns `None` and that `None` is cached for the 500ms TTL so the draw loop doesn't re-panic every frame.
- Prevention: Any new integration with `gix`, `tree-sitter`, `rusqlite`, `libc`, or other native-code dependencies must use `catch_unwind(AssertUnwindSafe(...))` at the boundary. The wrap is not optional even when "this call shouldn't panic" — the runtime cannot crash on a library bug.
- Promoted to rule/check: `scrollback_status_git.rs` carries an explicit `// AGENTS.md hard constraint #9` comment on the catch_unwind so future maintainers don't optimize it away.

## 2026-07-18 - Independent architect pass is part of the cost of multi-crate changes

- Trigger: I141 passed all unit tests (62 suites) and the full locked validation ladder, but Oracle first-pass still found 3 blockers: variant-not-cleared semantics bug, gix panic containment gap, and an undocumented public-API semver impact.
- Symptom: Tests passed but contract-level issues were invisible to "works on my machine" validation. The variant-clearing bug in particular would have shipped a UX regression (stale reasoning_effort after switching models) that no unit test caught because no test simulated the `Some → None` transition.
- Root cause: Unit tests exercise code paths, not contracts. Validation ladders check the build, not the design. Multi-crate changes have system-level invariants that only an architect-level review can verify.
- Fix: Two Oracle passes — first identified blockers, second verified fixes. Both passes were read-only and inexpensive relative to the cost of shipping the bugs.
- Prevention: Budget an Oracle pass (or equivalent senior review) for any iteration that touches multiple crates, public APIs, persistence formats, or security boundaries. The first pass finds issues; the second verifies the fixes are complete and don't introduce regressions.
- Promoted to rule/check: I141 closeout evidence now records Oracle first-pass findings + second-pass verification as part of the standard validation ladder for multi-crate iterations.

## 2026-07-22 - Inline viewport growth must clear before buffer-diff repaint

- Trigger: I145 real-terminal steering-queue acceptance in Alacritty.
- Symptom: Queue count and FIFO logic were correct, but stale “Message queued…” Tip text remained
  behind short queue entries when the preview grew from one row to six.
- Root cause: Changing the inline viewport resets both backing buffers. The renderer forced a clear
  only when the viewport shrank, so growth/reposition had no previous-buffer cells with which to
  erase physical terminal text in newly claimed rows.
- Fix: Any viewport-area change now requests a full clear before rendering the new buffer.
- Prevention: Test both shrinking and growing transient viewport components; a buffer-only widget
  test cannot prove terminal repaint correctness after a viewport-area change.
- Promoted to rule/check: `inline_terminal::tests::viewport_growth_requires_full_clear_to_prevent_stale_rows`.

## 2026-07-28 - Terminal input modes and application gestures need explicit ownership

- Trigger: Shift+Enter regressed after the Alternate-Screen migration, then a second Ctrl+C exited
  while queued content had already started another active turn.
- Symptom: Alacritty reported Shift+Enter like bare Enter; consecutive turn cancellations were
  interpreted as the idle double-press exit gesture.
- Root cause: Kitty keyboard-mode stacks are screen-local, but Talos pushed the mode on the primary
  screen and consumed events on the alternate screen. Separately, active-turn cancellation reused
  the state machine for the idle process-exit gesture.
- Fix: Push/pop keyboard enhancement inside the alternate-screen lifetime, and make processing
  Ctrl+C reset rather than arm the idle exit state.
- Prevention: Lifecycle tests assert screen/mode ordering; an entry-point regression cancels two
  consecutive processing turns without exiting.
- Promoted to rule/check: `inline_terminal::tests::best_effort_keyboard_enablement_is_paired_with_restore`
  and `app::app_tests::ctrl_c_cancels_each_consecutive_processing_turn_without_exiting`.

## 2026-07-29 - Protocol fallbacks must not manufacture normal completion

- Trigger: A maintainer-provided TLOG contained several assistant fragments ending immediately
  before an intended tool call; users had to send `继续` or another prompt to resume.
- Symptom: The fragments were committed as successful assistant turns, but the retained session
  had no stop reason, terminal event, timeout, cancellation, or transport-close evidence from
  which to reconstruct why generation stopped.
- Root cause: Both compatible-provider stream parsers mapped unknown finish reasons and
  terminal-frame-less EOF to `StopReason::EndTurn`; the agent treated every text-only `TurnEnd`
  (including `MaxTokens`) as success; interactive persistence retained messages but not bounded
  terminal-cause diagnostics.
- Fix: RUNTIME-003/I168 owns the P0 correction: explicit terminal signals remain success,
  unknown/missing signals become observable errors, truncation remains distinct, and bounded
  redacted terminal evidence is retained outside transcript/model/export.
- Prevention: Every streaming adapter fixture matrix must distinguish explicit completion,
  unsupported terminal reason, transport error, timeout, and EOF without a terminal frame.
  Fallback code may degrade to a specific error, never to a stronger success claim.
- Promoted to rule/check: RUNTIME-003 provider fixtures, terminal-diagnostic TLOG round-trip and
  exclusion tests, and I168 rebuilt-binary acceptance.

## 2026-08-12 - Focused tests do not replace all-target preflight

- Trigger: I191/I192 emergency fixes passed focused tests and package checks before the workspace
  release preflight.
- Symptom: The first preflight rejected an unused Unix trait import under `-D warnings`; the second
  rejected a test-only `chrono` import that the CLI crate does not declare.
- Root cause: The focused commands did not compile the same complete target set with the same
  warning policy as the repository preflight.
- Fix: Removed the redundant import, rewrote the test fixture with `std::time`, and reran the full
  preflight from the beginning until it passed.
- Prevention: Treat focused tests as fast feedback only. Before reporting workspace validation,
  run the standardized preflight and preserve every failed attempt as evidence rather than
  inferring success from a narrower command.
- Promoted to rule/check: existing `AGENTS.md` Standard Build And Release Flow and
  `scripts/release_preflight.sh`.

## 2026-08-12 - Loss-tolerant parsing cannot authorize destructive cleanup

- Trigger: Independent review of I192/SESSION-010 exercised shutdown cleanup with truncated JSONL
  and valid future-schema JSON that contained user content but produced zero recognized entries.
- Symptom: Both non-empty transcripts and their SQLite sidecars were deleted because cleanup used
  the parser's empty result as proof that the Session was empty.
- Root cause: `read_entries_from_path` intentionally skips invalid or unknown lines for crash-safe
  reading. Reusing that conservative read fallback as a deletion predicate inverted its safety
  meaning: unrecognized data became authorization to destroy ambiguous data.
- Fix: Cleanup now requires the transcript's on-disk byte length to be exactly zero. Any non-empty
  transcript is preserved without interpreting its schema; pending work remains an independent
  preservation gate.
- Prevention: Destructive decisions must use positive, lossless evidence of emptiness or ownership.
  A best-effort parser result, missing projection, or skipped record can only authorize preservation
  or an explicit diagnostic, never deletion.
- Promoted to rule/check:
  `mode_runners::tests::empty_tui_shutdown_preserves_nonempty_unparseable_transcripts` covers both
  truncated and valid unknown-schema transcripts and asserts their bytes and sidecars are unchanged.

## 2026-08-17 - Do not terminate a raw-mode TUI without terminal restoration

- Trigger: An emergency diagnosis ended a 100%-CPU `talos -c` process with `SIGTERM` after its
  active turn had committed.
- Symptom: The owning shell remained in raw/alternate-screen state; mouse movement and ordinary
  keypresses emitted visible escape bytes until the user closed the terminal window.
- Root cause: Direct process termination bypassed Talos terminal cleanup, and the diagnostic path
  treated durable Session safety as sufficient without separately preserving terminal ownership.
- Fix: The affected window was closed; Session and pending data remained intact. TUI-051/I209 now
  owns supported-signal terminal restoration and a bounded recovery path.
- Prevention: Prefer application-owned cancellation and graceful exit. Before any external signal,
  identify the owning tty and terminal-mode contract; never use `SIGTERM` as routine TUI recovery
  unless restoration is guaranteed or the user explicitly accepts closing/resetting the window.
- Promoted to rule/check: TUI-051/I209 real-terminal termination acceptance; no executable check
  exists until that iteration is implemented.

## 2026-08-17 - Transport chunks are not UTF-8 character boundaries

- Trigger: A live TUI turn failed while streaming Chinese review output.
- Symptom: The provider emitted `invalid UTF-8 byte stream` and terminated the active turn even
  though the response text was valid.
- Root cause: OpenAI-compatible and Anthropic adapters decoded each arbitrary reqwest transport
  chunk as a complete UTF-8 string; a multibyte code point split across chunks was misclassified.
- Fix: One incremental provider decoder now emits each valid prefix and retains only an incomplete
  suffix until the next chunk, while malformed bytes and incomplete EOF remain terminal errors.
- Prevention: Streaming byte protocols must test boundaries inside multibyte Chinese and emoji
  code points; whole-string multilingual fixtures do not exercise transport framing.
- Promoted to rule/check: `stream_utf8::tests::reassembles_code_points_split_across_transport_chunks`
  plus invalid-byte and incomplete-EOF regression tests.
## 2026-08-18 - Batch unavailable human validation instead of idling a long task

- Trigger: I200 implementation and Agent technical review reached `main`, but a distinct
  natural-person reviewer and mouse/touchpad walkthrough were unavailable, repeatedly blocking the
  ordered mainline task before I197.
- Symptom: The execution loop polled the same external gates and made no product progress even
  though the implementation was merged, automated gates passed and later children were separately
  claimable.
- Root cause: The long-task workflow treated every owner-local human gate as an immediate sequencing
  prerequisite and had no truthful way to batch non-security human/device validation near task
  closeout.
- Fix: Add Deferred Human Validation Mode. Activation creates a tracking Issue and planned
  evidence-only cleanup iteration; per-child machine, technical-review, CAS and security gates stay
  local, while listed human/device rows are deferred without marking the source Complete.
- Prevention: Long tasks with unavailable human validation select the mode at activation, update
  the tracker after each implementation head, and cannot close until the cleanup phase resolves all
  rows or creates corrective owners.
- Promoted to rule/check: `docs/sop/LONG-RUNNING-TASK.md`,
  `docs/sop/ITERATION-WORKFLOW.md`, `docs/sop/AGENT-COLLABORATION.md`, and
  `docs/sop/CHANGE-CONTROL.md`; no mechanical validator is added in this slice.

## 2026-08-21 - Remote review is a stage gate, not the development loop

- Trigger: The I205 audit found 32 coordination/state/review/correction PRs versus 10
  implementation or delivery-evidence PRs in a 42-PR sample; I214 then repeated separate claim,
  activation, decision and expected closeout PRs.
- Symptom: PR and review round trips exceeded the underlying code/document changes, while repeated
  owner/derived-state drift still passed mechanical validation and delayed product progress.
- Root cause: Talos required target-branch ownership and exact-head evidence but encoded each state
  transition as a remote ceremony. It did not explicitly require local convergence before first
  push, atomic claim+activation, or a validity contract for delegated review output.
- Fix: Merge claim and activation into one governance transition, require a complete local
  convergence checkpoint, submit one stable stage candidate, batch review corrections in the same
  PR, and allow safe prior-closeout plus next-activation combination with pre-existing evidence.
- Prevention: Four scenario classes now exercise early implementation, partial remote candidates,
  protected review, release ordering, bounded maintenance and self-certifying completion failures.
- Promoted to rule/check: `AGENTS.md`, collaboration/iteration/Git/release/document/long-task SOPs,
  `scripts/validate_delivery_workflow.py`, and `scripts/fixtures/delivery-workflow-cases.json`.

## 2026-09-03 - Global reconciliation must not block unrelated implementation

> Historical guidance. The [December clarification](#2026-12-26---check-ci-prerequisites-against-the-workflow-and-its-tests) supersedes the advisory CI rule.

- Trigger: I244's converged implementation candidate was blocked by unrelated Issue registration;
  the separate reconciliation PR then forced a rebase and invalidated relevant exact-head evidence.
- Symptom: Governance PRs and review rounds multiplied while the selected behavior change did not.
- Root cause: The remote workflow treated a repository-wide metadata check as a hard gate for every
  PR instead of routing gates by changed Work Slice.
- Fix: ADR-071 defines local convergence, scope-based remote gates, batched global reconciliation,
  substantive-only evidence invalidation, and one stable candidate with batched corrections.
- Prevention: Keep unrelated Issue/Board/matrix repair in a separately owned governance batch and
  require fresh CI/review only when the candidate or relevant base substantively changes.
- Promoted to rule/check: `AGENTS.md`, the collaboration/iteration/start SOPs, and ADR-071.

## 2026-10-03 - Local claim commits do not establish target-branch ownership

- Trigger: Independent Agent review of TUI-062 / PR #628 before merge.
- Symptom: The implementation PR carried claim commits not present on main, while owners described Direct-commit authorization and effective Claimed state.
- Root cause: Local commit order and structural-validator success were mistaken for target-branch claim activation; ordinary user implementation authorization was mistaken for permission to bypass the collaboration sequence.
- Fix: Record the historical deviation, restore Unclaimed while retaining truthful Review delivery, and prepare a separate governance-only claim before implementation merge. The recovery remains pending until that claim is effective.
- Prevention: Verify target-branch owner content and claim ancestry before implementation, and verify authorization evidence semantically rather than relying on validator success. Never backdate an activation or selection inventory to conceal a missing preflight.
- Promoted to rule/check: Existing AGENTS.md Goal-Driven Execution and docs/sop/AGENT-COLLABORATION.md Target-branch truth / Direct-Commit Sequence already require this; no new policy is needed.

## 2026-10-09 - Admission evidence must not depend on prior admission

- Trigger: Local follow-up review of SEARCH-001-D / #687's parser-evidence paragraph.
- Symptom: The paragraph required an admitted parser before fixtures could prove parser behavior,
  reversing D's evidence-before-E/F dependency and creating a circular qualification gate.
- Root cause: Distinguishing research evidence from shipped behavior was expressed as a new
  prerequisite instead of a limit on what the evidence could establish.
- Fix: Permit independently authored offline fixtures toward D qualification; require any executed
  evidence to name the tested implementation and distinguish disposable experiments from shipped
  adapters and invented fixtures from captured responses.
- Prevention: Trace every proposed evidence prerequisite against the accepted child dependency
  order; an honest scope limitation must not create an unapproved reverse dependency.
- Promoted to rule/check: none; accepted ADR-085 and D/E/F owners already define the stage order.

## 2026-10-10 - Budget temporary workspace build artifacts

- Trigger: I294 validation on a 32 GiB temporary filesystem, followed by checkout/log cleanup.
- Symptom: Default-debug workspace test linking exhausted disk; the later compact preflight result
  was unavailable after the temporary checkout/log disappeared.
- Root cause: Underestimated accumulated debug/incremental/feature-variant artifacts; unobserved
  final results could not be safely recovered from an ephemeral worktree.
- Fix: Clean only the checkout's build cache; restore and revalidate with local dev/test debug=0,
  incremental disabled and bounded jobs. Do not infer missing test results.
- Prevention: Budget disk before warming target variants and checkpoint verified stages promptly
  to the authorized repository; retain exact validation evidence in owner/PR records.
- Promoted to rule/check: none; no source profile, dependency, test or CI policy change.

## 2026-10-10 - Recheck control signals after candidate polling

- Trigger: Independent local review of the disposable I293 scheduler.
- Symptom: A candidate poll could signal cancellation after select had polled its control branch,
  allowing a replacement launch or valid winner to escape the earlier check.
- Root cause: Select branch priority does not guard side effects of later candidate polling.
- Fix: Reenter a checked launch boundary and check control again before returning a winner.
- Prevention: Exercise cancellation raised during Failed, Pending and Valid candidate polls.
- Promoted to rule/check: `crates/talos-tools/tests/i293_router_policy_experiment.rs`; test model
  only, not a production cancellation guarantee.

## 2026-10-10 - Isolate and verify local build environments

- Trigger: Restoring the I293 experiment and its lost temporary build environment.
- Symptom: Shared targets across checkout roots produced crate-resolution/StableCrateId failures;
  overlapping workspace runs had five Session elapsed-time failures. Later registered Rust 1.97
  executables failed with SIGBUS despite rustup metadata reporting the expected toolchain.
- Root cause: Cache/toolchain integrity was not established by registration or prior results.
  Fresh repeated cached runs reused process ID 16 and `/tmp` Session sidecars keyed by PID and
  instance; prior pending/terminal rows were observed. Earlier timeout and SIGBUS causes remain
  unknown; do not retroactively attribute them to this newly established fixture mechanism.
- Fix: Use an isolated target, serialize workspace runs and install a separate pinned rustup home;
  verify actual compiler/formatter execution before fresh validation. Archive only identified
  current-run fixture sidecars before rerunning; restored default-concurrency workspace passed.
- Prevention: Preserve observed failures separately from successful reruns; do not change test
  thresholds, assertions, repository toolchain pin or CI coverage to repair local artifacts.
- Promoted to rule/check: none; local validation procedure within existing locked-build rules.

2026-10-21 follow-up: the external SDK validator passes an explicit checkout `target` directory,
so `CARGO_TARGET_DIR` alone did not isolate that build. After session restoration the expected
link was a directory, and SDK archive creation observed a zero-byte cranelift object. The cause
of that object's zero length is not established. Preserve the failed journal/object, quarantine
only the generated target directory, restore the link to the isolated physical target, and assert
both paths resolve identically before rerunning standard preflight. The local recovery driver now
checks this link; do not change source, lockfiles, test thresholds or native CI to repair artifacts.

## 2026-10-10 - PTY readiness must not bypass acceptance deadlines

- Trigger: I291 macOS real-TUI locale acceptance repeatedly exceeded the 15-minute CI step limit after successful full preflight and nine REPL cases.
- Symptom: The fresh-interpreter startup repair emitted child-start diagnostics, then no interaction result; exact blocking operation is unknown without a child stack.
- Root cause: Not established for the CI stall. The driver contained blocking PTY reads/writes after readiness and an unbounded forced-child wait, so its nominal interaction deadline did not cover every operation. Python also documents preexec_fn as unsafe after threads start. A later `/new` failure exposed blind parent-side sleep without output pumping, which does not observe the app's consumer-time IME interval.
- Fix: Run controlling-terminal setup in a fresh child interpreter, use a nonblocking master and select-based selector, bound input/cursor responses and forced cleanup, continuously pump output while awaiting provider requests, hang up the PTY before cleanup waits, pace slash keys while pumping so the consumer-time IME guard can expire, and log every expected marker.
- Prevention: Verify missing-marker and saturated-input deadlines plus consumer-time slash submission under output/cursor backpressure with disposable PTY children; keep fresh Darwin real-binary acceptance mandatory rather than infer cross-platform success from Linux or a bootstrap repair.
- Promoted to rule/check: scripts/accept_auto_locale_tui.py; existing 25-second interaction and 15-minute CI limits retained.

## 2026-10-12 - Verify rejection cause in permission characterization

- Trigger: I293 offline caller-boundary fixtures through real Agent permission dispatch.
- Symptom: A rejection case passed while allowed cases never reached the tool.
- Root cause: The Network stand-in omitted a typed resource; rejection occurred during permission
  state/grant validation, before the intended unavailable-approval boundary.
- Fix: Declare an invented typed Domain resource, observe the denial reason and resolver count,
  then verify actual tool readiness before testing deadline/cancellation effects.
- Prevention: A zero-start assertion alone does not prove which gate rejected a call. Pair it with
  cause-specific observations, and keep synthetic resource admission distinct from production
  WebSearchTool/wrapper authorization evidence.
- Promoted to rule/check: I293 caller characterization tests only; no permission policy change.


## 2026-10-12 - Audit production registration before attributing wrapper behavior

- Trigger: I293 follow-up on the real WebSearchTool permission profile after stand-in admission.
- Symptom: Named PermissionAwareTool implementations appeared to be candidate production seams.
- Root cause: Both CLI and SDK wrappers are cfg(test); live composition registers tool objects
  directly and installs the Agent permission pipeline. Class names alone do not prove call paths.
- Fix: Trace feature/cfg conditions, actual contributions, registration and pipeline installation;
  characterize real tool metadata at the permission state boundary without executing search.
- Prevention: Distinguish default Ask grant compilation from configured Allow admission, and
  distinguish source audits/state tests from actual binary/transport acceptance.
- Promoted to rule/check: I293 registered-search characterization only; no permission repair.


## 2026-10-12 - Missing-file optimizations must preserve path materialization semantics

- Trigger: I301 startup recovery optimization after #705 measured SQLite initialization cost.
- Symptom: A new regression recovered zero records through `missing/../session.tlog`, despite a
  durable acknowledged journal at the canonical target; the original initialization finds it.
- Root cause: NotFound is a path observation, not proof that SQLite's original directory-creation
  route cannot reveal an existing journal. Dangling ancestor links create a related ambiguity.
- Fix: Verify nearest existing parents and preserve errors; conservatively retain the original
  SQLite route for ParentDir paths and existing final entries, without path normalization.
- Prevention: Test actual acknowledged custody, missing parents, ancestor/final links, permissions,
  relative paths and cross-instance snapshots before publishing storage read optimizations.
  Observe actual filesystem ErrorKind rather than infer permission-test coverage from UID alone.
- Promoted to rule/check: bounded pending-submission recovery regressions only; no new policy.

## 2026-10-13 - Endpoint authority must use actual HTTP host canonicalization

- Trigger: I293 final source audit after a carrier candidate had passed stand-in IP tests.
- Symptom: An actual parsed IPv4-mapped IPv6 URL was rejected before permission admission.
- Root cause: HTTP URL serialization uses a hex mapped tail; std::net display uses dotted IPv4.
  A self-chosen host fixture did not exercise the representation supplied by the real HTTP stack.
- Fix: Validate the HTTP canonical mapped representation without adding a dependency or copying
  a serializer; test parsed URL -> endpoint -> Domain proposal -> admission -> live check.
- Prevention: Exercise producer/consumer representations at the real boundary, not only matching
  hand-constructed values. Preserve private-address/connection enforcement as a separate gate.
- Promoted to rule/check: parsed_http_url_ip_hosts_share_endpoint_and_policy_canonicalization.


## 2026-10-13 - Explicit deadline fences supplement async timeout wrappers

- Trigger: Independent I293 controlled-transport source preview before publication.
- Symptom: Source inspection found an expired/late-ready inner future could precede the timer
  check; no pre-fix failing execution is claimed.
- Root cause: Tokio Timeout polls the inner future before its delay and returns immediately
  on Ready. A wrapper alone does not fence later DNS/send or success boundaries.
- Fix: Check the shared monotonic deadline before/after DNS, before send, at redirect/read
  boundaries and before success; retain timeout_at to wake pending work. Join/drain socket
  fixtures before making negative connection claims, rather than read a transient counter.
- Prevention: Use paused-clock expired-budget and adversarial ready-DNS fixtures, plus actual
  owned-socket deadline/drop receipts. Separate logical-start races from already-sent exposure.
- Promoted to rule/check: expired_shared_budget_never_resolves_or_starts_a_connection;
  dns_ready_after_advancing_past_deadline_cannot_start_a_request.


## 2026-10-13 - TLS Callback Receipts Need Physical Connection Identity

- Trigger: Direct TLS/CONNECT focused run produced33pass/3fail.
- Symptom: A correct direct handshake repeated its SNI callback; CONNECT TLS aborted in the
  fixture when an IP target legitimately supplied no SNI.
- Root cause: Tests assumed one callback per connection and conflated None with counter update.
- Fix: Use a distinct counter sentinel; compare callback values and count accepted TCP sockets.
- Prevention: Keep wrong SAN/untrusted/expired/IP-SAN negatives; do not infer a packet-level
  handshake cause without a trace or describe a fixture exception as a production TLS defect.
- Promoted to rule/check: direct_tls_preserves_original_sni_host_and_pinned_dial_address;
  connect_target_ip_san_is_checked_even_with_a_trusted_fixture_ca.

## 2026-10-14 - Synthetic TLS Leaves Must Satisfy Native Platform Policy

- Trigger: #715 CI3172 Windows13 TLS cases passed; macOS five positive TLS cases failed.
- Symptom: Closed Request errors with25-year synthetic positive leaf validity.
- Root cause: A confirmed fixture incompatibility with Apple's825-day maximum; closed errors
  do not establish that it was the sole cause of every failure. Reqwest's platform verifier
  can apply OS policies beyond whether an injected root is present.
- Fix: Regenerate a coherent public bundle with365-day positive/host-only leaves, unchanged
  verification and expired/wrong-SAN/untrusted/IP-SAN negatives. Discard CA signing key.
- Prevention: Check fixed-date certificate metadata/signatures/key linkage offline; record
  renewal deadline and require actual native macOS/Windows CI before claiming portability.
- Promoted to rule/check: tests/fixtures/search-tls/generate.py --check; direct_tls_preserves_original_sni_host_and_pinned_dial_address.

## 2026-10-14 - Process-wide Resource Counters Need Isolated Workers

- Trigger: #716 CI3175 Windows handle-count fixture failed with before151/after162.
- Symptom: The sampled process also ran concurrent socket/TLS/process tests.
- Root cause: Confirmed measurement scope includes sibling activity; the observed +11 alone
  establishes neither a real leak nor interference as its sole cause.
- Fix: Run the exact fixture in an owned single-test worker, preserving40 faults and +2
  threshold. Existing outer Job ownership also covers descendants before inner assignment.
- Prevention: Require the intended fault at each attempt and a completed count receipt;
  continuously drain bounded diagnostics and prove native CI rather than retrying old heads.
- Promoted to rule/check: windows_partial_setup_failures_release_every_parent_handle.

The isolated worker then failed CI3176 with73→76. Isolation removes sibling-test activity from
that worker but does not establish the cause of remaining resource growth. Record fixed-size
per-attempt samples after all original assertions, then emit diagnostics outside the interval;
preserve the independent final sample/threshold and both failures. Warmup or threshold widening
without a proven cause would conceal evidence rather than repair the fixture.

CI3177 localizes growth to first Pipe(+1) and first Assignment(+2), followed by stable samples.
This is boundary evidence, not handle identity/lifetime proof. Check existing cleanup return values
after all release attempts; adding new native observation needs its own reviewed contract/claim.

CI3190 self-only type metadata still does not identify resource lifetimes. Source inspection
also shows injected Assignment short-circuits before AssignProcessToJobObject: a fault label
names an error boundary, not proof that its namesake API executed. Read actual control flow
before attribution; use existing-operation stage controls and retain cold failure/uncertainty.

When observing a launcher with live raw resources, contain the entire checkpoint (counts,
capture, numeric copy and storage), then report observer failure only after original cleanup.
Returned handle values retained after cleanup are historical numbers, not proof of live owners.

## 2026-10-15 — Separate API Return Evidence From Cleanup And Module Identity

- CI3198 direct checkpoints put unexplained growth before failure cleanup; known returned
  handles disappeared from bounded snapshots. Do not translate disappearance into object lifetime
  or all-resource release proof, or diagnostic success into the original failed regression's fix.
- Version-qualified official DLL disassembly can establish an initialization mechanism without
  proving the CI runner uses those bytes. Hash fixed installed files before matching offline
  samples; on-disk identity still does not attest a later process's loaded module.
- Preserve PDB GUID/age mismatch instead of treating symbol-server retrieval as strict matching.
  Keep unknown handle types unknown and original cold/+2 failures visible. Diagnostic metadata
  collection must be bounded and cannot suppress the original full test command.

## 2026-10-16 — Exact Binary Lookup Beyond Auxiliary Index Coverage

CI3202's installed-file hashes were absent from auxiliary indexes. Do not turn nearby-version
cache disassembly into exact-runner attribution. Decode only validated symbol-store identity
fields from the same capped hash prefix, then require full hash agreement on an official download.
This does not establish loaded-module identity or binary trust. Preserve native failures, download
integrity failures and disposable fixture results as distinct evidence.


## 2026-10-16 - Preserve native attribute value storage across owner borrows

- Trigger: Independent I302 control review rejected an inline handle-list field borrowed by a native attribute list.
- Symptom: Later mutable owner borrows included that native-borrowed inline field, creating avoidable provenance/lifetime uncertainty.
- Root cause: Owning the attribute-list allocation does not independently preserve the lifetime and borrow boundary of its input values.
- Fix: Allocate the handle-list elements separately before acquiring resources, do not resize/mutate after native borrowing, and keep them alive through DeleteProcThreadAttributeList.
- Prevention: Review both attribute allocation and input-value ownership, including subsequent Rust borrows and every error/unwind cleanup path.
- Promoted to rule/check: ADR-091 direct-control clarification and protected native review; no production ownership expansion.


## 2026-10-16 — Negative controls must reject through the actual acceptance predicate

- Trigger: TEST-004 protected review rejected omission detectors derived only from injection flags.
- Root cause: recovering before final validation could let a negative pass even when the real gate no longer rejected missing operations.
- Fix: call the same per-role release/termination predicates before recovery and in final acceptance; require the precise missing release or native live timeout, then checked in-frame recovery.
- Prevention: consume termination/release attempt state before native invocation, reject duplicate requests before another call, and test failed results/wait timeout/no retry separately from real native negative fixtures.
- Promoted to check: TEST-004 source inventory mutations and independent protected native review. Whole-file fingerprints detect source change, not semantic ownership proof; keep unknown resources residual.


## 2026-10-17 — Canonicalize fixture inputs before synthesizing checkout line endings

CI3219 exposed a test that converted already-CRLF source into CR-CR-LF. Normalize fixture input
toLF first, derive both LF/CRLF variants, and run against both incoming checkout forms. Preserve
actual source hashes and validators. Successful harness assertions do not imply raw receipts were
visible; distinguish passed assertions from independently emitted evidence.

## 2026-10-18 — Preserve the exact entity helper contract

- Trigger: the first Instant Answer focused run passed16/failed1 on a numeric entity fixture.
- Symptom: the fixture expected &#46; to become a period, but the existing helper retained it.
- Root cause: treating a fixed seven-replacement helper as a general HTML entity decoder.
- Fix: inspect the pinned helper and preserve the literal entity in the compatibility expectation;
  no implementation change or test suppression.
- Prevention: characterize named and numeric entities, tag-cleanup order and raw sentence splitting
  against the exact helper before claiming parity.
- Promoted to rule/check: instant_answer topic/limited-cleanup tests and the parser reference.

## 2026-10-26 - Materialized provider defaults are not explicit protocol intent

- Trigger: #748 continuation audited runtime routing against Config queries and connection flows.
- Symptom: choosing/connecting an official OpenAI model could silently pin Chat, while other paths
  resolved Responses; model overrides could also disagree with a second public resolver.
- Root cause: built-in provider defaults were copied into user overrides and then classified as
  explicit intent; an intermediate resolver survived after factory activation.
- Fix: preserve protocol omission during model/credential materialization and use one resolver for
  adapter construction, public queries and selection previews.
- Prevention: exercise persisted configuration edits and adapter selection through the actual binary;
  assert protocol/source after model selection and credential reload, not just pure precedence.
- Promoted to rule/check: `responses_config` binary tests and config protocol-resolution regressions.
## 2026-10-12 - Keep proof consumption inside the cancellation boundary

- Trigger: Independent incremental I300 permission/API review.
- Symptom: Consuming an admitted invocation could block a Tokio worker on the Session mutex.
- Root cause: Admission used nonblocking locking, but the new final consumption step used
  a synchronous blocking lock; an outer async deadline cannot interrupt that wait.
- Fix: Use `try_lock` and fail closed with `StateUnavailable` on contention.
- Prevention: Exercise actual fence contention at every authorization lifecycle boundary,
  including final consumption for both legacy and prepared invocations.
- Promoted to rule/check: `session::tests::invocation_proof_consumption_fails_closed_when_state_fence_is_contended`
  in `crates/talos-permission/src/session.rs`.

## 2026-10-12 - Verify tool availability by invocation

- Trigger: Maintainer corrected repeated unsupported claims that workspace tools were unavailable.
- Symptom: Automatic goal continuations repeated a blocker without attempting a tool call.
- Root cause: The Agent treated tool-list presentation as conclusive capability evidence;
  no failed invocation supported the reported blocker.
- Fix: Invoked the documented `functions.exec` route; `git status --short` succeeded and
  confirmed the existing I300 candidate remained in the workspace.
- Prevention: Attempt the documented read-only operation before declaring a tool unavailable;
  report the actual error if the invocation fails. A repeated status message is not progress.
- Recurrence: The maintainer reported the same unsupported status again after successful
  workspace calls. Fresh `pwd`, `git status` and disk inspection succeeded. Whether
  subagent context leakage contributed is unknown; no evidence establishes that cause.
  Treat capability statements in summaries or agent messages as historical claims,
  not current tool results. Keep an actual failed call distinct from an unattempted call.
- Promoted to rule/check: none; existing goal no-progress rules already require revalidation.

## 2026-10-12 - Separate discovery authority from auxiliary reads and cleanup evidence

- Trigger: Independent I300 permission/process review found auxiliary files read
  during config-only discovery and a cancelled host command without an externally
  retained cleanup receipt.
- Root cause: Discovered paths were mistaken for admitted content reads; requesting
  cleanup was mistaken for shutdown ownership. A bare PGID cleanup experiment also
  reaped the leader before its final group signal, permitting identity reuse.
- Fix: Deferred auxiliary reads to a fresh concrete Path Read admission; discovered
  system attributes through fixed path-only Git queries; rejected unsupported
  object links/alternates/split-index. Reused ADR-082's existing sole-owner
  supervisor instead of a second process lifecycle implementation.
- Remaining: Tool-owned receipts and production Agent/Runtime/MCP shutdown waiting
  remain a proposed API amendment pending maintainer decision; cancellation tests
  alone do not close that gate.
- Prevention: Review every pre-admission read separately, bind actual filesystem
  topology, and require retained, awaitable cleanup evidence before claiming
  cancellation or shutdown completion.
- Promoted to rule/check: no new global rule; I300 regressions and publication gates.

## 2026-10-12 - Bind target-induced execution and configuration reloads

- Trigger: Independent checkout security review found a target branch could create
  an executable post-checkout hook after the pre-execution hook check passed.
- Symptom: Current-state snapshots alone did not describe the operation's later
  helper/configuration behavior; empty include files contributed no origin values.
- Root cause: The reviewed input state was treated as constant throughout a command
  that itself changes that state. Canonical paths also discarded intermediate aliases.
- Fix: Check target effects against hooks and all effective configuration candidates,
  including missing/empty include and system/global/local/worktree entrypoints.
  Preserve symlink hops and traversal ancestors, and account conservatively for
  case/normalization aliases. Refuse unsupported branch-conditional reloads.
- Prevention: Review both initial state and states produced before later helper
  execution. A configuration value list is not a complete file dependency graph.
- Promoted to rule/check: checkout target-hook, configuration rewrite, alias/`..`,
  and absent global-configuration-path regressions in prepared_add.rs; I300 retains
  final security review and production acceptance gates.

## 2026-10-19 - Compare HTTP fixture headers by protocol semantics

- Trigger: I300 full preflight failed four unrelated provider registration fixtures.
- Evidence: The same failures reproduced outside the sandbox; changing only header
  name comparison to ASCII case-insensitive matching made all eight registration
  tests pass. Credential values remain exact after HTTP whitespace trimming.
- Root cause: The fixture required a lowercase wire spelling for case-insensitive
  HTTP field names. It confused a representation choice with missing credentials.
- Prevention/check: The shared registration fixture now compares names and values
  separately; retain strict credential-value and empty-GET-body assertions.

## 2026-10-26 - Separate Cargo artifacts for independent worktrees

- Trigger: Validating code and generated-data worktrees under the same package versions.
- Symptom: A shared target directory produced E0463 and colliding StableCrateId errors.
- Root cause: Path-distinct Talos workspaces reused package artifacts and dependency metadata.
- Fix: Use each worktree's own target directory; clean affected local package artifacts and rebuild
  the code-side SDK consumer. Keep the original failed attempt distinct from passing source evidence.
- Prevention: Share immutable registry/download caches, rather than build outputs across worktrees.
- Promoted to rule/check: none; recorded in the I306 build/validation invocation contract.

2026-12-22 follow-up for I406. Even in one worktree, rebuilding while a test uses
`std::env::current_exe()` to launch a child can replace its executable. On Linux the old
process then sees a path ending in ` (deleted)` and the child launch fails with ENOENT.
A minimal replacement reproduced this. The four interruption and lock tests passed
from an unchanged executable and again in full preflight. Serialize rebuilds with
self-spawning tests or give concurrent checks separate target directories.

## 2026-10-26 - End HTTP readers at semantic stream terminals

- Trigger: I306 Responses stream lifecycle audit after green cross-platform CI.
- Symptom: A terminal response could retain the provider channel until HTTP EOF/idle timeout, or
  be followed by another transport error from trailing malformed data.
- Root cause: The semantic parser tracked terminal state but the framing/HTTP loop kept reading.
- Fix: Stop decoding/reading after the first terminal batch and release the HTTP response body.
- Prevention: Exercise a real chunked HTTP response that emits a terminal but never closes.
- Promoted to rule/check: `semantic_terminal_closes_stream_without_waiting_for_http_eof` and
  `semantic_terminal_discards_later_records_and_closes_decoder` provider regressions.

## 2026-10-27 - Exercise the configured runtime boundary in provider tests

- Trigger: Independent I306 review found tool-generated images and explicit textual protocols unusable despite green CI.
- Symptom: Direct Multimodal/stream tests and a user --attach binary case bypassed EphemeralImage dispatch; direct protocol calls bypassed the dropped configuration field.
- Root cause: Fixtures proved nearby input paths rather than the runtime boundary named by acceptance.
- Fix: Implement the actual image trait entry and retain tool_protocol when merging configuration; verify real CLI read_image and configured Compat/Strict tool rounds.
- Prevention: Separate durable attachments from request-local tool images, and dispatch configuration through the real binary. A TTL guard alone does not satisfy no automatic image repost.
- Promoted to rule/check: responses_tool_image_is_sent_once_through_real_agent, responses_compat_tool_round_through_real_agent, responses_strict_tool_round_through_real_agent and tool_image_is_never_automatically_reposted_after_503.

## 2026-10-27 - Preserve presentation behavior across Auto protocol changes

- Trigger: #783 workspace CI failed real REPL locale acceptance after Desktop
  fixtures had already been migrated to ordinary invocation review.
- Root cause: protocol routing changed without preserving the old branch's
  session-language and actionable human-decision presentation. An additional
  external acceptance fixture still recognized only the old protocol.
- Repair: restore the existing locale detector and sanitized explanation renderer
  for ordinary review; keep locale separate from authorization identity and
  reject stale/unbound presentation. Migrate real REPL/TUI fixtures while keeping
  their original user-visible language, resume and manual-Deny assertions.
- Check: passing unit/default-workspace tests do not prove optional Desktop or
  real REPL/TUI acceptance. Audit all consumers of a replaced protocol before
  publishing the next stable stage; fixture changes alone cannot close a lost
  product behavior. Local acceptance passes; fresh remote gates remain required.


## 2026-10-27 - Validate retained-handle platform semantics

- Trigger: native Windows CI rejected rename in three directory freshness tests.
- Cause: Unix replacement assumptions were copied to Windows without checking
  cap-std's intentional no-FILE_SHARE_DELETE handle contract. Compile-only xwin
  checks cannot detect native filesystem behavior.
- Repair/check: preserve the upstream invariant; assert blocked replacement and
  unchanged execution on Windows, replacement detection/refusal on Unix, and
  successful rename after releasing the Windows identity handle. Assert hook
  completion outside panic containment. Keep native Windows CI as required
  runtime evidence, separate from cross-compilation.


## 2026-10-28 - Parse URL authority and propagate connection errors

- Trigger: Independent review of I306 model-endpoint routing.
- Symptom: `http://localhost:80@remote.test` passed a string-prefix loopback check; a factory endpoint error could then panic the CLI rather than fail model preparation safely.
- Root cause: Authority was split as text instead of parsed as a URL, while callers still assumed infallible provider construction after adding fallible configuration resolution.
- Fix: Reuse the locked Rust URL parser across catalog/runtime validation, reject userinfo and unsupported destinations, and propagate provider construction errors through every CLI/TUI entry point.
- Prevention: Test hostile authority syntax, manual invalid configuration through the real binary, environment-template persistence, and failed model activation without changing config/session/generation.
- Promoted to rule/check: `endpoint_authority_cannot_disguise_remote_http_as_loopback`, `invalid_manual_model_endpoint_returns_an_error_without_panicking`, and the extended `p1fix3_handle_session_model_failure_no_rebuild` regression.

## 2026-11-01 - Assert actual continuation receipts and fence permission commits

- Trigger: independent I313 review found a terminal receipt discarded by reuse of
  an already-observed request, while a test matched "Applied" in tool descriptions.
- Repair: keep runtime terminal metadata separate from previously consumed tool
  parts, append it to the actual observed request and re-estimate/seal without
  rerunning effectful hooks. Parse the receipt and assert operation ID/outcome;
  substring presence in serialized prompts is not receipt evidence.
- Permission lesson: checking a revision snapshot then releasing its lock before
  installation permits reset/rebind to race. Compare and perform the short synchronous
  commit under one fence; acquire the inner permission lock nonblockingly under the
  runtime lock, forbid callback reentry, and test both reset-before and reset-after
  commit orderings. Narrow helper success does not prove the model-visible path.

## 2026-11-06 - Test persisted workloads across the actual consumer boundary

- Trigger: QUALITY-001 delivery assessment and failed standard preflight.
- Symptom: a valid large stored record could not be restored; normal workspace checks exceeded fixed execution budgets; a checkout fixture retained a superseded refusal expectation.
- Root cause: writer/reader limits and real Cargo workloads were not tested together; the hook fixture selected a different branch from the attempted creation.
- Fix: incremental host-record restoration with separate model limits; quiet Cargo tests with finite workload-sized budgets; matching conditional-hook refusal plus safe-creation assertions.
- Prevention: use writer-produced large records and real Cargo execution, and verify the actual selected branch/configuration before changing security behavior.
- Promoted to rule/check: message_scan large-record regressions, CLI validation_workspace integration fixture, and conditional checkout regression.

## 2026-11-08 - Approval must reach the production file capability

- Trigger: an approved external worktree write still failed with `path escapes workspace root`.
- Symptom: permission approval succeeded but the CLI-installed atomic creator rejected absolute paths.
- Root cause: bare-tool authorization tests omitted the production capability; workspace membership and execution authority were treated as interchangeable.
- Fix: preserve exact external authorization through capability-relative creation; separately bind Session-owned worktree receipts and invalidate old approvals when root identities change.
- Prevention: test real approval delivery with CLI-equivalent capabilities, approved/denied external paths, and stale Once/Session grants after worktree replacement.
- Promoted to rule/check: `external_write_tui_approval_reaches_capability_execution`, `workspace_defaults_and_external_auto_fallback_reach_real_write`, and Session worktree custody/revocation tests. Implementation remains under review; this entry is not delivery evidence.


## 2026-11-17 - Clean Git merges can retain incompatible test fixtures

- Trigger: approval history merged after recovery while UI integration was pending.
- Symptom: conflict-free combined CLI tests failed E0560 for removed `EventLoop.workspace_root`; new `runtime_generation` and `input_started` fields were absent.
- Root cause: candidate-only CI and mergeability were checked, but the existing combined-candidate fixture adaptation was not propagated into the merge delivery sequence.
- Fix: retain the already validated initializer adaptation; actual compile reproduced failure, then all four approval queue regressions passed with unchanged causal assertions.
- Prevention: compare prospective merge trees with the validated integration candidate, including test-only adapters; run affected test compilation when independently green branches meet changed struct shapes.
- Promoted to rule/check: existing `approval_queue_tests` compilation and `release_preflight.sh`; no new global governance rule.
