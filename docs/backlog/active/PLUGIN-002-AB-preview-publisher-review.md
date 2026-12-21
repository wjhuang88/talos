# PLUGIN-002-AB Review language preview publishers offline

Status: Complete

Completion Commit: a4846cdefc5c868303d6ef8d26e0b049cd864cd7

Technical Story under [PLUGIN-002](PLUGIN-002-official-bundle-delivery.md#independent-publisher-intake) and [#1189](https://github.com/wjhuang88/talos/issues/1189). [I401](../../iterations/I401-preview-publisher-review.md) and this claim become effective on merge of #1436. The maintainer needs a repeatable check for each developer's control of the keys before reviewing a first language preview.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-AB review initial language developer preview applications and record local decisions |
| Claimed At | 2026-12-20 |
| Source Issue | #1189 |
| Governance Claim PR | #1436 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1436](https://github.com/wjhuang88/talos/pull/1436) took effect at `1490235f`. [#1437](https://github.com/wjhuang88/talos/pull/1437) records independent technical, security and API review of `71f4db10` and the sole maintainer’s authorization to merge after all 17 checks and final review. |
| Implementation PR | #1437 |
| Last Updated | 2026-12-21 |
| Handoff / Release Condition | Verify both IDs with isolated public proofs, concurrent use, rejection, grant and revocation tests and record the operator procedure. Leave host trust empty. |

## Scope and acceptance

- Given an independently reviewed initial fingerprint, account and origin, issue a short-lived challenge for exactly one reserved language ID. Accept the developer's proof once only when distinct targets signatures meet the current threshold. Refuse substitutions, duplicate or foreign keys, replay and competing claims. Preserve the other ID.
- Given a verified application, require an explicit maintainer decision with evidence before recording time-limited preview rights. Verify current status, expiry and terminal revocation. Recheck the predecessor under lock. No approval from a malformed, partial, stale or copied response.
- Run the maintenance executable on actual signed public roots with external signatures. Document review, recovery and local limits in the offline Bundle reference. Keep private material outside the host, CI and packager.

The Rust `talos-plugin` maintainer feature and example use existing libraries. Keep the installed CLI, publisher table, network, releases, stable trust and third-party policy unchanged. Registration service, future root updates and distributing decisions remain with #1189. [Plugin #80](https://github.com/wjhuang88/talos-plugins/issues/80) retains signing and release evidence.

## Required reads

Read [ADR-150](../../decisions/150-preview-publisher-review.md), [ADR-117](../../decisions/117-signed-offline-bundle-installation.md), [ADR-131](../../decisions/131-installed-publisher.md), [the enrollment proposal](../../proposals/PLUGIN-002-official-delivery-contract.md#publisher-enrollment), [the profile](../../../crates/talos-plugin/src/signed/profile.rs) and [the offline reference](../../reference/OFFLINE-BUNDLES.md). Follow [I401 verification](../../iterations/I401-preview-publisher-review.md#verification) and the collaboration and testing procedures.

## Review evidence on 2026-12-20

[Claim #1436](https://github.com/wjhuang88/talos/pull/1436) took effect at [1490235f](https://github.com/wjhuang88/talos/commit/1490235f6005a0561873b83465cd102d92f19f99). The [maintainer command](../../reference/OFFLINE-BUNDLES.md#review-a-preview-publisher-offline) now checks the first two applications with a single private journal, independent head and separate grant and revocation decisions. It has no connection to the installed trust table.

On Linux x86_64 the opt-in package suite passed 191 tests, including seven new reviewer cases. Strict Clippy and the locked Windows MSVC cross-check included tests and examples. In two network-isolated runs with an empty executable search path, an independent external signer reconstructed both challenges. Each language order produced eight records. Wrong pins, an extra signed newline, reused proofs, stale decisions and repeat grants failed. Revoking one grant preserved the other. These used disposable keys, simulated decisions and temporary stores only.

Require the workspace preflight, both governance validators, applicable native CI, independent technical, security and API review, and final merge checks. Record the implementation PR and acceptance in the closure. Keep real grants, production recognition and publication separate under #1189 and [plugin #80](https://github.com/wjhuang88/talos-plugins/issues/80).

## Acceptance on 2026-12-21

[Implementation #1437](https://github.com/wjhuang88/talos/pull/1437) merged at [a4846cde](https://github.com/wjhuang88/talos/commit/a4846cdefc5c868303d6ef8d26e0b049cd864cd7). The [iteration evidence](../../iterations/I401-preview-publisher-review.md#acceptance-on-2026-12-21) covers local and native validation, the independently confirmed roots, both external proofs and replay rejection. This completes the offline review tool.

The maintainer separately authorized a developer preview for each of the two IDs only. [The host record](PLUGIN-002-official-bundle-delivery.md#independent-publisher-intake) tracks the scope and deadline. [Plugin #80](https://github.com/wjhuang88/talos-plugins/issues/80) owns the release evidence. Production admission, third-party listing, subsequent grants and authenticated revocation distribution remain open under #1189.
