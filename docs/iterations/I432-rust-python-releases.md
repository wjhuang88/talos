# I432 Install and restore Rust and Python releases

> Document status: Active
> Published plan date: 2026-12-29

[LANG-004-E3](../backlog/active/LANG-004-E3-rust-python-releases.md)
· [#616](https://github.com/wjhuang88/talos/issues/616)
· [ADR-167](../decisions/167-rust-python-releases.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-E3 offer pinned Rust and Python releases with explicit upgrade and recovery |
| Claimed At | 2026-12-29 |
| Source Issue | #616 |
| Governance Claim PR | #1578 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer directed host acceptance and direct installation of Rust and Python under #616. Require independent Agent review and a separate delegated merge decision on each verified head. |
| Implementation PR | Not started |
| Last Updated | 2026-12-29 |
| Handoff / Release Condition | Verify both public packages and recovery on the installed merge. Leave #616 and plugin #197 open. |

Both claim and activation take effect only on the reviewed [#1578](https://github.com/wjhuang88/talos/pull/1578) merge into main.

## Selection

Inventory on 2026-12-29 at `59090bfc6` covers 423 numbered iteration
files. The [historical index](ITERATIONS-INDEX-pre-I170-closeout-2026-08-01.md)
marks I001 through I007 complete. Leave I164 and I404 paused, defer
I249 and retain I277, I302 and I318 in Review. Respect I324's Git
decision block. No separate Blocked header. Leave I363, I424 and
I428 with their actors. No overlap with #1445, #1541, #1573 or
#1574. Keep the signed store lock work in I404 separate.

[I431](I431-script-languages.md#verified-merge) verified the thirteenth
standalone retirement. Before another default change, make both
[0.3.2 releases](https://github.com/wjhuang88/talos-plugins/blob/10127a8a533fd6d86bf5ecf0a44cc06b5a159bc7/docs/releases/languages-0.3.2.json)
available through the same host with explicit recovery. The same
bytes passed the [prior host checks](https://github.com/wjhuang88/talos/issues/616#issuecomment-8156830437).
Retain both native grammars and the signed previews. Keep the eight
outstanding 0.1.0 decisions, retirement of Rust and Python, YAML and
the final matrix under #616. The #1535 claim covers coordination.

## Execution plan

Work mode: Standard. Deferred validation tracker: None.

Follow the [acceptance checks](../backlog/active/LANG-004-E3-rust-python-releases.md#acceptance)
in order after claim merge. Use a separate implementation branch.

| Step | Deliverable and verification | Recovery |
|---|---|---|
| A | Compare the public archives and modules with both lists. Add fixed 0.3.2 direct offers and exact offline restoration of both versions. | Keep existing files readable and preserve exclusions. |
| B | Check CLI and private TUI consent, cancellation, replacement, restart, mixed versions, denial and removal. | Restore either public preview and recheck the previous CLI offline. |
| C | Check real consumers, unrelated languages and shared features. Verify the guides and update owners. | Resolve any change to unselected routing or signed operations before proceeding. |
| D | Review the full change and install the verified main merge on GNU and musl. | Record failures here and resume at the first unverified row. |

Use Rust 1.99.0 and up to three build jobs per target. Run locked
tests, the language host suite, both governance validators and
`./scripts/release_preflight.sh` including workspace tests. Require
independent technical, API and security review, CI on the candidate
and a separate merge decision. Recheck current owners, feedback and
the merge tree.

Use temporary profiles, local fixtures and public GitHub assets.
No personal configuration changes, paid services, publisher or
signed store changes, moving index, package production, tags or
release. Retry transient failures on the same inputs. Revalidate
changed candidates. Append evidence here, update the Story, derived
views and #616, and resume from the last verified commit.
