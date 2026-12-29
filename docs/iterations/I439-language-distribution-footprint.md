# I439 Verify language distribution and footprint

> Document status: Active
> Published plan date: 2026-12-30
> Planned objective: Compare native and optional language support after the last default grammar moved.
> MVP deliverable: Run the installed language checks offline and compare build and package sizes.

[LANG-004-F](../backlog/active/LANG-004-F-language-distribution-footprint.md)
· [#616](https://github.com/wjhuang88/talos/issues/616)
· [ADR-172](../decisions/172-language-distribution-footprint.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-F verify the default language distribution and measure native and installed sizes |
| Claimed At | 2026-12-30 |
| Source Issue | #616 |
| Governance Claim PR | #1601 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer directed continued retirement under #616 after publication of the language packages. Require independent Agent review and a separate delegated merge decision on each verified head. |
| Implementation PR | Not started |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Verify the matrix, offline installation and size comparisons on main. Leave #616, plugin #197 and TOOL-008 open. |

Both claim and activation take effect only on the reviewed [#1601](https://github.com/wjhuang88/talos/pull/1601) merge into main.

## Selection

Inventory on 2026-12-30 at `8f39afcf8` covers 430 numbered iteration files.
The [historical index](ITERATIONS-INDEX-pre-I170-closeout-2026-08-01.md)
marks I001 through I007 complete. Leave I164 and I404 paused.
Defer I249 in Planned and keep I277, I302 and I318 in Review. I324 remains active
with its Git decision block. No separate Blocked header. Retain I363,
I424, I435 and I436 with their existing owners. The three open PRs
cover signed store locks (#1445), Vertex (#1541) and Search records
(#1596). None owns the language distribution matrix. Recheck the shared indexes
and open work on the current main revision before merge.

[Go](I425-go.md#verified-merge) and the six E steps through
[I438](I438-rust-python-native-options.md#verified-merge) are complete.
Select the ready F child of [LANG-004](../backlog/active/LANG-004-language-provider-composition-migration-closure.md#delivery-sequence-for-616).
Claim #1535 covers coordination.

## Execution plan

Work mode: Standard. Deferred validation tracker: None.

Follow the [five acceptance rows](../backlog/active/LANG-004-F-language-distribution-footprint.md#acceptance).
Use a separate worktree from the effective claim on main. Verify the
inputs and standalone baseline first. The native comparisons in A can
then run alongside B. C requires both sets of results. D follows C.
Keep local checkpoints and resume from the last verified revision.

| Step | Output and gate | Recovery |
|---|---|---|
| A | Verify both sets of reviewed files and build identities. Compare the empty CLI, each native switch, common eight and full set. | Keep targets separate and repeat any unmatched configuration. |
| B | Add an explicit local input to the host suite. Check the installed table and totals, refusal cases, consumer fixtures and online control. | Preserve default online checks. Reject incomplete inputs without a download. |
| C | Publish the distribution and download guides and compare all six TOOL-008 criteria with actual features and tests. | Record discrepancies and retain the original target. |
| D | Review the diff, run preflight and CI and repeat installation on main. Record evidence in both owners, parent, derived views and #616. | Repeat affected checks after changes. Leave failures in Review and resume at the first unresolved check. |

Use pinned Rust 1.99.0, three build jobs and locked Cargo commands.
Keep the local run within the session window. Bound each build group
to 12 GiB and run the long release builds in sequence.
Check debug and release diagnostics, feature graphs, CLI and TUI
consumers and `talos-tools` with default, all and explicit native
features. Run the host suite, both governance validators and
`./scripts/release_preflight.sh` with workspace tests. Require
independent technical, API and security review, CI for the final head,
current ownership, feedback and tree checks and a separate delegated
merge decision.

Use temporary profiles and read-only inputs. Keep Bash and host
utilities confined to the existing Unix validation path. Without the
required local tools, report the check as unavailable. Reconsider the
script when an equivalent portable harness exists. Use public assets
and the existing GitHub review workflow. No paid services, user data
changes, destructive operations, release, tags or permission changes.
Keep the CLI, runtime, trust rules, root guides and production package
selection unchanged. Record failures before retrying unchanged inputs.
Leave query limits with #616 and independent size goals with TOOL-008.
