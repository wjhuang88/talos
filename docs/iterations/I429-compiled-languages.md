# I429 Separate language packages for C, C++, Java, Kotlin, C#, Dart and Swift

> Document status: Active

[LANG-004-E1](../backlog/active/LANG-004-E1-compiled-languages.md)
· [#616](https://github.com/wjhuang88/talos/issues/616)
· [ADR-165](../decisions/165-compiled-languages.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-E1 separate C and C++ and five application language grammars from the standalone CLI |
| Claimed At | 2026-12-28 |
| Source Issue | #616 |
| Governance Claim PR | #1565 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer directed continued retirement under #616. Require independent Agent review and a separate delegated merge decision on each verified head. |
| Implementation PR | Not started |
| Last Updated | 2026-12-28 |
| Handoff / Release Condition | Verify each selected language on main and record the implementation commit. Keep #616 and plugin #197 open. |

Both claim and activation take effect only on the reviewed [#1565](https://github.com/wjhuang88/talos/pull/1565) merge into main.

## Selection

Inventory of 419 numbered iterations at `3173bdbc9` on 2026-12-28.
Retain I164 and I404 paused, I249 deferred, I277, I302, I318 and I426
in Review and I324 blocked on the Git decision. No separate Blocked
header. Leave I363, I424 and I427 with their actors. I426 has an
independent closeout in #1564. Reserve I428 for Search #1562. Keep the
signed store draft #1445, site and Computer work separate. Recheck
parallel ownership, shared files and the current target before merging.

[I425](I425-go.md#verified-merge) completed the required pilot. The
[producer groups](https://github.com/wjhuang88/talos-plugins/blob/b000f59deb5c3ceb26023785f9852d8e77e73aab/docs/tasks/language-migration.md#inventory-on-2026-12-27)
3 and 4 can use independent grammar switches while TypeScript remains
a native mixed-project control. #1535 owns coordination only. Leave
the other groups, Rust and Python, YAML and the final matrix with #616.

## Execution plan

Work mode: Standard. Deferred validation tracker: None.

Deliver explicit installation and offline recovery for seven direct
packages in the standalone CLI and TUI. Follow [the acceptance rows](../backlog/active/LANG-004-E1-compiled-languages.md#acceptance)
in order of the steps below. Each step requires its predecessor.

| Step | Deliverable and check | Recovery |
|---|---|---|
| A | From effective main, extend direct identity and validation in talos-plugin and installation in talos-cli. Exercise the private talos-tui panel and rejection paths. | Preserve existing choices and native controls. |
| B | Compare selected C and C++ with native results. Repeat separately for Java, Kotlin, C#, Dart and Swift. Verify the installed profile, restart and mixed use. | Investigate any dispatch or output mismatch before retirement. |
| C | Isolate the grammar features in talos-text, talos-cli and talos-runtime. Compare profiles, cost and restoration for each ID. Verify the resulting CLI and embedded hosts. | Retain native support where checks fail. |
| D | Update guides and owners, run local and remote gates, then verify the merge before closing this child. | Record a failing step here and resume there. |

Use an isolated governance worktree and a separate implementation
branch from the effective claim. Use Rust 1.99.0 with locked builds
and focused tests, the host language script, both governance validators
and `./scripts/release_preflight.sh` including workspace tests. Require
independent technical, API and security review, exact-head CI and a
separate merge decision. Check current base, ownership and review
feedback again before each merge.

Bound local builds to three jobs. Use temporary profiles, offline
fixtures, GitHub public assets and the project's PR and Issue workflow.
No paid services, personal profile changes, producer work, tags,
release, destructive migration or changes to publisher trust. Retry
transient failures on unchanged inputs. Revalidate changes. Append
evidence here and update the Story, indexes, Board and #616. Resume
from the last verified commit. Preserve residual work under #616.
