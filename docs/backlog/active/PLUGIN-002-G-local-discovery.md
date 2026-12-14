# PLUGIN-002-G Local Bundle discovery and diagnostics

Status: Complete

Completion Commit: bd79e39e08c9915116fc7cc78b4519f791abf0a4

[Claim #1304](https://github.com/wjhuang88/talos/pull/1304) established [I369](../../iterations/I369-local-discovery.md) under [PLUGIN-002 / #1189](PLUGIN-002-official-bundle-delivery.md) at `c57800df44c417b64d29e3a5f6a501a794ca61ad`.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | PLUGIN-002-G shared read-only local discovery and diagnostics for managed inactive Bundles |
| Claimed At | 2026-12-13 |
| Source Issue | #1189 |
| Governance Claim PR | #1304 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested independent language downloads and first-run delivery under #1189. Require independent security and API review, exact-head checks and a separate maintainer decision. No activation or release. |
| Implementation PR | #1308 |
| Last Updated | 2026-12-14 |
| Handoff / Release Condition | Record the independent language inputs, verified local diagnostics across applications, SDK opt-in, and no-execution evidence. Leave first-use prompts, bootstrap and routing with their respective owners. |

## User outcome

After installing one or both language packages and restarting Talos, a user can tell which versions were found without passing `--plugin`. They can distinguish inactive selections from providers in use, see why a package is unavailable and preserve a decision to exclude a package even when its files are absent. The session stays usable offline. A missing or invalid plugin does not trigger a network request.

## Inputs and ownership

Read [ADR-120](../../decisions/120-local-bundle-discovery.md), [the delivery proposal](../../proposals/PLUGIN-002-official-delivery-contract.md), the [offline guide](../../reference/OFFLINE-BUNDLES.md), [I368](PLUGIN-002-F-language-download.md) and [the language guide](../../reference/LANGUAGE-DOWNLOAD.md). Use the same verifier for each entry point. The [independent producer](https://github.com/wjhuang88/talos-plugins/issues/4) owns guest source, tests, packaging and signing. Qualify freshly downloaded CI files separately from committed fixtures. Keep normal builds and tests independent of other checkouts and unreleased dependencies.

## Acceptance

- Exercise a clean private root, a single Rust or Python install, both orders, an upgrade, offline rollback and an offline restart. Show actual selected versions, IDs, carrier, source kind and reasons consistently in `talos bundle list`, TUI `/plugins`, live Desktop Settings and the opt-in runtime SDK. Intercept the slash command locally without sending a model message. Navigate to `live-settings-page` in `--live` mode. Check both locales, restart, cancellation, window closure and rejection of late results after a root or session switch. A fixture screenshot cannot establish that live mode read an installed package. Give the SDK a custom-root and a disabled path. Verify SDK defaults, print, inline and administrative behavior. No extra output in scripts or model requests.
- Preserve previous exclusions across restart. Test exclusions with and without retained files and after an explicit reinstall. Test absent, disabled, removed, incomplete, busy, corrupt, incompatible, withdrawn and expired states separately. Keep policy and verified bytes distinct. A broken package must leave the other one identifiable. For an invalid policy or partial inventory, report uncertainty and suppress positive decisions.
- Check identical and conflicting sources in opposite orders, including caller-provided built-ins and explicit directories. Verify the same ID from different sources remains visible as a conflict. Never select by enumeration order. Retain the current explicit provider contract and unrelated built-ins.
- Exercise changed selections, competing writers, timeouts, cancellation, entry and policy limits, single-file and aggregate read and decompression limits, symlinks and platform-specific aliases, malformed names and a project-local decoy store. Compare the store before and after, including lock files. Assert no payload or metadata traffic, guest instantiation, tool registration, helper process or filesystem mutation from inspection. Bound and redact diagnostics.
- Document the operator policy, recovery, public API and compatibility before shipping. Run the [iteration checks](../../iterations/I369-local-discovery.md#verification) and record local, native and independent review evidence separately.

## Boundaries and recovery

On regression disable the inspector. Retain explicit commands, user choices, signed history and installed files. No activation, production trust, release, first-run download, provider routing, actual deletion, permission change or source removal. The [parent](PLUGIN-002-official-bundle-delivery.md#official-installation-and-language-demand) retains H for first interactive language use and I for an approved non-language starter set. [LANG-004 / #616](LANG-004-language-provider-composition-migration-closure.md) owns actual simultaneous language dispatch. Keep the remaining stage 3 and release acceptance visible in #1189.

## Local verification on 2026-12-14

The candidate uses main `4dd31d295f30640f95c7f0184275ab814cbecedf` after [#1307](https://github.com/wjhuang88/talos/pull/1307). The [operator guide](../../reference/LOCAL-BUNDLES.md) describes the report, limits, uncertainty, policy and recovery. The [SDK contract](../../reference/RUNTIME-SDK-CONTRACT.md#local-bundle-discovery) documents the optional blocking call and the disabled path.

Use the [independent producer run](https://github.com/wjhuang88/talos-plugins/actions/runs/49103193130) from [plugin #39](https://github.com/wjhuang88/talos-plugins/pull/39). The [download check](https://github.com/wjhuang88/talos-plugins/pull/39#issuecomment-7671364688) binds the two disposable roots to this run. Keep those fingerprints out of product defaults. The upgrade inputs are test versions only.

| Portable file | Version | Bytes | SHA-256 |
|---|---|---:|---|
| Rust | 0.3.0 | 535922 | `c1c3d33fd89709ded2a67e18caf2bff66b175f92565afb18e58c6dac91e28210` |
| Python | 0.3.0 | 430942 | `fb58f4a4f41b1cdb7b45379abe00cfcd1ad79979577e21f7a0a074a67d9ef645` |
| Rust | 0.3.1 | 535922 | `d3e8b39221c1fa188e564752acfcfd592a0594c10351e30aaaecd492dea39167` |
| Python | 0.3.1 | 430942 | `434183dead130701d085b9e2975703b949248f762a2f1a7367828ec25e695cb8` |

Run `cargo test --locked -p talos-cli --bin talos bundle::transport::tests::both_orders_cold_warm_upgrade_and_offline_rollback -- --exact --nocapture` with `TALOS_TEST_LANGUAGE_REPOSITORIES` pointing to the extracted signed repositories and both `TALOS_TEST_RUST_ROOT_SHA256` and `TALOS_TEST_PYTHON_ROOT_SHA256` from that same producer run. Without these variables the test uses generated repositories with different language versions. Both orders passed for both sets. Inspection after cold install, upgrade and offline rollback preserved the store snapshot and added zero loopback requests. One interrupted process was rerun to completion.

- In a disposable home, run `talos bundle list` and start the real TUI with `--mock --no-init --no-context --tui`. After two starts, `/plugins` showed both 0.3.0 selections as verified and unloaded alongside 45 registered built-ins and the previous MCP section. The directory contents and modification times were unchanged. The diagnostics did not appear in the session files. Print, inline, session listing, help and version produced no unsolicited discovery output. With the explicit Rust directory from the same producer, both Rust rows showed a conflict. Only the explicit source was loaded. Python remained eligible.
- Open Settings in `talos-desktop-mock --live en-US` with the isolated default store. Both versions were visible after switching to Chinese. On Linux under Xvfb, another launch in Chinese and Refresh at 760 by 540 showed a verified but disabled Python and an absent Rust with removal intent. The view checks managed files only and reports session use as unknown. Unit tests reject late completion across replacement, close, timeout, host, root and session changes. Other native GUI environments have no manual visual receipt here.
- An external consumer using only `talos-runtime` read the same two verified 0.3.0 selections and detected a caller-supplied conflicting built-in. The tracked fixture ran in default, coding, local storage and explicit discovery configurations. Default SDK and standalone Kit dependency trees omitted signed discovery. Inspection only reaches static WASM validation. It has no guest constructor, registration, fetch or helper callback.
- The first Rust 1.99.0 locked validation passed 1,062 all-feature tests across CLI, conversation, runtime and plugin with `TALOS_LANGUAGE_BUNDLE_ROOT` set to the two extracted language directories. This includes the real guest permission test, which requires these inputs. Desktop passed 122 tests with `desktop-ui`. Strict Clippy on the affected targets, twelve standalone Kit tests and four release-set checks passed. MSVC test compilation passed with `cargo xwin check --locked --tests --target x86_64-pc-windows-msvc`. Desktop used the pinned GPUI source directory in `INCLUDE` for its resource manifest. Native CI and five Kit platform runs remain separate gates.

## Review follow-up

Independent review of the initial local candidate `d09daab90ad7d7e3f9b6460f989c445934e26e35` requested changes before submission. Session source checks ran after dropping the managed locks. The installer also used case folding for overlap detection, which could hide distinct source directories if reused for identity. Hold shared locks through source checks and recheck policy, selection, inventory and expiry afterwards. Preserve canonical directory case for identity. A regression changes policy or selection during host lookup and verifies the writer lock is unavailable. Another tests both lookup orders using the actual filesystem's case behavior.

An immutable signed version with different bytes now produces an invalid observation. An absent release remains withdrawn. Preserve the older status command's eligibility semantics. A TUI deadline reports a local timeout to the requesting session and root only. Require fresh checks and independent review of the corrected candidate.

The initial review left the claim open pending the corrected candidate, preflight, review and merge checks. [#1189](https://github.com/wjhuang88/talos/issues/1189) remains open.

## Session replacement follow-up

On 2026-12-14, a real Linux TUI replay changed the contents of a disposable explicit development directory between launches of `/new`. With both Rust followed by Python and Python followed by Rust, a failed preparation retained the original symbol provider. After successful replacement, symbol results changed but the existing WASM section of `/plugins` still named the first package. The same behavior occurred on main `4dd31d295f30640f95c7f0184275ab814cbecedf` and [#1308](https://github.com/wjhuang88/talos/pull/1308) at `88decc6aa9bd0706721d22c2312616f21d1b1610`. The new local source rows already followed the replacement.

Treat consistent reporting of explicit packages as an in-scope correction. Inspect the two sections together, including capability names, after a replacement with the same generation number. Do not reload plugins or use managed data in the conversation snapshot. The separate stale highlighter and the first-language selection remain with [#616](LANG-004-language-provider-composition-migration-closure.md). Require fresh candidate validation and review.

The bridge now captures both lists from the same published sender on each command. Keep a pending inspection when the replacement notification arrives after a request already using that sender. The regression first timed out during immediate delivery. Waiting for the route change exposed the stale `demo@1.0.0` alongside the new `read-only-demo` explicit row. The corrected test exercises immediate delivery in both directions and checks for missing session evidence. Five focused tests passed with a dedicated Cargo target. An earlier shared build directory had retained artifacts from the main comparison.

An additional regression reproduced the loss of the MCP and hook counts when session information was missing. The [conversation projection](../../reference/ARCHITECTURE.md#plugin-system) now preserves both counts and distinguishes unknown from a known empty list even after the route closes. A separate test compares the extension snapshot before and after three observations. The final local run passed 1,067 all-feature tests across CLI, conversation, plugin and runtime with the two #45 development inputs, strict all-target Clippy on the three revised crates and the locked CLI MSVC test compilation with all features. Keep the earlier reviews and CI for `88decc6a` as historical evidence only.

With Rust 1.99.0, a private home and the dedicated build directory, `./scripts/release_preflight.sh` passed including the external SDK and SQLite fixtures. The workspace reported 6,019 passes and zero failures. The existing isolated Git child fixture runs through its parent. Both project validators passed with two existing SEARCH-001 claim warnings. Confirm native CI, the five Kit targets and independent reviews on the new commit before seeking a merge decision.

Run `cargo test --locked -p talos-cli --bin talos tui_bridge::bundles::tests` for the offline regression. For the terminal check, use a clean home, a loopback model fixture and a disposable copy of one of the [producer CI development packages](https://github.com/wjhuang88/talos-plugins/actions/runs/49151625957) as the only `--plugin` input. Check `/plugins` before replacement, after a failed `/new` with the directory absent, and after restoring the other package at that path and successfully running `/new`. Repeat with the languages reversed. Both replays preserved MCP diagnostics, reported the retained package with incomplete directory evidence after failure, and matched the replacement package in both sections after success. None of the six commands issued a model request. Twelve separate symbol calls verified the active tool behavior. The renderer still highlighted the original language. See the [operator guide](../../reference/LOCAL-BUNDLES.md#diagnose-and-recover) for the limitation.

## Acceptance on 2026-12-14

[Implementation #1308](https://github.com/wjhuang88/talos/pull/1308) merged at `bd79e39e08c9915116fc7cc78b4519f791abf0a4`. The parents were main `4dd31d295f30640f95c7f0184275ab814cbecedf` and the reviewed candidate `d7aadbd97948bb712fc2bbe265c160455b9ba23d`. Both the merge preview and the final commit matched file tree `07280e308d185aad61c760d4c967093500b04add`. The [independent security and API reviews](https://github.com/wjhuang88/talos/pull/1308#issuecomment-7684386590) approved this revision. The [maintainer decision](https://github.com/wjhuang88/talos/pull/1308#issuecomment-7684824046) covered only this revision under the shared GitHub identity. Both local governance validators passed. The final ownership, branch and feedback checks found no conflicting claim or unresolved objection.

All twelve [host checks](https://github.com/wjhuang88/talos/actions/runs/49190487635) and five [Kit builds](https://github.com/wjhuang88/talos/actions/runs/49190487630) passed. The [main CI run](https://github.com/wjhuang88/talos/actions/runs/49193647409) passed. The [download verification](https://github.com/wjhuang88/talos/pull/1308#issuecomment-7684651575) matched each executable and its record. On Linux x86_64 the musl Kit passed nine producer inputs and twelve separate commands on four TBND files. The three example commands all rejected a changed module.

The [independent producer](https://github.com/wjhuang88/talos-plugins/issues/4#issuecomment-7684268419) at `d8b67a68eafc2ad91cd2af7e2a330ae377ccf100` supplied the same four digests listed above. With the host's entire `plugins/` directory absent, the six consumer checks passed. The explicit development directories exercised real WASM, per-language lifecycle, TUI rendering, four symbol tools and permission denial. The disposable signed repositories exercised loopback retrieval, discovery, upgrade and offline rollback with both orders. Separate offline checks covered twenty install or rollback operations, twenty-eight policy observations and three TUI restarts. No production roots were used.

The [five-session terminal comparison](https://github.com/wjhuang88/talos/issues/616#issuecomment-7684711925) confirmed that both diagnostic sections follow the loaded packages. Explicit language dispatch and the highlighter still need [#616](LANG-004-language-provider-composition-migration-closure.md). The [parent](PLUGIN-002-official-bundle-delivery.md#remaining-stage-3-ownership) retains first use, setup, policy writes, uninstall and managed execution. The [Kit handoff](PLUGIN-002-B-testkit-distribution.md) still requires a release.
