# LANG-004-E5 Choose JavaScript and TypeScript analysis

Status: Complete

Product Story · P1 · [LANG-004](LANG-004-language-provider-composition-migration-closure.md)
· [#616](https://github.com/wjhuang88/talos/issues/616) · [I437](../../iterations/I437-javascript-typescript-languages.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-E5 separate JavaScript and TypeScript analysis from the standalone CLI |
| Claimed At | 2026-12-29 |
| Source Issue | #616 |
| Governance Claim PR | #1594 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer directed continued retirement under #616. See the [independent technical, API and security review](https://github.com/wjhuang88/talos/pull/1595#issuecomment-8192897455) and the separate [delegated merge decision](https://github.com/wjhuang88/talos/pull/1595#issuecomment-8192923313). |
| Implementation PR | #1595 |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Verified both packages, independent build options and recovery on main. Leave Rust, Python, YAML and the final matrix under #616. |

The claim and activation took effect when [#1594](https://github.com/wjhuang88/talos/pull/1594) merged into main.

## User outcome

A standalone CLI user can install and restore JavaScript and TypeScript
separately. Keep the existing file extensions and fence spellings.
A user can also build either native parser for offline use without
installing a package.

## Required reads

- [Producer receipt](https://github.com/wjhuang88/talos-plugins/issues/197#issuecomment-8140082511),
  [public packages](https://github.com/wjhuang88/talos-plugins/blob/7535cd755d30e9a9dadf748322750de5853f81f0/docs/releases/languages-0.1.0.json) and
  [host comparison](https://github.com/wjhuang88/talos/issues/616#issuecomment-8138584311).
- [Default distribution](../../decisions/076-language-provider-default-distribution-policy.md),
  [direct delivery](../../decisions/153-direct-releases.md),
  [native compatibility](../../decisions/163-go-language-distribution.md)
  and [both decisions](../../decisions/170-javascript-typescript-languages.md).
- [TUI](../../decisions/121-explicit-language-routing.md),
  [CLI](../../decisions/122-cli-language-routing.md),
  [language inventory](../../decisions/123-language-capabilities.md)
  and [the previous group](LANG-004-E4-data-markup-languages.md#acceptance-on-main).

## Acceptance

1. Verify the two release and asset statements, original IDs, lengths
   and digests for both archives and modules. Offer each canonical ID
   through explicit CLI add and private TUI confirmation. Verify skip,
   retry, cancellation, confirmation, list, removal, restart, local
   restore, policy exclusions, writer contention and failure without
   replacing existing files. Keep signed selection unchanged.
2. Compare highlights and all four symbol operations for JavaScript
   and TypeScript. Check every file extension, aliases and canonical
   fences, including the distinct treatment of `mjs`. Include a JSDoc
   comment, ES modules, JSX, generics, an interface and TSX with JSX.
   Record misses, repeated imports, span differences, deep expressions
   and the source limit. Separate empty results from unavailability.
3. Test print, pipe, inline, RPC and TUI, production permission denial,
   mixed directories, both explicit orders, priority, opt-out, stopped
   providers, restart and the previous host. Retain useful results
   with one omission notice. Verify unrelated native and external
   providers after a failure. Include selected Rust and Python with
   native TypeScript in a compatibility build. Do not switch providers
   in the same request.
4. Compare standalone default, no-default and release builds, individual
   and combined native recovery, Desktop and the SDK. Measure static
   bytes, installed archives, modules and first use. Check JavaScript’s
   dependency on JSDoc and its use by TypeScript, HTML and Markdown.
   Distinguish parser dependencies from registered languages. Keep
   each native default until its own evidence is sufficient.
5. Update [downloads](../../reference/LANGUAGE-DOWNLOAD.md),
   [local management](../../reference/LOCAL-BUNDLES.md),
   [distribution](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md)
   and affected API references. Install and exercise the merged GNU
   and musl CLI. Keep Rust, Python, YAML and the final matrix under
   #616.

## Implementation review

The [host comparison](../../iterations/I437-javascript-typescript-languages.md#javascript-and-typescript-queries)
records both packages, the five extensions, query misses, highlighter
differences and mixed results. See [installation](../../reference/LANGUAGE-DOWNLOAD.md#add-a-github-release)
and [native recovery](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#native-compatibility).
Keep Rust and Python built in for separate review. YAML remains
recognition only. CI, independent review, the delegated decision
and both main installations were pending at candidate review.

## Acceptance on main

Completion Commit: ffed6cbf91363e43d879324b9a70cbf826363aa6

[Implementation #1595](https://github.com/wjhuang88/talos/pull/1595) and the
[installation checks](../../iterations/I437-javascript-typescript-languages.md#verified-merge)
cover the five acceptance rows. Both packages are available separately
in the standalone CLI, with individual
[native options](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#native-compatibility).
Retain the extension and fence distinctions, declaration misses,
repeated import rows and highlight differences recorded in I437.
Keep the Rust and Python decisions and final matrix under #616.
