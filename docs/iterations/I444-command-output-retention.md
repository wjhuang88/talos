# I444 Keep paged command output available in the current turn

> Document status: Active
> Published plan date: 2026-12-30
> Planned objective: Protect unfinished foreground output across entry and byte pressure.
> MVP deliverable: Run a command once and recover its full captured UTF-8 report from the original cursors in built-in and SDK chat.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | TOOL-036 protect unfinished foreground command output and offer authorized paging to SDK wrappers |
| Claimed At | 2026-12-30 |
| Source Issue | #1614 |
| Governance Claim PR | #1618 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer authorized #1614. Require independent technical, API and security Agent reviews, passing checks and a separate delegated decision for each merge. |
| Implementation PR | Not started |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Verify counted built-in and SDK cases, permission and cleanup evidence on main before closing #1614. |

Claim and activation take effect when [#1618](https://github.com/wjhuang88/talos/pull/1618) merges into main.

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
