# LANG-004-E6 Choose Rust and Python analysis

Status: Review

Product Story · P1 · [LANG-004](LANG-004-language-provider-composition-migration-closure.md)
· [#616](https://github.com/wjhuang88/talos/issues/616) · [I438](../../iterations/I438-rust-python-native-options.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-E6 make native Rust and Python analysis optional in the standalone CLI |
| Claimed At | 2026-12-30 |
| Source Issue | #616 |
| Governance Claim PR | #1598 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer directed continued retirement under #616 after publication of the individual packages. Require independent Agent review and a separate delegated merge decision on each verified head. |
| Implementation PR | Not started |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Verify each distribution decision, installed recovery and mixed results. Leave #616 and plugin #197 open. |

Both claim and activation take effect only on the reviewed [#1598](https://github.com/wjhuang88/talos/pull/1598) merge into main.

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
Keep YAML recognition only. Require CI, independent review, a separate
delegated merge decision and verification of both main installations
before completion. Keep the final distribution matrix under #616.
