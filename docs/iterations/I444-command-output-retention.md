# I444 Keep paged command output available in the current turn

> Document status: Complete
> Published plan date: 2026-12-30
> Planned objective: Protect unfinished foreground output across entry and byte pressure.
> MVP deliverable: Run a command once and recover its full captured UTF-8 report from the original cursors in built-in and SDK chat.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | TOOL-036 protect unfinished foreground command output and offer authorized paging to SDK wrappers |
| Claimed At | 2026-12-30 |
| Source Issue | #1614 |
| Governance Claim PR | #1618 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer delegated #1614. Independent Agent reviews of #1621 covered [technical and API changes](https://github.com/wjhuang88/talos/pull/1621#issuecomment-8228864773) and [security and permissions](https://github.com/wjhuang88/talos/pull/1621#issuecomment-8228866947). The [merge decision](https://github.com/wjhuang88/talos/pull/1621#issuecomment-8231053111) followed verification. |
| Implementation PR | #1621 |
| Last Updated | 2026-12-31 |
| Handoff / Release Condition | Verified #1621 on main. Close #1614 after the separately reviewed completion records and their checks pass on main. |

Claim and activation took effect in [#1618](https://github.com/wjhuang88/talos/pull/1618) at `8f5b88afc`.

## Selection and dependencies

At `3cea36009`, inventoried 434 numbered iterations and the
[historical index](ITERATIONS-INDEX-pre-I170-closeout-2026-08-01.md).
Keep I164 and I404 paused, I249 planned, and I277, I302 and I318 in
Review. Preserve active I324 and its Git decision blocker, I363 in
progress, and active I424, I442 and I443 with their existing owners.
No standalone Blocked header. The signed store, Vertex, Git approval,
Search and native highlights PRs (#1445, #1541, #1605, #1606, #1617)
have distinct scopes. Recheck shared files and claims before merge.

Select [TOOL-036](../backlog/active/TOOL-036-command-output-retention.md)
for [#1614](https://github.com/wjhuang88/talos/issues/1614). Build on [I383](I383-tool-output-continuation.md) and
[ADR-175](../decisions/175-command-output-retention.md). Preserve
capture limits, background behavior, permission defaults and durable
formats. No replay, remote storage, release or plugin changes.

## Execution plan

Work mode: Standard. Deferred validation tracker: None.

The sole maintainer authorized this isolated parallel iteration on
2026-12-30, including branch creation and cleanup, commits, pushes,
PRs, Issue updates, independent Agent reviews and delegated merges after
all gates pass. Separate the merge decision from the reviews. Use only
synthetic data, local providers, Rust 1.99.0 and the locked dependency
graph. Limit local builds to two Cargo jobs per environment within the
session budget. No paid services or production credentials.

| Stage | Deliverable and verification | Recovery |
|---|---|---|
| A | Verify the merged claim, branch there or later and reproduce both losses in [the acceptance cases](../backlog/active/TOOL-036-command-output-retention.md#acceptance). | Resolve competing claims before implementation. |
| B | Implement bounded progress, release, optional temporary storage and host registration. Run focused Agent and Runtime tests including permission, cleanup and concurrent reads. | Preserve existing unfinished pages on any admission failure. |
| C | Exercise counted built-in and SDK turns. Document errors, quotas and opt-in in both root READMEs and the Runtime SDK contract. | Record missing evidence in TOOL-036 and keep it open. |
| D | Review staged changes, run both governance validators and `./scripts/release_preflight.sh` including locked workspace checks, Clippy and tests. Verify exact revision CI and independent technical, API and security reviews before merge. | Batch fixes locally and repeat checks and review on the new revision. |
| E | Verify merge parents, tree and main checks. Record the existing implementation SHA in both owners, then sync indexes, Board, matrix and Issue. Verify closeout on main before cleanup. | Keep the Issue open until acceptance is verified. |

Keep per-stage logs in the isolated workspace outside tracked files.
Resume at the first unmet gate after checking remote ownership and the
last verified tree. Disable spill on storage problems. Roll back code
with a reviewed revert, expire affected turns and never replay commands
to reconstruct a report.

## Implementation and validation

At `8f5b88afc` the original FIFO lost a saved offset of 3744 in both
synthetic cases. One used 19,470 UTF-8 bytes followed by eight reports.
The other used two reports of about 2,200,000 bytes each. The merged
claim passed [main CI](https://github.com/wjhuang88/talos/actions/runs/52716517248).

- [Counted Linux turns](../../crates/talos-agent/src/command_output/pressure.rs)
  use built-in exec and shell plus two differently named wrappers. Each
  case checks the head and tail of both streams, appends once to a
  counter, saves the first cursor, issues eight
  more commands or two large captures, and compares every reconstructed
  byte to the original report. All 16 combinations passed, including
  explicit refusal at the memory limit and protected spill. Only the
  fixture sets a larger exec stream budget for byte pressure.
- [Storage tests](../../crates/talos-agent/src/command_output/storage/tests.rs)
  cover gaps, duplicate and overlapping ranges, release, simultaneous
  reads and migration, file and byte exhaustion, short reads, an invalid
  temporary directory, cancellation and child exit without destructors.
  [Agent sessions](../../crates/talos-agent/src/command_output.rs)
  verify reader and producer revocation, hook changes and both history
  formats. A wrapper's projected stream lengths must match before a
  split preview can use them.
- [SDK tests](../../crates/talos-runtime/tests/i444_command_output.rs)
  exercise a wrapper without built-ins, denial of release, scope changes,
  later turns and a separate session. A replacement loses the registration.
  The [external fixture](../../tests/fixtures/runtime-sdk-external/src/api_surface.rs)
  compiles the public methods through `talos-runtime` alone. Both external
  lockfiles include the existing `tempfile` version. Cargo also removed
  a stale `talos-memory` edge and package from the browser fixture,
  reproduced independently on the unchanged base.
- Initial workspace preflight exposed a Bash preview regression when
  no permission pipeline was present. Preserve supervised step ranges
  independently from permission to retain. The existing
  `bash_compression_keeps_both_large_streams_and_capture_loss` test
  passed unchanged after the fix. An intermittent prefix-refresh failure
  also reproduced on the unchanged claim base on run four. Leave that
  checkpoint test intact and require a green full rerun. The existing
  CLI test caught a change to the approval text. Preserve the read
  prompt and identify a release separately. Reproduce with
  `cargo test --locked -p talos-cli --test responses_agent shell_utf8_preview_and_continuation_through_real_cli`.
- Independent pre-review led to preserving timed-out sandbox trailers,
  rejecting producer identity changes in hooks and checking the original
  host scope after both result hooks. Carry the admitted revision across
  reader and source approvals, including an interactive `AlwaysApprove`,
  and atomically commit delivery only while it remains current.
  Test changes between checks and during reads and releases, provider
  diagnostics and the case where two spills free room for source data.
- Integrated [#1617](https://github.com/wjhuang88/talos/pull/1617)
  at `5a628f34d`. Windows MSVC 1.99.0 passed 12 Agent cases and the
  interactive SDK test. Linux coverage additionally includes counted
  commands and session tests. Reproduce with
  `cargo test --locked -p talos-agent --lib command_output`,
  `cargo test --locked -p talos-runtime --test i444_command_output` and
  `cargo test --locked -p talos-runtime --lib command_output`. Keep
  workspace preflight and platform results with the reviewed revision.
  The real CLI passed on Linux and native Windows with an isolated
  CPython 3.14.4 on the test process path. The Windows Store alias
  alone could not run the Python fixture.
- Refreshed the base through #1606 and #1605 at `c3dfe8b5f`.
  The new HumanOnce response channel is separate from ordinary
  admission. Recheck the full workspace, the two SDK checks and
  native Windows before submission. Verify the merge before recording
  completion. Production capture budgets remain unchanged.
- Integrated the I443 implementation and closeout through `c2d4659f0`.
  Keep its completed matrix row and execution lessons. A second
  intermittent equal-length rewrite test in `talos-session` reproduced
  on unmodified `c3dfe8b5f`. Neither history test was changed or waived.
- The first [implementation](https://github.com/wjhuang88/talos/pull/1621)
  at `27f9f4338` passed [CI](https://github.com/wjhuang88/talos/actions/runs/52753874828).
  Both [technical](https://github.com/wjhuang88/talos/pull/1621#issuecomment-8226213035)
  and [security](https://github.com/wjhuang88/talos/pull/1621#issuecomment-8226214336)
  reviews found a file lifetime issue. With all eight files in use and
  the only blocking worker busy, a Windows test reproduced a new spill
  attempt after a timed-out seek and release. Guard reads and writes
  together. Timeout or cancellation disables new spills for this turn,
  even after another read succeeds. Verify the failed page leaves a gap,
  the released reference expires, and memory remains usable. Recheck
  the combined tree with the I442 and LANG-004 documentation from
  `d7895c1e3` before resubmitting.
- After the fix in `390e81d3a`, all eight storage tests passed on
  Windows MSVC. The timeout test failed before the fix and passed
  with the same worker blocked. A separate cancellation test drops
  the guarded operation while it is pending. The integration at
  `618255572` preserved the added and removed lines of both branches,
  including both sets of lessons in `EVOLUTION.md`.

## Handoff checkpoint

- Stage D is in Review. Continue [#1621](https://github.com/wjhuang88/talos/pull/1621)
  on `feat/i444-command-output`. The last code change is `390e81d3a`.
  `7a78eafb60801ececc85cf32ebe653aa244855d1` includes the integration
  with `d7895c1e3` and the Windows reproduction record.
- On `7a78eafb6`, both governance validators and the scale check passed
  with two existing Search warnings. Native Windows passed all 14
  `cargo test --locked -p talos-agent --lib command_output` tests and
  the `talos-runtime` integration test `i444_command_output`.
- First verify the current PR head, target, ownership and feedback.
  Keep @wjhuang88 responsible until any successor claim is effective.
  Run the focused commands above, the real CLI and
  `./scripts/release_preflight.sh` on the revision to be reviewed.
  The previous green preflight and CI belong to the first revision.
- Obtain fresh technical/API and security/permission reviews of the
  timeout fix and all acceptance cases, passing checks and a separate
  merge decision for the current head and base. Follow stages D and E.
  Keep #1614 open pending verification on main and the owner closeout.

## Resumption on Linux

On 2026-12-31, @wjhuang88 continued with Codex / GPT-6 under the
[same claim](https://github.com/wjhuang88/talos/pull/1618) and authorization.
The Work Slice and responsible actor are unchanged. Resumed stage D in
[#1621](https://github.com/wjhuang88/talos/pull/1621#issuecomment-8226737501) from `fb6f9c945ce1663d6780131626c6eb6a7a6cd6be`.
Integrated main `581c0736c` in `192d97957` and verified that
both sets of documentation changes survived.

- On the handoff revision, Rust 1.99.0 passed 23 Linux Agent cases,
  the Runtime registration and SDK integration tests, the real CLI
  and the unchanged Bash preview regression with `--locked`.
- In isolated copies, the same blocked-worker test failed on
  `27f9f4338` when release allowed another spill attempt. It passed
  on the corrected code. Three rounds of a Linux descriptor check
  covered both timeout and cancellation. The unlinked file remained
  open after release until the queued seek drained. Every new spill
  was refused, including after a successful read of another file.
  Free memory still accepted a report.
- The 16 counted Linux cases each ran the source once. After entry
  or byte pressure, the saved offset of 3744 led to a byte-for-byte
  match across five pages. Extra measurements stayed outside the PR.
- Resume with the integrated revision's focused tests, locked workspace
  preflight, governance checks and CI. Recheck both first-round findings
  in independent technical/API and security/permission reviews. Record
  the separate merge decision only after all gates pass, then follow
  stage E. Keep any unmet gate with TOOL-036.

### Provider metadata follow-up

The independent technical/API and security/permission reviews of
`b03dd24dd` confirmed the quota fix. Security review also found that
a custom provider could echo a reference in the tool origin displayed
by SDK clients. The [SDK test](../../crates/talos-runtime/tests/i444_command_output.rs)
reproduced the leak in progress events before the correction. It now
checks the MCP server and all three plugin labels directly, including
a normal server name. Only the descriptive strings are projected.
The registered tool still supplies the permission context. The same
test and the Agent diagnostic, private text and provenance cases passed
after the fix. Repeat all stage D checks on the corrected head.

## Verified merge

Completion Commit: 1c99a66f57842a1473b78497a0f3524dd15e3cd0

On 2026-12-31 (Asia/Shanghai), [#1621](https://github.com/wjhuang88/talos/pull/1621) merged with parents
`581c0736cd39433b910e82ed404d036c4fc715d4` and
`50e5e5a2ebddaa2f7e0a26c7f84323df1dbf526a`.
The merge tree `decf8abca087bf25882cba8d6e2f8b2fbc1150ec`
matched the reviewed head and GitHub preview. Two independent Agents
using the same maintainer account verified both original findings
and the provider metadata correction. The maintainer delegated the
merge decision separately.

- On the final head, Rust 1.99.0 passed the locked Linux preflight
  including Clippy, 6,618 workspace tests excluding nested counts,
  the external SDK fixtures and SQLite. The existing child-only
  fixture ran through its parent. Both history rewrite tests passed
  unchanged. Both governance validators passed with two existing
  Search warnings.
- All 16 Linux combinations ran the original command once and
  recovered the exact UTF-8 report over five pages from the saved
  cursors. Eight additional public SDK wrapper cases checked events,
  tracing, reopened history and handle cleanup. Three rounds each of
  timed-out and cancelled seeks reproduced the delayed handle close
  without reopening file admission. [Interrupted file creation and writes](https://github.com/wjhuang88/talos/pull/1621#issuecomment-8228902011)
  also left spill disabled. Existing pages and free memory stayed usable.
- All 22 [PR checks](https://github.com/wjhuang88/talos/actions/runs/52800490692) passed, including
  [Windows](https://github.com/wjhuang88/talos/actions/runs/52800490692/job/163464683062) and
  [macOS](https://github.com/wjhuang88/talos/actions/runs/52800490692/job/163464625856).
  [Attempt one](https://github.com/wjhuang88/talos/pull/1621#issuecomment-8229662234)
  failed on a Linux language bundle download and two macOS highlighting
  assertions. Both jobs and the dependent gate passed on retry with
  the same SHA and unchanged limits. CPU throttling reproduced both
  assertions on the unchanged Linux base. The remote causes remain unknown.
- [Main CI](https://github.com/wjhuang88/talos/actions/runs/52815983252) verified and reused the same
  tree's PR results. Six jobs passed and nine were skipped by routing.
  On the merge commit, all 39 focused tests passed again, including
  the Agent, SDK, real CLI, Bash preview and redaction cases.

Stage D passed with no deferred acceptance. For stage E, verify this
closeout and its checks on main before closing #1614 and cleaning up
the two branches. Temporary files require a trusted local filesystem
and offer no secure erasure. On regression disable spill, expire the
affected turns and review a revert. Never replay the source command.
