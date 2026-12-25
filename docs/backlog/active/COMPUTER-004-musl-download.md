# COMPUTER-004 Fetch the matching Computer package on Linux musl

Status: Complete

Completion Commit: e3a2384b7cf68796823d6f4ef83690efbea39b3d

Product Story · [#1496](https://github.com/wjhuang88/talos/issues/1496) · [I415](../../iterations/I415-computer-musl.md) · No parent

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I415 fetch the exact qualified Linux musl Computer package on explicit TUI request |
| Claimed At | 2026-12-24 |
| Source Issue | #1496 |
| Governance Claim PR | #1497 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Independent technical, security and API reviews](https://github.com/wjhuang88/talos/pull/1498#issuecomment-8023254351) approved `f07af549`. The [delegated maintainer decision](https://github.com/wjhuang88/talos/pull/1498#issuecomment-8024146290) is separate under the shared account. |
| Implementation PR | #1498 |
| Last Updated | 2026-12-24 |
| Handoff / Release Condition | Demonstrate target selection on both Linux musl builds, explicit acquisition, offline reuse, failure handling and Linux x64 session behavior. Verify the merged host and synchronize the producer. |

[#1497](https://github.com/wjhuang88/talos/pull/1497) established ownership and activation on main. The merged implementation and validation are recorded below.

## Outcome

The Linux archives in the Talos release workflow use musl. With an existing [matching release](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-computer-v0.1.0-linux-musl), an operator should be able to enter `/computer enable` in ordinary TUI chat, inspect one download and choose the application without finding the archive by hand. Keep activation and each action under separate local review.

## Required reads

- [ADR-156](../../decisions/156-tui-computer.md) governs explicit downloads. Keep [ADR-155](../../decisions/155-computer-session.md) for the private session and [ADR-158](../../decisions/158-computer-platforms.md) for platform identity. Preserve [I412](../../iterations/I412-tui-computer.md) and [I413](../../iterations/I413-computer-platforms.md).
- [Producer release](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-computer-v0.1.0-linux-musl) is immutable prerelease 495465838 from [ae68a51c](https://github.com/wjhuang88/talos-plugins/commit/ae68a51c2d2ead362f6be0d9b8b3b11dab55cda1). Check its named attachments, release checksums and [native receipts](https://github.com/wjhuang88/talos-plugins/actions/runs/51477243752). The x64 and ARM64 asset IDs are 931552304 and 931552312 respectively. The whole-file digests identify the reviewed bytes. They cannot establish publisher identity.

| Exact Talos target | TBND bytes | SHA-256 |
|---|---:|---|
| x86_64-unknown-linux-musl | 1,437,663 | `e4d28c5166ae1f2d69b3524f372c0b010b2e53fe54726f654a4d8ca56fe59a10` |
| aarch64-unknown-linux-musl | 1,426,755 | `df370273d25a224475efe922c54a0c6be764c829284e871ee2a38a5d4f01a943` |

## Acceptance

1. Given a supported Linux build, diagnostics and the short TUI command agree on availability. Select only the exact host target and ABI. Each musl file is `talos-computer-0.1.0-TARGET.tbnd` on the versioned GitHub release above. Preserve the historical x64 GNU download and explicit local selection. No new GNU product target.
2. Given a cache miss, display the exact URL, size and digest before network access. Denial and cancellation grant nothing. Use only the reviewed release URL and its existing single permitted redirect. Require the expected size, digest, schema 4, capability and target. Do not use another origin, architecture, ABI or version on failure. Do not run a downloaded process on acquisition.
3. Given a valid private cache, recheck it offline before selection. Invalid, linked or replaced state stops setup. Preserve the profile lock and any unresolved write across failure. Setup still requires a live app, separate confirmation and a new authorization per operation. Revocation, disable, shutdown and offline recovery keep their existing behavior.
4. Exercise both native musl targets with controlled transport and diagnostics. On Linux x64 check actual GitHub retrieval without dispatch and an offline session with an independently reproduced matching local build. Verify a single write by independent readback, explicit denial, pending recovery without replay and chat availability after failure.
5. Keep release and desktop implementation with [plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10). No automatic enablement, device expansion, new interpreter, public API or trust change, signing work, alternate distribution or host release. Update README, README.zh-CN, [Computer](../../reference/COMPUTER.md), [local bundles](../../reference/LOCAL-BUNDLES.md), the iteration, indexes, Board and Issue matrix.

## Implementation

The [consumer](../../../crates/talos-cli/src/bundle/computer.rs) now uses one target selection for the diagnostic, download preview, transport and private cache. [Local validation](../../iterations/I415-computer-musl.md#local-validation) includes installed Linux x64 binaries, actual GitHub retrieval without execution and a separately rebuilt matching helper for isolated use. All five native jobs passed. The CLI needs no extra runtime tools.

## Accepted download

[#1498](https://github.com/wjhuang88/talos/pull/1498) merged at [`e3a2384b`](https://github.com/wjhuang88/talos/commit/e3a2384b7cf68796823d6f4ef83690efbea39b3d). The [verified host results](../../iterations/I415-computer-musl.md#verified-merge) cover both native Linux musl targets, actual x64 retrieval and an offline session with an identical local rebuild. Follow [Linux downloads](../../reference/COMPUTER.md#linux-downloads) in a current source build. This change did not publish a host release or grant desktop access.
