# LANG-004-E3 Install and restore the Rust and Python releases

Status: Complete

Product Story · P1 · [LANG-004](LANG-004-language-provider-composition-migration-closure.md)
· [#616](https://github.com/wjhuang88/talos/issues/616) · [I432](../../iterations/I432-rust-python-releases.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-E3 offer pinned Rust and Python releases with explicit upgrade and recovery |
| Claimed At | 2026-12-29 |
| Source Issue | #616 |
| Governance Claim PR | #1578 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer requested host acceptance and installation for Rust and Python under #616. See the [independent technical, API and security review](https://github.com/wjhuang88/talos/pull/1579#issuecomment-8179927234) and the separate [delegated merge decision](https://github.com/wjhuang88/talos/pull/1579#issuecomment-8179947428). |
| Implementation PR | #1579 |
| Last Updated | 2026-12-29 |
| Handoff / Release Condition | Verified explicit upgrades and offline rollback on main. Leave native retirement and the remaining matrix with #616. |

The claim and activation took effect when [#1578](https://github.com/wjhuang88/talos/pull/1578) merged into main.

## User outcome

A user can install Rust or Python 0.3.2 directly and restore a checked
copy offline. Upgrading the CLI leaves existing choices alone. The user
can replace or roll back either package independently and verify the
version before restarting. Keep native analysis during this transition.

## Required reads

- [Producer release](https://github.com/wjhuang88/talos-plugins/actions/runs/52457024623) and [fixed list](https://github.com/wjhuang88/talos-plugins/blob/10127a8a533fd6d86bf5ecf0a44cc06b5a159bc7/docs/releases/languages-0.3.2.json).
  The [prior host check](https://github.com/wjhuang88/talos/issues/616#issuecomment-8156830437) used the same two archives.
- [Direct releases](../../decisions/153-direct-releases.md),
  [I406 acceptance](PLUGIN-002-AE-direct-releases.md#acceptance-on-2026-12-22),
  [Go recovery](../../decisions/163-go-language-distribution.md) and
  [the version decision](../../decisions/167-rust-python-releases.md).
- [TUI](../../decisions/121-explicit-language-routing.md),
  [CLI](../../decisions/122-cli-language-routing.md) and
  [language inventory](../../decisions/123-language-capabilities.md).

## Acceptance

1. Check both published tags, immutable assets and producer evidence.
   Explicit CLI add and private terminal confirmation offer 0.3.2. Check
   the exact archive and WASM lengths and SHA-256 values, identity,
   capability, target and protocols. Retain bounded GitHub transport,
   isolated execution and the publisher warning. Reject aliases.
2. Restore a checked 0.3.2 or original public 0.3.0 copy offline. Report
   the version actually installed. Verify old profiles without a network
   or write, both replacement orders, running sessions, restart and
   downgrade with an older host. Do not silently upgrade, replace or
   grant trust to an existing choice.
3. Reject wrong or changed files, unsafe paths and competing writers.
   Preserve old bytes on interrupted installation, cancellation, failed
   checks or policy conflicts. Disabled and removed packages stay blocked.
   Preserve explicit routing, saved opt-out, independent removal, signed
   state, lazy initialization and refusal to retry a failed selection
   through another provider.
4. Compare real analysis in mixed Rust, Python and peer projects through
   CLI and TUI. Check highlighting, all four symbol operations, production
   permission denial, order and revocation. Exercise the other direct
   packages and keep native defaults, signed commands and profiles intact.
5. Update [downloads](../../reference/LANGUAGE-DOWNLOAD.md),
   [local management](../../reference/LOCAL-BUNDLES.md) and
   [distribution](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md).
   Explain old-client behavior, source exposure and recovery. Repeat
   the checks with independently installed GNU and musl builds of main.

## Candidate for review on 2026-12-29

Under [#1578](https://github.com/wjhuang88/talos/pull/1578),
`e11f0532b` pins the two public versions and
`fc5b6e5d1` implements CLI and private terminal installation,
startup compatibility and offline rollback. Both GNU and musl passed
the [host checks](../../iterations/I432-rust-python-releases.md#installed-candidate).
See [how to change versions](../../reference/LANGUAGE-DOWNLOAD.md#update-or-roll-back-rust-and-python).
Retain the signed 0.3.0 route and both native grammars. An existing
preview still has weaker admission than a fresh installation.
At this point the remaining gates were independent review, CI, a
merge decision and installation on main.

## Acceptance on main

Completion Commit: 863887a25fa764ccb2e5eb11595481c5385616fd

[Implementation #1579](https://github.com/wjhuang88/talos/pull/1579) and the
[installed checks](../../iterations/I432-rust-python-releases.md#verified-merge)
cover all five acceptance rows. Direct add and private confirmation
offer 0.3.2. Offline recovery accepts either pinned public version.
The previous CLI can read the restored preview after restart.
Keep both native grammars until a separate distribution decision.
Retain #616 and plugin #197.
