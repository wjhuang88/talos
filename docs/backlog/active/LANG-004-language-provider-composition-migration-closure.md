# LANG-004: Language Provider Composition And Migration Completion

> Document status: Complete / Closed

| Field | Value |
|---|---|
| Story ID | LANG-004 |
| Type | Language Provider Architecture / Migration Completion |
| Priority | P1 |
| Status | Complete / Closed |
| Source | [GitHub Issue #616](https://github.com/wjhuang88/talos/issues/616) |
| Selected Iteration | None |
| Depends On | CAP-001; LANG-001; LANG-002; LANG-003; CAP-001-D; TOOL-008; Issue #317 |

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | Coordinate the remaining language candidates with talos-plugins and define host checks for each proposed transfer |
| Claimed At | 2026-12-27 |
| Source Issue | #616 |
| Governance Claim PR | #1535 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer requested this coordination claim. [#1535](https://github.com/wjhuang88/talos/pull/1535) records the checks and merge decision. Effective on main at [`58ac3a645`](https://github.com/wjhuang88/talos/commit/58ac3a645e80180d1f5e333df35384108615247c). The [child owners](#delivery-sequence-for-616) record their own implementation PRs. |
| Implementation PR | None |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | The plugin project accepted all 23 guests. Each migration decision and the [final verification](#migration-decision) are recorded below. |

## Migration decision

Completion Commit: 5a628f34df7bcef0ce559a069fb38668112ed6fb

The 12 child implementations together satisfy the [migration requirement](https://github.com/wjhuang88/talos/issues/616).
We checked all 15 criteria and 12 required tests against the
[acceptance table](https://github.com/wjhuang88/talos/blob/56713a937dfd974f097e84dac9a6b74f9269dc8c/docs/backlog/active/LANG-004-G-native-language-highlights.md#migration-acceptance-for-616)
and the [verification on main](https://github.com/wjhuang88/talos/blob/56713a937dfd974f097e84dac9a6b74f9269dc8c/docs/iterations/I442-native-language-highlights.md#verified-merge).
The final implementation in [#1617](https://github.com/wjhuang88/talos/pull/1617)
and the [I442 record](https://github.com/wjhuang88/talos/pull/1622)
passed their PR checks. Main CI also passed for the
[implementation](https://github.com/wjhuang88/talos/actions/runs/52725845992) and
[completion record](https://github.com/wjhuang88/talos/actions/runs/52759240233).

| Acceptance | Result |
|---|---|
| Coexistence and ordering | TUI, the four symbol tools and the [CLI entry points](../../decisions/122-cli-language-routing.md) share [canonical routing](../../decisions/121-explicit-language-routing.md). Rust and Python keep their bindings in either load order. Duplicate assignments fail before publication. |
| Independent lifetimes | In a compatible build, Go and TypeScript still work alongside both guests. A stopped or failed selection leaves text plain or the operation unavailable. The same request never switches providers. After removing the selection, rebuild the routes or start a new session to use a compiled grammar again. |
| Transfer and static size | [Go](../../iterations/I425-go.md#verified-merge) left the standalone defaults first. [I439](../../iterations/I439-language-distribution-footprint.md#verified-merge) measured the static host, native increments and separate WASM and installed archive sizes after all retirements. Those figures apply to the [measured revision](https://github.com/wjhuang88/talos/commit/1f770720bef4205350bbe5d9b4a10ae3d458bf34). |
| Remaining languages | The [distribution matrix](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#cost-by-language) covers all 23 optional guests and native switches. The standalone CLI and its TUI ship with zero native grammars and no preinstalled guests by default. YAML has recognition only. Desktop and the [listed SDK features](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#native-compatibility) retain all 23 native grammars. |

Talos owns [language metadata](../../decisions/123-language-capabilities.md),
routing, permissions, pinned release digests, [offline recovery](../../reference/LANGUAGE-DOWNLOAD.md#restore-a-package-offline)
and native compatibility. The plugin project owns queries, guests
and release artifacts for [21 packages at 0.1.0](https://github.com/wjhuang88/talos-plugins/issues/197#issuecomment-8140082511)
and [Rust and Python at 0.3.2](https://github.com/wjhuang88/talos-plugins/issues/205#issuecomment-8182995830).
Downloads require explicit consent. Direct installation applies to
future sessions and respects disabled selections. Checking local language support at startup requires no network access.

We verified each implementation merge against the PR head for
[A](https://github.com/wjhuang88/talos/commit/d48d7c44132285d8b56117e7c8a03ef9f29f8bf9), [B](https://github.com/wjhuang88/talos/commit/faa9a16dabd3bf76466dcf1bd426a297ef806369), [C](https://github.com/wjhuang88/talos/commit/725841d7ad3783e97f44291da6937ae2a99e6461), [D](https://github.com/wjhuang88/talos/commit/731b9f468c5592ab14bcbfc41a705f00bd3c8c49),
[E1](https://github.com/wjhuang88/talos/commit/07a4fa3e5d9875bf4585d66c6de0f0d363f99247), [E2](https://github.com/wjhuang88/talos/commit/f24ebd2f1e12476eb552533f80356b3b28b708dd), [E3](https://github.com/wjhuang88/talos/commit/863887a25fa764ccb2e5eb11595481c5385616fd), [E4](https://github.com/wjhuang88/talos/commit/aeed4ed779aabe3cb6c29b2cd3ec04f98ae90744),
[E5](https://github.com/wjhuang88/talos/commit/ffed6cbf91363e43d879324b9a70cbf826363aa6), [E6](https://github.com/wjhuang88/talos/commit/cbac0d832fd5c00dbb721de8b32250def4159be2), [F](https://github.com/wjhuang88/talos/commit/314aa637afd1b4a2b1791018b73935cbab6c950c) and [G](https://github.com/wjhuang88/talos/commit/5a628f34df7bcef0ce559a069fb38668112ed6fb).
The [delivery sequence](#delivery-sequence-for-616) links each
owner. We verified that each child claim was effective on both
parents of its implementation merge. A, B and C preceded the
[coordination claim #1535](https://github.com/wjhuang88/talos/pull/1535), which covered the
remaining candidates. Each implementation has its own PR.

The dependencies on [TOOL-008](TOOL-008-tree-sitter-on-demand.md) and
[#317](CODE-003-tree-sitter-usage-pattern-analysis.md) concern size
measurement and the shared language contract.
[I439](../../iterations/I439-language-distribution-footprint.md#c-hosts-and-tool-008)
compares all six TOOL-008 criteria. The common eight still require
explicit selection. The default GNU and musl builds measured 62,676,344
and 62,789,552 bytes respectively, both above the 35 MB target. The original tool test commands also lack the
requested coverage. TOOL-008 remains open. The original Issue leaves
broader code intelligence with #317.
[Query gaps and incomplete embedded highlighting in HTML and Markdown](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#limits-of-the-direct-packages)
remain visible to users. [Plugin #197](https://github.com/wjhuang88/talos-plugins/issues/197)
tracks the producer work. Publisher trust remains with
[#1447](PLUGIN-003-publisher-trust.md).

The following sections record earlier decisions at each stage.
Instructions to keep #616 open applied until this assessment.

## Native capture handling

[LANG-004-G](LANG-004-G-native-language-highlights.md#acceptance-on-main) and
[I442](../../iterations/I442-native-language-highlights.md#verified-merge)
completed [#1617](https://github.com/wjhuang88/talos/pull/1617) at `5a628f34d`
under [#1612](https://github.com/wjhuang88/talos/pull/1612) and
[ADR-173](../../decisions/173-native-language-highlights.md).
Verified native colors, strict guest handling and the installed routes.
The [acceptance checklist](LANG-004-G-native-language-highlights.md#migration-acceptance-for-616)
links the 15 criteria and 12 required tests to their evidence and
remaining limits. I442 left #616 open for the parent decision above.

## Distribution and size comparison

[LANG-004-F](LANG-004-F-language-distribution-footprint.md) and
[I439](../../iterations/I439-language-distribution-footprint.md#verified-merge)
completed [#1603](https://github.com/wjhuang88/talos/pull/1603) at `314aa637a` under
[claim #1601](https://github.com/wjhuang88/talos/pull/1601) and [ADR-172](../../decisions/172-language-distribution-footprint.md).
The [distribution matrix](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#compare-installed-sizes)
compares 29 release builds. With all 23 packages installed, the
standalone CLI saves 30,941,345 bytes on GNU and 30,954,145 on musl
against the full native builds. Six individual GNU options favor
native compilation. The [offline checks](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#check-offline-copies)
use the same pins as the online checks.

I439 left #616 and [plugin #197](https://github.com/wjhuang88/talos-plugins/issues/197)
open for the remaining [query and highlighting limits](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#limits-of-the-direct-packages).
YAML remains recognition only. [TOOL-008](TOOL-008-tree-sitter-on-demand.md)
retains its original size, feature and tool coverage criteria.

## Native Rust and Python options

[LANG-004-E6](LANG-004-E6-rust-python-native-options.md) and
[I438](../../iterations/I438-rust-python-native-options.md#verified-merge) completed
[#1599](https://github.com/wjhuang88/talos/pull/1599) at `cbac0d832` under
[claim #1598](https://github.com/wjhuang88/talos/pull/1598) and [ADR-171](../../decisions/171-rust-python-native-options.md).
The standalone CLI has no native grammars by default. Choose any of
the [23 packages](../../reference/LANGUAGE-DOWNLOAD.md) or enable
[individual native options](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#native-compatibility).
Installing both 0.3.2 packages still saves 1,626,928 bytes on GNU
and 1,638,192 on musl over the corresponding I437 builds.
I438 left the distribution comparison to I439.

## JavaScript and TypeScript

[LANG-004-E5](LANG-004-E5-javascript-typescript-languages.md) and
[I437](../../iterations/I437-javascript-typescript-languages.md#verified-merge) completed
[#1595](https://github.com/wjhuang88/talos/pull/1595) at `ffed6cbf9` under
[claim #1594](https://github.com/wjhuang88/talos/pull/1594) and [ADR-170](../../decisions/170-javascript-typescript-languages.md).
GNU and musl verified separate installation, queries and recovery
for both languages. The standalone CLI with both archives saves
986,964 bytes on GNU and 980,820 on musl over the preceding builds.
After I437, all 21 languages in the 0.1.0 set had optional native
grammars. Rust and Python were the last native defaults.

## Data and markup analysis

[LANG-004-E4](LANG-004-E4-data-markup-languages.md) and
[I433](../../iterations/I433-data-markup-languages.md#verified-merge) completed
[#1586](https://github.com/wjhuang88/talos/pull/1586) at `aeed4ed77` under
[claim #1581](https://github.com/wjhuang88/talos/pull/1581) and [ADR-168](../../decisions/168-data-markup-languages.md).
The standalone CLI now offers separate packages for JSON, TOML, SQL,
HTML, CSS and Markdown. GNU and musl verified installation, application
behavior and recovery. Including all six archives, the GNU CLI saves
7,521,677 bytes over I432. SQL accounts for most of the reduction.
Keep the [query and highlighting limits](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#limits-of-the-direct-packages)
visible. After I433, 19 of the original 21 had left the default.
JavaScript, TypeScript, Rust and Python were still built in.

## Rust and Python direct releases

[LANG-004-E3](LANG-004-E3-rust-python-releases.md) and
[I432](../../iterations/I432-rust-python-releases.md#verified-merge) completed
[#1579](https://github.com/wjhuang88/talos/pull/1579) at `863887a25` under
[claim #1578](https://github.com/wjhuang88/talos/pull/1578) and [ADR-167](../../decisions/167-rust-python-releases.md).
GNU and musl verified explicit installation of Rust and Python 0.3.2,
independent rollback to the public previews and older CLI recovery.
Both grammars were still built in at I432. Ten languages remained
in the default CLI until the decisions in I433, I437 and I438.

## Script language packages

[LANG-004-E2](LANG-004-E2-script-languages.md) and
[I431](../../iterations/I431-script-languages.md#verified-merge) completed
[#1576](https://github.com/wjhuang88/talos/pull/1576) at `f24ebd2f1` under
[claim #1572](https://github.com/wjhuang88/talos/pull/1572) and [ADR-166](../../decisions/166-script-languages.md).
Bash, PowerShell, Lua, PHP and Ruby now have separate packages for
the standalone CLI. GNU and musl verified installation and recovery.
The GNU build including these five archives saves 3,288,889 bytes.
By I431, thirteen of the 21 original candidates had left the standalone
default. Script execution and permissions stayed unchanged.

## Compiled language packages

[LANG-004-E1](LANG-004-E1-compiled-languages.md) and
[I429](../../iterations/I429-compiled-languages.md#verified-merge) completed
[#1567](https://github.com/wjhuang88/talos/pull/1567) at `07a4fa3e5` under
[claim #1565](https://github.com/wjhuang88/talos/pull/1565) and [ADR-165](../../decisions/165-compiled-languages.md).
The standalone CLI offers C, C++, Java, Kotlin, C#, Dart and Swift as
separate packages. GNU and musl verified installation and recovery.
The GNU CLI with all seven archives saves 17,670,356 bytes over the
matching baseline. Keep the [limits and native options](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md).
At I429 the remaining thirteen candidates, Rust and Python still had
native defaults. YAML had recognition only.

## Go pilot on 2026-12-28

The [producer handoff](https://github.com/wjhuang88/talos-plugins/issues/197#issuecomment-8140082511)
and [host verification](https://github.com/wjhuang88/talos/issues/616#issuecomment-8138584311)
led to [ADR-163](../../decisions/163-go-language-distribution.md) and
[claim #1549](https://github.com/wjhuang88/talos/pull/1549).
[LANG-004-D](LANG-004-D-go.md) completed the Go pilot in
[#1556](https://github.com/wjhuang88/talos/pull/1556) at `731b9f468`.
The [I425 measurements](../../iterations/I425-go.md#c-build-and-recovery-controls)
show a 204,160-byte reduction for the standalone GNU CLI and a
186,621-byte increase over baseline once the package is installed.
The [compatibility option](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#go-builds),
Desktop and existing SDK host features retain native Go.

The other 20 languages with released guests and both preview languages
kept their built-in grammars at that point. YAML remains detection only.
LANG-004-E covered the remaining decisions. I425 left #616 and
[plugin #197](https://github.com/wjhuang88/talos-plugins/issues/197)
open, including the query and embedded capture limitations.

## Coordination for the remaining languages

The following inventory and plan describe the 2026-12-27 baseline.

[Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) completed the Rust and Python
producer handoff. [Plugin #197](https://github.com/wjhuang88/talos-plugins/issues/197) tracks
the other candidates. At [`6310b9a3`](https://github.com/wjhuang88/talos/commit/6310b9a3cea881b2f7138b2c528f0b715b62f917),
`talos diagnostics languages --json` reported 24 [known IDs](../../../crates/talos-text/src/languages.rs)
and 23 direct grammars in the default Linux CLI. Only Rust and Python had download IDs at that revision.
The [six proposed groups](https://github.com/wjhuang88/talos-plugins/blob/b000f59deb5c3ceb26023785f9852d8e77e73aab/docs/tasks/language-migration.md#inventory-on-2026-12-27)
cover the other 21 direct grammars once each.
Talos recognizes `.yaml` and `.yml` but has no direct YAML grammar to retire.

Go is the first proposed guest to evaluate because [I370](LANG-004-A-explicit-language-routing.md#mixed-project)
already measured built-in Go alongside Rust, Python and TypeScript. Keep that control.
In a separate trial with Go selected, verify dispatch for highlighting and all four symbol
operations while unrelated languages keep working. Under [ADR-121](../../decisions/121-explicit-language-routing.md#decision),
a failed request must not switch providers. Check offline restoration separately after
removing the selection and starting a new session.
The coordination baseline left the first retirement undecided.

- **Plugin repository** owns guest code, queries, licenses, one portable TBND per selected
  language, producer CI and package checks with the published Test Kit. Record each source
  revision, package digest and test result in the receiving issue.
- **Talos** owns the contract, Test Kit, routing, permissions, installation and compatibility
  checks against those exact bytes. Record each decision to keep or retire a grammar here
  with the distribution policy, fallback, rollback and measured static size impact.

At intake, this claim covered coordination only. LANG-004-D required qualified availability, a separate
[distribution decision](../../decisions/076-language-provider-default-distribution-policy.md)
and its own claim. LANG-004-E followed D. The coordination claim authorized no iteration, download, default change or release.
Update the [language guide](../../reference/LANGUAGE-DOWNLOAD.md) when a new target ships.

## Scope

- Define one authoritative multi-provider routing/composition model keyed by canonical LanguageId.
- Preserve unrelated built-in languages while multiple external providers coexist.
- Define deterministic duplicate-provider, lifecycle-revocation and fallback semantics.
- Converge language metadata ownership and provide an explicit per-language built-in retirement path.
- Keep TUI highlighting and symbol/code-intelligence consumers on the same routing decision.

## Exclusions

No wholesale language migration, Arborium/Tree-sitter replacement, startup network dependency, silent fallback broadening, or TOOL-008 completion claim is authorized.

## Acceptance

- Multiple providers coexist deterministically and load order cannot select semantics.
- Rust/Python external providers can coexist with unrelated built-in languages.
- At least one later claimed child proves real ownership transfer and static grammar retirement with compatibility/footprint evidence.
- Remaining language classes have explicit owners or an explicit built-in decision before LANG-004 can close.

## Delivery sequence for #616

The first child combines the router and TUI integration into one runnable result. This refines the proposed sequence in #616. Each later row needs its own decision and effective claim. [PLUGIN-002](PLUGIN-002-official-bundle-delivery.md) owns installation, managed-store activation, first use and final release.

| Child | Prerequisite | Observable outcome |
|---|---|---|
| [LANG-004-A](LANG-004-A-explicit-language-routing.md) | Existing explicit loader and [routing decision](../../decisions/121-explicit-language-routing.md) | TUI and all four symbol tools use one deterministic selection in a mixed Rust and Python session. Unrelated built-ins remain usable. |
| [LANG-004-B](LANG-004-B-cli-language-routing.md) | A | Print, inline and remaining explicit CLI entry points route through the same contract. Verify unchanged script output, tool exposure and permission decisions. |
| [LANG-004-C](LANG-004-C-language-capabilities.md) | A | Consolidate canonical IDs, extensions, aliases, actual grammar and operation support. Supply local capability observations for first use without execution. Coordinate with #317. |
| [LANG-004-D](LANG-004-D-go.md) | A, B, C, separate distribution decision and qualified external availability | Transfer one language using measured compatibility, fallback, upgrade, downgrade and static parser removal evidence. Keep an offline recovery path. |
| LANG-004-E including [E1](LANG-004-E1-compiled-languages.md), [E2](LANG-004-E2-script-languages.md), [E3](LANG-004-E3-rust-python-releases.md), [E4](LANG-004-E4-data-markup-languages.md), [E5](LANG-004-E5-javascript-typescript-languages.md) and [E6](LANG-004-E6-rust-python-native-options.md) | D | Record migration or an explicit built-in decision for every remaining language class. Verify each changed class separately. |
| [LANG-004-F](LANG-004-F-language-distribution-footprint.md) | D and E | Publish a verified default language matrix with host, parser, guest and installed sizes reported separately. Reconcile the independent TOOL-008 targets. |
| [LANG-004-G](LANG-004-G-native-language-highlights.md) | A through F | Resolve overlapping native captures and verify the migration criteria without relaxing plugin validation. |

Built-in capture normalization requires independent acceptance before claiming visual parity for affected samples. Preserve existing strict validation for guest output. Track this work with LANG-004 separately from A. The [Rust and Python handoff](https://github.com/wjhuang88/talos-plugins/blob/021ba1aa7484e1e8bf8fc57d961826c3e8bde054/docs/tasks/language-extraction.md#current-language-handoff) records the package and distribution evidence. [I406](PLUGIN-002-AE-direct-releases.md#acceptance-on-2026-12-22) exercised both public 0.3.0 packages together after user selection and offline restart. Guest production has moved. Keep built-in grammar retirement and footprint decisions with #616. Publisher trust is deferred to [#1447](PLUGIN-003-publisher-trust.md).

## Explicit TUI progress on 2026-12-14

[LANG-004-A](LANG-004-A-explicit-language-routing.md#acceptance-on-2026-12-14) completed [I370](../../iterations/I370-explicit-language-routing.md) in [#1310](https://github.com/wjhuang88/talos/pull/1310) at `d48d7c44` under claim #1309. Both development directories worked together in either order in the Linux TUI. [LANG-004-B](LANG-004-B-cli-language-routing.md#acceptance-on-2026-12-14) completed [I371](../../iterations/I371-cli-language-routing.md) in [#1313](https://github.com/wjhuang88/talos/pull/1313) at `faa9a16d` for print, piped input, inline and RPC. [LANG-004-C](LANG-004-C-language-capabilities.md#acceptance-on-2026-12-14) completed [I372](../../iterations/I372-language-capabilities.md) in [#1315](https://github.com/wjhuang88/talos/pull/1315) at `725841d7` for [local language capabilities](../../decisions/123-language-capabilities.md). At that point D still required a distribution decision and qualified external availability. Normalization of overlapping built-in captures, grammar migration and size acceptance remained open. No built-in parser had been retired. [PLUGIN-002](PLUGIN-002-official-bundle-delivery.md) retains installed-session and release acceptance.
