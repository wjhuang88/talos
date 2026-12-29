# LANG-004-E4 Choose analysis for data and markup files

Status: Complete

Product Story · P1 · [LANG-004](LANG-004-language-provider-composition-migration-closure.md)
· [#616](https://github.com/wjhuang88/talos/issues/616) · [I433](../../iterations/I433-data-markup-languages.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-E4 separate JSON, TOML, SQL, HTML, CSS and Markdown analysis from the standalone CLI |
| Claimed At | 2026-12-29 |
| Source Issue | #616 |
| Governance Claim PR | #1581 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer directed continued retirement under #616. See the [independent technical, API and security review](https://github.com/wjhuang88/talos/pull/1586#issuecomment-8185852676) and the separate [delegated merge decision](https://github.com/wjhuang88/talos/pull/1586#issuecomment-8185873337). |
| Implementation PR | #1586 |
| Last Updated | 2026-12-29 |
| Handoff / Release Condition | Verified six independent packages, native options and installed recovery. Leave the four native decisions, YAML and the final matrix with #616. |

The claim and activation took effect when [#1581](https://github.com/wjhuang88/talos/pull/1581) merged into main.

## User outcome

A CLI user can add analysis for JSON, TOML, SQL, HTML, CSS or Markdown
individually, work offline and recover a selection from a local file.
Keep text readable without a selection. Reading configuration, querying
Talos storage and displaying Markdown messages must keep working.

## Required reads

- [Producer receipt](https://github.com/wjhuang88/talos-plugins/issues/197#issuecomment-8140082511),
  [release list](https://github.com/wjhuang88/talos-plugins/blob/7535cd755d30e9a9dadf748322750de5853f81f0/docs/releases/languages-0.1.0.json) and
  [host comparison](https://github.com/wjhuang88/talos/issues/616#issuecomment-8138584311).
- [Default distribution](../../decisions/076-language-provider-default-distribution-policy.md),
  [direct releases](../../decisions/153-direct-releases.md), [Go recovery](../../decisions/163-go-language-distribution.md)
  and [the six decisions](../../decisions/168-data-markup-languages.md).
- [TUI](../../decisions/121-explicit-language-routing.md),
  [CLI](../../decisions/122-cli-language-routing.md) and
  [language inventory](../../decisions/123-language-capabilities.md).
  Preserve [Rust and Python recovery](LANG-004-E3-rust-python-releases.md#acceptance-on-main).

## Acceptance

1. Verify all six public release and asset proofs. Check archive and
   module lengths, digests, identity and protocols on explicit add,
   local recovery and restart. Exercise list, removal, private terminal
   skip, retry, cancellation and confirmation. Reject aliases, unsafe
   files, incorrect bytes, policy conflicts and competing writers.
   Preserve earlier files, signed choices and operator exclusions.
2. Compare native and selected routes for every extension, fence and
   alias, highlights and all four symbol operations. Exercise nested
   JSON, TOML arrays, SQL definitions and references, CSS imports,
   embedded scripts and styles, Markdown fences and front matter.
   Distinguish a successful empty result from unavailable analysis.
   Record false negatives, span differences and input limits. Include
   145 nested Markdown block quotes. A failed outline can coincide
   with a successful empty definition response. Do not replay source
   to infer a cause.
3. Verify old and new hosts, restart, opt-out, explicit priority,
   order, revocation, mixed projects and production permission denial.
   Test print, pipe, inline, RPC and TUI. Keep existing packages and
   unrelated built-ins usable. Never retry an operation through another
   provider. Preserve useful directory results and a single omission
   notice when necessary.
4. Compare standalone default, no-default and release builds. Check
   each native switch, the combined build, Desktop and SDK. Measure
   static cost, installed bytes, module size and first use. Distinguish
   registrations from transitive parser dependencies. Retain each
   built-in until its evidence and recovery path are sufficient.
5. Update [downloads](../../reference/LANGUAGE-DOWNLOAD.md),
   [local management](../../reference/LOCAL-BUNDLES.md),
   [distribution](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md)
   and affected API references. Install and exercise the merged GNU and
   musl CLI. Record remaining decisions under #616.

## Implementation review

[Host results](../../iterations/I433-data-markup-languages.md#data-and-markup-queries)
cover individual offers, native switches, permission denial, parser
dependencies, installation, restart and recovery. The [download guide](../../reference/LANGUAGE-DOWNLOAD.md#add-a-github-release)
lists the six packages. See [limitations](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#limits-of-the-direct-packages)
for empty matches, embedded highlights and nested Markdown.

Independent review, CI, a merge decision and both installed main builds
were pending at this stage.

## Acceptance on main

Completion Commit: aeed4ed779aabe3cb6c29b2cd3ec04f98ae90744

[Implementation #1586](https://github.com/wjhuang88/talos/pull/1586) and the
[installation checks](../../iterations/I433-data-markup-languages.md#verified-merge)
cover the five acceptance rows. The standalone CLI now offers each
of the six languages separately. Use a package or the individual
[native option](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#native-compatibility).
Configuration loading, storage and TUI message layout still work
without these packages. Retain the embedded highlighting and Markdown
lookup limitations. Keep #616 and plugin #197 open.
