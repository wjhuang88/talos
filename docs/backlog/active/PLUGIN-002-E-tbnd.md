# PLUGIN-002-E Single TBND distribution format

Status: Review for [I367](../../iterations/I367-tbnd.md) under [PLUGIN-002 / #1189](PLUGIN-002-official-bundle-delivery.md). The claim became effective at [#1297](https://github.com/wjhuang88/talos/pull/1297) in `53fd55efb0869d3a448ab67bf214f5ce57e733fe`.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | PLUGIN-002-E single TBND file format for host validation, signed installation, rollback and standalone Kit |
| Claimed At | 2026-12-13 |
| Source Issue | #1189 |
| Governance Claim PR | #1297 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer chose .tbnd and direct replacement. Require independent API and security review, exact-head checks and a separate merge decision. No release. |
| Implementation PR | Not started |
| Last Updated | 2026-12-13 |
| Handoff / Release Condition | Record both candidate commits, digests and host verification. Retain published Kit consumption, discovery, online transport and activation with their existing owners. |

## Operator and author outcome

The maintainer chose `.tbnd` for a recognizable file with readable metadata and asked to replace the pre-release ZIP candidate in one step. The main repository owns the [wire decision](../../decisions/118-tbnd.md), reader, signed local admission, stored file and standalone Test Kit. [Plugin #31](https://github.com/wjhuang88/talos-plugins/issues/31) owns its independent encoder, publisher, author checks and candidate CI. Each side works from the same reviewed document revision and immutable artifacts. No sibling source dependency.

## Required reads and dependencies

Read [ADR-116](../../decisions/116-portable-language-archives.md), [ADR-117](../../decisions/117-signed-offline-bundle-installation.md), [ADR-118](../../decisions/118-tbnd.md), [I366](../../iterations/I366-signed-offline-installation.md), the [Kit distribution owner](PLUGIN-002-B-testkit-distribution.md) and [offline guide](../../reference/OFFLINE-BUNDLES.md). The unpublished I365 and I366 candidates established the checks being carried over. The package format is a breaking input change before the first release. Preserve public Rust signatures. Preserve explicit schema 1 developer directories and do not introduce a second file format.

## Acceptance

Given a fresh host and a signed two-language TBND repository, the operator can verify, approve, install, inspect, upgrade, repeat and explicitly roll back once. The standalone Kit accepts the same bytes with both providers in either declaration order. Every consumer rejects naked ZIP and renamed ZIP, unsupported versions, malformed lengths, ambiguous manifests, corrupt or excess data and signature substitutions. Old test stores remain untouched. Qualify actual producer and consumer bytes on [I367's checklist](../../iterations/I367-tbnd.md#ordered-acceptance).

This scope includes `talos-plugin`, `talos-plugin-testkit`, `talos-cli`, packaging and release validation scripts, affected CI and documentation. Keep formal Kit publication and digest pinning with B, session composition with [#616](https://github.com/wjhuang88/talos/issues/616), and online distribution, mainland carrier measurements, discovery and official cutover with the parent. No activation, grant, process carrier, native backend, deleted producer, production key, tag or release.

## Local qualification on 2026-12-13

The [plugin candidate](https://github.com/wjhuang88/talos-plugins/pull/34) at `6be7879737da62fc6743b17159b10293dced8171` implements [decision 003](https://github.com/wjhuang88/talos-plugins/blob/087d6fff5a1887cfd05caf1bf51881ed8ef140ab/docs/decisions/003-tbnd.md). A clean export built both real providers with the pinned toolchain. The local 0.2.0 file measured 645,046 bytes with SHA-256 `8331019c6f42528b696c4db6efe9af43e0abc1e1193ec2fad35a4c72f68f30a6`. The test upgrade to 0.2.1 had SHA-256 `1c0071c6b32d4097ea5f903e6f2ca98388c49f6280dc0a6ad870adaef3661656`. Different build inputs need their own digests.

The standalone Kit verified both development directories and both components in the file. The CLI checked the signed target, installed, upgraded, repeated the same upgrade and rolled back once in a separate store. The stored bytes matched the signed files. Reusing the previous approval and a second rollback failed. Reading a superseded store failed with all seven file digests unchanged. These fixtures are disposable. Never import test roots as production trust.

The all-feature test of talos-plugin, talos-plugin-testkit and talos-cli passed 695 tests after setting `TALOS_LANGUAGE_BUNDLE_ROOT` to the producer's development directory containing both providers. The permission test requires those inputs. Windows MSVC test compilation and Linux Rust 1.96 checks passed. See [I367](../../iterations/I367-tbnd.md) for final gates. Record exact-head CI, the five Kit records, two downloaded producer artifacts, independent API and security review, maintainer decisions and merged implementation evidence before closure.

## Producer CI exercise

The [plugin CI run 49064212140](https://github.com/wjhuang88/talos-plugins/actions/runs/49064212140) passed all four jobs at `6be7879737da62fc6743b17159b10293dced8171`. The signed 0.2.0 file and the development file matched byte for byte. The two CI files were 647,008 bytes each. Both the WASM inputs and these digests differ from the local build above.

| CI file | SHA-256 |
|---|---|
| 0.2.0 portable TBND | `826e67e3e494bb248ba3eea47b35d9fcf9de921f16b0d30b366c656da463e808` |
| 0.2.1 test upgrade | `3594b24debedb7928acb451fd6f804fdd8f803ebf2109775f6dad62627ed4da6` |
| Disposable initial root, expires 2026-12-20 03:59:41 UTC | `6b4c50d748a56dec9537b7d3fe91ffceb5ea5e7ec64e6fe0f0cb2c6496cb54ae` |

The CLI checked the four roles against the fingerprint from the [signing job](https://github.com/wjhuang88/talos-plugins/actions/runs/49064212140/job/150922677823), verified the signed bytes and repeated the install, upgrade, retry and rollback exercise. Wrong approval and reused approval attempts left the store unchanged. A second signer rebuilt both identical files from the downloaded inputs with a fresh test root. In a fresh directory each repository verified only against its own fingerprint. The initialized store also rejected switching to the other valid root. This verifies root binding within a rehearsal. Neither a CI log nor a CI artifact establishes production trust.

## Independent file compatibility

A separate Linux exercise used the Kit ABI 2 fixture, Python 3.14 standard Zstandard and cryptography 51.0.1 to produce TBND and four Ed25519 roles in a temporary directory without using the official signer. Both `example-solo` with one root signature and `example-team` with two of three root signatures verified and installed inactive under distinct IDs. One signature for the two-signature threshold failed. Reversing the signature array failed with the same signed body and a matching initial fingerprint. Ordering it by key ID passed. Replacing an established root for identical file bytes and requesting the wrong ID both failed. These were disposable interoperability checks. See the [author guide](../../reference/OFFLINE-BUNDLES.md#independent-publishers) for the current public contract.
