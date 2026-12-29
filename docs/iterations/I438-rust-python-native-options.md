# I438 Choose Rust and Python analysis

> Document status: Active
> Published plan date: 2026-12-30

[LANG-004-E6](../backlog/active/LANG-004-E6-rust-python-native-options.md)
· [#616](https://github.com/wjhuang88/talos/issues/616)
· [ADR-171](../decisions/171-rust-python-native-options.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-E6 make native Rust and Python analysis optional in the standalone CLI |
| Claimed At | 2026-12-30 |
| Source Issue | #616 |
| Governance Claim PR | #1598 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer directed continued retirement under #616 after publication of the individual packages. Require independent Agent review and a separate delegated merge decision on each verified head. |
| Implementation PR | Not started |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Verify each distribution decision, installed recovery and mixed results. Leave #616 and plugin #197 open. |

Both claim and activation take effect only on the reviewed [#1598](https://github.com/wjhuang88/talos/pull/1598) merge into main.

## Selection

Inventory on 2026-12-30 at `bab622b17` covers 429 numbered iteration files.
The [historical index](ITERATIONS-INDEX-pre-I170-closeout-2026-08-01.md)
marks I001 through I007 complete. Leave I164 and I404 paused,
I249 planned and I277, I302 and I318 in Review. I324 remains active
with its Git decision block. No separate Blocked header. Retain I363,
I424, I435 and I436 with their existing owners. The three open PRs
cover signed store locks (#1445), Vertex (#1541) and Search records
(#1596). None owns these native defaults. Recheck the shared indexes
and open work on the current main revision before merge.

[I437](I437-javascript-typescript-languages.md#verified-merge) left Rust and Python
as the last native defaults. [I432](I432-rust-python-releases.md#verified-merge)
verified 0.3.2 selection and offline preview recovery. Preserve both
and maintain the mixed-provider controls. Claim #1535 covers coordination.

## Execution plan

Work mode: Standard. Deferred validation tracker: None.

Deliver independent Rust and Python build options and installed analysis in the standalone CLI and TUI. Follow the [acceptance checks](../backlog/active/LANG-004-E6-rust-python-native-options.md#acceptance)
in order. Begin implementation on a separate branch after claim merge.

| Step | Deliverable and verification | Recovery |
|---|---|---|
| A | Check both public inputs. Verify direct and preview recovery, explicit and saved choices, private consent and offline behavior. | Keep native controls and previous files. |
| B | Verify query and highlight results, aliases, declarations, imports, lifecycle, mixed routing, permission counts and limits. | Resolve unexplained differences before changing defaults. |
| C | Test both native switches separately and together. Compare zero native grammars, release and embedded configurations. | Retain any grammar that fails its checks. |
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
