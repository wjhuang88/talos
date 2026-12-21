# I389 Retrieve signed packages through GitHub Releases

Status: Complete

Completion Commit: 807396b4f35f352dae6aba6b59cd9aa9e9e852af

[PLUGIN-002-R](../backlog/active/PLUGIN-002-R-github-releases.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) covers system-managed GitHub asset downloads in [ADR-138](../decisions/138-github-bundle-delivery.md).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-R GitHub Release transport for approved Bundle requests and single-language downloads |
| Claimed At | 2026-12-17 |
| Source Issue | #1189 |
| Governance Claim PR | #1391 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1391 review](https://github.com/wjhuang88/talos/pull/1391#issuecomment-7801330406) and [maintainer decision](https://github.com/wjhuang88/talos/pull/1391#issuecomment-7801445573) cover the claim at 95f4be80. [#1396](https://github.com/wjhuang88/talos/pull/1396) passed [independent security and API review](https://github.com/wjhuang88/talos/pull/1396#issuecomment-7802728982), [native CI](https://github.com/wjhuang88/talos/actions/runs/50029697160) and [five Kit jobs](https://github.com/wjhuang88/talos/actions/runs/50029696789). The separate [maintainer decision](https://github.com/wjhuang88/talos/pull/1396#issuecomment-7812067562) covered `104c2bcd`. |
| Implementation PR | #1396 |
| Last Updated | 2026-12-18 |
| Handoff / Release Condition | Verify direct and redirected GitHub assets under an independent pin, preserve direct HTTPS and isolate tool permissions. |

## Inventory and dependencies

At `95ebd8f5` the inventory covers 380 iteration files. Keep I164 paused, defer Planned I249 and retain I277, I302 and I318 in Review for visual, Windows and physical keyboard evidence. Keep I324 active with its Git production decision blocked. No additional owner has a Blocked header. Retain I334 with CLI and SDK (#1381), I340 with the provider owner (#1089), I359, I360 and I362 with Computer, and I363 with Git. I388 [#1388](https://github.com/wjhuang88/talos/pull/1388) owns offline native storage. Incorporate its merged CLI baseline before implementation if available. Keep the tool-side 302 decision under [#1389](https://github.com/wjhuang88/talos/issues/1389). No existing owner covers the GitHub transport.

Use [plugin decision 008](https://github.com/wjhuang88/talos-plugins/blob/941a3959c35ffe2ea877bc8a6afad9c96b60e815/docs/decisions/008-github-releases.md) and the existing signed verifier. Start implementation only from the effective claim merge or a later main. A released package is unnecessary for a controlled TLS rehearsal. Production acceptance still requires real signed assets and an independent production pin.

## Deliverable and verification

1. Exercise the [CLI request and acceptance cases](../backlog/active/PLUGIN-002-R-github-releases.md#acceptance) with both signed language candidates. First reproduce rejection of the current asset layout or redirect. Run the complete preview and apply on separate controlled TLS origins. Count requests, validate response budgets and reject alternate destinations. Show the noninteractive system path needs no redirect prompt.
2. Check the resulting selection, signed digest and absence of temporary URL material in output and local state. Verify a warm repeat, an upgrade, cancellation and failure. Recheck ordinary direct HTTPS, mirrors, TUI and quiet startup. Keep fixture keys and transport overrides outside production builds.
3. Update [language downloads](../reference/LANGUAGE-DOWNLOAD.md), [architecture](../reference/ARCHITECTURE.md#plugin-system), both READMEs and owner views. Run pinned formatting, locked affected tests and Clippy, both governance validators, Windows MSVC cross-checks per [local development](../sop/LOCAL-DEV.md), workspace preflight and applicable CI. Require separate independent security and API review and maintainer authorization. Keep #1189 open for [first setup](../backlog/active/PLUGIN-002-I-official-starter-installation.md), official enrollment, publication, regional qualification and cutover.

## Local rehearsal on 2026-12-17

The claim at [95f4be80](https://github.com/wjhuang88/talos/commit/95f4be80fe1ea78f158e7dce7bde4b1243e83e51) includes the I388 implementation. The implementation branch advanced to [422d7533](https://github.com/wjhuang88/talos/commit/422d75339583b436af76e3565fd6698350b1acd1) for its archive. The old client rejected `--source github` as a repository base. The [transport tests](../../crates/talos-cli/src/bundle/transport/tests/github.rs) exercise the command through two separate TLS servers using test-only resolution and certificate overrides.

Reconstructed the staged attachments from [plugin main](https://github.com/wjhuang88/talos-plugins/actions/runs/50021615929) using the [producer procedure](https://github.com/wjhuang88/talos-plugins/blob/eb4fb6ded5af5d6703c4ce65edb475b02d6fb2a0/docs/tasks/github-releases.md). Pass the signed directory in `TALOS_TEST_LANGUAGE_REPOSITORIES` and both disposable signing-step fingerprints in `TALOS_TEST_RUST_ROOT_SHA256` and `TALOS_TEST_PYTHON_ROOT_SHA256` to `cargo test --locked -p talos-cli --bin talos both_orders_cold_warm_upgrade_and_offline_rollback -- --nocapture`. The test also runs with generated repositories and independently advancing versions.

For each language, previewing 0.3.0 and the synthetic upgrade 0.3.1 took five GitHub requests and four asset requests each. Approval took eleven and nine. A cached preview plus its approval took fifteen and twelve without a payload request. The initial 404 for `2.root.json` stayed on GitHub. Verified selections used the canonical base and matched the signed targets byte for byte. The simulated temporary query was absent from preview and persisted files. The tests also cover direct 200 responses, invalid tags, mirrors, invalid destinations, framing, TLS, cancellation, shared limits, stale approval, a wrong initial pin and retention of the installed version after an invalid upgrade.

The [public checksum observation](../decisions/138-github-bundle-delivery.md#github-transport) and these controlled runs leave real plugin publication and production trust open. The starter set and publisher table remain empty. No native download, new tool authorization or automatic activation.

Strict Clippy, locked MSVC cross-checks with tests and 860 affected tests with all features and both real repositories passed. The first two workspace runs each failed one existing history test, first an archived continuation event timeout and then checkpoint detail preparation. Each passed five isolated retries. A full pinned `./scripts/release_preflight.sh` with `RUST_TEST_THREADS=1` passed 6,199 tests and the standalone fixtures. The existing isolated Git sentinel is normally invoked by its parent. Native CI and release acceptance remain separate.

## Acceptance on 2026-12-18

[#1396](https://github.com/wjhuang88/talos/pull/1396) merged at [807396b4](https://github.com/wjhuang88/talos/commit/807396b4f35f352dae6aba6b59cd9aa9e9e852af) after #1397. Both merge directions, independent patch application and the actual merge matched tree `3b2a84b4cbd6cab8ee00172101f9c6ce4a79e864`. All 17 checks passed on the candidate, including a macOS rerun after the initial offline uninstall test reported Busy. The [main run](https://github.com/wjhuang88/talos/actions/runs/50096335530) was cancelled when main advanced.

The combined I389 and I390 build passed the controlled TLS test for both installation orders with the [plugin test downloads](https://github.com/wjhuang88/talos-plugins/actions/runs/50041993194). The host followed the expected redirects, verified the selected digest, reused the cached payload and restored the prior version offline. See the [download guide](../reference/LANGUAGE-DOWNLOAD.md). Keep first setup, published assets, production trust and real regional delivery under #1189.
