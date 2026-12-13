# I367 Single TBND distribution format

Status: Complete

Completion Commit: 21ef9304e264d05707fab87457b591627952f66e

The [PLUGIN-002-E owner](../backlog/active/PLUGIN-002-E-tbnd.md) holds this claim. This table mirrors it. The reviewed merge of #1297 established the claim, activation and [ADR-118](../decisions/118-tbnd.md).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | PLUGIN-002-E single TBND file format for host validation, signed installation, rollback and standalone Kit |
| Claimed At | 2026-12-13 |
| Source Issue | #1189 |
| Governance Claim PR | #1297 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer chose .tbnd and direct replacement. Require independent API and security review, exact-head checks and a separate merge decision. No release. |
| Implementation PR | #1299 |
| Last Updated | 2026-12-13 |
| Handoff / Release Condition | Record both candidate commits, digests and host verification. Retain published Kit consumption, discovery, online transport and activation with their existing owners. |

## Selection and disposition

At main `ea5d1934352ce973418b8385b741e07b29671496`, close I366 with its existing implementation evidence and retain PLUGIN-002-B in Review for deferred publication. The maintainer requested a direct switch to a single distribution file before discovery consumes installed state. I249 remains deferred. I277, I302 and I318 retain human or platform review. I324 retains its production decision blocker. I334 and I340 keep their runtime and provider work. I359, I360 and I362 retain Computer qualification and composition. I363 retains Git approval. I364 is active with the search owner. No separately Blocked iteration header or overlapping PR was found. [Plugin #31](https://github.com/wjhuang88/talos-plugins/issues/31) requires its own effective assignment and pinned contract.

## Ordered acceptance

1. Replace the unpublished ZIP input with the single ADR-118 reader. Keep directory mode. Validate header, declared and actual sizes, paths, digests and WASM structure without extraction or execution. Reject raw or renamed ZIP, missing or duplicate fields, path conflicts, invalid boundaries, unsupported carriers, invalid frames, excess memory requests, extra blocks or trailing data, oversized or inconsistent output and bad second entries. Include property tests and cancellation checks.
2. Verify the public reader, CLI and standalone Kit agree on shared fixtures, ABI mismatch, reversed component declarations, both real providers and individually modified modules and notices. Verify static mode triggers no guest calls. Remove old packaging, dependency and verification paths. Check the five platform records and reject a pre-change record. Verify the Kit remains independent of the host runtime, signing and native codec libraries.
3. Prove TUF name, target metadata and complete-file digest binding against [the independent producer](https://github.com/wjhuang88/talos-plugins/issues/31). Verify exact approvals, eligibility, expiry, withdrawal, competing writes, interrupted installation, upgrade, idempotence and explicit rollback. Preserve previously created stores without conversion or trust reset. Keep historical fixtures isolated from new candidate identities.
4. Update both READMEs, install pages, Kit guide, architecture reference, offline operator guide, dependency and release records. Run locked affected tests, strict Clippy, separate package and feature checks, Linux Rust 1.96, Windows MSVC cross-check, release verifier tests, both governance validators and `./scripts/release_preflight.sh`. Require independent security and API review and native CI for the exact candidate. Record both source revisions, candidate digests, platform evidence and authorization before closure.

## Recovery and boundaries

Stop on a failed candidate. Use the explicit developer directory workflow and preserve all trust and version records. A rollback within TBND requires an eligible signed previous release. Do not add a fallback decoder. The parent retains online delivery, discovery, activation and published release acceptance. Keep the incumbent language producer through installed coverage and verified rollback.

## Execution

The [local qualification](../backlog/active/PLUGIN-002-E-tbnd.md#local-qualification-on-2026-12-13) identifies the independent producer and both local file digests. The shared Rust reader uses ruzstd 0.9.1 with only its std feature. The 8 MiB window limit applies before decoder allocation. The reader stops after at most 65,536 blocks per frame and checks cancellation between blocks and byte chunks. No host executable or native compression library is required. Python 3.14 with the standard Zstandard module is required only for the independent packaging checks.

Use the [offline guide](../reference/OFFLINE-BUNDLES.md) to repeat qualification from a fresh store. Keep this iteration in Review pending the checks and decisions in ordered acceptance. Publication stays with PLUGIN-002-B.

## Change control

The maintainer requested independent developer signing and free distribution options. Document and verify existing public file interoperability here. Keep a general author tool, production trust provisioning, publisher identity rules and online distribution with [the parent](../backlog/active/PLUGIN-002-official-bundle-delivery.md#independent-publisher-intake). Each new implementation requires a separately reviewed scope. The published I367 acceptance and exclusions are unchanged.

## Acceptance and follow-up

[Implementation #1299](https://github.com/wjhuang88/talos/pull/1299) passed 12 host and five Kit checks, local preflight, independent API and security review and a separate maintainer decision. The [owner](../backlog/active/PLUGIN-002-E-tbnd.md#acceptance-on-2026-12-13) records the two producer runs, exact digests, downloaded Kit verification, inactive installation and explicit rollback. All I367 checks passed. The original recovery and publication boundaries remain in force.

Separate per-language delivery and first-run installation were requested after submission. They add new acceptance criteria under [PLUGIN-002](../backlog/active/PLUGIN-002-official-bundle-delivery.md#official-installation-and-language-demand). Preserve the two-language fixture and I367 baseline.
