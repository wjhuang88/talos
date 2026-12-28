# LANG-004-E1 Separate packages for C, C++, Java, Kotlin, C#, Dart and Swift

Status: Complete

Product Story · P1 · [LANG-004](LANG-004-language-provider-composition-migration-closure.md)
· [#616](https://github.com/wjhuang88/talos/issues/616) · [I429](../../iterations/I429-compiled-languages.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-E1 separate C and C++ and five application language grammars from the standalone CLI |
| Claimed At | 2026-12-28 |
| Source Issue | #616 |
| Governance Claim PR | #1565 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer directed continued retirement under #616. See the [independent technical, API and security review](https://github.com/wjhuang88/talos/pull/1567#issuecomment-8151715120), [integration review](https://github.com/wjhuang88/talos/pull/1567#issuecomment-8153767179) and the separate [delegated merge decision](https://github.com/wjhuang88/talos/pull/1567#issuecomment-8153795982). |
| Implementation PR | #1567 |
| Last Updated | 2026-12-28 |
| Handoff / Release Condition | Seven standalone language packages verified on main. Keep remaining decisions with #616 and plugin #197. No Talos release. |

The claim and activation took effect when [#1565](https://github.com/wjhuang88/talos/pull/1565) merged into main.

## User outcome

A standalone CLI or TUI user can install just the language they need,
use it offline and restore it from the same release. Each language keeps
its own file routing and selection. Native builds remain available to
users who need larger input limits or embedded parsing.

## Required reads

- [Go pilot](LANG-004-D-go.md#acceptance-on-main), [distribution policy](../../decisions/076-language-provider-default-distribution-policy.md),
  [direct releases](../../decisions/153-direct-releases.md), [Go decision](../../decisions/163-go-language-distribution.md)
  and [this decision](../../decisions/165-compiled-languages.md).
- [TUI routing](../../decisions/121-explicit-language-routing.md),
  [CLI routing](../../decisions/122-cli-language-routing.md) and
  [build inventory](../../decisions/123-language-capabilities.md).
- [Public release receipt](https://github.com/wjhuang88/talos-plugins/issues/197#issuecomment-8140082511)
  and [host controls](https://github.com/wjhuang88/talos/issues/616#issuecomment-8138584311).

## Acceptance

1. Accept each canonical name for direct add, list, remove and offline
   restore. Check the pinned archive before extraction and its sole
   module before use. Refuse alias, signed, wrong-package, corrupt,
   linked, excluded, cancelled and competing writes. Retain good files,
   existing previews, Go and unrelated selections.
2. Exercise the private terminal panel, including skip, retry and
   confirmation. Verify offline restart, opt-out, explicit precedence,
   lazy activation, permission denial without dispatch and no fallback
   after a failed call. Check upgrade and downgrade on one profile.
3. Compare both groups separately against native fixtures. Check C
   headers and C++ headers, Kotlin scripts, C# aliases, type and member
   queries, import syntax and every recognized extension. Verify real
   highlighting, four symbol operations, dispatch identity and retained
   limitations per ID. Cover mixed projects in print, pipe, inline,
   RPC and TUI. Preserve text, unrelated results and one final omission
   notice on missing or rejected input.
4. Check default, reduced, optimized, compatibility and combined builds,
   Desktop and SDK. Verify grammar removal and explicit native recovery
   independently per ID. Record static size deltas, package and module
   sizes, installed footprint and first use. Keep any failed retirement
   on its prior native path pending a reviewed decision.
5. Update [downloads](../../reference/LANGUAGE-DOWNLOAD.md),
   [local management](../../reference/LOCAL-BUNDLES.md) and
   [distribution](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md)
   with actual commands and limits. Keep remaining decisions with #616.

## Standalone checks

The seven packages passed the [host checks](../../iterations/I429-compiled-languages.md#host-comparison)
and the [standalone installation checks](../../iterations/I429-compiled-languages.md#standalone-sessions).
Each is an explicit 0.1.0 selection with offline recovery. The change
drops those seven grammars from the standalone CLI, retains native
[build options](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#native-compatibility)
and leaves the SDK and Desktop defaults unchanged. Each of C and C++
keeps a separate header route.

Retain the 256 KiB guest limit, incomplete syntax results and possible
[definition misses](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#partial-directory-results).
Standalone guests cannot inject into the native Markdown grammar.
Review [startup and first use](../../iterations/I429-compiled-languages.md#first-use)
before choosing a build. The direct packages have no Talos signature.
Keep the other thirteen 0.1.0 releases, Rust, Python, YAML and the final
matrix with [LANG-004](LANG-004-language-provider-composition-migration-closure.md).

## Acceptance on main

Completion Commit: 07a4fa3e5d9875bf4585d66c6de0f0d363f99247

[Implementation #1567](https://github.com/wjhuang88/talos/pull/1567) and the
[verified merge](../../iterations/I429-compiled-languages.md#verified-merge)
cover the five acceptance rows for all seven languages. The standalone
CLI retains 15 built-in grammars. Installing all seven packages still
saves 17,670,356 bytes on the measured GNU build. To restore a missing
language, use the [pinned package](../../reference/LANGUAGE-DOWNLOAD.md)
or a native build and start a new session. Desktop and SDK composition
retain 23 native grammars.
