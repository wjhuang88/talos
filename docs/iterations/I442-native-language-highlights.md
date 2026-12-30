# I442 Render overlapping native highlights

> Document status: Active
> Published plan date: 2026-12-30
> Planned objective: Resolve duplicate and nested native captures and verify the migration contract.
> MVP deliverable: Render Python function names in a native TUI without losing source text or accepting malformed guest output.

[LANG-004-G](../backlog/active/LANG-004-G-native-language-highlights.md)
· [#616](https://github.com/wjhuang88/talos/issues/616)
· [ADR-173](../decisions/173-native-language-highlights.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-G normalize overlapping native highlights and verify the language migration requirements |
| Claimed At | 2026-12-30 |
| Source Issue | #616 |
| Governance Claim PR | #1612 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer requested completion of #616 after I439. Require independent Agent review and a separate delegated merge decision on each verified head. |
| Implementation PR | Not started |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Verify native rendering, strict guest handling and the #616 acceptance checklist on main before closing this child. |

Both claim and activation take effect only on the reviewed [#1612](https://github.com/wjhuang88/talos/pull/1612) merge into main.

## Selection

The 2026-12-30 inventory at `84a58e8ec` covers 432 numbered
iteration files. The [historical index](ITERATIONS-INDEX-pre-I170-closeout-2026-08-01.md)
marks I001 through I007 complete. Retain I164 and I404 as paused.
Defer I249 in Planned. Leave I277, I302 and I318 in Review.
Keep I324 active with its Git decision block, I363 in progress and
I424 active with their existing owners. No separate Blocked header.
Open PRs cover signed store locks (#1445), Vertex (#1541), Git approval
(#1605) and a Search claim for I441 (#1606). Recheck the shared
indexes and ownership before merging.

The migration through [I439](I439-language-distribution-footprint.md#verified-merge)
is complete. Select the [remaining native capture work](../decisions/121-explicit-language-routing.md)
under [LANG-004](../backlog/active/LANG-004-language-provider-composition-migration-closure.md#delivery-sequence-for-616).
Parent claim #1535 covers coordination.

## Execution plan

Work mode: Standard. Deferred validation tracker: None.

Follow the [acceptance tests and exclusions](../backlog/active/LANG-004-G-native-language-highlights.md#acceptance).
Start a separate implementation worktree at the effective claim or later.
Each step depends on the previous one. Save logs and the last checked
commit outside the worktree. Resume at the first unmet check.

| Step | Deliverable and gate | Recovery |
|---|---|---|
| A | Compare the original native results with the documented samples. Require a failing regression on the baseline. | Identify the actual overlapping ranges before changing the adapter. |
| B | Normalize only native captures and exercise the TUI and malformed inputs. Compare feature graphs, no-grammar and compatibility builds. | Keep the source readable. Reject unsafe results and investigate any lost valid capture. |
| C | Verify installed and explicit routes, run host acceptance and publish the guide and issue checklist. | Record any unsupported case with its actual owner. Keep #616 open for unmet migration requirements. |
| D | Review the staged diff, run both governance validators and locked preflight, check native CI and verify the merged result. | Keep failures in Review. Recheck feedback, ownership, the reviewed revision and merge tree before any new decision. |

Use Rust 1.99.0 and locked Cargo checks, tests, Clippy and
`./scripts/release_preflight.sh`. Use isolated profiles and local copies
of the reviewed packages. Run large builds sequentially with three
Cargo jobs and a 12 GiB memory limit within this session. The maintainer
requested completion of #616. Use the repository PR and CI workflow
with an independent technical, API and security assessment and a separate
delegated merge decision. No new paid service, destructive operation,
publication, user profile, root README or plugin repository change.

Keep the earlier distribution measurements tied to their revisions.
Update the Story, iteration, parent and derived views in that order.
Report results in #616. Keep remaining release and query limitations
visible in the [guide](../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md).
