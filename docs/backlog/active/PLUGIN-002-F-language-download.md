# PLUGIN-002-F On-demand language package download

Status: Complete

Completion Commit: 1bc2de4309d5f2ab6fa6b70bade4847ed37c637f

The scope was defined for [I368](../../iterations/I368-language-download.md) under [PLUGIN-002 / #1189](PLUGIN-002-official-bundle-delivery.md). [Claim #1300](https://github.com/wjhuang88/talos/pull/1300) took effect at `63cf8042d` on main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | PLUGIN-002-F operator-requested HTTPS retrieval and consented inactive installation of one Rust or Python TBND |
| Claimed At | 2026-12-13 |
| Source Issue | #1189 |
| Governance Claim PR | #1300 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested separate language packages on demand. Require independent security and API review, exact-head CI and a separate maintainer decision. No release or automatic activation. |
| Implementation PR | #1302 |
| Last Updated | 2026-12-13 |
| Handoff / Release Condition | Record the single-language wire, user approval and install evidence. Leave official bootstrap, discovery and same-session composition with the named owners. |

## Outcome and dependencies

An operator can request Rust alone or Python alone over HTTPS before configuring a model. The host verifies the offer against an independently authenticated test root and shows the requested language, package, exact version, origin, target, size and digest. Only an approved operation retrieves the payload and installs the verified inactive selection. The first release path is a candidate exercised against isolated HTTPS fixtures. Use of the command with a supplied fingerprint conveys no official endorsement.

## Required reads

Read [ADR-072](../../decisions/072-capability-provider-bundle-boundary.md), [ADR-076](../../decisions/076-language-provider-default-distribution-policy.md), [ADR-077](../../decisions/077-consented-on-demand-bundle-resolution.md), [ADR-117](../../decisions/117-signed-offline-bundle-installation.md), [ADR-118](../../decisions/118-tbnd.md), [ADR-119](../../decisions/119-language-download.md), the [delivery mapping](../../proposals/PLUGIN-002-official-delivery-contract.md#language-demand-and-first-run) and [offline guide](../../reference/OFFLINE-BUNDLES.md). Preserve the offline path and its per-ID trust, withdrawal and rollback history. The [experiment](PLUGIN-002-official-bundle-delivery.md#split-package-feasibility) establishes feasibility. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) owns deterministic producer output and CI. Use independent fixtures until the new producer is available. Record the actual producer and host revisions and downloaded bytes before cross-repository acceptance.

## Behavior and acceptance

- Given a clean private store, requesting a supported language shows verified metadata for that ID only. A decline, invalid pin or changed offer must cause zero payload requests and no store change. A local path or different language approval cannot authorize an online request.
- Given exact approval, an operator receives a verified, inactive TBND containing the one requested guest. Prove this on loopback HTTPS with normal certificate checks using a fixture-only CA. Test both languages in both installation orders. Inspect actual requests and byte counts. Reject wrong IDs, capabilities, carrier, ABI, component count, file names, lengths and digests even with test signatures.
- Given the same locally eligible target, avoid downloading its file again. During concurrent requests, interruption or a failed update, preserve immutable bytes, the prior selection and all verified trust progress. Confirm independent rollback without modifying the other language.
- Given an ordinary startup, script, SDK, Desktop, missing optional plugin or offline operation, this change sends no network traffic. Test cancellation, limits, failure diagnostics and the existing offline commands. Require independent API and security review.

## Documentation and remaining work

Update both READMEs, installation documentation, architecture reference, the operator guide, owner and iteration records. Keep the transport in the application and the trust and validation rules in `talos-plugin`. Keep HTTP out of the Test Kit. Follow [I368](../../iterations/I368-language-download.md) for checks and recovery.

No implicit installation, execution, production root, real service provisioning, automatic update, public release or removal of the incumbent producer. Return local discovery, first-use UI, first-run installation of approved non-language plugins and distribution policy to [the parent](PLUGIN-002-official-bundle-delivery.md#official-installation-and-language-demand). [LANG-004](LANG-004-language-provider-composition-migration-closure.md) still owns multi-provider routing and fallback.

## API and storage plan before implementation

Starting from main `04235986ee3e5d099f16bb9e5d50675e24b3c8ae`, add `signed::download` under the existing signed-bundles feature. Expose a closed language choice, a request with explicit HTTPS repository base, version, pin and private destination, and separate read-only preview and approved application functions. A synchronous caller-supplied fetch function receives only a host-derived repository-relative path and a byte limit. It can report a missing optional successor root. Map other transport failures to bounded variants of the existing non-exhaustive error type. The CLI alone implements HTTPS on a blocking worker with a shared deadline and cancellation token. The Kit gains no network dependency. Do not change offline public signatures.

The new `talos bundle download rust|python` preview includes a versioned online consent domain, language binding, canonical source and the same trust and selection evidence as the offline path. Require the reviewed digest from an earlier interaction. Re-fetch authenticated evidence, bind prior state, check under the lock and preserve approved progress before admitting any target. Validate the one-language profile on cache hits too.

| Record | Reading and writing | Downgrade |
|---|---|---|
| Trust and target | Keep schema 2 and the same floors per ID for both transports. | Retain all history. No reset or alternate trust store. |
| Receipt | Preserve the exact schema 2 absolute local `source` representation. Schema 3 uses only `https_source` for a validated canonical base. Reject missing, mixed and unknown forms. Keep immutable version receipts intact. | Keep the dual reader with the online command disabled. A schema 2 binary must reject a schema 3 record. Never translate a URL to a path. |
| Selection | Write schema 3 if either selected slot needs the HTTPS form. Otherwise keep schema 2. Local rollback still verifies the signed metadata and immutable bytes. | Continue status, offline install and rollback with the dual reader. Return to schema 2 selection only through a normal approved operation with exclusively local slots. A retained schema 3 version still requires a compatible reader. |

Test old canonical bytes and approvals, mixed local and HTTPS selections, replay across transports, rejection by a strict legacy reader, unknown versions, provenance validation, cache reuse and offline rollback before qualifying the candidate. Preserve the original producer and do not publish any test roots.

## Candidate qualification on 2026-12-13

The [operator guide](../../reference/LANGUAGE-DOWNLOAD.md) covers both commands, direct hosting, versioned receipts, trust and recovery. The CLI enters before model setup. It uses one pinned public DNS answer, normal TLS validation, a 30-second operation deadline, bounded streaming, no implicit proxy, redirection, cookies, automatic decoding or retry. The app sends fixed GET paths and no model, project or local path data. Only the test module can inject a private TLS endpoint. The signed library validates the profile in memory before any payload write, including on local cache reuse.

[Plugin #37](https://github.com/wjhuang88/talos-plugins/pull/37) merged as `3ea1bc614da455b9dce06159c68f9f0a60c232d5`. [PR CI](https://github.com/wjhuang88/talos-plugins/actions/runs/49089511962) and [main CI](https://github.com/wjhuang88/talos-plugins/actions/runs/49090372411) each passed four checks. Both independent downloads matched all twelve exported digests in their respective signing logs. Their TBND files matched across builds. The temporary trust roots differed. [Offline evidence](https://github.com/wjhuang88/talos-plugins/pull/37#issuecomment-7669345924) was repeated with the main files and fresh private stores. The [#1301 Kit](https://github.com/wjhuang88/talos/actions/runs/49083280693) checked the development directories, originals and synthetic upgrades. No released Kit is claimed.

The host used the two main CI repositories through the actual CLI argument parser, download operation and HTTPS client against a loopback TLS server. Each preview requested `metadata/1.root.json`, the empty 404 for `metadata/2.root.json`, `metadata/timestamp.json`, `metadata/1.snapshot.json` and `metadata/1.targets.json`. Each approved install checked metadata twice more. Only a cold operation requested `targets/<sha256>.<id>-<version>-portable.tbnd`. The test recorded exact paths, headers, response body lengths, selected file hashes and the other ID's file digests. The totals exclude HTTP headers and TLS framing.

| Language and version | Role bytes per inspection | TBND bytes | Preview plus cold installation | Installed SHA-256 |
|---|---:|---:|---:|---|
| Rust 0.3.0 | 3341 | 536569 | 546592 | `43bf5f7f015f5cabfe704c3061ac66756dce83fdf9d1f8dd09f4c8684890500f` |
| Python 0.3.0 | 3349 | 430130 | 440177 | `87d00e9adbd6fca44e45460f05899cf073b73f27775b4b31886af85a6ea3d68c` |
| Rust 0.3.1 | 3341 | 536569 | 546592 | `13b3d4664c0542989ca90c16849b2b39539efdee897d4056057f05ab60145dab` |
| Python 0.3.1 | 3349 | 430130 | 440177 | `345ca3a707896a37e42776f433c92e3de200af69566b42cd4856e0202ba96180` |

Both orders passed in isolated stores. Each upgrade, repeat and offline rollback preserved the other ID. Warm repeats rechecked metadata with zero target requests. Offline rollback used only local role copies and the retained package. There were no guest or model calls. For a repeatable test, use `cargo test --locked -p talos-cli --bin talos bundle:: -- --nocapture`. This always runs synthetic signed repositories. Also set `TALOS_TEST_LANGUAGE_REPOSITORIES` to the directory containing both unwrapped ID repositories and set `TALOS_TEST_RUST_ROOT_SHA256` and `TALOS_TEST_PYTHON_ROOT_SHA256` to the corresponding export-step pins for a fresh run with actual producer bytes. Never derive a production trust choice this way.

The process test `cargo test --locked -p talos-cli --test language_download` exercised help, version, wrong language and redacted invalid inputs without model setup or store creation. Signed-library tests check the old canonical local receipt, mixed selection, offline recovery, wrong profile, changed approvals, expired and rotated metadata, incomplete history, withdrawal, corrupted files and cancellation during publication. Transport tests cover public address restrictions, rejected certificates, redirects, partial and encoded responses, streamed size, concurrency, cancellation and retry. Windows MSVC test compilation is distinct from native execution.

The first local review reproduced an empty store and lock left behind after a changed second HTTPS offer. The regression test failed on `6c74c526`. A missing lock is now created only after both authenticated offers match. Under that lock the host rechecks the local state bound to consent, including the trust digest, selection and initial directory contents. Existing locks stay in place. All twelve download library tests passed locally, including the absent store, existing parent, empty ID directory, existing lock, competing first installation and fixed offline schema 2 approval digest. The offline lock order is unchanged.

The review required native CI, independent security and API review and maintainer authorization for the exact submitted host commit. No production identity, automatic activation, first-run enrollment, public endpoint, regional mirror qualification, released Kit, multi-provider routing or old producer removal.

## Windows contention and independent versions

[The first native Windows run](https://github.com/wjhuang88/talos/actions/runs/49094246596/job/151018346738) failed the competing first install assertion at `260d4d654`. The other 115 plugin library tests passed. The log did not identify the returned variant. A local reproduction ordered directory entries by name in a disposable copy. It saw `selection.json` before `trust.json` and returned `Unmanaged` instead of reporting contention. Repeating the same order with [849c0cc7](https://github.com/wjhuang88/talos/commit/849c0cc73cb4230bfb1dc560709731b49d1ad88d) passed. The installer now checks for the trust file directly on an unexpected entry. It still rejects unrelated contents without trust. Tests require `Busy` in that interleaving, identical trust and selection bytes for the winner, no losing target request and no losing version.

The [producer experiment](https://github.com/wjhuang88/talos-plugins/issues/4#issuecomment-7670077052) changed only the Python version in a disposable producer checkout. A disposable host test used those files over loopback HTTPS. Rust 0.3.0 to 0.3.1 and Python 0.4.9 to 0.4.10 passed in both orders, including warm repeats and independent offline rollback. The normal synthetic HTTPS test now uses those distinct version pairs. The optional input from the unchanged producer CI uses 0.3.0 and 0.3.1 for both. These versions are rehearsal data.

The [first Kit run](https://github.com/wjhuang88/talos/actions/runs/49094246674) passed all five platforms. The verifier checked the five binaries with their reports. The Linux x86_64 musl Kit ran twelve checks on the four independent producer files. Those checks apply to the superseded head. [#1302](https://github.com/wjhuang88/talos/pull/1302) remained in Review pending replacement checks.

## Acceptance on 2026-12-13

[Implementation #1302](https://github.com/wjhuang88/talos/pull/1302) merged at `1bc2de4309d5f2ab6fa6b70bade4847ed37c637f` from `b820ca4d216f5adb719b04efc52399b5d061fee8` against `2ba74aedfed37c90f027e8d6222fddb9b353e970`. The merge tree matched the reviewed tree `690f9b49024727cc65cb46509395b1c976e509dd`. The independent API and security review in the PR approved the corrected candidate. The [maintainer decision](https://github.com/wjhuang88/talos/pull/1302#issuecomment-7670879394) covered only that commit. Both governance checks and the final claim, feedback and branch checks passed.

The locked local preflight passed with 5,999 passing tests, zero failures and one existing child fixture exercised by its parent. The affected all-feature run passed 716 tests. Formatting, strict Clippy, MSVC test compilation and Kit isolation passed. All twelve [host checks](https://github.com/wjhuang88/talos/actions/runs/49097922459) passed, including the corrected [native Windows test run](https://github.com/wjhuang88/talos/actions/runs/49097922459/job/151029840122). The Windows log confirms the competing first install, unmanaged directory and changed offer regressions each passed. All five [Kit builds and qualifications](https://github.com/wjhuang88/talos/actions/runs/49097922398) passed. Their binaries matched the qualification records. The Linux x86_64 musl Kit had SHA-256 `dd47e4bbbe18b64d3f3cf4e37dba34622b7203f40b661de3668a2d7fd9fe5f64`. Its validate, test and verify commands passed in isolation on each of the four original and upgrade files above.

[Producer #38](https://github.com/wjhuang88/talos-plugins/pull/38) merged the independent evidence at `53fd44e589f75c716d96493dd592aefaf7d9f52e`. The [candidate qualification](#candidate-qualification-on-2026-12-13) and [different version checks](#windows-contention-and-independent-versions) cover the installed bytes, request counts and independent rollback. This completes explicit single-language download and inactive installation only. Keep [#1189](https://github.com/wjhuang88/talos/issues/1189), [#616](https://github.com/wjhuang88/talos/issues/616) and [plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) open. The Test Kit still awaits a separately authorized release. Keep both existing producers until the release, consumption and rollback gates are met.
