# I431 Choose language analysis for scripts

> Document status: Active
> Published plan date: 2026-12-29

[LANG-004-E2](../backlog/active/LANG-004-E2-script-languages.md)
· [#616](https://github.com/wjhuang88/talos/issues/616)
· [ADR-166](../decisions/166-script-languages.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-E2 separate Bash, PowerShell, Lua, PHP and Ruby grammars from the standalone CLI |
| Claimed At | 2026-12-29 |
| Source Issue | #616 |
| Governance Claim PR | #1572 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer directed continued retirement under #616. Require independent Agent review and a separate delegated merge decision on each verified head. |
| Implementation PR | Not started |
| Last Updated | 2026-12-29 |
| Handoff / Release Condition | Verify the installed merge per language and record its commit. Leave #616 and plugin #197 open. |

Both claim and activation take effect only on the reviewed [#1572](https://github.com/wjhuang88/talos/pull/1572) merge into main.

## Selection

Inventory on 2026-12-29 at `d24ed4aab` covers 421 numbered iteration
files. The [historical index](ITERATIONS-INDEX-pre-I170-closeout-2026-08-01.md)
records I001 through I007 as complete. Keep I164 and I404 paused,
defer I249, retain I277, I302 and I318 in Review and preserve I324's
Git decision block. No additional Blocked header. Leave I363, I424
and I430 with their actors. Reserve I428 for Search #1562. No overlap
with #1445, #1541 or #1570. Recheck owners, shared documents and
the target before merging.

[I425](I425-go.md#verified-merge) and [I429](I429-compiled-languages.md#verified-merge)
are complete. [Producer group 5](https://github.com/wjhuang88/talos-plugins/blob/b000f59deb5c3ceb26023785f9852d8e77e73aab/docs/tasks/language-migration.md#inventory-on-2026-12-27)
can use the existing direct selector while TypeScript remains available
for mixed projects. The #1535 claim covers coordination. Leave the
other eight releases, both previews, YAML and the final matrix under
#616. Leave shell execution and PowerShell tool behavior with their
existing owners.

## Execution plan

Work mode: Standard. Deferred validation tracker: None.

Deliver separate direct packages for Bash, PowerShell, Lua, PHP and
Ruby in the standalone CLI and TUI. Apply the [acceptance checks](../backlog/active/LANG-004-E2-script-languages.md#acceptance)
in the order below. Each step depends on the previous one.

| Step | Deliverable and verification | Recovery |
|---|---|---|
| A | From the effective claim, extend talos-plugin pins, CLI management and TUI consent. Check every refusal and offline reinstallation. | Retain the earlier profile and native controls. |
| B | Compare real guests with native analysis for every ID. Verify lifecycle, permission counts, mixed sessions and failure isolation. | Resolve unexplained differences before changing distribution. |
| C | Enable independent native options and verify the standalone and embedded builds. Compare sizes and actual recovery. | Retain any grammar that fails acceptance. |
| D | Update the guides and owners, review the complete patch, verify CI and install the merge. | Record any failing row here and resume at that row. |

Use a separate implementation branch after claim merge. Limit each
build to three jobs. Use Rust 1.99.0, locked tests, the language host
suite, both governance validators and `./scripts/release_preflight.sh`
including workspace tests. Require independent technical, API and
security review, CI on the candidate and a separate merge decision.
Recheck current ownership, feedback and the actual tree.

Use temporary profiles, local fixtures and public GitHub assets.
No paid services, personal configuration changes, guest production,
signed store changes, trust changes, tags or release. Retry transient
failures on unchanged inputs. Revalidate changed candidates. Append
evidence here, then synchronize the Story, derived views and #616.
Resume at the last verified commit.
