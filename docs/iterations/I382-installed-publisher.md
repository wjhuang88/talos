# I382 Inspect the publisher of an installed language

Status: Complete

Completion Commit: 093d2a077d152ce8e79b05a9b11413df23604cdd

[PLUGIN-002-O](../backlog/active/PLUGIN-002-O-installed-publisher.md) / [#1189](https://github.com/wjhuang88/talos/issues/1189) gives an operator a local answer to a specific question. Does this installed language match a release the host recognizes? Deliver an explicit `talos bundle status talos-language-rust --publisher` and its Python equivalent under [ADR-131](../decisions/131-installed-publisher.md). The assignment and decision took effect together on merge of [#1360](https://github.com/wjhuang88/talos/pull/1360) to main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-O read-only comparison of one installed language against the host distribution's publisher record |
| Claimed At | 2026-12-16 |
| Source Issue | #1189 |
| Governance Claim PR | #1360 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1360](https://github.com/wjhuang88/talos/pull/1360) merged at [be9cd5d1](https://github.com/wjhuang88/talos/commit/be9cd5d1ab918b6da8de20a64554f20b30becff3) after [independent review](https://github.com/wjhuang88/talos/pull/1360#issuecomment-7744274912) and a [maintainer decision](https://github.com/wjhuang88/talos/pull/1360#issuecomment-7755384205). [Implementation #1362](https://github.com/wjhuang88/talos/pull/1362) passed [security and API review](https://github.com/wjhuang88/talos/pull/1362#issuecomment-7756931757), [native CI](https://github.com/wjhuang88/talos/actions/runs/49700819509) and [five Kit jobs](https://github.com/wjhuang88/talos/actions/runs/49700819543). The [maintainer decision](https://github.com/wjhuang88/talos/pull/1362#issuecomment-7757521311) covered `3e5b7b33`. |
| Implementation PR | #1362 |
| Last Updated | 2026-12-16 |
| Handoff / Release Condition | Verify independent roots, exact package comparison, refusal on uncertainty and unchanged local state. Keep production entries and offers with #1189. |

## Selection and dependencies

Inventory on 2026-12-16 at `3f65498286add0d4b50859c1edcde2fa65a74a46` retains I164 paused and defers Planned I249. Keep I277, I302 and I318 in Review for visual, Windows and physical keyboard acceptance. I378 and I380 remain in Review pending their own records in #1351 and #1357. I324 remains blocked on the Git production decision. No separate Blocked header was found. Preserve I334 on CLI and SDK parity, I340 on provider authorization, I359, I360 and I362 on Computer, I363 on Git and I364 on hosted MCP. I377, I379 and I381 are complete.

This is a [new objective](../sop/CHANGE-CONTROL.md) after [I369](I369-local-discovery.md) and [I374](I374-managed-language-session.md). The signed store, language profile and bounded local inspection are on main. The [observed difference](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7741641656) and [rotation and withdrawal checks](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7743152275) use disposable publishers. No live trust entry or published Kit is needed to compare test inputs. Keep #1324, #1327 and #1328 on Kit and host qualification. #1358 and #1359 cover future prompts. Plugin [#68](https://github.com/wjhuang88/talos-plugins/pull/68) proposes producer custody. None owns the local comparison.

## Execution and verification

1. Verify the effective claim and read the [required context](../backlog/active/PLUGIN-002-O-installed-publisher.md#required-reads). Start from an isolated private store. Capture the current CLI behavior and write failing controls for the [acceptance rows](../backlog/active/PLUGIN-002-O-installed-publisher.md#acceptance).
2. Reuse the bounded, read-only language inspection in `talos-plugin`. Add the opt-in view in `talos-cli` before model setup. Run the built binary offline with real signed Rust and Python TBND files. Compare the empty shipping table against controlled test entries using the same verification path. Include same-name publishers, same module in two releases, a rotated root, untrusted history, expired metadata, withdrawal, partial inventory, cancellation and concurrent changes. Check store bytes and timestamps, stdout, exit codes and the absence of network and execution. Verify old command output and approval digests.
3. Update both [English](../../README.md) and [Chinese](../../README.zh-CN.md) instructions, [local management](../reference/LOCAL-BUNDLES.md), [offline installation](../reference/OFFLINE-BUNDLES.md), [architecture](../reference/ARCHITECTURE.md), owners and indexes. Explain how to verify an independent author and what local evidence cannot show. Withdraw the new view on regression. No storage migration.

Run pinned formatting, locked plugin and CLI tests, reduced features, strict Clippy, [Windows MSVC checks](../sop/LOCAL-DEV.md), both governance validators and `./scripts/release_preflight.sh`. Require applicable native CI, five-platform Kit checks and download verification, independent security and API review and a separate maintainer decision. Record host and test input digests, commands, results and residuals. The [parent](../backlog/active/PLUGIN-002-official-bundle-delivery.md) retains trusted host distribution, production roots, official offers, activation and release.

## Local verification on 2026-12-16

On Linux x86_64, build `talos-cli` with `cargo build --locked -p talos-cli` and the pinned Rust 1.99.0. The [baseline](https://github.com/wjhuang88/talos/commit/b4a8df25ffe21a5518ca3185192be9a6dbbcfdb9) returned exit 2 for `bundle status talos-language-rust --publisher`. The first reduced-feature test failed because the publisher module was absent. [The new tests](../../crates/talos-plugin/src/signed/tests/publisher_tests.rs) use disposable signers. They compare the same release under unrelated roots, a valid rotation, an upgrade, duplicate IDs and shared roots. They also interrupt a scan, exhaust read and expansion budgets and change files while shared locks are held.

Run the two binaries in a network-isolated environment with a fresh private store and read-only CI inputs from [plugin build 49550392319](https://github.com/wjhuang88/talos-plugins/actions/runs/49550392319) and [build 49690339755](https://github.com/wjhuang88/talos-plugins/actions/runs/49690339755). Authenticate the disposable fingerprints against each build log. Use `bundle verify`, then preview and approve `bundle install` for 0.3.0 and 0.3.1. Reverse the language order in the second store. Use the [publisher commands](../reference/LOCAL-BUNDLES.md#check-the-publisher-offline) after each step, during policy exclusions, after clearing them and after uninstall.

| Local debug executable | SHA-256 |
|---|---|
| Baseline | `308c5372a98ac9c77d068f46b06eb46d90da4224153f67bff0d94545436d7848` |
| Candidate | `8908a95e2e4e217559b77601feff9940a8265f7661e702707802ead1db4e55ee` |

| Language | Initial root in the first build | Initial root in the second build |
|---|---|---|
| Rust | `ceb83d1e4a6b5ac6f6a423f4239882b43a44e90cbff5304b524df5f83ce836a5` | `156ab49538df77acf13708e05ec78e2c0bd4f8fe9d11ac02865da15693c3644a` |
| Python | `79f301cfba2c710b950d9bfa42fe3bbf7e843317fa157dcde6aa0fcfe09e8ad1` | `d7a13d6315a2d79f060f5c1d1ae1034325f4dc4c6a8c6addc67329999796685a` |

| Language | TBND 0.3.0 SHA-256 | TBND 0.3.1 SHA-256 |
|---|---|---|
| Rust | `c1c3d33fd89709ded2a67e18caf2bff66b175f92565afb18e58c6dac91e28210` | `d3e8b39221c1fa188e564752acfcfd592a0594c10351e30aaaecd492dea39167` |
| Python | `fb58f4a4f41b1cdb7b45379abe00cfcd1ad79979577e21f7a0a074a67d9ef645` | `434183dead130701d085b9e2975703b949248f762a2f1a7367828ec25e695cb8` |

The 220 CLI calls included 78 comparisons against the baseline. The only normalized field was the ordinary status clock `as_of_utc`, which was checked separately. Session previews and approval digests agreed byte for byte. All 18 eligible inspections returned `no_record`. All 22 unavailable cases returned a nonzero exit and empty stdout, including lock contention, altered files, exclusions and missing selections. Reads preserved contents, modes and modification times. These temporary roots and debug binaries are test evidence only.

A second run used the CLI built by the workspace preflight with debug information and incremental compilation disabled. Its SHA-256 was `f497c403175225ae9d7ff6fcc13b1dfba7a7a1a34263f5a8c591fc045fc1c59e`. It reproduced the same 220 calls, 78 comparisons and unchanged stores.

- `cargo test --locked -p talos-plugin --no-default-features --features signed-bundles` passed 138 tests.
- `cargo test --locked -p talos-plugin -p talos-cli --all-features` passed 807 tests with `TALOS_LANGUAGE_BUNDLE_ROOT` pointing at the verified pair of development directories from the second plugin build. The first run without that input failed the real language fixture.
- Formatting, strict Clippy and `cargo xwin check --locked -p talos-plugin -p talos-cli --all-features --tests --target x86_64-pc-windows-msvc` passed. Native Windows execution remains a separate check.
- `./scripts/release_preflight.sh` passed with 6,127 top-level workspace tests, four runtime SDK configurations and the external SQLite check. The isolated Git child fixture is ignored at the top level and invoked by its passing parent. Claim validation reported two existing SEARCH warnings.

## Acceptance on 2026-12-16

[PR #1362](https://github.com/wjhuang88/talos/pull/1362) merged [3e5b7b33](https://github.com/wjhuang88/talos/commit/3e5b7b3346b6f98a5e742d859aaf42c8dcbc7bde) into `b4a8df25` as [093d2a07](https://github.com/wjhuang88/talos/commit/093d2a077d152ce8e79b05a9b11413df23604cdd). All 17 checks passed. The merge tree `0701c02c157a3e1c0c0c82ee74fb15f9920dfc34` matched the reviewed tree and the local replay.

[Download verification](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7757256954) matched five CI archives to their recorded SHA-256 values and checked the executable and JSON record for each platform against the source commit. The host accepted 15 valid record variants and rejected 60 invalid ones. The [plugin consumer](https://github.com/wjhuang88/talos-plugins/blob/d5324d6059c3e5b292647f2f4c2084cdf6c1e02e/scripts/check_testkit_release.py) agreed on all 15 Linux x86_64 cases. The Linux musl executable had SHA-256 `5cf465d7c71ef9b6b7e4724610aacc5607dc9b00e29ff9b3209695eb9e350c23`. Its JSON record had SHA-256 `f4f68d5ee8b7cb35289f01f69eb61ee88c169b5619abb22b0ad63823c8a8fab0`. The isolated run checked the 20 files from the second plugin build with 19 Kit inputs, including repeats across single and combined checks.

[Operator instructions](../reference/LOCAL-BUNDLES.md#check-the-publisher-offline) cover the empty table and independent comparison. The [parent](../backlog/active/PLUGIN-002-official-bundle-delivery.md#independent-publisher-intake) retains production records, distribution and installation offers. [Kit publication](../backlog/active/PLUGIN-002-B-testkit-distribution.md) remains open.
