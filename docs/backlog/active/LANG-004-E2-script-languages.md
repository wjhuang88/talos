# LANG-004-E2 Separate analysis packages for Bash, PowerShell, Lua, PHP and Ruby

Status: Review

Product Story · P1 · [LANG-004](LANG-004-language-provider-composition-migration-closure.md)
· [#616](https://github.com/wjhuang88/talos/issues/616) · [I431](../../iterations/I431-script-languages.md)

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

## User outcome

People working with scripts can choose a single analysis package from
the CLI or TUI, use it offline and restore it from a local copy.
Reading a script must never run it. Preserve native build options and
the ability to read plain text without analysis.

## Required reads

- [Go](LANG-004-D-go.md#acceptance-on-main) and the [seven compiled languages](LANG-004-E1-compiled-languages.md#acceptance-on-main)
  established host checks for direct distribution.
- [Default policy](../../decisions/076-language-provider-default-distribution-policy.md),
  [direct files](../../decisions/153-direct-releases.md), [Go distribution](../../decisions/163-go-language-distribution.md)
  and the [script decision](../../decisions/166-script-languages.md).
- [TUI](../../decisions/121-explicit-language-routing.md), [CLI](../../decisions/122-cli-language-routing.md)
  and [language identity](../../decisions/123-language-capabilities.md).
- [Published packages](https://github.com/wjhuang88/talos-plugins/issues/197#issuecomment-8140082511)
  and [initial host comparisons](https://github.com/wjhuang88/talos/issues/616#issuecomment-8138584311).

## Acceptance

1. Offer each canonical ID by direct add, list and remove. Verify archive
   and module pins, identity and protocols on install and restart.
   Check private terminal skip, retry, cancel and confirm. Allow recovery
   from the same offline file. Reject aliases for installation, signed
   selection, wrong or corrupt bytes, unsafe paths, competing writes,
   cancellations and policy conflicts. Preserve prior files and choices.
2. Compare every extension and alias, highlights and all four symbol
   operations to native controls. Include shell functions, PowerShell
   commands, Lua imports, mixed PHP markup and Ruby methods. Check the
   actual route and distinguish empty results from failure. Never
   execute fixture source or grant command permissions.
3. Check restart, older and newer hosts on the same profile, explicit
   precedence and order, opt-out, revocation without switching and
   permission denial without dispatch. Verify print, pipe, inline, RPC
   and TUI with mixed and incomplete selections, previous direct files
   and unrelated native TypeScript. Preserve useful results and a single
   directory notice on omission. Exercise source and depth limits.
4. Check CLI default, reduced, release and individual compatibility
   builds, Desktop, SDK and combined features. Measure changes in host
   size, installed bytes, modules and first use. Remove each default
   grammar only with the preceding evidence and native recovery.
5. Update [downloads](../../reference/LANGUAGE-DOWNLOAD.md),
   [local management](../../reference/LOCAL-BUNDLES.md),
   [distribution](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md)
   and relevant API guides with verified choices and limits. Preserve
   the remaining decisions under #616.

## Standalone candidate

The standalone CLI offers Bash, PowerShell, Lua, PHP and Ruby as
separate 0.1.0 packages. Choose a matching package, restore a checked
file offline or use a native build. Restart to change a selection.
The [host results](../../iterations/I431-script-languages.md#script-queries)
cover installation, permissions, per-language recovery and unrelated
providers. The GNU build plus five archives saves 3,288,889 bytes.
See [limits](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#limits-of-the-direct-packages)
for missed symbols, partial highlighting and input budgets.
Verify the installed merge on main before closure.
