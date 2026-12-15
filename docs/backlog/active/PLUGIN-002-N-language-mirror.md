# PLUGIN-002-N Approve one alternate language repository

Status: Complete

Completion Commit: 3f65498286add0d4b50859c1edcde2fa65a74a46

A user can reach the regional repository while the global site is down. [#1189](https://github.com/wjhuang88/talos/issues/1189) calls for installation in this situation without changing who may publish the package. Let an operator request one version of Rust or Python from two named copies and authorize one bounded switch. Keep the existing one-source command available.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-N one approved alternate HTTPS source for a single language download |
| Claimed At | 2026-12-15 |
| Source Issue | #1189 |
| Governance Claim PR | #1345 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1345](https://github.com/wjhuang88/talos/pull/1345) merged at [1fbfe4c1](https://github.com/wjhuang88/talos/commit/1fbfe4c176ea73a96ee09bb5e10f3c2d1f36f21d) after [technical review](https://github.com/wjhuang88/talos/pull/1345#issuecomment-7727304858) and a [maintainer decision](https://github.com/wjhuang88/talos/pull/1345#issuecomment-7727431722). [Implementation #1350](https://github.com/wjhuang88/talos/pull/1350) passed [security and API review](https://github.com/wjhuang88/talos/pull/1350#issuecomment-7732834260), [native CI](https://github.com/wjhuang88/talos/actions/runs/49526256662) and [five Kit jobs](https://github.com/wjhuang88/talos/actions/runs/49526256622). The [maintainer decision](https://github.com/wjhuang88/talos/pull/1350#issuecomment-7736317301) applied to `19c19982`. |
| Implementation PR | #1350 |
| Last Updated | 2026-12-15 |
| Handoff / Release Condition | Source binding, recovery and refusal verified. Production distribution and mainland trials remain with #1189. |

## Baseline and dependencies

On [the host source after #1344](https://github.com/wjhuang88/talos/commit/1942ae3f1569ad25cad91f6acb27bce1c84f6e8c), `talos bundle download --help` offers one source. The Linux executable tested for [#1340](https://github.com/wjhuang88/talos/pull/1340) rejected `--mirror` with exit 2. [I368](../../iterations/I368-language-download.md) binds approval and the selected receipt to one base. A second address supplied to a transport alone would let bytes come from an unreviewed location and could put the wrong source on the receipt. [ADR-129](../../decisions/129-language-mirror.md) defines the proposed extension. Both the assignment and that decision must reach main before implementation.

Talos owns the operator input, TLS transport, consent, signature checks, recovery and local receipts. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) retains packaging and publication of identical signed files. Two controlled test origins can serve the same disposable repository. Public endpoint selection, published binaries, production trust, automatic installation, activation, background updates and region detection remain outside [I380](../../iterations/I380-language-mirror.md). Keep [first interactive use](PLUGIN-002-H-interactive-language-demand.md) and [first setup](PLUGIN-002-I-official-starter-installation.md) separate. A successful fixture cannot establish mainland performance.

## Acceptance

| Given | When | Expected result |
|---|---|---|
| A single source | The operator omits the alternate | Preserve the prior preview, approval, API, request bounds and offline rollback. |
| Two different canonical bases | The first serves the signed data | Show both sources in the approval. Only the first receives traffic. A preview never requests the package or writes the store. |
| The primary cannot be reached | The operator previews and then approves a specific version | The alternate alone can supply the complete verified chain and one matching TBND. Run in both directions, including a regional primary with global access unavailable. |
| The first site fails during either metadata inspection or target transfer | The approved alternate is available | Switch at most once. Verify the completed metadata prefix, preserve signed identity and trust history, and start a failed transfer from byte zero. Show which site supplied the result. |
| The operator changes one address, their order, the version, pin, package or destination | The previous approval is reused | Refuse before requesting the target or writing trust. Require a new preview. |
| The first site returns a trust, TLS, integrity, identity or policy error | A healthy second site exists | Refuse without contacting it. Preserve the previous selection and any approved withdrawal. An alternate with conflicting history must also fail. |
| Both routes fail or an operation times out or is cancelled | The user retries or rolls back | Stop within the shared bounds. Keep verified trust progress, the previous eligible selection and the other language intact. Preserve immutable receipts, support an explicit retry and release the install lock. |

## Required Reads

Read the [regional contract](../../proposals/PLUGIN-002-official-delivery-contract.md#mainland-china-delivery-and-fallback), [operator consent](../../decisions/077-consented-on-demand-bundle-resolution.md), [offline trust](../../decisions/117-signed-offline-bundle-installation.md), [TBND](../../decisions/118-tbnd.md), [one-source transport](../../decisions/119-language-download.md), [removal](../../decisions/126-managed-bundle-uninstall.md), [local revocation](../../decisions/127-managed-language-revocation.md), [download API](../../../crates/talos-plugin/src/signed/download.rs), [selection](../../../crates/talos-plugin/src/signed/store.rs), [transport](../../../crates/talos-cli/src/bundle/transport.rs) and [operator guide](../../reference/LANGUAGE-DOWNLOAD.md). Record validation with [I380](../../iterations/I380-language-mirror.md).

## Implementation candidate on 2026-12-15

The [operator guide](../../reference/LANGUAGE-DOWNLOAD.md#choose-an-alternate) describes how to review an ordered pair. The [library](../../../crates/talos-plugin/src/signed/download/mirror.rs) verifies the signed chain and the completed metadata on a switch. The [CLI](../../../crates/talos-cli/src/bundle/transport.rs) controls the two HTTPS connections and the shared budget. A request without `--mirror` keeps its original API and approval domain. No source or pin comes from a configuration default.

The [iteration](../../iterations/I380-language-mirror.md#local-verification-on-2026-12-15) records checks against two controlled origins. A successful installation reports the actual supplier or verified local reuse. A retained conflict blocks the installation but the operator can still review a signed withdrawal. The [parent](PLUGIN-002-official-bundle-delivery.md#remaining-stage-3-ownership) retains official site selection, production trust, real mainland trials, release and migration.

## Acceptance on 2026-12-15

The [implementation](https://github.com/wjhuang88/talos/pull/1350) merged at [3f654982](https://github.com/wjhuang88/talos/commit/3f65498286add0d4b50859c1edcde2fa65a74a46) under [ADR-129](../../decisions/129-language-mirror.md). The [iteration](../../iterations/I380-language-mirror.md#acceptance-on-2026-12-15) records the reviewed change and validation. An operator can try a regional copy first and authorize one switch on temporary failure. Verification failures stop the command. The [producer](https://github.com/wjhuang88/talos-plugins/issues/4) retains publication and [replica checks](https://github.com/wjhuang88/talos-plugins/pull/64). Keep #1189 open for production trust, regional service and network trials, setup, activation, migration and release.
