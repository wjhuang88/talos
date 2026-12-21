# I380 Download one language from an approved alternate

Status: Complete

Completion Commit: 3f65498286add0d4b50859c1edcde2fa65a74a46

[PLUGIN-002-N](../backlog/active/PLUGIN-002-N-language-mirror.md) / [#1189](https://github.com/wjhuang88/talos/issues/1189) lets an operator preview and install one language when only a regional copy is reachable. The [decision](../decisions/129-language-mirror.md) and assignment took effect in #1345.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-N one approved alternate HTTPS source for a single language download |
| Claimed At | 2026-12-15 |
| Source Issue | #1189 |
| Governance Claim PR | #1345 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1345](https://github.com/wjhuang88/talos/pull/1345) merged at [1fbfe4c1](https://github.com/wjhuang88/talos/commit/1fbfe4c176ea73a96ee09bb5e10f3c2d1f36f21d) after [technical review](https://github.com/wjhuang88/talos/pull/1345#issuecomment-7727304858) and a [maintainer decision](https://github.com/wjhuang88/talos/pull/1345#issuecomment-7727431722). [Implementation #1350](https://github.com/wjhuang88/talos/pull/1350) passed [security and API review](https://github.com/wjhuang88/talos/pull/1350#issuecomment-7732834260), [native CI](https://github.com/wjhuang88/talos/actions/runs/49526256662) and [five Kit jobs](https://github.com/wjhuang88/talos/actions/runs/49526256622). The [maintainer decision](https://github.com/wjhuang88/talos/pull/1350#issuecomment-7736317301) applied to `19c19982`. |
| Implementation PR | #1350 |
| Last Updated | 2026-12-15 |
| Handoff / Release Condition | Source binding, recovery and refusal verified. Production distribution and mainland trials remain with #1189. |

## Selection and dependencies

Inventory at `1942ae3f1569ad25cad91f6acb27bce1c84f6e8c` on 2026-12-15 retains I164 paused and I249 Planned and deferred. Keep I277, I302 and I318 in Review for visual, Windows and device acceptance. I324 remains blocked on its Git production decision. No separate Blocked header was found. Keep I334 on CLI and SDK parity, I340 on provider authorization in #1089, I359, I360 and I362 on Computer, I363 on Git, I364 on hosted MCP under #1330, I377 on lease release, I378 on tool counts under #1342 and I379 on Windows environment handling. I376 closed with #1344. The pending #1324, #1327 and #1328 address Kit and host qualification.

[I368](I368-language-download.md) already supplies a signed one-source path. This [change](../sop/CHANGE-CONTROL.md) adds a distinct approval for a pair of bases. Keep I368 closed. No production root, publisher, change to ordinary startup, automatic activation, plugin repository modification or release in this assignment. The [parent](../backlog/active/PLUGIN-002-official-bundle-delivery.md) retains regional service selection, three-carrier field evidence, installed-host release checks and migration.

## Execution and acceptance

1. Verify the effective claim. Read the [required context](../backlog/active/PLUGIN-002-N-language-mirror.md#required-reads). Capture the single-source preview and an unavailable first endpoint. Add failing controls for paired authorization and recovery after an interrupted transfer.
2. Extend `talos-plugin` for the reviewed pair and verified selection. Extend `talos-cli` for operator input, source diagnostics and bounded HTTPS requests. Prove both surfaces with [every acceptance row](../backlog/active/PLUGIN-002-N-language-mirror.md#acceptance). Use isolated stores, two test servers with separate request logs and both language orders. Count requests and bytes, compare receipts, trust, unrelated files and actual target digests. Cover cancellation during metadata and transfer, cache reuse, upgrade, rollback, withdrawal, conflicting sources, stale consent, parallel installers and old single-source clients. Confirm that requests contain no private paths, model credentials or project data.
3. Update [English](../../README.md) and [Chinese](../../README.zh-CN.md) instructions, the [language download guide](../reference/LANGUAGE-DOWNLOAD.md), [architecture](../reference/ARCHITECTURE.md), owners and indexes. Describe both the direct regional route and the ordered alternate, visible sources, limits, safe retry and offline recovery. Withdraw the option if authorization, origin reporting or recovery regresses. Preserve trust and installed bytes.

Run pinned formatting, locked plugin and CLI tests, reduced features, strict Clippy, [Windows MSVC checks](../sop/LOCAL-DEV.md), both governance checks and `./scripts/release_preflight.sh`. Require independent security and API review, applicable native CI, five platform Kit checks and file verification, and a separate maintainer decision. Record commands and results, hashes for both language inputs, reproducible failure controls and any residual before closing the assignment.

## Local verification on 2026-12-15

The assignment became effective in [#1345](https://github.com/wjhuang88/talos/pull/1345) at `1fbfe4c1`. The single-source control passed with the same signed files. The earlier parser rejected `--mirror`. The candidate accepted it in either flag order and kept the original one-source approval separate. The [library cases](../../crates/talos-plugin/src/signed/tests/mirror_tests.rs) interrupt each of the eleven request positions on a fresh install. They check replay of successful roles and the absent next root, refusal of stale approvals, competing installation, release conflicts, withdrawal, retained receipts and local reuse. A cache change after the final inspection originally caused an unapproved file request. Comparing against the reviewed cache state now stops both changes before reading a target. A second control reproduced a retained version conflict that prevented review of a withdrawal. The operator can now approve the verified trust change alone.

The [CLI cases](../../crates/talos-cli/src/bundle/transport/tests/mirror.rs) use two loopback TLS servers, separate temporary certificates and private stores. They check connection refusal, certificate rejection, gateway status, timeouts, cancellation, response framing, body limits, exact request paths and headers. A gateway reply with an unsupported transfer coding originally triggered a switch. Paired downloads now reject it and conflicting framing. An independent review found that a malformed internationalized alternate could pass the ASCII checks and reach the primary. The two-server regression reproduced the request. Both bases now pass the CLI URL parser before any DNS lookup. The invalid pair reaches neither server. No test authority or loopback override is available in a production build.

Use the [producer CI download](https://github.com/wjhuang88/talos-plugins/actions/runs/49477609321) after checking the 20-file manifest with SHA-256 `29935d417797143dcf8e5491e6fcc808b55594c5e7eaa79dc8eb3bca7056319d`. Set `TALOS_TEST_LANGUAGE_REPOSITORIES` to its extracted signed directory. Set `TALOS_TEST_RUST_ROOT_SHA256` and `TALOS_TEST_PYTHON_ROOT_SHA256` to the independently checked test pins for this run. Run `cargo test --locked -p talos-cli --bin talos both_orders_cold_warm_upgrade_and_offline_rollback -- --nocapture` before test metadata expires. The built-in disposable test repositories run without environment variables. Both orders, both site preferences, upgrades, local reuse and offline rollback passed with these TBND files.

| Language | Version | Bytes | SHA-256 |
|---|---|---:|---|
| Rust | 0.3.0 | 535922 | `c1c3d33fd89709ded2a67e18caf2bff66b175f92565afb18e58c6dac91e28210` |
| Rust | 0.3.1 | 535922 | `d3e8b39221c1fa188e564752acfcfd592a0594c10351e30aaaecd492dea39167` |
| Python | 0.3.0 | 430942 | `fb58f4a4f41b1cdb7b45379abe00cfcd1ad79979577e21f7a0a074a67d9ef645` |
| Python | 0.3.1 | 430942 | `434183dead130701d085b9e2975703b949248f762a2f1a7367828ec25e695cb8` |

The fixtures do not establish reachability in mainland China. Keep regional publication and three-carrier evidence with the parent.

## Acceptance on 2026-12-15

[Implementation #1350](https://github.com/wjhuang88/talos/pull/1350) merged at [3f654982](https://github.com/wjhuang88/talos/commit/3f65498286add0d4b50859c1edcde2fa65a74a46) on [45aec0e9](https://github.com/wjhuang88/talos/commit/45aec0e9373ff49c165e4bacbbc77c056fce643e). All 25 files in the comparison against current main matched the reviewed tree. Two additional owner labels in the older PR comparison were already present through [#1356](https://github.com/wjhuang88/talos/pull/1356). The [main CI](https://github.com/wjhuang88/talos/actions/runs/49549582554) passed.

The pinned `./scripts/release_preflight.sh` passed 6,120 tests, four SDK configurations and external SQLite checks on `0fc74360`. The subsequent synchronization affected nine documents. Both governance validators passed with two existing search warnings. The original Windows session timeout passed on rerun. The synchronized candidate passed all 12 native checks and five Kit jobs. [Downloaded artifacts](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7733558904) matched all five archives and ten members. The Linux x86_64 musl executable had SHA-256 `5cf465d7c71ef9b6b7e4724610aacc5607dc9b00e29ff9b3209695eb9e350c23`.

The [producer run](https://github.com/wjhuang88/talos-plugins/actions/runs/49505566794) matched its 20-file record with SHA-256 `f607e4f80111701147c8c26d1d9b327fd9dad16a6e310d751e7c8904c42d9c7f`. With this run's disposable roots and the four target digests above, the two-origin TLS case passed in both orders. Three offline runs of the plugin repository’s verification script passed. The Rust and Python runs checked five inputs each. The combined run checked nine, for 19 checks including repeated inputs. In 84 separate CLI calls, 32 attempts to substitute another root were rejected without changing the store. Repeat with new test material after expiry. [Published Kit verification](../backlog/active/PLUGIN-002-B-testkit-distribution.md), production sites, trust and mainland trials remain with #1189.
