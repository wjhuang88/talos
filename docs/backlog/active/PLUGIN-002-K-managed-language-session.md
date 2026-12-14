# PLUGIN-002-K Use installed languages in one session

Status: Complete

Completion Commit: a7e654679054986ecb16bab7eeb6fd1f04b9a059

Product and API Story under [PLUGIN-002](PLUGIN-002-official-bundle-delivery.md#remaining-stage-3-ownership) and [#1189](https://github.com/wjhuang88/talos/issues/1189). [I374](../../iterations/I374-managed-language-session.md), this assignment and [ADR-125](../../decisions/125-managed-language-session.md) took effect on main at `b5faf6b0` through [#1318](https://github.com/wjhuang88/talos/pull/1318).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-K explicit session use of separately installed Rust and Python Bundles with version binding and local revocation |
| Claimed At | 2026-12-14 |
| Source Issue | #1189 |
| Governance Claim PR | #1318 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Claim #1318](https://github.com/wjhuang88/talos/pull/1318) took effect at b5faf6b0. [Implementation #1320](https://github.com/wjhuang88/talos/pull/1320) passed [independent security and API review](https://github.com/wjhuang88/talos/pull/1320#issuecomment-7700171852) and [CI](https://github.com/wjhuang88/talos/actions/runs/49295007652). The [separate maintainer decision](https://github.com/wjhuang88/talos/pull/1320#issuecomment-7701858908) applied only to 3b8367d6. |
| Implementation PR | #1320 |
| Last Updated | 2026-12-14 |
| Handoff / Release Condition | Verify actual dispatch in one authorized session, denial and retirement, upgrades and rollback. Keep default installation, deletion, production trust and publication with #1189. |

## User outcome

An operator can review an installed Rust or Python package offline and explicitly choose it for a Talos invocation. Use both signed installations in one session without development directories, extraction or another download. Preserve the existing tool permissions and fallback behavior. Show the difference between a version selected on disk and the version serving the session.

## Observed baseline

On Linux at [#1317](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7693797553) (`1ae574ee`), two isolated homes each contained Rust and Python 0.3.0 installed from [producer CI 49210510124](https://github.com/wjhuang88/talos-plugins/actions/runs/49210510124) using disposable roots. Both rows were verified and eligible. Against a loopback model, print returned the same 17 normalized symbol results for Rust, Python, TypeScript and Go in each home. The language trace showed zero guest operations with just the installations and 16 with both explicit development directories. Check dispatch separately from output.

An independent CLI and SDK run in a fresh home agreed on seven reports across six install, upgrade and rollback operations. The two versions remained present after rollback and each trust record stayed unchanged with this particular index listing both releases. The original and upgrade modules have identical guest digests per language. Use the actual TBND identities and distinct behavioral fixtures to prove version isolation. Do not infer it from syntax output.

## Dependencies and ownership

[Signed installation](PLUGIN-002-D-signed-offline-installation.md), [TBND](PLUGIN-002-E-tbnd.md), [single-language download](PLUGIN-002-F-language-download.md), [discovery](PLUGIN-002-G-local-discovery.md), [policy](PLUGIN-002-J-bundle-policy.md#acceptance-on-2026-12-14) and [the explicit consumers](LANG-004-language-provider-composition-migration-closure.md#explicit-tui-progress-on-2026-12-14) are on main. Talos owns the managed binding and lifecycle in `talos-plugin` and runtime assembly in `talos-cli`. Reuse #616's canonical selection. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) retains guest source, producer checks, packaging, notices, signing and release. Use pinned test inputs without a sibling checkout. No cross-repository build dependency.

## Required Reads

Read [ADR-125](../../decisions/125-managed-language-session.md), [the delivery contract](../../proposals/PLUGIN-002-official-delivery-contract.md#installation-and-startup), [operator policy](../../reference/LOCAL-BUNDLES.md), [language distribution](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md) and [host assembly](../../decisions/104-host-composition-ownership-boundary.md). Inspect the [inventory](../../../crates/talos-plugin/src/signed/discovery/inventory.rs), [receipts](../../../crates/talos-plugin/src/signed/store.rs), [trust](../../../crates/talos-plugin/src/signed/trust.rs), [WASM admission](../../../crates/talos-plugin/src/wasm.rs), [lifecycle](../../../crates/talos-plugin/src/lifecycle.rs), [provider batch](../../../crates/talos-cli/src/registry.rs), [language routes](../../../crates/talos-cli/src/language_routing.rs) and [session handoff](../../../crates/talos-cli/src/session_transition.rs).

## Acceptance

1. Given either language alone or both installed in either order, preview each with `talos bundle session <rust|python> [--root PATH]` in a clean home. Verify exact identities, current trust and expiry, complete inspection, deterministic approval and no writes, execution, model setup or network. Prove that merely installing, listing, previewing, clearing an exclusion or restarting makes zero managed calls.
2. Given the reviewed digests, select either language or both with repeatable `--use-language NAME=SHA256` and optional `--bundle-root PATH`. Exercise print, piped input, inline, RPC and the TUI with real installed bytes in both argument orders. Prove independent routing of highlights and the four existing symbol operations, no wrong-language source delivery, unrelated built-ins, unchanged tool exposure, output protocols and zero guest dispatch for denied tools. Observe the actual selected versions locally. Repeat in isolation without access to the producer, guest directories or signing keys.
3. Given invalid or stale consent, changed source, pin, version, root, receipt or content, conflicting identities, duplicate languages, invalid paths, interrupted installation, lock contention, partial inventory, withdrawal, expiry, cancellation or exhausted limits, reject unsafe setup before publishing a partial batch. Check ABI disagreement, forbidden imports, traps and timeouts with bounded fixtures. Preserve valid explicit-only operation, legacy REPL and non-session commands.
4. Given one running session, upgrade just one language, authorize a fresh runtime and roll back. Verify the original binding remains usable while eligible. Observe actual behavior with distinct guest outputs. Exercise local disable, removal intent, invalid policy, signed withdrawal and expiry with retained handles, queued calls and an unrelated language. Prove no new calls under revoked authority, no silent fallback and no reactivation of a retired binding on clear. Cover successful and failed session transitions, same-generation replacement, cancellation, exit and release of the final in-memory reference.

## Boundary and recovery

Follow the [iteration checks](../../iterations/I374-managed-language-session.md#validation-and-recovery). Document the CLI, trust assumptions, local revocation limits and recovery in both READMEs and the language and Bundle guides. Keep automatic installation or activation, H and I, official keys, online refresh, Desktop and embedded runtime activation, durable leases, uninstall and collection, native helpers, parser removal, source cutover and publication with their respective owners. Leave #1189 and #616 open. An installed candidate session does not close released-byte acceptance.

## Review on 2026-12-14

The [host binding](../../../crates/talos-plugin/src/signed/session.rs) uses a separate session preview and a private batch. The [guarded provider](../../../crates/talos-plugin/src/signed/session/provider.rs) checks each operation, including multiple calls inside a single symbol callback. The [CLI and TUI](../../../crates/talos-cli/src/registry.rs) share the existing permission pipeline, language routes and publication fence. The [operator guide](../../reference/LOCAL-BUNDLES.md#choose-an-installed-language) explains what source reaches the guest and how to stop using it.

On main `b5faf6b0`, two isolated homes reproduced the baseline of 17 normalized symbol results with zero and 16 guest operations. The candidate used separate signed packages from [producer CI 49216046638](https://github.com/wjhuang88/talos-plugins/actions/runs/49216046638) at `6cd4ceacecb9c5f7c9e2cf00346620f21fe7c3ec` and disposable pins. Each test moved the source mirror out of reach before session admission. On Linux, 20 runs across print, piped input, inline and RPC matched the control protocol, tools and results with 192 guest operations. Another 56 denied tool calls made no guest dispatch. Five real terminal runs exercised 145 tool calls, matching Rust and Python highlights, both argument orders, unrelated languages and the private store display. The loopback model received no approval, store path or package diagnostic.

A separate terminal run kept the previous version after upgrade, rejected a stale replacement, accepted a fresh runtime after rollback and retired Rust after a removal decision. Clearing the exclusion left Rust retired. The mixed directory query stopped at the unavailable provider. Python and unrelated single-file queries still succeeded. The producer's two versions share guest bytes per language. Separate [behavioral fixtures](../../../crates/talos-plugin/src/signed/tests/session_tests.rs) returned different version labels across upgrade and rollback. An independent Rust caller checked both languages, cross-language rejection, per-operation admission and retained handles after owner drop.

Local review found two gaps before the first managed ABI probe. The policy recheck now uses the exact bytes that established eligibility, including across disable, clear and disable again. The host counts actual built-ins alongside explicit sources. The test admits 64 sources and rejects 65. The router also checks aliases and duplicate language declarations before opening the store, including duplicate assignments for a language outside the requested pair.

The HTTPS loopback used both installation orders, cold and warm selections, upgrades and offline rollback with the pinned producer inputs. The optimized external Rust consumer used the same two installed 0.3.0 packages. On this Linux machine, 40 warm calls per language gave median local rechecks of 240 µs for Python and 265 µs for Rust. Median end-to-end highlights took 15.1 and 41.4 ms respectively with other tests running. These small samples describe that run only.

Keep the child in Review for the [remaining gates](../../iterations/I374-managed-language-session.md#validation-and-recovery). No startup download, automatic execution, production keys, durable leases, physical removal or release.

## Acceptance on 2026-12-14

[Implementation #1320](https://github.com/wjhuang88/talos/pull/1320) merged `3b8367d694c6cf4d32753a65eb699f0f76ca2767` at `a7e654679054986ecb16bab7eeb6fd1f04b9a059`. Rechecked both parents and the reviewed tree. [Native CI](https://github.com/wjhuang88/talos/actions/runs/49295007652) passed twelve jobs. [All five Kit jobs](https://github.com/wjhuang88/talos/actions/runs/49295007679) and the [five archive and ten member checks](https://github.com/wjhuang88/talos/pull/1320#issuecomment-7701772137) passed. The downloaded Linux x86_64 Kit accepted the example, rejected its modified digest and ran all three commands on both languages and versions. [Main CI](https://github.com/wjhuang88/talos/actions/runs/49306458401) passed all six applicable checks with six skipped.

Pinned Rust 1.99.0 passed formatting, strict Clippy, 762 locked CLI and plugin tests, 141 reduced-feature tests, three additional feature builds, MSVC test compilation, both governance checks and the full preflight with 6,065 tests and the external consumers. Two existing SEARCH claim warnings remain unrelated. [Host results](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7701980223) and the [language owner](https://github.com/wjhuang88/talos/issues/616#issuecomment-7701983053) record actual use, denial and retirement separately from the release gates. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4#issuecomment-7702452089) retains production and publication. Keep #1189 and #616 open for the outstanding host and cross-repository work.
