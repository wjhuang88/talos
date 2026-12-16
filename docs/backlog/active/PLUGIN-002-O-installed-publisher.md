# PLUGIN-002-O Identify the publisher of an installed language

Status: Complete

Completion Commit: 093d2a077d152ce8e79b05a9b11413df23604cdd

An operator needs to know whether an installed Rust or Python package matches a release recognized by this copy of Talos. Two publishers can sign the same file under different roots. The [observed inventories](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7741641656) were identical. [PLUGIN-002](PLUGIN-002-official-bundle-delivery.md#independent-publisher-intake) owns this distinction under [#1189](https://github.com/wjhuang88/talos/issues/1189).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-O read-only comparison of one installed language against the host distribution's publisher record |
| Claimed At | 2026-12-16 |
| Source Issue | #1189 |
| Governance Claim PR | #1360 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1360](https://github.com/wjhuang88/talos/pull/1360) merged at [be9cd5d1](https://github.com/wjhuang88/talos/commit/be9cd5d1ab918b6da8de20a64554f20b30becff3) after [independent review](https://github.com/wjhuang88/talos/pull/1360#issuecomment-7744274912) and a [maintainer decision](https://github.com/wjhuang88/talos/pull/1360#issuecomment-7755384205). [Implementation #1362](https://github.com/wjhuang88/talos/pull/1362) passed [security and API review](https://github.com/wjhuang88/talos/pull/1362#issuecomment-7756931757), [native CI](https://github.com/wjhuang88/talos/actions/runs/49700819509) and [five Kit jobs](https://github.com/wjhuang88/talos/actions/runs/49700819543). The [maintainer decision](https://github.com/wjhuang88/talos/pull/1362#issuecomment-7757521311) covered `3e5b7b33`. |
| Implementation PR | #1362 |
| Last Updated | 2026-12-16 |
| Handoff / Release Condition | Verify independent roots, exact package comparison, refusal on uncertainty and unchanged local state. Keep production entries and offers with #1189. |

## Scope

Add an explicit offline view to `talos bundle status <id> --publisher` in [I382](../../iterations/I382-installed-publisher.md). Restrict this view to the two canonical language IDs. [ADR-131](../../decisions/131-installed-publisher.md) describes the evidence and the limits of the result. The reviewed table ships empty. Operators can still compare the observed initial fingerprint and exact release with an author through an independent channel. The default status, list, manual workflows and session approvals keep their existing contracts.

Talos owns comparison and admission. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) supplies the signed bytes and publication evidence. [Independent authors](https://github.com/wjhuang88/talos-plugins/issues/50) control their own roots. Leave production entries, host distribution authentication, network access, source selection, [interactive requests](PLUGIN-002-H-interactive-language-demand.md), [initial setup](PLUGIN-002-I-official-starter-installation.md), automatic loading and release to their separate decisions.

## Acceptance

| Given | When | Required observation |
|---|---|---|
| An eligible managed installation and the shipping empty table | The operator requests the publisher view | Show the observed initial root SHA-256 and release identity with no host record. Never infer a publisher from a name. |
| Two otherwise identical installations under unrelated roots | A test host recognizes exactly one | Only the installation with the approved initial root and exact release matches. Report a different root explicitly and preserve both stores. |
| An authorized rotation or renewal | Current evidence still validates the same approved file | Match against the original pin. A replacement initial pin, another version or altered content cannot inherit that match. |
| A missing, excluded, removed, expired, withdrawn, conflicted or unverifiable selection | Inspection cannot establish current eligibility | Return a bounded local reason or an error. Produce no positive result, approval or automatic repair. |
| Both languages installed | The operator changes or revokes just one | Inspect each independently. Check both orders. Preserve valid results for the other language when inventory is complete. |
| Any invocation, including interruption or concurrent writes | The command exits | No network, store mutation, guest execution or approval. Keep private paths, source URLs, trust documents and credentials out of this view. |

## Required Reads

Use the [signed profile](../../decisions/117-signed-offline-bundle-installation.md), [TBND](../../decisions/118-tbnd.md), [language checks](../../decisions/119-language-download.md), [discovery](../../decisions/120-local-bundle-discovery.md), [session inspection](../../decisions/125-managed-language-session.md), [revocation](../../decisions/127-managed-language-revocation.md), [host comparison](../../decisions/131-installed-publisher.md) and [validation plan](../../iterations/I382-installed-publisher.md#execution-and-verification). Keep implementation and release evidence separate.

## Implementation candidate on 2026-12-16

The [CLI](../../../crates/talos-cli/src/bundle.rs) exposes [offline comparison](../../reference/LOCAL-BUNDLES.md#check-the-publisher-offline) for one installed Rust or Python package before model setup. The [signed library](../../../crates/talos-plugin/src/signed/publisher.rs) uses the same bounded eligibility check as session admission. The integrated table is empty. Only internal tests use recognized records.

[I382](../../iterations/I382-installed-publisher.md#local-verification-on-2026-12-16) records the comparison inputs and results. See the [acceptance](../../iterations/I382-installed-publisher.md#acceptance-on-2026-12-16) for merged [#1362](https://github.com/wjhuang88/talos/pull/1362) at `093d2a07`. The [parent](PLUGIN-002-official-bundle-delivery.md#independent-publisher-intake) retains real entries, authenticated host release, production signing and any offer to fetch or run a guest.
