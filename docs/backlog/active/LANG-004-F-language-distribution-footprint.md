# LANG-004-F Compare language builds and installed packages

Status: Complete

Product Story · P1 · [LANG-004](LANG-004-language-provider-composition-migration-closure.md)
· [#616](https://github.com/wjhuang88/talos/issues/616) · [I439](../../iterations/I439-language-distribution-footprint.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-F verify the default language distribution and measure native and installed sizes |
| Claimed At | 2026-12-30 |
| Source Issue | #616 |
| Governance Claim PR | #1601 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer directed continued retirement under #616. See the [independent technical, API and security review](https://github.com/wjhuang88/talos/pull/1603#issuecomment-8207068027) and the separate [delegated merge decision](https://github.com/wjhuang88/talos/pull/1603#issuecomment-8207092161). |
| Implementation PR | #1603 |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Verified the main installations, size comparisons and offline checks. Keep #616, plugin #197 and TOOL-008 open. |

The claim and activation took effect when [#1601](https://github.com/wjhuang88/talos/pull/1601) merged into main.

## User outcome

Choose which language support to ship on a connected or offline machine.
Check a standalone CLI, compare the native build options and reproduce
the installed size of the 23 direct releases from local copies.

## Required reads

- [Go](LANG-004-D-go.md), the [remaining classes](LANG-004-language-provider-composition-migration-closure.md#delivery-sequence-for-616)
  through [E6](LANG-004-E6-rust-python-native-options.md#acceptance-on-main)
  and the [I438 handoff](https://github.com/wjhuang88/talos/issues/616#issuecomment-8199988040).
- [Default distribution](../../decisions/076-language-provider-default-distribution-policy.md),
  [build metadata](../../decisions/123-language-capabilities.md),
  [direct releases](../../decisions/153-direct-releases.md) and
  [measurement rules](../../decisions/172-language-distribution-footprint.md).
- [0.1.0 packages](https://github.com/wjhuang88/talos-plugins/blob/7535cd755d30e9a9dadf748322750de5853f81f0/docs/releases/languages-0.1.0.json) from [plugin #197](https://github.com/wjhuang88/talos-plugins/issues/197#issuecomment-8140082511)
  and [0.3.2 packages](https://github.com/wjhuang88/talos-plugins/blob/10127a8a533fd6d86bf5ecf0a44cc06b5a159bc7/docs/releases/languages-0.3.2.json) from [plugin #205](https://github.com/wjhuang88/talos-plugins/issues/205#issuecomment-8182995830).
- [TOOL-008](TOOL-008-tree-sitter-on-demand.md) and the
  [host checks](../../../scripts/validate_language_plugins.sh).

## Acceptance

1. Use `talos diagnostics languages --json` to verify 24 known IDs,
   23 direct choices, zero default native grammars and YAML recognition
   only. Check individual native switches, combined features, the CLI
   with Desktop and SDK feature graphs. Distinguish transitive parsers
   from registered grammars.
2. Reuse the real host suite with both its online path and an explicit
   offline directory of current packages. Check installed files,
   versions, module lengths and totals in a disposable profile.
   Fail on missing, wrong, damaged or old inputs. Never fetch a
   substitute. Retain normal user rollback to 0.3.0.
3. Compare the locked standalone release on x86-64 Linux GNU and musl
   with no native grammars, the eight from TOOL-008 and all 23.
   Measure each single switch on GNU. Compare default and
   `--no-default-features`. Record the executable, native increment,
   TBND, decoded WASM and installed bytes separately.
4. Reconcile each original TOOL-008 criterion. Exercise default and
   all-feature tools, a full parser control, TUI fallback and the
   published guest fixtures. Identify exactly which tests include
   symbol tools and native parsers. Keep any gaps open.
5. Publish the [distribution matrix](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md)
   and link it from [downloads](../../reference/LANGUAGE-DOWNLOAD.md).
   Explain ownership, activation, offline recovery and limitations.
   Verify the merged installations and leave both tracking issues open.

## Boundaries

No changes to runtime behavior, Cargo features, package pins, permissions,
the plugin repository, trust, releases or startup. No moving index.
Keep query and highlight limitations under the parent. Preserve TOOL-008
as a separate owner, including its original targets.

## Distribution evidence on 2026-12-30

The [host suite](../../../scripts/validate_language_plugins.sh) at
`5be1cf95094a90f2adc965de4d9a938323e7c690` verifies the 24 known IDs,
23 current downloadable packages and empty standalone native set.
It now accepts a private directory of `<id>.tbnd` files for offline
testing. The default online path remains available. Both paths passed
the [host checks](../../iterations/I439-language-distribution-footprint.md#b-host-acceptance)
with identical versions and lengths. The first online run stopped at
Ruby. A complete rerun passed without changes. Restore of either
0.3.0 preview remains available to users.

The [distribution comparison](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#compare-installed-sizes)
at `b36f505bfad57977b0bd1c0bfd2f73498d0f1d9f` records all 29
release configurations and distinguishes downloaded archives, installed
files and decoded modules. Direct files for all 23 total 10,944,479
bytes. The standalone CLI with these files is smaller than the full
native build on GNU and musl. Six individual native options are
smaller than their packages on GNU.

See [TOOL-008 reconciliation](../../iterations/I439-language-distribution-footprint.md#c-hosts-and-tool-008)
for coverage and unmet goals. Keep the 35 MB goal, feature defaults and
tool test requirements with that owner. Keep query and highlighting
limits under #616 with [plugin #197](https://github.com/wjhuang88/talos-plugins/issues/197).
The [main acceptance](#acceptance-on-main) records the final checks.

## Acceptance on main

Completion Commit: 314aa637afd1b4a2b1791018b73935cbab6c950c

[Implementation #1603](https://github.com/wjhuang88/talos/pull/1603) and the
[merged installation checks](../../iterations/I439-language-distribution-footprint.md#verified-merge)
cover the five acceptance rows. The GNU and musl CLIs matched the
measured defaults. The eight storage profiles and the offline package
table reproduced the original results. Keep the original TOOL-008
targets and the [provider limitations](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#limits-of-the-direct-packages)
visible under their respective owners.
