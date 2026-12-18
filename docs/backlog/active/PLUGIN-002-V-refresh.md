# PLUGIN-002-V Refresh the signed index of an installed language

Status: Complete

Completion Commit: 46ee39e05bfc83667637bc5384504c5f4148a9ca

The [official delivery owner](PLUGIN-002-official-bundle-delivery.md#official-installation-and-language-demand) under [#1189](https://github.com/wjhuang88/talos/issues/1189) needs a way for an operator to receive a renewal or withdrawal when the installed package has no corresponding upgrade. The [publisher's offline experiment](https://github.com/wjhuang88/talos-plugins/blob/12cf990164737da4ea01908e2768f3ae07cac30f/docs/tasks/github-releases.md#renewable-asset-acceptance-on-2026-12-18) found that approving an unavailable version can advance trust while returning an installation error.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-V explicit metadata refresh for one installed language from GitHub Releases |
| Claimed At | 2026-12-18 |
| Source Issue | #1189 |
| Governance Claim PR | #1417 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1417](https://github.com/wjhuang88/talos/pull/1417) established the claim at `c0970429`. [#1418](https://github.com/wjhuang88/talos/pull/1418) records independent technical, security and API review of `4019cf7f` and the separate maintainer decision after all 17 checks passed. |
| Implementation PR | #1418 |
| Last Updated | 2026-12-18 |
| Handoff / Release Condition | Verify renewal and withdrawal using the CLI with isolated stores. Retain production trust and publication under #1189. |

## Deliverable

Run `talos bundle refresh rust --source github --release X.Y.Z --root-sha256 PIN --root STORE` or select `python`. Inspect the signed index, prior selection, new evidence and effect on the installed version. Repeat with `--approve SHA256` to save the verified metadata alone. The operator provides the exact release containing the index. The installed version can differ. This keeps the [existing downloader](PLUGIN-002-R-github-releases.md) and the installation and rollback consent formats intact.

## Acceptance

| Given | When | Required result |
|---|---|---|
| An existing portable Rust or Python selection under the authenticated initial root | Preview a newer release with the same eligible target | Fetch metadata only. Show the immutable origin, prior state, verified chain, expiry and projected eligibility. Leave the store unchanged. |
| A renewal or a complete signed withdrawal, including an empty index | Approve that exact preview | Record verified trust progress and report the effect. Keep versions, selections, exclusions and saved choices intact. Compare local status and reject stale history. |
| A missing or removed selection, wrong pin, invalid release, incompatible ID or unsupported source | Request a refresh | Refuse before any network call or change to the store. Never bootstrap trust. |
| A failed fetch, stale or partial metadata, invalid signature, cancellation, expired evidence or changed offer | Preview or recheck | Reject invalid evidence and stale approval. Preserve the existing interruption and recovery rules for approved trust writes. |
| A second language, a disabled package or an active session | Refresh one language | Preserve the other language and operator exclusions. Existing checks must deny new use of a withdrawn version. Never launch a guest. |

## Dependencies and handoff

Use `talos-plugin` for trust and consent and `talos-cli` for transport and presentation. Retain the existing self-contained Rust runtime, GitHub redirect policy and installation lock. Exclude automatic requests, other origins, starter packages, native helpers, package downloads, activation, new credentials and production publication. [Plugin #80](https://github.com/wjhuang88/talos-plugins/issues/80) owns release snapshots and signer custody. Keep #1189 open for real downloads and migration. Update both READMEs, the Bundle operator reference and CLI help.

## Required Reads

Read [I395](../../iterations/I395-bundle-refresh.md), [the refresh decision](../../decisions/144-bundle-refresh.md), [signed installation](../../decisions/117-signed-offline-bundle-installation.md), [language download](../../decisions/119-language-download.md), [GitHub assets](../../decisions/138-github-bundle-delivery.md), [local policy](../../decisions/124-bundle-policy.md), [revocation](../../decisions/127-managed-language-revocation.md), [the existing tests](../../../crates/talos-plugin/src/signed/tests/download_tests.rs) and [offline recovery](../../reference/OFFLINE-BUNDLES.md).

## Candidate verification

The [I395 rehearsal](../../iterations/I395-bundle-refresh.md#local-rehearsal) covers both languages. The host can confirm a renewal or a signed empty index while keeping the installed version. See [the operator procedure](../../reference/OFFLINE-BUNDLES.md#refresh-an-installed-language). Retain actual publication and production acceptance with #1189.

## Delivery evidence

The [implementation PR](https://github.com/wjhuang88/talos/pull/1418) merged at [46ee39e0](https://github.com/wjhuang88/talos/commit/46ee39e05bfc83667637bc5384504c5f4148a9ca). [I395](../../iterations/I395-bundle-refresh.md#acceptance-on-2026-12-18) records the two language sequences, host checks and candidate Kit verification. [PLUGIN-002-W](PLUGIN-002-W-snapshot-download.md) handles first installs after renewal. Production publication remains with [plugin #80](https://github.com/wjhuang88/talos-plugins/issues/80).
