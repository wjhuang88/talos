# LANG-004-E6 Choose Rust and Python analysis

Status: Complete

Product Story · P1 · [LANG-004](LANG-004-language-provider-composition-migration-closure.md)
· [#616](https://github.com/wjhuang88/talos/issues/616) · [I438](../../iterations/I438-rust-python-native-options.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-E6 make native Rust and Python analysis optional in the standalone CLI |
| Claimed At | 2026-12-30 |
| Source Issue | #616 |
| Governance Claim PR | #1598 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer directed continued retirement under #616. See the [independent technical, API and security review](https://github.com/wjhuang88/talos/pull/1599#issuecomment-8199166399) and the separate [delegated merge decision](https://github.com/wjhuang88/talos/pull/1599#issuecomment-8199187461). |
| Implementation PR | #1599 |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Verified both native options, absence, installation, replacement and recovery on main. Leave the final matrix under #616. |

The claim and activation took effect when [#1598](https://github.com/wjhuang88/talos/pull/1598) merged into main.

## User outcome

Choose Rust and Python independently, even on a machine with no native
grammars. Retain the two direct release choices, offline recovery from
a previous archive and explicit native build options. Make the result
of a missing selection visible to both terminal and tool users.

## Required reads

- [Release evidence](https://github.com/wjhuang88/talos-plugins/issues/205#issuecomment-8182995830), [0.3.2 manifest](https://github.com/wjhuang88/talos-plugins/blob/10127a8a533fd6d86bf5ecf0a44cc06b5a159bc7/docs/releases/languages-0.3.2.json),
  [I432 upgrade checks](https://github.com/wjhuang88/talos/issues/616#issuecomment-8180443499) and
  [I437 acceptance](LANG-004-E5-javascript-typescript-languages.md#acceptance-on-main).
- [Default distribution](../../decisions/076-language-provider-default-distribution-policy.md),
  [direct delivery](../../decisions/153-direct-releases.md),
  [preview recovery](../../decisions/167-rust-python-releases.md)
  and [native options](../../decisions/171-rust-python-native-options.md).
- [TUI](../../decisions/121-explicit-language-routing.md),
  [CLI](../../decisions/122-cli-language-routing.md),
  [language inventory](../../decisions/123-language-capabilities.md)
  and [the SDK contract](../../reference/RUNTIME-SDK-CONTRACT.md).

## Acceptance

1. Verify the pinned public Rust and Python 0.3.2 archives and modules.
   Compare both with the prior CLI, local 0.3.0 recovery and development
   directories. Retain saved choices, opt-out, signed and direct priority,
   exclusions, replacement checks and the previous file on failure.
   Exercise add, list, removal, restart, local recovery, private TUI
   confirmation, skip, retry and cancellation.
2. Compare highlights and all four symbol operations on both extensions.
   Include Unicode, Rust generics, methods and macros, Python classes,
   decorators, imports and lambdas. Check aliases, canonical fences,
   input limits and syntax misses. Record differences.
3. Verify print, pipe, inline, RPC and TUI. Test an empty profile, both
   orders, conflicting declarations, denied operations, a stopped or
   failing provider, partial directory results and explicit restart.
   Preserve plain text and report unavailable queries. Never transfer
   a failed request to another provider. Verify an unrelated guest and
   native Go and TypeScript in compatible builds.
4. Compare default, no-default and release builds, each native option
   independently and together, Desktop and existing SDK compatibility
   features. Verify grammar registrations and dependencies. Measure
   host bytes, archives, modules and first and repeat calls separately.
   Retain each default until its own checks justify removal.
5. Update [downloads](../../reference/LANGUAGE-DOWNLOAD.md),
   [local management](../../reference/LOCAL-BUNDLES.md),
   [distribution](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md)
   and affected embedding and API references. Install and verify the
   merged GNU and musl CLI. Record YAML as recognition only. Leave
   the final distribution and size matrix under #616.

## Implementation review

[Query and highlight results](../../iterations/I438-rust-python-native-options.md#rust-and-python-queries)
and [installed behavior](../../iterations/I438-rust-python-native-options.md#installed-behavior)
cover both native options, the standalone build with no native grammars,
saved 0.3.0 choices, 0.3.2 installation and recovery. See the
[download guide](../../reference/LANGUAGE-DOWNLOAD.md#update-or-roll-back-rust-and-python)
and [native build options](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#native-compatibility).
Keep YAML recognition only. The final distribution matrix remains under #616.

## Acceptance on main

Completion Commit: cbac0d832fd5c00dbb721de8b32250def4159be2

[Implementation #1599](https://github.com/wjhuang88/talos/pull/1599) and the
[installation checks](../../iterations/I438-rust-python-native-options.md#verified-merge)
cover the five acceptance rows. Rust and Python are optional individually
in the standalone CLI. Users may install either release, restore an
earlier archive offline or build with the corresponding native option.
Retain the [query and highlight limits](../../iterations/I438-rust-python-native-options.md#limits-and-repeat-checks).
Keep the final distribution matrix under #616.
