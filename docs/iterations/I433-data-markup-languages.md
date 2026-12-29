# I433 Choose analysis for data and markup files

> Document status: Active
> Published plan date: 2026-12-29

[LANG-004-E4](../backlog/active/LANG-004-E4-data-markup-languages.md)
· [#616](https://github.com/wjhuang88/talos/issues/616)
· [ADR-168](../decisions/168-data-markup-languages.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-E4 separate JSON, TOML, SQL, HTML, CSS and Markdown analysis from the standalone CLI |
| Claimed At | 2026-12-29 |
| Source Issue | #616 |
| Governance Claim PR | #1581 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer directed continued retirement under #616 after publication of the individual packages. Require independent Agent review and a separate delegated merge decision on each verified head. |
| Implementation PR | Not started |
| Last Updated | 2026-12-29 |
| Handoff / Release Condition | Verify each distribution decision, installed recovery and mixed results. Leave #616 and plugin #197 open. |

Both claim and activation take effect only on the reviewed [#1581](https://github.com/wjhuang88/talos/pull/1581) merge into main.

## Selection

Inventory on 2026-12-29 at `a88da4972` covers 424 numbered iteration
files. The [historical index](ITERATIONS-INDEX-pre-I170-closeout-2026-08-01.md)
marks I001 through I007 complete. Leave I164 and I404 paused,
defer I249 and retain I277, I302 and I318 in Review. I324 remains
active with a Git decision block. No separate Blocked header.
Leave I363, I424 and I428 with their current actors. No competing
claim in #1445, #1541, #1573 or #1574. I404 retains signed store
lock work. Recheck shared documentation before merging.

[I431](I431-script-languages.md#verified-merge) left ten native
grammars in the standalone CLI. [I432](I432-rust-python-releases.md#verified-merge)
verified explicit upgrades and recovery of Rust and Python. Evaluate
the [six data and markup packages](https://github.com/wjhuang88/talos-plugins/issues/197#issuecomment-8140082511)
while retaining JavaScript and TypeScript for mixed and embedded
controls. Keep the remaining four native decisions, YAML and the
final matrix under #616. Claim #1535 covers coordination.

## Execution plan

Work mode: Standard. Deferred validation tracker: None.

Deliver separate 0.1.0 packages for JSON, TOML, SQL, HTML, CSS and
Markdown through the standalone CLI and TUI. Follow the [acceptance checks](../backlog/active/LANG-004-E4-data-markup-languages.md#acceptance)
in order. Begin implementation on a separate branch after claim merge.

| Step | Deliverable and verification | Recovery |
|---|---|---|
| A | Check the six public inputs. Extend direct offers, CLI management and private consent. Exercise refusal and offline restoration. | Keep native controls and previous files. |
| B | Verify query and highlight results, application behavior, lifecycle, mixing, permission counts and limits. | Resolve unexplained differences before changing defaults. |
| C | Test the native switches individually and together. Compare default, reduced, release and embedded configurations. | Retain any grammar that fails its checks. |
| D | Update the guides and owners. Review the full diff and install the verified merge. | Record failed checks here and resume at the first pending row. |

Use Rust 1.99.0 and three build jobs per target. Run locked checks,
the installed language suite, both governance validators and
`./scripts/release_preflight.sh` including workspace tests. Require
independent technical, API and security review, CI on the submitted
head and a separate merge decision. Recheck current ownership,
feedback and the merge tree.

Use temporary profiles, local fixtures and public GitHub assets. No
personal configuration changes, paid services, guest production, trust
changes, tags or release. Retry transient failures with unchanged
inputs and revalidate changed candidates. Record the results here,
then update the Story, derived views and #616. Resume from the last
verified commit.
