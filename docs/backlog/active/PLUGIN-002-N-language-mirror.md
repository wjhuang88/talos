# PLUGIN-002-N Approve one alternate language repository

Status: In Progress upon merge of #1345

A user can reach the regional repository while the global site is down. [#1189](https://github.com/wjhuang88/talos/issues/1189) calls for installation in this situation without changing who may publish the package. Let an operator request one version of Rust or Python from two named copies and authorize one bounded switch. Keep the existing one-source command available.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-N one approved alternate HTTPS source for a single language download |
| Claimed At | 2026-12-15 |
| Source Issue | #1189 |
| Governance Claim PR | #1345 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1345](https://github.com/wjhuang88/talos/pull/1345) requires independent security and API review, applicable CI and a separate maintainer decision on the reviewed commit. The implementation requires its own review and decision. |
| Implementation PR | Not started |
| Last Updated | 2026-12-15 |
| Handoff / Release Condition | Verify source binding, single-switch recovery, actual provenance and refusal on trust failures. |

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
