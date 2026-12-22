# PLUGIN-002 Official plugin bundle delivery

Status: Complete

Completion Commit: 56b45f39cbb36f14336d3860eb6c740c4685838a

Source: [GitHub Issue #1189](https://github.com/wjhuang88/talos/issues/1189)

## Current migration scope

On 2026-12-21 the maintainer narrowed [#1189](https://github.com/wjhuang88/talos/issues/1189) to direct GitHub Releases delivery and the transfer of existing producers. [ADR-153](../../decisions/153-direct-releases.md) and [I406](../../iterations/I406-direct-releases.md) define the current acceptance. Earlier phases, gates and results below are retained as history wherever they differ.

1. From an installed Talos, request either Rust or Python, fetch just its versioned `.tbnd`, then use both together on demand after an offline restart. Verify removal, failure isolation and replacement of 0.3.0 with ordinary 0.3.2 build inputs and restoration of 0.3.0. A second public release is unnecessary.
2. Keep the host interfaces, runtime, permissions, sandbox, lifecycle, Kit and consumer tests in Talos. After equivalent coverage and actual consumption, remove duplicate language and Computer production from Talos. The [plugin repository](https://github.com/wjhuang88/talos-plugins) owns guests, packager, Computer helper, private tests, build CI and release assets under [#4](https://github.com/wjhuang88/talos-plugins/issues/4) and [#10](https://github.com/wjhuang88/talos-plugins/issues/10). Check the independent contributor handoff.
3. Keep Browser at the existing [#9 handoff](https://github.com/wjhuang88/talos-plugins/issues/9). Future Browser implementation, live Computer qualification and host composition stay with their domain owners. These feature milestones are separate from moving the existing implementation.
4. Defer publisher trust, keys and signatures including the existing predevelopment to [#1447](PLUGIN-003-publisher-trust.md) and [plugin #80](https://github.com/wjhuang88/talos-plugins/issues/80). Distribution platform selection, mirrors and mainland qualification stay with [plugin #81](https://github.com/wjhuang88/talos-plugins/issues/81). None blocks migration. Preserve existing signed clients, private state and public releases.

The [I406 implementation](PLUGIN-002-AE-direct-releases.md#acceptance-on-2026-12-22) merged in [#1451](https://github.com/wjhuang88/talos/pull/1451) at [`56b45f39`](https://github.com/wjhuang88/talos/commit/56b45f39cbb36f14336d3860eb6c740c4685838a). It replaces host guest production with consumption of the two public 0.3.0 files and moves Computer source and probe maintenance to the receiving workspace. See the [current commands](../../reference/LANGUAGE-DOWNLOAD.md#add-a-github-release) and [recovery guide](../../reference/LOCAL-BUNDLES.md#direct-language-downloads).

The [receiving record](https://github.com/wjhuang88/talos-plugins/blob/021ba1aa7484e1e8bf8fc57d961826c3e8bde054/docs/migration.md) merged in [plugin #147](https://github.com/wjhuang88/talos-plugins/pull/147) at [`021ba1aa`](https://github.com/wjhuang88/talos-plugins/commit/021ba1aa7484e1e8bf8fc57d961826c3e8bde054). The [single-language workflow](https://github.com/wjhuang88/talos-plugins/blob/021ba1aa7484e1e8bf8fc57d961826c3e8bde054/README.md#build-and-check-one-language) and [Computer simulator](https://github.com/wjhuang88/talos-plugins/blob/021ba1aa7484e1e8bf8fc57d961826c3e8bde054/README.md#build-the-computer-helper) run without a Talos checkout. The migration closes on the revised scope above. The separate [first-setup intake](PLUGIN-002-I-official-starter-installation.md) still has an empty non-language starter set. No automatic download occurs. Languages stay on demand. The original Stage 0 claim remains Released. The I406 assignment under #1448 is Closed. Earlier requests below to keep this migration open or retain the old producers are historical.

## Original scope

Track the proposed standalone plugin project and user-level official bundle discovery. The first requested milestone loads Rust and Python in the same session. The Epic also calls for live browser and native computer execution evidence. The issue owns the cross-repository phase plan.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Released |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | Stage 0 documentary contract and migration specification |
| Claimed At | 2026-12-12 |
| Source Issue | #1189 |
| Governance Claim PR | #1271 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer selected local stage 0 plan; exact-head governance checks and merge evidence tracked in #1271 |
| Implementation PR | #1276 |
| Last Updated | 2026-12-12 |
| Handoff / Release Condition | Publish reviewed stage 0 specification, record remaining decision gates and release this slice before component implementation |


## Stage 0 claim scope

The stage 0 documentation claim ended with [#1276](https://github.com/wjhuang88/talos/pull/1276) at `006684546dcaa94bdb82ec92811c3a6df20177b4`. The [delivery proposal](../../proposals/PLUGIN-002-official-delivery-contract.md) and the migration inventory below are available to receiving owners. The claim is released. This does not accept production trust, discovery, executable supervision or final migration. Keep #1189 open for the remaining stages and keep the existing producers through equivalent installed coverage and a verified rollback.

[Official delivery contract](../../proposals/PLUGIN-002-official-delivery-contract.md) records the proposed format, lifecycle and acceptance for review.

The receiving repository baseline is published. Select only the documentary decision and ownership slice for stage 0. Its deliverable is a reviewable contract and migration specification covering the archive, integrity, publisher trust, installation and discovery state, session selection, process envelope, independent Test Kit, compatibility matrix and release policy. Record dependencies, executable acceptance and receiving owners for stages 1–7. Verify the specification against both repositories and existing domain owners. Maintain separate approval for production security decisions.

Selection carries forward the I363 inventory. Its Git work and the runtime/provider candidates in #1240 and #1089 retain their owners. Computer qualification, language composition and BrowserHost remain with #1192, #616 and #452. No component changes owner in this slice.

## Incubate and Extract — maintainer direction 2026-12-06

[COMPUTER-001](COMPUTER-001-managed-computer-use.md) / [#1192](https://github.com/wjhuang88/talos/issues/1192) owns Computer Use functionality; [WEB-007](WEB-007-optional-managed-browser-tool-core.md) / #452 owns Browser-specific work, consuming accepted #618/#683 contract. PLUGIN-002 owns shared process carrier, trust, installation/discovery, Bundle, cross-repository source cutover and official release. Preserve #616 language owner and #508 read-only connector. Do not allocate a duplicate implementation owner.

Two parallel lanes: domain contract/host, mock and explicit SDK composition, standalone independently built in-repo helper and authorized real-platform validation can proceed without PLUGIN-002 implementation (after the domain's own accepted decisions and effective child claim). PLUGIN-002 advances its infrastructure stages independently. Before the reviewed shared carrier exists, a bounded test-only explicit connector may validate wire fixtures; real delegated operations need their own reviewed security/lifecycle boundary. Separate host fixture and standalone native evidence is not integrated E2E. No competing production supervisor, loader, policy, release path or default activation. Coordinate provisional wire protocol at stage 0; freeze only after review.

Incubation: plugin implementation under standalone `plugins/<domain>/` workspace with own locked build, no default workspace native deps, no relative parent source/include!, no unpublished cross-repo main. Only public versioned wire contract/fixtures or published minimal contract crate. Host API, permissions and domain conformance remain in main; private backend and backend tests move. SDK explicit executor remains supported. No new native/unsafe/runtime dependency exception without ADR; review HOST-TRUST-001 and #1033 before process integration.

Stage 0 adds incubation constraints/ownership and common envelope decision. Stages 1–4 retain language-first goals. Stage 5 owns shared carrier and official Browser integration, consuming WEB-007 functional evidence. Stage 6 consumes COMPUTER-001 G evidence and coordinates H/I domain adapter/acceptance, not duplicate Computer feature work. Stage 7 retains real cross-repo release acceptance. Earlier functional acceptance does not close the official delivery Epic.

Migration gates, for each domain:
1. Pin source commit, protocol/toolchain/lock, conformance and real-platform evidence; identify residuals.
2. Build from exported subtree/clean plugin repo without main checkout; same conformance/real behavior, signed/digest-verified release candidate.
3. Integrate official carrier and Bundle on host, verify install, disabled/missing/incompatible handling, new-session upgrades/revocation/rollback and real authorized calls; no source path or temporary bridge dependency.
4. Switch artifact source, establish single authoritative implementation in plugin repo; remove old source/build tasks and test-only bridge after switch, retain host contract/negative fixtures. No indefinite dual maintenance. Record both repositories' commits, exact-head CI/review, digests and owner-first closure; rollback uses verified prior release, not divergent source.

Stage 0 documentary work becomes effective upon #1271 merge. Production stages require their own accepted decisions and claims. #1189 is the operational phase index; this document governs scope and ownership. Preserve existing published iteration baselines.

## Native plugin ownership on 2026-12-16

Apply the incubation guidance above to existing code. At [41755820](https://github.com/wjhuang88/talos/tree/4175582024f80c38d0de94694a6c115e71fcaf8b/plugins) the repositories have different starting points for the two native plugins.

- [Browser](WEB-007-optional-managed-browser-tool-core.md) has a host interface, conformance examples and a separate read-only connector. Hand off the interactive requirements to [talos-plugins #9](https://github.com/wjhuang88/talos-plugins/issues/9) now. That repository selects and builds the backend in its own future iteration. There is no official executor subtree to export. Talos keeps the interface, frame and origin checks, permissions, cancellation and integrated acceptance. Stage 5 still needs a real authorized operation through the installed package.
- [Computer](COMPUTER-001-managed-computer-use.md) has an existing [helper](https://github.com/wjhuang88/talos-plugins/blob/90697170abd34de8a2866a201301fe59e409de86/computer/README.md). [talos-plugins #10](https://github.com/wjhuang88/talos-plugins/issues/10) receives its platform code, private tests, probes, producer CI and release packaging after assignment. Talos keeps the SDK, wire contract, permission checks, supervision, recovery and [installed acceptance](COMPUTER-001-G-product-composition.md). Retain the helper and producer checks here until the migration gates above pass.

Both receiving issues remain open. On 2026-12-17 [plugin #74](https://github.com/wjhuang88/talos-plugins/pull/74) received the 53 Computer files at `ca68be18`. [Three platform jobs](https://github.com/wjhuang88/talos-plugins/actions/runs/49849515119) and the [SDK fixture](https://github.com/wjhuang88/talos-plugins/issues/10#issuecomment-7778703916) passed. [Plugin #75](https://github.com/wjhuang88/talos-plugins/pull/75) released only that assignment. Keep the original Computer helper and its Talos CI until installed equivalence and rollback are verified. Talos retains Browser interfaces and acceptance. The plugin repository will develop the Browser executor separately.

## Stage 0 requirement and Issue migration

### Initialize the receiving repository

For this maintainer workspace, the Talos checkout is `/home/wjhuang/WorkSpace/personal/talos` and the plugin checkout is its sibling `/home/wjhuang/WorkSpace/personal/talos-plugins`. These paths locate the working copies; cross-repository builds consume versioned contracts and artifacts.

Before the first Issue or component changes owner, establish the following baseline on the default branch of `wjhuang88/talos-plugins`:

1. Initialize Git and the default branch, confirm maintainer access, and publish a README with the project scope, contribution entry point and supported host/plugin boundary. Record the license decision before importing source.
2. Publish an AGENTS.md task router, governance manifest and documentation index. Establish owners and indexes for requirements, backlog, roadmap, iterations, architecture decisions, proposals, long-running tasks, release evidence and lessons learned. Derive the Board from owner records.
3. Map every Talos SOP to its plugin-repository counterpart, a shared versioned reference, or a documented reason it applies only to the host or one historical task. Cover intake, claims and handoff, iteration planning and execution, change control, Git and review, local development, testing, dependency upgrades, documentation checks, release and rollback, and feedback. Include plugin-specific steps for contract compatibility, per-platform verification, bundle provenance and cross-repository cutover.
4. Install executable governance and claim checks and wire them into pull-request CI. Document who can approve, merge and publish. From a clean clone, follow the router through a real migration candidate, verify owner/Issue/Board traceability and run the documented checks. Exercise a failing governance fixture to confirm CI rejects it before expensive jobs.

Record the receiving repository's baseline commit, reviewed SOP mapping, validation run and receiving maintainer in #1189 before authorizing the first transfer. Track gaps against their owners. Plugin release and installed-host acceptance remain at their existing delivery stages.

Receiving baseline: [plugin commit 898d873](https://github.com/wjhuang88/talos-plugins/commit/898d87325340025d95ae4dd09bbec58bd070172d), maintainer `wjhuang88`. The [procedure map](https://github.com/wjhuang88/talos-plugins/blob/898d87325340025d95ae4dd09bbec58bd070172d/docs/procedures.md) covers all 16 host SOPs at the pinned revision. The [push CI run](https://github.com/wjhuang88/talos-plugins/actions/runs/48828445028) passed the governance check and its missing-source negative fixture. A clean HTTPS clone passed `python3 scripts/governance.py`. Review of the mapping, component claims, release automation and installed-host qualification remain pending.

### Migrate CI and establish independent plugin releases

Stage 0 delivers a reviewed job/step inventory for each component. Include local preflight scripts, path filters, required-check names, aggregate jobs, caches, release triggers, artifact consumers and runner/credential owners. Record the replacement check and its first successful run before retiring a source check.

| Current Talos responsibility | Destination at component cutover |
|---|---|
| `ci.yml` job `macos-plugins` calls `scripts/validate_language_plugins.sh`. The script builds Rust/Python WASM, checks the plugin workspace and packages both bundles. | Move those producer steps to plugin CI. Publish candidate bundles once for consumer tests. |
| The same script invokes host guest verification, installed-language examples and TUI/tools/CLI acceptance. | Keep host assertions and the Bundle Test Kit in Talos. Use versioned fixtures or digest-pinned bundles for host PRs. Exercise the candidate pair in one installed Talos session at cutover. |
| macOS workspace preflight compiles Computer qualification probes. The plugin tree also contains Linux and Windows qualification scripts. | Move backend probes and device qualification with the helper. Record which scripts actually run in CI and which need a native device receipt. Keep host permission, discovery and lifecycle checks in Talos. |
| Talos workspace preflight, Desktop checks, host release, Pages and Actions maintenance. | Retain host workflows. Update the affected change filters and aggregate required check when removing a producer job. Configure plugin cache retention and workflow permissions independently. |

**Plugin PR CI.** Run governance and change classification first. Gate expensive jobs on success. Documentation-only changes run applicable governance checks; a change to shared packaging, contracts, lockfiles or CI expands coverage to all affected plugins. Run locked format/build/test/lint checks for the relevant workspaces, build portable guests once, and run native backend tests on the supported Linux, macOS and Windows targets. Keep interactive device receipts tied to the candidate SHA and platform. The required aggregate check must reject missing, failed or cancelled required jobs. PR jobs use read-only credentials.

**Plugin release.** Stage 0 must decide and document the release unit (individual plugin or coordinated bundle), immutable tag format, compatibility range and supported artifact matrix. A protected plugin release tag selects the reviewed source SHA independently of Talos releases. Reuse successful CI evidence only for that SHA and equivalent inputs. Build any missing release artifacts once, then test those exact bytes against a pinned released host or versioned Test Kit without a sibling checkout. Verify installation, compatibility rejection, upgrade and rollback. Publish the verified bytes with a versioned manifest, target, digest, signature and provenance through a restricted publish job after every required target passes. Record the release URL, source SHA and artifact digests in the migration owner. Roll back to a prior verified release without moving tags.

**Cutover evidence.** Link both repositories' workflow runs, matching producer/consumer digests and required-check settings. Demonstrate that a broken plugin prevents publication and that ordinary host changes can validate against pinned bundles without triggering a plugin release. Remove duplicate builds, source-path dependencies and obsolete required checks only after equivalent coverage passes. Keep installed-host and real-platform delivery gates at their published stages.

### Published language handoff and host-only checks

[Plugin #142](https://github.com/wjhuang88/talos-plugins/pull/142) recorded [five public checks](https://github.com/wjhuang88/talos-plugins/actions/runs/50718339172). Each native CLI target passed 18 sessions and 28 guest calls with the two signed 0.3.0 previews. Both released languages worked together in either order. The [host checks](https://github.com/wjhuang88/talos/issues/616#issuecomment-7901638102) on Linux x86_64 used Talos v0.12.0-preview.2 and a locked offline build of `7d0d89e8` exported without the entire `plugins/` tree. The six existing consumer checks passed with the original build's development directories. Their module digests matched the two public releases. With installed public archives each CLI separately passed 50 print, pipe, inline, RPC and TUI sessions including 30 zero-dispatch controls. Both passed active lease, live revocation, stale approval, uninstall and offline reinstall tests in temporary stores. Other platforms still need their own interactive evidence.

The first public rollback correctly stopped for lack of a predecessor. Keep the old producer and CI through replacement and rollback acceptance. The [offline preview check](../../reference/OFFLINE-BUNDLES.md#repeat-host-checks-from-public-previews) can supply the same six host checks from just the ten public files. It still requires fresh operator review.

[PLUGIN-002-AC](PLUGIN-002-AC-released-language-check.md) / [I403](../../iterations/I403-released-language-check.md) is **Complete** under #1189 in [#1443](https://github.com/wjhuang88/talos/pull/1443) at [321c7f78](https://github.com/wjhuang88/talos/commit/321c7f78d88a162d47eea3e2b06039ec830afc2b). The offline host check verified both public previews without guest sources. Keep the producer and its CI until replacement and public rollback pass.

### Map and transfer requirements

Inventory open Issues, backlog Stories and requirements without Issues. For each record, identify the source ID, destination repository, receiving owner, dependencies, acceptance criteria, evidence and target cutover stage. Decide whether to retain, transfer or split the item.

Talos retains the host contracts, permission policy, discovery, installer and Bundle Test Kit. [wjhuang88/talos-plugins](https://github.com/wjhuang88/talos-plugins) takes ownership of plugin implementations, backend tests, packaging and release tasks as each component moves. Review #616, #452 and #1192 for mixed scope. Keep #1189 as the cross-repository index.

Stage 0 delivers the reviewed mapping. At component cutover, transfer whole Issues or create linked plugin-side children for mixed work. Preserve claims, implementation commits, device receipts and deferred acceptance such as #1267. Verify the receiving owner and repository-qualified links, then synchronize both backlogs, Boards and Issue registers. Close product requirements only against their original acceptance criteria.

| Source in talos | Proposed disposition and receiving scope | Cutover evidence |
|---|---|---|
| #616 (open) | Split at language extraction. Keep provider composition and host migration in #616. Assign Rust and Python guest builds and packaging to a plugin-side child. | Independently built guests pass the pinned Test Kit and both serve requests in one installed-host session. |
| #452 (open), #618 (closed), PR #683 (merged), #508 (closed) | Keep BrowserHost, frame/origin authorization and the read-only connector in Talos. Assign the official interactive executor implementation to a plugin-side child under #452 at stage 5. | Record real authorized browser calls through the released component and the production carrier. |
| #1192 (open), #1267 (open) | Keep Computer contracts, host authorization and integrated acceptance with COMPUTER-001. Assign private backends and backend tests at extraction. Keep Windows logoff and cross-session cleanup traceable to #1267. | Stage 6 needs native receipts for each required platform plus integrated disconnect recovery, backend dispatch counts and independent target readback. |
| #1189 (open) | Retain as cross-repository index. Talos owns installer, discovery, carrier and Test Kit release. The plugin repository owns examples, pinned Test Kit consumption and official Bundle publication. | Record both release revisions and artifact digests before stage 7 installed-host verification. |

## Bundled executable resources

A plugin may carry multiple self-contained CLI tools and managed services with different binaries per supported platform. Stage 0 specifies resource identity and lifecycle in the [delivery contract](../../proposals/PLUGIN-002-official-delivery-contract.md#bundled-cli-tools-and-managed-services). Stage 2 covers one portable archive for WASM/data-only bundles and separate self-contained archives per qualified target for bundles carrying native executables. Talos automatically selects the matching archive at installation under the same bundle ID and version and verifies its integrity. Stage 5 owns authorized process execution and supervision. Stage 7 verifies the released bytes, shutdown and rollback across advertised targets.

The [native target proposal](../../proposals/PLUGIN-002-native-bundle-targets.md) records current selection limits and the remaining decisions for self-contained tools, services and cross-platform rollback. Offline storage is in review. Supervision remains open.

[PLUGIN-002-P](PLUGIN-002-P-native-tbnd-inspection.md) / [I387](../../iterations/I387-native-tbnd-inspection.md) completed in [#1384](https://github.com/wjhuang88/talos/pull/1384) at `8a523ac3` under [ADR-136](../../decisions/136-native-tbnd-inspection.md) and [claim #1382](https://github.com/wjhuang88/talos/pull/1382) for static inspection by Talos and the Kit. Keep language validation and signed admission unchanged. The plugin repository owns the producer and updated its release consumer in [plugin #76](https://github.com/wjhuang88/talos-plugins/pull/76). A successful inspection grants no trust or execution authority.

[PLUGIN-002-Q](PLUGIN-002-Q-native-offline.md) / [I388](../../iterations/I388-native-offline.md) completed in [#1388](https://github.com/wjhuang88/talos/pull/1388) at `7b5bf2e8` under [ADR-137](../../decisions/137-native-offline.md) and claim [#1387](https://github.com/wjhuang88/talos/pull/1387) for signed offline installation, host target selection and rollback of inactive archives. The [plugin fixture](https://github.com/wjhuang88/talos-plugins/pull/78) has separate [download receipts](https://github.com/wjhuang88/talos-plugins/pull/79). Keep distribution, activation, supervision and real devices separate. The reviewed claim reached main at `95ebd8f5`.

## Stage 0 Test Kit and language extraction baseline

[PLUGIN-002-Z](PLUGIN-002-Z-wasm-cancellation.md) / [I399](../../iterations/I399-wasm-cancellation.md) is **Complete** under #1189 in [#1431](https://github.com/wjhuang88/talos/pull/1431) at [`336ff24c`](https://github.com/wjhuang88/talos/commit/336ff24ce0bef5598b92e6215f4032054a12f2ca). The Kit can cancel one WASM language probe.

[PLUGIN-002-C](PLUGIN-002-C-language-archive.md) delivered [#1291](https://github.com/wjhuang88/talos/pull/1291) (257f805c8) in [I365](../../iterations/I365-portable-language-archive.md). The [independent language producer](https://github.com/wjhuang88/talos-plugins/pull/25) packaged the original unreleased ZIP candidate. The [mainland delivery requirement](../../proposals/PLUGIN-002-official-delivery-contract.md#mainland-china-delivery-and-fallback) applies to the signed release and regional acceptance stages. The receiving [distribution record](https://github.com/wjhuang88/talos-plugins/blob/e92b146db27d7ddabef0b2c9282c55c22ab72a74/docs/releases/distribution-options.md#mainland-china-access) tracks origin selection and measurements.

[PLUGIN-002-D](PLUGIN-002-D-signed-offline-installation.md) / [I366](../../iterations/I366-signed-offline-installation.md) completed [#1295](https://github.com/wjhuang88/talos/pull/1295) (ea5d19343) for signed offline candidate installation and rollback under #1189. [Plugin #26](https://github.com/wjhuang88/talos-plugins/issues/26) completed the earlier disposable signing rehearsal. Online source policy, production keys, discovery, activation, #616 same-session acceptance, Browser, Computer and publication remain open.

[PLUGIN-002-E](PLUGIN-002-E-tbnd.md) / [I367](../../iterations/I367-tbnd.md) completed [#1299](https://github.com/wjhuang88/talos/pull/1299) (21ef9304e) for the single `.tbnd` format under [ADR-118](../../decisions/118-tbnd.md) and claim #1297. [Plugin #31](https://github.com/wjhuang88/talos-plugins/issues/31) owns the [producer candidate](https://github.com/wjhuang88/talos-plugins/pull/34). No ZIP fallback, release or activation.

[PLUGIN-002-A standalone WASM Test Kit](PLUGIN-002-A-wasm-testkit.md) completed stage 1 directory and WASM developer validation in #1282 (42e179c5).

[PLUGIN-002-B Test Kit binary distribution](PLUGIN-002-B-testkit-distribution.md) is Complete at `bd9248f79`. [v0.12.0-preview.2](https://github.com/wjhuang88/talos/releases/tag/v0.12.0-preview.2) includes five verified Kit binaries. [Plugin CI](https://github.com/wjhuang88/talos-plugins/actions/runs/50249060028) passed with the pinned Linux Kit. #1189 remains open.

At host revision `e9c764d81`, `cargo tree --locked -e normal -p talos-plugin --features wasm --prefix none` resolves four Talos crates: `talos-plugin`, `talos-core`, `talos-permission` and `talos-text`. This is the candidate production-library dependency for the independent Test Kit. Repeat the dependency check on the actual Test Kit binary and build it independently when adding that target. The two host examples `verify_language_guests` and `verify_installed_languages` are existing language validation consumers.

The [I403 graph checks](../../iterations/I403-released-language-check.md#acceptance-on-2026-12-21) confirm that both the published and candidate Kit resolve the same five Talos crates for all five targets. The host keeps its two consumer examples and tests.

At the original baseline, both language guests shared `plugins/languages/guest/src/lib.rs`, which imported `symbol.rs` and `symbol_queries.rs` directly from the host checkout. Stage 1 required the producer to replace both imports and exercise the exported guest build with no host source tree present.

At [the two published plugin tags](https://github.com/wjhuang88/talos-plugins/tree/41d9ac7cee3fe34f26836d36205d5e02992ebac6/languages/guest/src) and the [accepted producer](https://github.com/wjhuang88/talos-plugins/tree/ef1a2b454adc4f75ae1180ba837c9941e0781192/languages/guest/src), the guest builds `symbol.rs` and `symbol_queries.rs` from its own tree. Compared with `6b493d86` the first file is identical. The second matches through all 8,702 bytes preceding its test module. Only test code differs. Keep the host’s built-in analyzer. The old [host guest](https://github.com/wjhuang88/talos/blob/f0fd1fd558a40d90edd90353f80d148c1d75c35f/plugins/languages/guest/src/lib.rs) still imports both files from the host and remains subject to the [cutover gates](#migrate-ci-and-establish-independent-plugin-releases).

## I356 domain payload compatibility

Fixture revision `d1df3c93` contains the [v1 payloads](../../../crates/talos-core/tests/fixtures/computer/v1). The domain owns the version, operation, session/window tokens, completed result and stale-target error. Stage 0 retains correlation, framing, authentication and transport negotiation; none of the three fixtures carries these fields. The external executor test consumes the same request with live and replaced mock targets. This establishes compatibility with the documented ownership split. Byte-level carrier interoperability remains pending its implementation and stage 5 tests.

## Independent publisher intake

[PLUGIN-002-AB](PLUGIN-002-AB-preview-publisher-review.md) / [I401](../../iterations/I401-preview-publisher-review.md#acceptance-on-2026-12-21) is **Complete** under #1189 in [#1437](https://github.com/wjhuang88/talos/pull/1437) at [a4846cde](https://github.com/wjhuang88/talos/commit/a4846cdefc5c868303d6ef8d26e0b049cd864cd7). The optional offline reviewer separates developer proof from operator decisions.

On 2026-12-20 the maintainer granted wjhuang88 (GitHub user 6157210) two independent developer preview permissions, revision 1, for repository 1492908369 and `https://github.com/wjhuang88/talos-plugins/releases/download/`. Each applies only to its exact ID and initial root below, until 2027-01-19T14:10:00Z exclusive, subject to earlier revocation. Check the private journal before relying on a decision. These records leave the client’s trust table empty.

| Application and ID | Initial 1.root.json SHA-256 |
|---|---|
| [talos-language-rust](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7888428801) | `4fafb8ce84db659168b8f0ea69049ffc157a47dab3c9cb0e343ebe3b4443fec9` |
| [talos-language-python](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7888429650) | `ff2ad26832da95a882287914348324686770e66d8058a53f84cd75306a332c58` |

On 2026-12-21 [plugin #80](https://github.com/wjhuang88/talos-plugins/issues/80) published two separately approved [0.3.0 previews](../../reference/LANGUAGE-DOWNLOAD.md#use-github-releases) from [41d9ac7c](https://github.com/wjhuang88/talos-plugins/commit/41d9ac7cee3fe34f26836d36205d5e02992ebac6). On Linux x86_64 the published v0.12.0-preview.2 CLI used an empty PATH and a separate private store per language. Each GitHub preview left storage untouched. After explicit approval the installed bytes matched the signed target, the selection stayed inactive and offline publisher status returned `no_record`. Restoring both repositories from public assets also passed installation in either order, wrong-pin and wrong-approval rejection. For a separate installed-session test, the published CLI used the restored public repositories and explicit session approvals in a network-isolated Linux environment with a loopback model fixture. Both argument orders returned the expected Rust, Python and Go symbols. Dispatch traces showed two calls per selected guest per order and none for Go or the four unselected control sessions. All six runs preserved the installed files. This covers `--print` on Linux x86_64. Keep full platform, highlighting, rollback and interactive acceptance with [language composition](LANG-004-language-provider-composition-migration-closure.md). Keep production recognition, automatic setup, hosted third-party admission and final cutover open.

One minimal environment lacked OS CA certificates. v0.12.0-preview.2 panicked in `reqwest::Client::new` while starting the control session, before the loopback model received a request. Exposing the system CA directories read-only resolved the test without network access beyond loopback. Retain graceful handling of missing system trust as host follow-up under #1189. Preserve TLS verification.

On 2026-12-20 the maintainer requested developer custody for both official and third-party signing keys. For a Talos listing, the [enrollment proposal](../../proposals/PLUGIN-002-official-delivery-contract.md#publisher-enrollment) would let an author apply for the right to publish one Bundle ID using locally generated keys. Talos would verify public evidence. Keep independent offline distribution available. This is intake under [#1189](https://github.com/wjhuang88/talos/issues/1189). The broader third-party application process, revocation policy and authenticated distribution of approvals still require review.

On 2026-12-13 the maintainer requested a signing path for third-party developers and free hosting options, including a self-managed repository. The [offline author guide](../../reference/OFFLINE-BUNDLES.md#independent-publishers) covers the current contract. I367 records file interoperability only. Keep production trust and online publishing unclaimed here until the security decision and receiving ownership are established.

The host owns binding the independently authenticated initial root to the requested ID, distinguishing official and third-party sources, handling same-name conflicts, and showing exactly what an operator trusts. A publisher must not gain authority over other IDs, activate a component or grant permissions by signing. The plugin project owns general packaging and publishing instructions, release checks, notices, mirrored byte equality and regional evidence. Third parties retain their own keys and may host their own repositories. Never give independent authors access to an official private key.

Before selection, define an independent author workflow for first release, renewal, rotation, withdrawal, lost keys and rollback. Test two unrelated publishers, duplicate IDs, insufficient signatures, new roots, expired or stale mirrors and fresh offline installation without a sibling checkout. Verify anonymous retrieval of identical signed files on free infrastructure and record limits and billing conditions. Retain mainland three-carrier qualification and a GitHub-independent route. No service, production root, signing backend or release is approved by this intake.

[PLUGIN-002-O](PLUGIN-002-O-installed-publisher.md) / [I382](../../iterations/I382-installed-publisher.md) completed [offline comparison](../../iterations/I382-installed-publisher.md#acceptance-on-2026-12-16) of one locally eligible language in [#1362](https://github.com/wjhuang88/talos/pull/1362) at `093d2a07`. [ADR-131](../../decisions/131-installed-publisher.md) keeps the shipping table empty. A real entry, endpoint selection, authenticated distribution and installation offers need separate acceptance.

## Official installation and language demand

[PLUGIN-002-R](PLUGIN-002-R-github-releases.md) / [I389](../../iterations/I389-github-releases.md) completed in [#1396](https://github.com/wjhuang88/talos/pull/1396) at `807396b4` under claim #1391 for the initial GitHub Releases transport under [ADR-138](../../decisions/138-github-bundle-delivery.md). The [plugin owner](https://github.com/wjhuang88/talos-plugins/issues/80) verified [offline attachment staging](https://github.com/wjhuang88/talos-plugins/pull/84). Talos handles the expected GitHub asset redirect. Production files and trust remain pending. Use that channel for language demand and the future official starter set. [Later platform selection](https://github.com/wjhuang88/talos-plugins/issues/81) keeps mainland availability open. Keep the [tool confirmation task](https://github.com/wjhuang88/talos/issues/1389) separate.

Keep the Talos runtime self-contained. Discovery, download, signature checks, TBND decoding, installation and language execution must work without an installed Python interpreter, Node.js, shell, package manager or external download and archive tools. Use the host's Rust libraries and embedded WASM runtime. Keep build and CI scripts on the producer or test side. A future native package must include its own approved tools for the selected target and document its OS requirements under the [native target proposal](../../proposals/PLUGIN-002-native-bundle-targets.md).

On 2026-12-13 the maintainer requested an automatic first-run installation of official plugins and a separate download for each programming language on demand. Keep [I367](../../iterations/I367-tbnd.md) and its signed two-provider test intact. These are new outcomes. Preserve one TBND format, existing built-ins, explicit directories and the same-session goal. The [delivery proposal](../../proposals/PLUGIN-002-official-delivery-contract.md#language-demand-and-first-run) defines the handoff.

| Owner | Acceptance and dependency |
|---|---|
| [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) | Build, sign and qualify Rust and Python separately. Each portable file contains one guest and its notices. Retain each previous eligible version. Prove operation without a sibling checkout. |
| [PLUGIN-002-F](PLUGIN-002-F-language-download.md) | Request one language explicitly, inspect authenticated metadata, approve the exact source and target, then download and install only that file. Use isolated test trust. [I368](../../iterations/I368-language-download.md) completed this scope in [#1302](https://github.com/wjhuang88/talos/pull/1302) under claim #1300 and ADR-119. |
| [PLUGIN-002-G](PLUGIN-002-G-local-discovery.md) under #1189 | Provide shared read-only local discovery, policy and diagnostics across CLI, Desktop and opt-in SDK. Detect installed identities, conflicts, ineligible or withdrawn selections and prior removal before offering installation. No startup network or execution. |
| [PLUGIN-002-H](PLUGIN-002-H-interactive-language-demand.md) under #1189 with [LANG-004](LANG-004-language-provider-composition-migration-closure.md) | Offer the missing official language once at the first interactive request for that capability. Resolve from trusted local policy, reuse F, support skip, disable and explicit retry. Keep the built-in or documented fallback. #616 owns language detection, routing, lifecycle and real simultaneous Rust and Python requests after separate authorization. |
| [PLUGIN-002-I](PLUGIN-002-I-official-starter-installation.md) under #1189 | Install the approved official starter set during first interactive setup. Exclude all language packages, third parties and native helpers. Define the exact set, consent mode, independent root provisioning, durable opt-out and retry first. Empty approved set means no download. Require a decision on any change to ADR-077 before unattended installation. |

[Claim #1304](https://github.com/wjhuang88/talos/pull/1304) established G. [Implementation #1308](https://github.com/wjhuang88/talos/pull/1308) completed read-only discovery at `bd79e39e`. The [acceptance record](PLUGIN-002-G-local-discovery.md#acceptance-on-2026-12-14) separates verified installations from explicit session providers. [H](PLUGIN-002-H-interactive-language-demand.md#acceptance-on-2026-12-17) completed in [#1372](https://github.com/wjhuang88/talos/pull/1372) at `aeed7cd5` under [I385](../../iterations/I385-language-request.md#acceptance-on-2026-12-17) and claim #1369. The private TUI panel reports local status. Only isolated test publishers exercised the separate metadata and installation decisions. I still needs an approved starter set and its own activation. The host must never treat a detected filename, repository file, model output or third-party catalog as an install decision. Network problems must leave the session usable. Keep installation, activation, tool authorization, production root custody and public release separate.

### Single-language implementation handoff

[Plugin #37](https://github.com/wjhuang88/talos-plugins/pull/37) now builds separate portable Rust and Python candidates. The [I368 implementation](PLUGIN-002-F-language-download.md#acceptance-on-2026-12-13) exercised both main CI files using the explicit HTTPS path. Keep the [earlier experiment](#split-package-feasibility) as feasibility evidence. Discovery, first interactive use and first-run setup remain separate. Do not add language files to the starter set.

### Remaining stage 3 ownership

[PLUGIN-002-AE](PLUGIN-002-AE-direct-releases.md) / [I406](../../iterations/I406-direct-releases.md) under #1189 is in Review for direct GitHub Release language installation and producer cutover under claim [#1448](https://github.com/wjhuang88/talos/pull/1448). [Required reads](PLUGIN-002-AE-direct-releases.md#required-reads).

[PLUGIN-003](PLUGIN-003-publisher-trust.md) / [#1447](https://github.com/wjhuang88/talos/issues/1447) is Deferred / Unclaimed. [PLUGIN-002-AD](PLUGIN-002-AD-signed-store-locks.md) / [I404](../../iterations/I404-signed-store-locks.md) is paused. Claim #1444 is released with [#1445](https://github.com/wjhuang88/talos/pull/1445) retained as a draft. [Additional channels](https://github.com/wjhuang88/talos-plugins/issues/81) remain deferred.

[PLUGIN-002-AA](PLUGIN-002-AA-portable-history.md) / [I400](../../iterations/I400-portable-history.md) is **Complete** under #1189 in [#1433](https://github.com/wjhuang88/talos/pull/1433) at [`cee0b435`](https://github.com/wjhuang88/talos/commit/cee0b435ea7a59019a6cf891eca54f8017e19bd3). Talos refuses a new portable version beyond the 64-directory uninstall limit.

[PLUGIN-002-Y](PLUGIN-002-Y-tui-snapshots.md) / [I398](../../iterations/I398-tui-snapshots.md) is **Complete** under #1189 in [#1425](https://github.com/wjhuang88/talos/pull/1425) at [`413149d4`](https://github.com/wjhuang88/talos/commit/413149d4f4c2dbaf3c3372256131c9ddf0b0473f). The TUI verifies the reviewed GitHub tag separately from the language package version. Official publisher enrollment remains open.

[PLUGIN-002-X](PLUGIN-002-X-helper-protocol.md) / [I397](../../iterations/I397-helper-protocol.md) is **Complete** under #1189 in [#1422](https://github.com/wjhuang88/talos/pull/1422) at [`4b02f1c3`](https://github.com/wjhuang88/talos/commit/4b02f1c30ac539d966f4655cb0101b28300cb747). Talos and the Kit check recorded helper exchanges offline. Live transport and recovery remain open.

[PLUGIN-002-W](PLUGIN-002-W-snapshot-download.md) / [I396](../../iterations/I396-snapshot-download.md) is **Complete** under #1189 in [#1420](https://github.com/wjhuang88/talos/pull/1420) at [`4862e234`](https://github.com/wjhuang88/talos/commit/4862e234e67c4d01938b4e3e43d5fabf6cf12089). A CLI download can select an exact GitHub snapshot and language version separately.

[PLUGIN-002-V](PLUGIN-002-V-refresh.md) / [I395](../../iterations/I395-bundle-refresh.md) is **Complete** under #1189 in [#1418](https://github.com/wjhuang88/talos/pull/1418) at [`46ee39e0`](https://github.com/wjhuang88/talos/commit/46ee39e05bfc83667637bc5384504c5f4148a9ca). The CLI can apply a signed renewal or withdrawal for one installed language.

[PLUGIN-002-U](PLUGIN-002-U-desktop-languages.md) / [I394](../../iterations/I394-desktop-languages.md) is **Complete** under #1189 in [#1409](https://github.com/wjhuang88/talos/pull/1409) at [`98a4322b`](https://github.com/wjhuang88/talos/commit/98a4322b9f1365ab241d16b24b508369a9e83abd). [ADR-142](../../decisions/142-desktop-languages.md) requires fresh approval for each selected language in a new or resumed Desktop task.

[PLUGIN-002-T](PLUGIN-002-T-sdk-languages.md) / [I393](../../iterations/I393-sdk-languages.md) is **Complete** under #1189 in [#1406](https://github.com/wjhuang88/talos/pull/1406) at [`ebd0f6bb`](https://github.com/wjhuang88/talos/commit/ebd0f6bbdb9b8871ab26652dbafaf5e02cba7bcc) for one explicitly approved runtime. [ADR-141](../../decisions/141-sdk-languages.md) keeps CLI saved choices separate from SDK consent.

[PLUGIN-002-S](PLUGIN-002-S-saved-languages.md) / [I392](../../iterations/I392-saved-languages.md) completed in [#1402](https://github.com/wjhuang88/talos/pull/1402) at `08d64ff0` under claim #1400 for a separate operator choice in later CLI and TUI sessions under [ADR-140](../../decisions/140-saved-languages.md). Keep installation inactive and initialize an approved language only on its first matching operation. See T for the separate SDK verification. Desktop obtains its own operator decision.

[PLUGIN-002-N](PLUGIN-002-N-language-mirror.md) / [I380](../../iterations/I380-language-mirror.md) covers one operator-approved alternate source for a single language download. [ADR-129](../../decisions/129-language-mirror.md) and the assignment took effect in [#1345](https://github.com/wjhuang88/talos/pull/1345). The [acceptance](PLUGIN-002-N-language-mirror.md#acceptance-on-2026-12-15) records [implementation #1350](https://github.com/wjhuang88/talos/pull/1350) at `3f654982`. The parent retains official endpoint configuration, production trust and [mainland field acceptance](../../proposals/PLUGIN-002-official-delivery-contract.md#mainland-china-delivery-and-fallback). The plugin repository owns publication and checks for identical signed files on each site.

[PLUGIN-002-G](PLUGIN-002-G-local-discovery.md) reports local state without changing it. [PLUGIN-002-J](PLUGIN-002-J-bundle-policy.md#acceptance-on-2026-12-14) completed [I373](../../iterations/I373-bundle-policy.md) in [#1317](https://github.com/wjhuang88/talos/pull/1317) at `1ae574ee` under [ADR-124](../../decisions/124-bundle-policy.md) and claim #1316. [H](PLUGIN-002-H-interactive-language-demand.md) and [I385](../../iterations/I385-language-request.md) completed in [#1372](https://github.com/wjhuang88/talos/pull/1372) after the claim in [#1369](https://github.com/wjhuang88/talos/pull/1369) under [ADR-133](../../decisions/133-language-request.md). I remains unclaimed. Both must respect recorded exclusions. [PLUGIN-002-M](PLUGIN-002-M-managed-language-revocation.md) / [I376](../../iterations/I376-managed-language-revocation.md) completed in [#1340](https://github.com/wjhuang88/talos/pull/1340) at `e805d3f5` under [ADR-127](../../decisions/127-managed-language-revocation.md) and claim #1333. Clearing an exclusion now requires fresh approval to reuse the affected language. Require separate decisions and claims under #1189 for automatic activation and registration, remote revocation and background cleanup. Keep denial of new calls separate from the version protection in L. Keep the public Kit and host contracts in Talos. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) retains packaging, producer CI and independent release evidence. [LANG-004](LANG-004-language-provider-composition-migration-closure.md) retains same-session dispatch and the built-in grammar retirement decision. No automatic activation follows from an installation or a diagnostic.

[PLUGIN-002-K](PLUGIN-002-K-managed-language-session.md#acceptance-on-2026-12-14) completed [I374](../../iterations/I374-managed-language-session.md#acceptance-on-2026-12-14) in [#1320](https://github.com/wjhuang88/talos/pull/1320) at `a7e65467` under [claim #1318](https://github.com/wjhuang88/talos/pull/1318). Explicit approvals bind the installed Rust and Python languages to one invocation. [Host acceptance](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7701980223) used candidate packages. Automatic activation, Desktop and embedded runtime integration, release acceptance and source cutover remain separate.

[PLUGIN-002-L](PLUGIN-002-L-managed-bundle-uninstall.md#acceptance-on-2026-12-15) completed [I375](../../iterations/I375-managed-bundle-uninstall.md#acceptance-on-2026-12-15) in [#1323](https://github.com/wjhuang88/talos/pull/1323) at `28013c37` under [ADR-126](../../decisions/126-managed-bundle-uninstall.md) and [claim #1321](https://github.com/wjhuang88/talos/pull/1321). Operators can preview and approve removal of one signed Bundle after the last version lease ends. [Policy edits](PLUGIN-002-J-bundle-policy.md) alone keep installed files. Uninstall retains publication history, trust and the removal choice. Reinstall requires fresh approval and leaves exclusions intact. No automatic cleanup or release.

### Split package feasibility

A Linux experiment on 2026-12-13 used the two guest files and both notice assets from [plugin main CI](https://github.com/wjhuang88/talos-plugins/actions/runs/49071073386). An independent fixture used Python 3.14 standard Zstandard level 9, separate disposable roots and two single-component TBND files. A temporary loopback HTTPS client fetched the four metadata files and just the selected target from each repository. The [candidate Kit](https://github.com/wjhuang88/talos/actions/runs/49069543264) verified the exact files. The host CLI at `b2b4d79eada3c3f99a2d7198bd16b4c2df189c59` installed them inactive in the same private test store after separate preview checks.

| Fixture 0.3.0 | TBND bytes | With metadata | TBND SHA-256 |
|---|---:|---:|---|
| talos-language-rust | 536,569 | 539,910 | `43bf5f7f015f5cabfe704c3061ac66756dce83fdf9d1f8dd09f4c8684890500f` |
| talos-language-python | 430,130 | 433,479 | `87d00e9adbd6fca44e45460f05899cf073b73f27775b4b31886af85a6ea3d68c` |

Both installation orders passed. A Python approval could not authorize Rust and the rejected operation preserved all five Python files. For each ID, upgrade to synthetic 0.3.1 and explicit rollback to 0.3.0 preserved every file digest under the other ID. Neither request touched the other repository. Both downloads together totalled 973,389 bytes versus 650,333 for the earlier combined rehearsal, excluding HTTP overhead and root probes. Measure production encoder outputs separately. No Talos online client, public release, automatic installation, official trust or same-session language dispatch was exercised.
