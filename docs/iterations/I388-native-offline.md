# I388 Signed offline installation of inactive native Bundles

Status: Complete

Completion Commit: 7b5bf2e8af9a7cc5ff2ad7f1341f56cbb1f0f1ed

[PLUGIN-002-Q](../backlog/active/PLUGIN-002-Q-native-offline.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) covers matching the running build, verifying the full archive and keeping an inactive selection with a safe way back. The assignment and [ADR-137](../decisions/137-native-offline.md) took effect on the reviewed governance merge.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-Q signed offline installation and rollback of inactive native TBND archives |
| Claimed At | 2026-12-17 |
| Source Issue | #1189 |
| Governance Claim PR | #1387 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1387 review](https://github.com/wjhuang88/talos/pull/1387#issuecomment-7798579364) and [maintainer decision](https://github.com/wjhuang88/talos/pull/1387#issuecomment-7798823889) cover the claim at 95ebd8f5. [#1388](https://github.com/wjhuang88/talos/pull/1388) passed [independent security and API review](https://github.com/wjhuang88/talos/pull/1388#issuecomment-7799965694), [native CI](https://github.com/wjhuang88/talos/actions/runs/50009967649) and [five Kit jobs](https://github.com/wjhuang88/talos/actions/runs/50009967798). The separate [maintainer decision](https://github.com/wjhuang88/talos/pull/1388#issuecomment-7800890438) covered `13230ee8`. |
| Implementation PR | #1388 |
| Last Updated | 2026-12-17 |
| Handoff / Release Condition | Verify exact host selection, inactive storage, withdrawal, rollback and portable isolation with signed fixtures. |

## Inventory and dependencies

Inventory at `335211d5` on 2026-12-17 keeps I164 paused and defers Planned I249. Retain I277, I302 and I318 in Review for visual, Windows and physical keyboard evidence. I324 remains active with its Git production decision blocked. No other owner has a Blocked header. Keep I334 with the CLI and SDK owner (#1381), I340 with the provider owner (#1089), I359, I360 and I362 with Computer, and I363 with Git. I386 and I387 are complete. None of those assignments covers this offline admission profile.

Use the existing [signed installer](I366-signed-offline-installation.md), [TBND format](I367-tbnd.md) and [static reader](I387-native-tbnd-inspection.md). The [plugin producer](https://github.com/wjhuang88/talos-plugins/pull/78) delivered three unsigned simulated helper archives in `4ab47105`. [The receipts](https://github.com/wjhuang88/talos-plugins/blob/fb7ea5ed9d55f0c517f931afc261bfee25fc4225/docs/tasks/computer-extraction.md#fixture-receipts-on-2026-12-17) identify the files for separate cross-repository qualification. Keep tests self-contained. No adjacent checkout, live CI artifact or external utility is required by Talos.

## Runnable outcome

An operator can run `talos bundle verify ID --native --version X.Y.Z --source DIR --root-sha256 PIN --root STORE` with absolute private paths. Repeat with `install` to preview and with the reviewed `--approve SHA256` to select. Check `status` and `list`, upgrade and use `rollback --native` with the repository and store arguments and its own approval. Check removal and recovery in that private store. The [acceptance table](../backlog/active/PLUGIN-002-Q-native-offline.md#acceptance) governs the whole operation.

## Validation and documentation

1. Verify the merged claim and [required reads](../backlog/active/PLUGIN-002-Q-native-offline.md#boundaries-and-required-reads). Start implementation from that merge or later. First demonstrate rejection by the old installer. Exercise all eight target mappings including GNU versus musl with signed vectors. Check CLI flags, portable compatibility, TUF progress, integrity, cancellation, budget, trust, replay, collision, concurrent installation, interruption, removal and rollback cases.
2. Use an isolated offline store, an empty PATH and disposable keys. Compare the selected archive with an actual [plugin CI download](https://github.com/wjhuang88/talos-plugins/actions/runs/49997681246). Confirm foreign targets are skipped, failed requests cannot select an alternative and no helper or extra executable appears. Test both installed language choices in a mixed inventory. Preserve the Kit and host static checks. Do not execute downloaded contents.
3. Run formatting, locked focused tests and Clippy, both governance validators, `./scripts/release_preflight.sh` and applicable CI. Use the [Windows MSVC procedure](../sop/LOCAL-DEV.md) for cross-checks. Record native Windows and macOS checks separately from local Linux results. Verify any Kit artifacts built by CI. Require independent security and API review and a separate maintainer merge decision for the final implementation.
4. Update the [offline guide](../reference/OFFLINE-BUNDLES.md), [local management](../reference/LOCAL-BUNDLES.md), English and Chinese READMEs, [architecture](../reference/ARCHITECTURE.md#plugin-system), owners and indexes. Document the receipt version and older host limitations. On a regression suspend native installation, preserve trust and use a compatible host for recovery.

[PLUGIN-002](../backlog/active/PLUGIN-002-official-bundle-delivery.md) retains production distribution and trust, online delivery, automatic activation, process supervision, true device qualification, source cutover and release. No signing infrastructure, backend, execution authority or release change.

## Local validation on 2026-12-17

With Rust 1.99.0 on Linux x86_64, the CLI, Plugin and Kit passed 854 locked tests with all features and both [real language inputs](https://github.com/wjhuang88/talos-plugins/actions/runs/49999398472). Supply their verified development directories through `TALOS_LANGUAGE_BUNDLE_ROOT` as in the [consumer script](../../scripts/validate_language_consumers.sh). An earlier run without that input failed the real guest prerequisite. One parallel uninstall test reported a busy lock once. It passed 13 isolated attempts and the full rerun. Strict Clippy, the archive-only build and the locked Windows MSVC cross-check with tests passed. Native CI and Kit downloads still require separate acceptance.

Start point [95ebd8f5](https://github.com/wjhuang88/talos/commit/95ebd8f5efe79f7e65bb7dd0a11071e1a64965e6) contains the claim and passed [12 main checks](https://github.com/wjhuang88/talos/actions/runs/50002347896). The earlier installer refused an authentic native fixture. The [signed tests](../../crates/talos-plugin/src/signed/tests/native_tests.rs) cover signed target and manifest identity checks, concurrent approval, expiry, changed bytes, withdrawal, interrupted writes, removal and downgrade protection. The target mapping tests distinguish all eight supported triples.

An interruption after publishing a version but before the first selection initially allowed a portable release to take over a native ID. Checking only during payload admission still allowed foreign retries to overwrite trust first. The installer now checks retained receipts at preview and under the writer lock before cleanup or trust changes. A mismatched orphan, previous receipt or foreign history blocks that attempt. The same host can still record an approved withdrawal when a payload fails. New native versions respect the removal limit of 64 retained directories. Older portable blocked previews keep their original digest input.

In an isolated Linux x86_64 GNU store without networking or PATH utilities, a disposable four-role repository listed the three [unsigned Computer fixtures](https://github.com/wjhuang88/talos-plugins/actions/runs/49997681246) at `0.1.0` and three local manifest variants at `0.1.1`. Only the two host payloads were present. Talos retained the original `0.1.0` archive with SHA-256 `8916b4c6c7422e4fbcc7e3495f710356e1736f62003375d4de7292d75fb09adf` and its receipt. The earlier host refused the selection. Upgrade, repeat, rollback, withdrawal, removal and fresh reinstall kept the expected selection and policy. [Rust and Python](https://github.com/wjhuang88/talos-plugins/actions/runs/49999398472) remained separately selectable. No native program was extracted or launched. These disposable signatures establish no production trust.

## Acceptance on 2026-12-17

[#1388](https://github.com/wjhuang88/talos/pull/1388) merged [13230ee8](https://github.com/wjhuang88/talos/commit/13230ee8a4d7da797b7b8bf21bd2c7f24c138886) at [7b5bf2e8](https://github.com/wjhuang88/talos/commit/7b5bf2e8af9a7cc5ff2ad7f1341f56cbb1f0f1ed) after all 17 candidate checks passed. The original branch was based on the claim. The target also included the [tool intake](https://github.com/wjhuang88/talos/pull/1390). Both merge directions, independent patch application, governance checks and the actual two-parent merge agreed on tree `25bda0bffbe50fe6fe151cf72595591b7102ea93`. The later [main run](https://github.com/wjhuang88/talos/actions/runs/50016823679) was cancelled when main advanced. The 17 results above belong to the candidate.

The first workspace preflight reported a history pagination failure. Eight focused reruns passed. With `RUST_TEST_THREADS=5`, the locked `./scripts/release_preflight.sh` completed with 6,193 tests passed. Keep the intermittent history and uninstall observations separate from the product claims.

Verified the five candidate ZIP digests, ten members, source and executable records. The x86_64 Linux musl Kit SHA-256 was `a5cd2b7804a7fcc6bd855c39d869b2a08a32510008e6222736ad3c7f49bed182`. In isolation, Talos and the Kit returned matching static reports on six simulated Computer files from the [producer PR](https://github.com/wjhuang88/talos-plugins/actions/runs/49996711065) and [producer main](https://github.com/wjhuang88/talos-plugins/actions/runs/49997681246). Both portable readers refused the native files. Only the local signed exercise above tested automatic platform selection and recovery. The verified Linux Kits ran in isolation. No executable from a downloaded TBND ran.

The [published Kit handoff](../backlog/active/PLUGIN-002-B-testkit-distribution.md), production signing, materialization, process supervision, real devices and automatic loading remain separate. Keep [#1189](https://github.com/wjhuang88/talos/issues/1189) open.
