# I443 Recover a remote MCP connection before a tool call

> Document status: Complete
> Published plan date: 2026-12-30
> Planned objective: Let the same host make a fresh call when a remote session ends and prevent automatic replay after possible delivery.
> MVP deliverable: Run Talos with a loopback MCP server, lose a session and complete a new authorized call with exactly one dispatch.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | MCP-004 recover remote MCP sessions before dispatch and preserve per-call delivery evidence without replay |
| Claimed At | 2026-12-30 |
| Source Issue | #1611 |
| Governance Claim PR | #1615 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer authorized #1611. [Technical and API review](https://github.com/wjhuang88/talos/pull/1619#issuecomment-8218605081), [security and permission review](https://github.com/wjhuang88/talos/pull/1619#issuecomment-8218605970) and the [delegated merge decision](https://github.com/wjhuang88/talos/pull/1619#issuecomment-8219830537) cover `d7b3e2039` against `c3dfe8b5f`. All 12 applicable checks passed. |
| Implementation PR | #1619 |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Verified the merged client and host outcomes. Close #1611 after both completion records reach main and pass CI. No release. |

The [#1615](https://github.com/wjhuang88/talos/pull/1615) merge activated I443 on main at `3cea36009`.

## Selection

At `8400a58db`, checked 433 numbered iteration files and the
[historical index](ITERATIONS-INDEX-pre-I170-closeout-2026-08-01.md).
Keep I164 and I404 paused, defer I249 and retain I277, I302 and I318 in
Review. Preserve I324 with its Git decision block, I363 in progress and
I424 and I442 active with their owners. No separate Blocked header.
The signed-store, Vertex, Git approval and proposed I441 Search changes
(#1445, #1541, #1605 and #1606) have separate scopes. Recheck their
shared indexes before each merge.

Select the ready [MCP-004 Story](../backlog/active/MCP-004-remote-transport-recovery.md)
from [#1611](https://github.com/wjhuang88/talos/issues/1611). The
[MCP-003 transport](../tasks/rmcp-client-session-migration.md) is complete.
Keep its SDK, stdio ownership, startup discovery and permission policy.
Use [ADR-174](../decisions/174-mcp-remote-recovery.md) and the
[counted acceptance cases](../backlog/active/MCP-004-remote-transport-recovery.md#acceptance).
No general retry framework, live registry edits, external test service or release.

## Execution plan

Work mode: Standard. Deferred validation tracker: None.

On 2026-12-30 the maintainer authorized this isolated parallel iteration,
topic commits and pushes, PRs, Issue updates, independent Agent reviews
and delegated merges after all checks pass. Record technical and protected
review separately from each merge decision. No other maintainer is available.

Proceed in order in an isolated checkout. Preserve command logs outside
the repository and record the last verified revision at each stage.
Resume from the first unmet gate after verifying ownership.

| Step | Output and gate | Fallback |
|---|---|---|
| A | Verify the claim on main. Branch there or later. Count the baseline failure on loopback. | Reconcile overlapping work before selection. |
| B | Recover remote sessions, check tool bindings and expose per-call delivery evidence. Run `cargo test --locked -p talos-mcp` with cancellation and concurrent callers. | Treat uncertain delivery conservatively. Reproduce failures before changing the design. |
| C | Verify the actual `talos` binary with a local provider and MCP peer. Update both root READMEs, client docs and owner records. | Keep any missing runtime evidence in Review. |
| D | Run both governance validators, pinned `./scripts/release_preflight.sh` including locked workspace check, Clippy and tests, and review the staged changes. Verify CI and independent technical, API and security reviews for the submitted revision. | Batch corrections locally, repeat the checks and obtain fresh review. |
| E | Verify merge parents, tree and main checks. Record the implementation SHA in both owners, synchronize the backlog, iteration index, Board and Issue matrix, then close #1611 after the reviewed closeout merges. | Keep the Issue open until all acceptance evidence is verified. |

Use Rust 1.99.0, three local Cargo jobs and an 11 GiB memory cap for large
builds within this session. No paid service, deployment, production data,
credential changes or destructive work. Keep unresolved items in MCP-004.
For rollback, disable the affected remote configuration while reviewing a
revert. Check any uncertain effect at the server before another invocation.

## Baseline observations

On Linux at `8400a58db`, an isolated `talos --print --no-context` with
a loopback chat provider received two distinct model calls. On a
session-bearing 404 the remote fixture received arguments 1, 1, 2 in
order, with no listing on the replacement. This also occurred when the
replacement removed the read-only hint. With write classification at
startup the same CLI denied the request and the fixture received zero
calls. Disconnect after receipt produced a generic transport failure.
A separate single-threaded dispatcher probe polled one HTTP call once
and dropped it before yielding. Both that call and a later control
reached the fixture. These baseline observations require regression
checks on the candidate.

## Local verification

On 2026-12-30, verified [#1615](https://github.com/wjhuang88/talos/pull/1615)
on main at `3cea3600999b1ad75dd95e666f62f2d7610b7d1e` and branched
from that merge. Local review exposed a stale list after an interrupted
refresh and an ambiguous observation after cancellation. Reproduced
both before correcting them.

- `cargo test --locked -p talos-mcp` passed 133 tests on Linux with
  Rust 1.99.0. All 29 recovery tests passed. Both SSE endpoint modes
  served inputs 1, 2 and 3 with one replacement after EOF. Twenty
  concurrent callers shared one replacement. A second configured
  connection on the same URL made progress independently.
- Counted HTTP expiry on POST, listener and response stream. Counted
  effects separately from requests and hooks. A late failure left the
  new session intact. Checked cancelled callers, stalled setup,
  abandoned POSTs, partial listings, duplicate names, identity, schema,
  description and read-only changes. Unchanged tools remained usable.
- `cargo test --locked -p talos-cli --test mcp_remote_recovery`
  passed all four loopback cases. A separate binary probe saw zero
  calls on denial. Expiry produced inputs 1 and 2 with only effect 2.
  A changed read-only hint stopped input 2. A lost reply produced one
  effect and an unknown outcome. A dispatcher probe that dropped a
  queued call before yielding sent only the later control.
- Locked Clippy with warnings denied passed for MCP including tests
  and for the CLI fixture. Locked client documentation built.
- Repeated the 29 cases ten times with six test threads. An external
  four-thread Rust host retained the discovered adapters for 12
  expiries. On each new session 24 simultaneous calls shared one
  handshake and listing. Alternating the read-only hint for one tool
  yielded 72 unsent calls. The peer received 228 unique tool requests
  with 216 replies and 12 expired calls of unknown outcome.

## Candidate correction

The [first Windows workspace job](https://github.com/wjhuang88/talos/actions/runs/52717810590/job/163157196209)
for [#1619](https://github.com/wjhuang88/talos/pull/1619) passed the CLI
case and all 29 recovery tests. An existing truncated-body test saw
an initialization timeout in place of the listing error. On Linux an
immediate connection refusal could mask the same extra handshake.

Reproduced the error with the peer still listening. Restrict repeating
a failed listing to one observed session expiry. Other errors keep their
original diagnostics. A separate call can still recover. The original
offline test and the new explicit and implicit listing cases now pass
unchanged deadlines. Locked Linux MCP passed 134 tests. All 30 recovery
cases passed ten runs with six test threads.

## Verified merge

Completion Commit: 987282f7f7c9d329b293294f90fe9e6001d4c200

On 2026-12-30, [#1619](https://github.com/wjhuang88/talos/pull/1619) merged with parents
`c3dfe8b5f98bf2185c0675fff0c38389088f526c` and
`d7b3e20396a6ac60c7303725204cff1256de5d89`.
The merge tree `c8baa1ba30598a651e4fbf56eaa7799ff99e3a47`
matched both the reviewed candidate and the GitHub preview. Two
independent Agents reviewed the code under the shared maintainer account.
The delegated decision was separate. [All 12 selected checks](https://github.com/wjhuang88/talos/actions/runs/52735034861)
and [main CI](https://github.com/wjhuang88/talos/actions/runs/52743405163) passed.

- Pinned Linux preflight passed 6,601 workspace tests excluding nested
  counts, plus the external SDK and SQLite fixtures. Both governance
  validators passed with two existing Search claim warnings.
- [Native Windows](https://github.com/wjhuang88/talos/actions/runs/52735034861/job/163215292593)
  ran the original partial-body case, all 30 recovery tests and the CLI
  permission fixture successfully. The locked MSVC cross-check included
  the MCP tests. It reported the existing unused `execute_with_start_evidence`
  method in `talos-tools`.
- On the merge commit, reran the locked MCP suite (134 passed) and the
  real CLI test. Denial sent zero tool POSTs. Expiry sent inputs 1 and 2
  with only effect 2. A changed read-only hint withheld input 2. Losing
  the reply after one effect reported an unknown outcome.
- A dropped queued call left only the control request. The four-thread
  host repeated 12 expiries with 24 callers, 13 handshakes, 13 lists,
  216 replies, 72 unsent calls and 12 unknown outcomes. The peer counted
  228 distinct tool POSTs and no duplicates. Four hook calls remained
  separate from two observed outer calls.

Step D passed on the correction. For step E, close #1611 once
the completion records and their checks are verified on main. No deferred
acceptance. For a regression, retain the session and delivery observations,
disable the affected remote configuration and review a revert. A missing
reply never proves whether the server performed the operation.
