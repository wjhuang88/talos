[OBS-003](../backlog/active/OBS-003-automation-traces.md) / [I449](I449-automation-traces.md) / [#1632](https://github.com/wjhuang88/talos/issues/1632) · Complete / Closed. Verified the standalone Rust recorder across retry, lost response and process recovery in [PR #1649](https://github.com/wjhuang88/talos/pull/1649) at `20c1d8b6e`. [Required reads](../backlog/active/OBS-003-automation-traces.md#required-reads).

[PROVIDER-010](../backlog/active/PROVIDER-010-streamed-tool-recovery.md) / [I448](I448-streamed-tool-recovery.md) / [#1641](https://github.com/wjhuang88/talos/issues/1641) · Complete / Closed. One bounded correction with preserved receipts and redacted SDK evidence in [PR #1646](https://github.com/wjhuang88/talos/pull/1646) at `58d7e2a92`. [Required reads](../backlog/active/PROVIDER-010-streamed-tool-recovery.md#required-reads).

[COMPUTER-010](../backlog/active/COMPUTER-010-visual.md) / [#1650](https://github.com/wjhuang88/talos/issues/1650) · [I450](I450-computer-visual.md) · Review / Claimed under #1651. #1652 merged. Installed client checks partial. [Required reads](../backlog/active/COMPUTER-010-visual.md#required-reads).

[I445](I445-unix-computer-actions.md#verified-merge) · [COMPUTER-009](../backlog/active/COMPUTER-009-unix-actions.md) / [#1629](https://github.com/wjhuang88/talos/issues/1629) · Complete / Closed. Linux and macOS semantic actions in [PR #1631](https://github.com/wjhuang88/talos/pull/1631) at `ed610f78e`.

[I436](I436-computer-actions.md) · [COMPUTER-008 A–D](../backlog/active/COMPUTER-008-task-observation.md#child-stories-for-i436) / [#1583](https://github.com/wjhuang88/talos/issues/1583) · Complete / Closed. [PR #1608](https://github.com/wjhuang88/talos/pull/1608) at `f70cf124e`. Windows x64 tasks verified in TUI and SDK chat.

[I440](I440-native-text-defaults.md) · [TOOL-035](../backlog/active/TOOL-035-native-text-defaults.md) · Complete / Closed. Windows PowerShell text defaults verified in [#1604](https://github.com/wjhuang88/talos/pull/1604) at `3ae628a9b`. Follow-up to [#1557](https://github.com/wjhuang88/talos/issues/1557). [Required reads](../backlog/active/TOOL-035-native-text-defaults.md#required-reads).

[I434](I434-powershell-native-pipeline.md) · [TOOL-034](../backlog/active/TOOL-034-powershell-native-pipeline.md) / [#1557](https://github.com/wjhuang88/talos/issues/1557) · Complete / Closed. Windows PowerShell native UTF-8 and shell status verified in [#1591](https://github.com/wjhuang88/talos/pull/1591) at `f3a87ddfe`. [Required reads](../backlog/active/TOOL-034-powershell-native-pipeline.md#required-reads).

[COMPUTER-007](../backlog/active/COMPUTER-007-task-package-target.md) / [I430](I430-computer-task-target.md#verified-merge) / [#1568](https://github.com/wjhuang88/talos/issues/1568) · Complete / Closed. [PR #1570](https://github.com/wjhuang88/talos/pull/1570) at `f358b48bb` added host-only static musl selection for Rust tasks. Verified both GNU architectures and the merged SDK. Default setup and TUI stay strict.

[I427](I427-computer-tasks.md#verified-merge) · [COMPUTER-006](../backlog/active/COMPUTER-006-task-access.md) / [#1546](https://github.com/wjhuang88/talos/issues/1546) · Complete / Closed via [#1561](https://github.com/wjhuang88/talos/pull/1561) at `472b986a0` under claim #1555. Task access in ordinary TUI chat and the Rust SDK. [Required reads](../backlog/active/COMPUTER-006-task-access.md#required-reads).

[I426](I426-single-turn-compaction.md) · [MEM-013](../backlog/active/MEM-013-single-turn-compaction.md) / [#1550](https://github.com/wjhuang88/talos/issues/1550) · Complete / Closed via [#1559](https://github.com/wjhuang88/talos/pull/1559) at `3173bdbc9` under #1553. Continue a single long tool turn after compaction. [Required reads](../backlog/active/MEM-013-single-turn-compaction.md#required-reads).

[PROMPT-002](../backlog/active/PROMPT-002-task-continuity.md) · [I422](I422-system-prompt.md) · [#1536](https://github.com/wjhuang88/talos/issues/1536) · Complete / Closed via [#1548](https://github.com/wjhuang88/talos/pull/1548) at `38e5f26b7` under claim #1537. The shared prompt follows tool visibility and notebook scope. Paired observations include missed facts and competing answers. [Required reads](../backlog/active/PROMPT-002-task-continuity.md#required-reads).

[I444](I444-command-output-retention.md) · [TOOL-036](../backlog/active/TOOL-036-command-output-retention.md) / [#1614](https://github.com/wjhuang88/talos/issues/1614) · Complete / Closed · [#1621](https://github.com/wjhuang88/talos/pull/1621) at [`1c99a66f5`](https://github.com/wjhuang88/talos/commit/1c99a66f57842a1473b78497a0f3524dd15e3cd0). Built-in tools and SDK wrappers retain unfinished reports for the turn.

[I443](I443-mcp-remote-recovery.md) · [MCP-004](../backlog/active/MCP-004-remote-transport-recovery.md) / [#1611](https://github.com/wjhuang88/talos/issues/1611) · Complete / Closed · [#1619](https://github.com/wjhuang88/talos/pull/1619) at [`987282f7f`](https://github.com/wjhuang88/talos/commit/987282f7f7c9d329b293294f90fe9e6001d4c200). Remote sessions recover before dispatch and the host can observe delivery.

[I442](I442-native-language-highlights.md) · [LANG-004-G](../backlog/active/LANG-004-G-native-language-highlights.md) / [#616](https://github.com/wjhuang88/talos/issues/616) · Complete / Closed for native highlights and migration checks via [#1617](https://github.com/wjhuang88/talos/pull/1617) at `5a628f34d` under claim #1612. [Required reads](../backlog/active/LANG-004-G-native-language-highlights.md#required-reads).

[I439](I439-language-distribution-footprint.md) · [LANG-004-F](../backlog/active/LANG-004-F-language-distribution-footprint.md) / [#616](https://github.com/wjhuang88/talos/issues/616) · Complete / Closed for language distribution and size comparisons via [#1603](https://github.com/wjhuang88/talos/pull/1603) at `314aa637a` under claim #1601. [Required reads](../backlog/active/LANG-004-F-language-distribution-footprint.md#required-reads).

[I438](I438-rust-python-native-options.md) · [LANG-004-E6](../backlog/active/LANG-004-E6-rust-python-native-options.md) / [#616](https://github.com/wjhuang88/talos/issues/616) · Complete / Closed for Rust and Python native options via [#1599](https://github.com/wjhuang88/talos/pull/1599) at `cbac0d832` under claim #1598. [Required reads](../backlog/active/LANG-004-E6-rust-python-native-options.md#required-reads).

[I437](I437-javascript-typescript-languages.md) · [LANG-004-E5](../backlog/active/LANG-004-E5-javascript-typescript-languages.md) / [#616](https://github.com/wjhuang88/talos/issues/616) · Complete / Closed for JavaScript and TypeScript via [#1595](https://github.com/wjhuang88/talos/pull/1595) at `ffed6cbf9` under claim #1594. [Required reads](../backlog/active/LANG-004-E5-javascript-typescript-languages.md#required-reads).

[I433](I433-data-markup-languages.md) · [LANG-004-E4](../backlog/active/LANG-004-E4-data-markup-languages.md) / [#616](https://github.com/wjhuang88/talos/issues/616) · Complete / Closed for JSON, TOML, SQL, HTML, CSS and Markdown via [#1586](https://github.com/wjhuang88/talos/pull/1586) at `aeed4ed77` under claim #1581. [Required reads](../backlog/active/LANG-004-E4-data-markup-languages.md#required-reads).

[I432](I432-rust-python-releases.md) · [LANG-004-E3](../backlog/active/LANG-004-E3-rust-python-releases.md) / [#616](https://github.com/wjhuang88/talos/issues/616) · Complete / Closed for Rust and Python installation and recovery via [#1579](https://github.com/wjhuang88/talos/pull/1579) at `863887a25` under claim #1578. [Required reads](../backlog/active/LANG-004-E3-rust-python-releases.md#required-reads).

[I431](I431-script-languages.md) · [LANG-004-E2](../backlog/active/LANG-004-E2-script-languages.md) / [#616](https://github.com/wjhuang88/talos/issues/616) · Complete / Closed for Bash, PowerShell, Lua, PHP and Ruby via [#1576](https://github.com/wjhuang88/talos/pull/1576) at `f24ebd2f1` under claim #1572. [Required reads](../backlog/active/LANG-004-E2-script-languages.md#required-reads).

[I429](I429-compiled-languages.md) · [LANG-004-E1](../backlog/active/LANG-004-E1-compiled-languages.md) / [#616](https://github.com/wjhuang88/talos/issues/616) · Complete / Closed for C, C++, Java, Kotlin, C#, Dart and Swift via [#1567](https://github.com/wjhuang88/talos/pull/1567) at `07a4fa3e5` under claim #1565. [Host checks and recovery](I429-compiled-languages.md#verified-merge). [Required reads](../backlog/active/LANG-004-E1-compiled-languages.md#required-reads).

[I425](I425-go.md) · [LANG-004-D](../backlog/active/LANG-004-D-go.md) / [#616](https://github.com/wjhuang88/talos/issues/616) · Complete / Closed for Go via [#1556](https://github.com/wjhuang88/talos/pull/1556) at `731b9f468` under claim #1549. [Host checks and recovery](I425-go.md#verified-merge). [Required reads](../backlog/active/LANG-004-D-go.md#required-reads).

[I421](I421-notebook.md) · [MEM-012](../backlog/active/MEM-012-evolving-memory-experience.md) / [#475](https://github.com/wjhuang88/talos/issues/475) · Complete / Closed via [#1531](https://github.com/wjhuang88/talos/pull/1531) at `6310b9a3c` under claim #1525. [Pages](../backlog/active/MEM-012-B-pages.md) and [hosts](../backlog/active/MEM-012-C-hosts.md) implement the [ADR-161](../decisions/161-model-managed-notebook.md) transition with MEM-010 and MEM-011. The opt-in notebook supports a host-supplied SDK store. Release requires 0.13 or later. [Required reads](../backlog/active/MEM-012-evolving-memory-experience.md#required-reads).

[I420](I420-browser-session.md) / [WEB-007-G](../backlog/active/WEB-007-G-browser-session.md) · #452. **Complete** in [#1526](https://github.com/wjhuang88/talos/pull/1526) at `51195ea10`. [Installed Browser checks](I420-browser-session.md#verified-merge) passed on Linux x86_64 GNU and musl.

[I419](I419-command-utf8.md) / [TOOL-032](../backlog/active/TOOL-032-windows-powershell-output.md) / [TOOL-033](../backlog/active/TOOL-033-utf8-capture-boundaries.md) · #1516 and #1517. **Complete** in [#1522](https://github.com/wjhuang88/talos/pull/1522) at `af1c393f6`. Verified redirected Windows text and retained UTF-8 byte ranges.

[I418](I418-computer-gnu-musl.md) / [COMPUTER-005](../backlog/active/COMPUTER-005-gnu-musl-helper.md) / [#1512](https://github.com/wjhuang88/talos/issues/1512) · Explicit static musl helper selection by Linux GNU embedding hosts. **Complete** in [#1515](https://github.com/wjhuang88/talos/pull/1515) at `79d2f0c41`. Default selection stays strict. [Required reads](../backlog/active/COMPUTER-005-gnu-musl-helper.md#required-reads).

[I415](I415-computer-musl.md) / [COMPUTER-004](../backlog/active/COMPUTER-004-musl-download.md) / [#1496](https://github.com/wjhuang88/talos/issues/1496) is **Complete** in [#1498](https://github.com/wjhuang88/talos/pull/1498) at [`e3a2384b`](https://github.com/wjhuang88/talos/commit/e3a2384b7cf68796823d6f4ef83690efbea39b3d). [Selection](I415-computer-musl.md#selection-on-2026-12-24) and Linux musl verification.

[I413](I413-computer-platforms.md) / [COMPUTER-003](../backlog/active/COMPUTER-003-platform-host.md) / [#1492](https://github.com/wjhuang88/talos/issues/1492) is **Complete** in [#1494](https://github.com/wjhuang88/talos/pull/1494) at [`83d4262f`](https://github.com/wjhuang88/talos/commit/83d4262f34b5f5420d242d95e79df95a6f90d1c6). The [selection record](I413-computer-platforms.md#selection-on-2026-12-24) keeps other assignments unchanged.

[I412](I412-tui-computer.md) / [COMPUTER-002](../backlog/active/COMPUTER-002-tui-session.md) / [#1486](https://github.com/wjhuang88/talos/issues/1486) is **Complete** for Linux x86_64 GNU in [#1490](https://github.com/wjhuang88/talos/pull/1490) at [`78570d5a`](https://github.com/wjhuang88/talos/commit/78570d5ab2eaf43a8aa6bd1b89d310fd1cdae35e). The [selection record](I412-tui-computer.md#selection-on-2026-12-23) keeps other assignments unchanged.

[I411](I411-computer-session.md) / [COMPUTER-001-H](../backlog/active/COMPUTER-001-H-managed-session.md) / #1192 is **Complete** in [#1483](https://github.com/wjhuang88/talos/pull/1483) at `0d67b7ae` for supervised Linux sessions and recovery. [Plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10) retains release and additional device checks.

[I410](I410-inline-attachment-markers.md) / [TUI-063](../backlog/active/TUI-063-inline-attachment-markers.md) / [#1277](https://github.com/wjhuang88/talos/issues/1277) is **Complete** at [`2a11183f`](https://github.com/wjhuang88/talos/commit/2a11183fa318713ff6ca6fc4070b706466d29750) ([#1482](https://github.com/wjhuang88/talos/pull/1482)). [Acceptance](I410-inline-attachment-markers.md#acceptance-on-2026-12-23) covers inline editing, ordered image delivery and reopened history.

[I408](I408-reopen-parallel-tools.md) / [SESSION-012](../backlog/active/SESSION-012-reopen-parallel-tools.md) / #1463 is **Complete** at [`2b3e3724`](https://github.com/wjhuang88/talos/commit/2b3e37245361d02818120a70f8d81fbd94fe1cd3) ([#1468](https://github.com/wjhuang88/talos/pull/1468)). [Acceptance](I408-reopen-parallel-tools.md#acceptance-on-2026-12-22) covers both readers and CLI resume.

[SEARCH-001-M2-A](../backlog/active/SEARCH-001-M2-A-offline-contract.md) / [I414](I414-search-offline-contract.md) completed offline Search contract verification under [#1392](https://github.com/wjhuang88/talos/issues/1392). Implemented in [#1499](https://github.com/wjhuang88/talos/pull/1499). No live delegation.

[SEARCH-001-M2-B](../backlog/active/SEARCH-001-M2-B-offline-wasm.md) / [I416](I416-search-offline-wasm.md) completed offline WASM isolation evaluation under [#1392](https://github.com/wjhuang88/talos/issues/1392) in [#1503](https://github.com/wjhuang88/talos/pull/1503). NO-GO for live delegation; M2 remains open.

[SEARCH-001-M2-C](../backlog/active/SEARCH-001-M2-C-offline-observation.md) / [I417](I417-search-offline-observation.md) is Cancelled / Closed by scope reduction under [#1392](https://github.com/wjhuang88/talos/issues/1392). Independent observation remains inconclusive. Live delegation remains NO-GO.

[SEARCH-001-M2-H](../backlog/active/SEARCH-001-M2-H-wasm-bridge.md) / [I446](I446-search-wasm-bridge.md) is Complete / Closed for the offline WASM bridge in [#1642](https://github.com/wjhuang88/talos/pull/1642). M2 remains open. Live delegation stays NO-GO.

[SEARCH-001-M2-I](../backlog/active/SEARCH-001-M2-I-offline-matrix.md) / [I451](I451-search-matrix.md) is Active / Claimed on merge of [#1662](https://github.com/wjhuang88/talos/pull/1662) for offline conformance only. Live delegation stays NO-GO.

[SEARCH-001-M2-G](../backlog/active/SEARCH-001-M2-G-parser-adapter.md) / [I441](I441-search-parser-adapter.md) is Complete / Closed for offline parser conformance in [#1625](https://github.com/wjhuang88/talos/pull/1625). M2 remains open. Live delegation stays NO-GO.

[SEARCH-001-M2-F](../backlog/active/SEARCH-001-M2-F-host-parity.md) / [I435](I435-search-host-parity.md) is Complete / Closed for offline host checks in [#1588](https://github.com/wjhuang88/talos/pull/1588). M2 remains open. Live delegation stays NO-GO.

[SEARCH-001-M2-E](../backlog/active/SEARCH-001-M2-E-proxy-budget.md) / [I428](I428-search-proxy-budget.md) is Complete / Closed for offline proxy budget parity in [#1573](https://github.com/wjhuang88/talos/pull/1573). M2 remains open. Live delegation stays NO-GO.

[SEARCH-001-M2-D](../backlog/active/SEARCH-001-M2-D-offline-dispatch.md) / [I423](I423-search-offline-dispatch.md) is Complete / Closed for offline dispatch in [#1545](https://github.com/wjhuang88/talos/pull/1545). M2 and #1392 stay open. Live delegation stays NO-GO.

[SEARCH-001-M1](../backlog/active/SEARCH-001-M1-search-plugin-design.md) / [I405](I405-search-plugin-design.md) completed the [offline proposal](https://github.com/wjhuang88/talos/pull/1475) at [a1ddb0e4](https://github.com/wjhuang88/talos/commit/a1ddb0e4b35adb9b92edf5702cf2ab325ae88d9d). [#1392](https://github.com/wjhuang88/talos/issues/1392) remains open. No live delegation.

[I402](I402-chat-tool-identity.md) / [PROVIDER-009](../backlog/active/PROVIDER-009-openai-sse-tool-call-identity.md) / #1427 is **Complete** at [`4bb0c800`](https://github.com/wjhuang88/talos/commit/4bb0c800e15eac5643222c4503324d734ee3b929) ([#1440](https://github.com/wjhuang88/talos/pull/1440)). [Acceptance](I402-chat-tool-identity.md#acceptance-on-2026-12-21) covers tool identity and completed results after a failed continuation.

[I390](I390-rmcp-upgrade.md) completed in [#1397](https://github.com/wjhuang88/talos/pull/1397) at `bae81dce` under claim #1395. The workspace and both external fixtures use rmcp 3.15.0.

[I391](I391-confirm-http-redirect.md) / [TOOL-031](../backlog/active/TOOL-031-redirect-confirmation.md) / #1389 is **Complete** in [#1404](https://github.com/wjhuang88/talos/pull/1404) at [`79dbe4e6`](https://github.com/wjhuang88/talos/commit/79dbe4e6ebc1bdd1d5d2f9dde4a73a7f5934f31e). Each ordinary tool HTTP 302 requires a fresh user decision. Official package downloads keep their own policy. [ADR-139](../decisions/139-tool-redirect-confirmation.md).

[I386](I386-repeated-tool-calls.md) / [AGENT-006](../backlog/active/AGENT-006-repeated-tool-calls.md) / #1375 completed in #1377 (`50d8a79c`). Pause before the twenty-first identical consecutive call.

[I388](I388-native-offline.md) / [PLUGIN-002-Q](../backlog/active/PLUGIN-002-Q-native-offline.md) under #1189 completed in [#1388](https://github.com/wjhuang88/talos/pull/1388) at `7b5bf2e8` after the merge of [#1387](https://github.com/wjhuang88/talos/pull/1387). The host selects, verifies and stores a native archive offline without launching it. See the [inventory](I388-native-offline.md#inventory-and-dependencies) and [ADR-137](../decisions/137-native-offline.md).

[I387](I387-native-tbnd-inspection.md) / [PLUGIN-002-P](../backlog/active/PLUGIN-002-P-native-tbnd-inspection.md) completed in [#1384](https://github.com/wjhuang88/talos/pull/1384) at `8a523ac3` under claim #1382 for #1189. Inspect a native helper and its resources in Talos and the standalone Kit.

[I389](I389-github-releases.md) / [PLUGIN-002-R](../backlog/active/PLUGIN-002-R-github-releases.md) completed in [#1396](https://github.com/wjhuang88/talos/pull/1396) at `807396b4` under claim #1391 for GitHub Release transport under #1189. See the [inventory](I389-github-releases.md#inventory-and-dependencies).

[I385](I385-language-request.md) / [PLUGIN-002-H](../backlog/active/PLUGIN-002-H-interactive-language-demand.md) / #1189 completed in [#1372](https://github.com/wjhuang88/talos/pull/1372) at `aeed7cd5` under claim #1369. The private panel inspects one TUI language route and separates online review from inactive installation.

[PLUGIN-002-AE](../backlog/active/PLUGIN-002-AE-direct-releases.md) / [I406](I406-direct-releases.md) under #1189 is **Complete** in [#1451](https://github.com/wjhuang88/talos/pull/1451) at [`56b45f39`](https://github.com/wjhuang88/talos/commit/56b45f39cbb36f14336d3860eb6c740c4685838a). Direct GitHub Release language installation and producer transfer closed claim [#1448](https://github.com/wjhuang88/talos/pull/1448). [Required reads](../backlog/active/PLUGIN-002-AE-direct-releases.md#required-reads).

[PLUGIN-003](../backlog/active/PLUGIN-003-publisher-trust.md) / [#1447](https://github.com/wjhuang88/talos/issues/1447) is Deferred / Unclaimed. [PLUGIN-002-AD](../backlog/active/PLUGIN-002-AD-signed-store-locks.md) / [I404](I404-signed-store-locks.md) is paused. Claim #1444 is released with [#1445](https://github.com/wjhuang88/talos/pull/1445) retained as a draft. [Additional channels](https://github.com/wjhuang88/talos-plugins/issues/81) remain deferred.

[PLUGIN-002-AC](../backlog/active/PLUGIN-002-AC-released-language-check.md) / [I403](I403-released-language-check.md) is **Complete** under #1189 in [#1443](https://github.com/wjhuang88/talos/pull/1443) at [321c7f78](https://github.com/wjhuang88/talos/commit/321c7f78d88a162d47eea3e2b06039ec830afc2b). The offline host check verified both public previews without guest sources. I406 subsequently verified replacement and restoration using the ordinary builds and retired the duplicate producer.

[PLUGIN-002-AB](../backlog/active/PLUGIN-002-AB-preview-publisher-review.md) / [I401](../iterations/I401-preview-publisher-review.md) is **Complete** under #1189 in [#1437](https://github.com/wjhuang88/talos/pull/1437) at [a4846cde](https://github.com/wjhuang88/talos/commit/a4846cdefc5c868303d6ef8d26e0b049cd864cd7). The two offline preview grants leave installed trust empty. The grants remain separate from I406 direct installation.

[PLUGIN-002-AA](../backlog/active/PLUGIN-002-AA-portable-history.md) / [I400](I400-portable-history.md) is **Complete** under #1189 in [#1433](https://github.com/wjhuang88/talos/pull/1433) at [`cee0b435`](https://github.com/wjhuang88/talos/commit/cee0b435ea7a59019a6cf891eca54f8017e19bd3). Talos refuses a new portable version beyond the 64-directory uninstall limit.

[PLUGIN-002-Z](../backlog/active/PLUGIN-002-Z-wasm-cancellation.md) / [I399](I399-wasm-cancellation.md) is **Complete** under #1189 in [#1431](https://github.com/wjhuang88/talos/pull/1431) at [`336ff24c`](https://github.com/wjhuang88/talos/commit/336ff24ce0bef5598b92e6215f4032054a12f2ca). The Kit can cancel one WASM language probe.

[PLUGIN-002-Y](../backlog/active/PLUGIN-002-Y-tui-snapshots.md) / [I398](I398-tui-snapshots.md) is **Complete** under #1189 in [#1425](https://github.com/wjhuang88/talos/pull/1425) at [`413149d4`](https://github.com/wjhuang88/talos/commit/413149d4f4c2dbaf3c3372256131c9ddf0b0473f). The TUI verifies the reviewed GitHub tag separately from the language package version. Publisher enrollment is deferred to #1447.

[PLUGIN-002-X](../backlog/active/PLUGIN-002-X-helper-protocol.md) / [I397](I397-helper-protocol.md) is **Complete** under #1189 in [#1422](https://github.com/wjhuang88/talos/pull/1422) at [`4b02f1c3`](https://github.com/wjhuang88/talos/commit/4b02f1c30ac539d966f4655cb0101b28300cb747). Talos and the Kit check recorded helper exchanges offline. Live transport and recovery remain open.

[PLUGIN-002-W](../backlog/active/PLUGIN-002-W-snapshot-download.md) / [I396](I396-snapshot-download.md) is **Complete** under #1189 in [#1420](https://github.com/wjhuang88/talos/pull/1420) at [`4862e234`](https://github.com/wjhuang88/talos/commit/4862e234e67c4d01938b4e3e43d5fabf6cf12089). A CLI download can select an exact GitHub snapshot and language version separately.

[PLUGIN-002-V](../backlog/active/PLUGIN-002-V-refresh.md) / [I395](I395-bundle-refresh.md) is **Complete** under #1189 in [#1418](https://github.com/wjhuang88/talos/pull/1418) at [`46ee39e0`](https://github.com/wjhuang88/talos/commit/46ee39e05bfc83667637bc5384504c5f4148a9ca). The CLI can apply a signed renewal or withdrawal for one installed language.

[I394](I394-desktop-languages.md) / [PLUGIN-002-U](../backlog/active/PLUGIN-002-U-desktop-languages.md) is **Complete** under #1189 in [#1409](https://github.com/wjhuang88/talos/pull/1409) at [`98a4322b`](https://github.com/wjhuang88/talos/commit/98a4322b9f1365ab241d16b24b508369a9e83abd). [Acceptance](I394-desktop-languages.md#acceptance-on-2026-12-18).

[I393](I393-sdk-languages.md) / [PLUGIN-002-T](../backlog/active/PLUGIN-002-T-sdk-languages.md) is **Complete** under #1189 in [#1406](https://github.com/wjhuang88/talos/pull/1406) at [`ebd0f6bb`](https://github.com/wjhuang88/talos/commit/ebd0f6bbdb9b8871ab26652dbafaf5e02cba7bcc) for one explicitly approved runtime. [Verification](I393-sdk-languages.md#acceptance-on-2026-12-18).

[I392](I392-saved-languages.md) / [PLUGIN-002-S](../backlog/active/PLUGIN-002-S-saved-languages.md) completed in [#1402](https://github.com/wjhuang88/talos/pull/1402) at `08d64ff0` under claim #1400 for saved language use under #1189. See [inventory and dependencies](I392-saved-languages.md#inventory-and-dependencies).

[I383](I383-tool-output-continuation.md) / [TOOL-028](../backlog/active/TOOL-028-tool-output-continuation.md) / #1338 completed in #1373 (`93b45517`). Follow large file reads and inspect retained command diagnostics within the current turn.

[I382](I382-installed-publisher.md) / [PLUGIN-002-O](../backlog/active/PLUGIN-002-O-installed-publisher.md) / #1189 covers an offline publisher check for one installed language. Completed in [#1362](https://github.com/wjhuang88/talos/pull/1362) at `093d2a07` under claim #1360. The host table is empty.

[I381](I381-tool-failure-feedback.md) / [AGENT-005](../backlog/active/AGENT-005-deterministic-tool-failures.md) / #1346 completed in [#1352](https://github.com/wjhuang88/talos/pull/1352) at `121567a2`. The threshold result explains the failure and the model can recover in the same turn.

[I380](I380-language-mirror.md) / [PLUGIN-002-N](../backlog/active/PLUGIN-002-N-language-mirror.md) / #1189 covers one approved alternate source for an explicit language download. Completed with [implementation #1350](https://github.com/wjhuang88/talos/pull/1350) at `3f654982` under claim [#1345](https://github.com/wjhuang88/talos/pull/1345) and [ADR-129](../decisions/129-language-mirror.md).

[I384](I384-windows-console-visibility.md) / [TOOL-030](../backlog/active/TOOL-030-windows-console-visibility.md) / #1363 is Complete via #1368. Local Windows verification passed.

[I379](I379-windows-child-environment.md) / [TOOL-029](../backlog/active/TOOL-029-windows-child-environment.md) / #1341 completed in [#1347](https://github.com/wjhuang88/talos/pull/1347) at `c74e4094`. Windows launches skip private inherited entries and preserve drive directories.

[I378](I378-turn-tool-count.md) / [AGENT-004](../backlog/active/AGENT-004-turn-tool-count.md) / #1336 is Complete in #1342 (`3e0e06f5`). Verified long turns, interruption and repeated calls.

[I364 hosted MCP contracts](I364-search-mcp-contracts.md) — SEARCH-001-D2-T5 / #1287 under #848. Complete / Closed upon closeout merge (#1293). Offline only.

[I357 managed desktop host](I357-computer-host.md) — COMPUTER-001-C complete; implementation merged in #1218.

[I356 desktop executor contract](I356-computer-contract.md) — COMPUTER-001-B complete; implementation merged in #1214.

[I355: Desktop backend feasibility](I355-computer-feasibility.md) — COMPUTER-001-A / #1192, Complete (#1211).

[I352: Supervised stdio MCP cleanup on macOS](I352-supervised-stdio-mcp.md) — MCP-002 / #1033, Complete / Closed upon publication. [Implementation #1198](https://github.com/wjhuang88/talos/pull/1198), Completion Commit `fe9bd8871038b20b01ac7af4b48441559c1c7aca`, CI 47767611109 12/12.

[I351: Host-selected turn steering](I351-turn-scoped-steering.md) — I351 / #1170 — Complete / Closed upon owner-first closeout publication; #1175 merged, Completion Commit `025669f3c3453d81c7b390348d61b2ad4ea15773`, CI #5176 12/12. Remaining #614 SDK migration stays Refinement / Unclaimed.

[I350: External native-program trust boundary research](I350-external-native-program-trust.md) — HOST-TRUST-001 / #1154, Complete / Closed upon owner-first closeout publication; #1157 effective. Documentary research only, no operative policy or runtime change. #1162 merged; Completion Commit `aeb65a55d338649edb2e851e61c55ea94a03ffba`; CI #5187 and independent documentary APPROVE; #919 Open, A retained, B1/runtime NOT APPROVED.

[I349: Embedded Runtime Auto review](I349-embedded-runtime-auto-review.md) — #623, Complete / Closed; implementation #1142, Completion Commit `4096be765c85bf535af95d72e76b4fbc6f661932`, published SDK 0.11.5 verified.

[I348: Continuous CI quality](I348-continuous-ci-quality.md) — Complete.

[I347: Reproducibility qualification](I347-test-reproducibility-qualification.md) — Complete.

[I346: Prioritized test remediation](I346-prioritized-test-remediation.md) — Complete.

[I345: Shared deterministic test infrastructure](I345-shared-test-infrastructure.md) — Complete.

[I344: Deterministic test contracts](I344-deterministic-test-contracts.md) — Complete.

[I343: Repository-wide test oracle audit](I343-repository-wide-oracle-audit.md) — Complete.

[I342: CI failure census](I342-ci-failure-census.md) — Complete.

## SEARCH-001-D2-T4 / I339 / #1039 — bounded MCP execution

[I339](I339-search-mcp-bounded-execution.md) / [Owner](../backlog/active/SEARCH-001-D2-T4-mcp-bounded-execution.md) / [#1039](https://github.com/wjhuang88/talos/issues/1039): **Complete / Closed**. #1040 activated the claim. #1059 and #1275 delivered bounded execution at `58c26fd9024629b9fc8f4e750be638ab9c57b588`. No supplier admission or default routing change.

## I337 / SEARCH-001-D2-T3 — Complete / Closed

[I337](I337-search-mcp-offline-observation.md) / [Owner](../backlog/active/SEARCH-001-D2-T3-mcp-offline-observation.md) / [#1015](https://github.com/wjhuang88/talos/issues/1015): Complete / Closed upon owner-first publication; [source #1018](https://github.com/wjhuang88/talos/pull/1018), completion commit `9eddf0c5703d77f89bd754c5bf22c5b26bc84a6f`, CI 8/8 and independent review recommends approval. All other iterations retain their independent dispositions. #848/#624 remain open; no runtime/Auto admission.

## I335 / SEARCH-001-D3-T5 — Complete / Closed (explicit opt-in only)

[Iteration](I335-search-bing-dual-runtime.md) / [owner](../backlog/active/SEARCH-001-D3-T5-bing-dual-runtime.md) / [#1001](https://github.com/wjhuang88/talos/issues/1001): **Complete / Closed**; claim #1002 effective before source #1003; Completion Commit `bab2bdf31fc8200758397d38077dab57b9dd1aa4`; [#1011](https://github.com/wjhuang88/talos/pull/1011) merged `87404cc5dfd91369ab40110714ef2f20a8acaf23`; #1001 Closed. Gate-0/#1000 and #957 live/default remain blocked; default Auto unchanged.

## I333 / SEARCH-001-D3-T4 — Complete / Closed on owner-first closeout (offline-only)

[Iteration](I333-search-bing-prepared-dual-host-integration.md) / [canonical owner](../backlog/active/SEARCH-001-D3-T4-bing-prepared-dual-host-integration.md) / [Issue #991](https://github.com/wjhuang88/talos/issues/991): effective claim #992; [source PR #994](https://github.com/wjhuang88/talos/pull/994) merged **Completion Commit `c3b75e1e118dff37f29d7f028c99ac2336ba7b59`**; exact-head [CI #4483](https://github.com/wjhuang88/talos/actions/runs/44868769900) attempt 4 **8/8 SUCCESS**, [independent Agent APPROVE](https://github.com/wjhuang88/talos/pull/994#issuecomment-7075229507) and CAS. Private WWW-first/CN dual-host prepared plan + nine synthetic tests Complete/Closed upon owner-first closeout. No real/live WWW Bing calls, permissions, provider admission, vendor-use rights or China availability verification. #957 T3b BLOCKED/Unclaimed; #937/#624 Open and historical #644 ZERO-ADMISSION unchanged.

## I331 / SEARCH-001-D2 — Complete / Closed (source-only evidence; external admission blocked)

[I331](I331-search-keyless-mcp-rights-evidence.md) / [SEARCH-001-D2](../backlog/active/SEARCH-001-D2-keyless-mcp-admission.md) / [Issue #848](https://github.com/wjhuang88/talos/issues/848): documentary-only claim [#980](https://github.com/wjhuang88/talos/pull/980) effective `e290e8882e5a8be23e90f962f444d71861c6eca6`; accepted source [#981](https://github.com/wjhuang88/talos/pull/981) **Completion Commit `74caf947521bca51f7e3ff0a71509da78a237365`**, exact-head [CI #4400](https://github.com/wjhuang88/talos/actions/runs/44268853702) SUCCESS and independent [APPROVE](https://github.com/wjhuang88/talos/pull/981#issuecomment-6973577247). I331 source-only research is **Complete / Closed upon owner-first closeout merge**; Exa/Parallel **BLOCKED / NOT ADMITTED**. Supplier questions only; no vendor outreach, live MCP, rights license, Network/Auto or product admission. **#848 and parent #624 remain Open** for rights/MCP/real-region residuals; #644 ZERO-ADMISSION unchanged. I330 separately belongs to ARCH-035 E2 / #897.

## I329 / SEARCH-001-D3-T3 — proposed offline Bing non-CN→CN fallback contract

[I329](I329-search-bing-dual-host-offline.md) / [owner](../backlog/active/SEARCH-001-D3-T3-bing-dual-host-zero-key-route.md) / [#957](https://github.com/wjhuang88/talos/issues/957): governance-only proposed **Active / Claimed** test-only candidate, ineffective until its claim PR merges. One Bing family; non-CN `www.bing.com` preferred over existing `cn.bing.com` only if unavailable and permitted. **No** production route, newly admitted host, live Bing query, rights/region acceptance, default priority change or new independent provider.

## I323 Azure — Complete / Closed

## I327 / SEARCH-001-D3-T2 — Complete / Closed upon owner-first closeout

[I327](I327-search-bing-sponsored-ancestor-rejection.md) / [owner](../backlog/active/SEARCH-001-D3-T2-bing-sponsored-ancestor-rejection.md) / [#947](https://github.com/wjhuang88/talos/issues/947): **Complete / Closed upon owner-first closeout merge**. Governance #948 merged `5704bb66aca22919347705a5bff40a84d641c3c9`; implementation [#949](https://github.com/wjhuang88/talos/pull/949) Completion Commit `5b2fa4358b83698ca4c0e517ce24a6dbba021d99`. Exact-head [CI43465355386](https://github.com/wjhuang88/talos/actions/runs/43465355386) attempt 2 all eight successful and independent source review/CAS. Explicit synthetic `b_ad` ancestor correction only. #947 closes after closeout; #937/#624 stay Open, no new Bing admission.

## I326 / SEARCH-001-D3-T1 — Complete / Closed upon owner-first closeout

[I326](I326-search-bing-synthetic-negative-conformance.md) / [owner](../backlog/active/SEARCH-001-D3-T1-bing-synthetic-negative-conformance.md) / [#941](https://github.com/wjhuang88/talos/issues/941): **Complete / Closed upon owner-first closeout publication**; governance #943 merged `2f43e7d7`, synthetic-only implementation [#944](https://github.com/wjhuang88/talos/pull/944) merged Completion Commit `9cbc615cebb119ead9706a4d00159d7151639606`. Exact-head CI43428872719 8/8 and independent no-blocker review/CAS. No production search logic, endpoint, permission, new provider or China evidence. #941 to close after owner-first docs merge; D3/#937 and Epic/#624 remain Open.


[I323](I323-provider008c-azure-openai.md) / #914 is Complete / Closed via #978 (d1e07b59), CI4411 8/8.
All four child implementations are merged, ending with Bedrock #1009.

# Iterations

## I324 / GIT-COMPAT-001 — Active / Claimed; production decision-blocked

[I324](I324-git-236-preflight-compatibility.md) / [GIT-COMPAT-001](../backlog/active/GIT-COMPAT-001-gix-preflight-host-git-compatibility.md) / [#919](https://github.com/wjhuang88/talos/issues/919): #920 effective, six test-only candidates and #1153 decision evidence merged. I350 closed; no operative security change or native original Scoop acceptance. A retained, B1/runtime NOT APPROVED; #919 Open pending explicit decision/concrete evidence.

## I322 / STORE-002 C — Complete / Closed

[I322](I322-store-002-domain-contract-extraction.md) / [STORE-002](../backlog/active/STORE-002-storage-capability-contracts.md) / #670: governance #911 `60da1bb` and [implementation #912](https://github.com/wjhuang88/talos/pull/912) completion commit `3df409ef9ed707756350f2c7d4b2c8819f157222`. [Exact-head CI #4127](https://github.com/wjhuang88/talos/actions/runs/43249945758) scoped jobs and both validators passed; independent public API review and CAS no blockers. Old SessionStore reused; Pending/Todo, Memory, Evolution and Exploration domain contracts added with unchanged stores/callers. Advisory remote closed #901 owner-matrix drift retained; no new provider. I322 C closed; independent I325 D claim #932 is merged/effective (`e49ccde70556403a9d7b66551565e2b6c81ad32d`), D implementation #935 accepted/merged `027b8a59194f5ba496b0048c7183ad236e2e2dd2` (I325 Closed); E/F and #897 Host remain gated and #670 Open.

## I325 / STORE-002 D — Complete / Closed

[I325](I325-store-002-local-delegation.md) / [STORE-002](../backlog/active/STORE-002-storage-capability-contracts.md) / #670: governance #932 effective; D implementation [#935](https://github.com/wjhuang88/talos/pull/935) merged **Completion Commit `027b8a59194f5ba496b0048c7183ad236e2e2dd2`**, exact-head [CI #4223](https://github.com/wjhuang88/talos/actions/runs/43552408748) applicable jobs SUCCESS, independent no-blocker review/Copilot and final CAS. Actual SessionStore TLOG/JSONL, Pending/Todo, Memory+FTS/content dedup/graph, Evolution, Exploration tests. No default E profile, F parity, #897 Host or backend change. Separate remote Issue matrix reconciliation job FAILED #941/#947 and is recorded as unrelated ADR-071 governance residual, corrected in this docs batch. I325 D Complete / Closed; parent #670 Open for E/F.

## I328 / STORE-002 E — Complete / Closed (#956)

[I328](I328-store-002-default-local-composition.md) / [STORE-002](../backlog/active/STORE-002-storage-capability-contracts.md) / #670: governance #955 merged/effective; [implementation #956](https://github.com/wjhuang88/talos/pull/956) accepted as **Completion Commit `a28c1cccebad71eb5785d149129a640ceec3d098`**, with [exact-head CI #4339](https://github.com/wjhuang88/talos/actions/runs/44040504951) 8/8 success, independent technical/protected review and CAS. I328 E Complete / Closed, E claim Closed; I325 D already Complete/Closed. Parent #670 Open for F; opt-in SQLite/FTS5/TLOG/JSONL local composition preserves existing constructors, paths, typed errors and optional loading. ARCH-035/#897 E2/E3 requires a new independent activation; no Host/SDK/RuntimeBuilder wiring or F parity delivered.

## I321 / STORE-002 A/B — Complete / Closed (bounded slice)

[I321](I321-store-002-capability-contract-foundation.md): governance #908 and implementation #909 merged; exactly seven typed capability IDs, metadata-only registry requests and authority inventory, no functional provider binding or local storage migration. #670 OPEN for C/D/E/F.
## I409 / ARCH-035 E4 — Complete / Closed

[I409](I409-arch-035-e4-cross-host-acceptance.md) / [#897](https://github.com/wjhuang88/talos/issues/897). I409 E4 and ARCH-035 Complete / Closed at `dd681309` (#1474). No dependent activation or Desktop extraction.

## I407 / ARCH-035 E3b — Complete / Closed

[I407](I407-arch-035-e3b-desktop-host-parity.md) / [#897](https://github.com/wjhuang88/talos/issues/897). I407 E3b Complete / Closed under #1456 at `4de38c6a`. At E3b handoff #897 was released for a separate E4 claim. No Desktop extraction.

## I334 / ARCH-035 E3a — Complete / Closed

[I377](I377-session-lease-release.md) / ARCH-035-A / #1305 is Complete / Closed under #1335. [#1349](https://github.com/wjhuang88/talos/pull/1349) merged as `7a2f79fd`. The [native results](https://github.com/wjhuang88/talos/issues/1305#issuecomment-7729966787) cover both SDK interrupt paths and both bindings. I377 covered lease release only.


[I334](I334-arch-035-e3a-cli-sdk-host-parity.md) / [ARCH-035](../backlog/active/ARCH-035-behavior-preserving-host-composition.md) / [#897](https://github.com/wjhuang88/talos/issues/897): I334 E3a Complete / Closed under #995. CLI/TUI and embedded SDK acceptance ends at `41b8d25f` (#1452). At I334 closeout #897 was released for separate E3b and E4 claims. STORE-002 F and ServerHost remain separately gated.
## I330 / ARCH-035 E2 — Complete / Closed (#979 merged)

[I330](I330-arch-035-e2-host-storage-selection.md) / [ARCH-035](../backlog/active/ARCH-035-behavior-preserving-host-composition.md) / #897: governance #975 effective; [implementation #979](https://github.com/wjhuang88/talos/pull/979) **MERGED**, **Completion Commit `21589346d99263c5675ad0b648df684801d2e861`**. Exact HEAD `99d6ecf303a6ebb0d54f700de6613f857360ccc3`, native [CI #4412](https://github.com/wjhuang88/talos/actions/runs/44457476055) **8/8 SUCCESS**, independent [Copilot APPROVE](https://github.com/wjhuang88/talos/pull/979#issuecomment-6999596024), [single-maintainer CAS](https://github.com/wjhuang88/talos/pull/979#issuecomment-7002828221). E2 Host-facing opt-in RuntimeBuilder durable-session binding reuses accepted #670 E profile; source-compatible defaults and storage semantics maintained. I330 bounded slice **Complete / Closed**, former parent E2 claim Released. #897 **Open / Blocked / Released** for separately gated E3/E4, #670 **OPEN** for F, ServerHost blocked. Earlier #4383 test-oracle failure is historical; validator project 0 warnings, claims PASS with 1 unrelated SEARCH warning.
## I320 / ARCH-035 E0/E1 — Complete / Closed (docs-only)

[I320](I320-arch-035-host-composition-baseline.md) / [ARCH-035](../backlog/active/ARCH-035-behavior-preserving-host-composition.md) / #897: E0 code-truth and E1 owner/placement decision **Complete / Closed for the bounded documentation slice**, claim #905, E0 #906, contract-review #934, accepted [ADR-104](../decisions/104-host-composition-ownership-boundary.md) #936 merge and I320 documentary **Completion Commit `07c99a8c2aeff615caeb62d38318cc2ca3c7bb3b`**. The parent remains **Open / Blocked / Released** with no E2/E3 effective code claim or runtime parity proof. #670 D/E and #897 E2-E4 remain separately gated.

## I319 / SEARCH-001-L — Complete / Closed (owner-first closeout)

[I319](I319-search-legacy-dependency-retirement.md) / [SEARCH-001-L](../backlog/active/SEARCH-001-L-legacy-dependency-retirement.md) / #901: claim/ADR-085 A1 accepted via #902; frozen upstream oracle #904; code [#907](https://github.com/wjhuang88/talos/pull/907) merged as **`3cfe8927ac7c71976e8cb3aa02a44ad21c3ca970`** after [CI4121](https://github.com/wjhuang88/talos/actions/runs/43195189353) 8/8, final independent no-source-blocker review and exact-head CAS. This docs-only closure is not the code Completion Commit; #901 final remote closure follows owner closeout merge. Protected SearchRouter, I318/TUI, I310/Gemini, other dependency owners and E/F/G/I blocked gates remain independent.


## I318 native key repeat — Review

[I318](I318-native-key-repeat.md) / TUI-054 / #269 has locally validated native repeat-safe routing in PR #872.
Claim #869 is effective; physical terminal/IME acceptance is deferred, not waived.

## I317 / SEARCH-001-K post-merge closeout — 2026-11-07

[I317](I317-search-compat-fallback-ownership.md) /
[SEARCH-001-K](../backlog/active/SEARCH-001-K-compat-fallback-ownership.md) / #850
is **Complete / Closed** on this governance closeout's merge.
Existing Completion Commit `e32ea0a6220889e8346676d368110310171e2cce` (#860),
[CI3862](https://github.com/wjhuang88/talos/actions/runs/42340480867) 8/8 and independent API/security/parity
[review](https://github.com/wjhuang88/talos/pull/860#issuecomment-6702564750) no blockers. Remaining `rust-websearch` dependency, E/F/G/I
and D/#644 zero native-provider admission are deliberately unchanged;
parent SEARCH-001/#624 stays Open.

## Completed session handoff

I309 → I308/T8 → MODEL-014 → T4 → T5 → T1 → T6, including C0/T7 carryover,
are complete in their owners. See [implementation, validation and audit evidence](../tasks/2026-10-10-session-todo-final-audit.md).
Final status publication merged in PR #857 (`748557edc`); platform and API limits
remain in the linked audit and owners.

## I314 / SEARCH-001-H complete — 2026-11-04

[I314](I314-search-explicit-overrides.md) and
[SEARCH-001-H](../backlog/active/SEARCH-001-H-explicit-search-overrides.md) / #832
are **Complete / Closed**. Completion Commit: `9ba327728bfc87775ed31740d58636ba73a5c68e` (#842 implementation merge).
Exact-head CI3800/run `41787775314` passed 8/8; independent security/API review
`6624584293` found no blocking issues; merge CAS passed. No live paid provider
validation is claimed. I310 and other independently owned work remains unchanged;
SEARCH-001-E/F/G and I remain separately gated. Older snapshots below are historical.


[I307](I307-bubblewrap-workspace-visibility.md) is Complete for #757 at #762
(`f643d8775`). Native Linux isolation, full platform CI and independent security
review passed; I300 retains integration and final T7 acceptance.

## Purpose

[I305](I305-windows-known-resource-acceptance.md) / [TEST-004](../backlog/active/TEST-004-windows-known-resource-acceptance.md)
is Complete/Closed for the narrowed known-resource test criterion. Completion Commit `b5b8241e`
(#716), exact-head CI3221 all6jobs and protected review/CAS passed. #717/I302 retains the broader
unexplained native-resource residual; full SEARCH-C remains incomplete.

[I304](I304-absent-journal-pause.md) / [RUNTIME-011](../backlog/active/RUNTIME-011-absent-journal-pause.md)
is Complete / Closed for the absent-journal pause no-op, distinct from I301 recovery reads.
#726 merged as `c869a9af` after CI3203/review/CAS; CI3206 post-repair Windows comparison passed
2220/2220 original-budget executions. I304 retains prior failures and #705 timeout residuals.
The full selection inventory/non-overlap and preserved #705 failures are in I304.

[I303](I303-embedded-skill-progressive-disclosure.md) / [SKILL-006](../backlog/active/SKILL-006-embedded-skill-progressive-disclosure.md)
is Complete / Closed for #719 under ADR-092; implementation #721 merged as `6d72975e`
after exact-head CI, independent security/API review and CAS.

[I302](I302-windows-owned-handle-evidence.md) / [TEST-003](../backlog/active/TEST-003-windows-owned-handle-evidence.md)
is Review/Claimed after diagnostic #716 mergedb5b8241e. CI3221 all6jobs pass; TEST004/I305 closes
only known-resource acceptance. Prior cold73→76, static mechanism candidates and unknown/native
lifetime remain an OPEN#717 residual.
I294 and I300 are Complete / Closed; I277 retains Review, I249 Planned and I164 Paused.
I301 bounded startup closeout is recorded below.
I302 records the full inventory/non-overlap and workspace-recovery receipts; separate I302 commits
in #716 do not close original global-resource questions or authorize Search activation.

[I293](I293-search-router.md) / SEARCH-001-C is Complete / Closed with Completion Commit
`eb870cdf0a63f45f20d89f1a50eba276f9198643` (#808 merge). CI3676 / run `41281303499`
finished green, including Windows Desktop rerun job `124783776313` and dependent Windows Rust
workspace job `124784491542`; all other applicable jobs succeeded. Independent exact-head review
comment `6554584202` found no remaining security, API or #814 parity blocker. The final CAS
comparison was 7 ahead / 0 behind pre-merge `main` at `8b11e5f49794ea17f09c96eff8d59a6bf8f9a3d6`.
The owner preserves the historical stage records. SEARCH-001-D / #644 is Complete / Closed with
BLOCKED / ZERO-ADMISSION at #831; no provider was admitted, so SEARCH-001-E/F remain unauthorized.
#808/#814 establish no provider permission or legal authorization.

[I301](I301-missing-pending-sidecar-startup.md) / RUNTIME-010 is Complete / Closed.
#711 implementation `98fa04cb` merged `9cad344b` after CI3161/review/CAS; post-merge startup
comparisons satisfy the bounded storage acceptance. I301 retains prior failures and #705
retains independent broader timeout/integration residuals.

[I300](I300-structured-git-repair.md) is Active / Claimed for handoff T7 Git
permission/diff repair; #704 merged as `55fef9f9`, making the claim effective.
ADR-089 and its additive API amendment are accepted. Implementation remains
incomplete; PERM-007-H follows as a separate serial iteration.

[I299](I299-preserved-presentation-recovery.md) is Complete / Closed through #701,
Completion Commit `690926759229818fcec92b1487d0cffef1bf5fcb`.
Full preflight, independent exact-head API/privacy review, all four native observations,
six remote CI jobs and merge-time CAS passed; evidence is recorded in its owner. I293/I294 retain separate
ownership under explicit non-overlapping parallel authorization.
The seven session-handoff requirements remain pending outside this bounded presentation slice.

I298 context-budget repair is Complete / Closed through implementation #691 (`8d4ad50e`); see
[I298](I298-context-budget-recovery.md) for the incident, selection inventory and bounded scope.
I297 is Complete / Closed through #694 (`97b29bd8`); #688 merged as `7097f1b5`,
closing I297 and establishing I296 atomic activation. I296 now records Complete / Closed
using implementation #695 merge `435b6cf5` in its owner-first closeout.
The 2026-10-10 serial closeout schedule lives in I297; no publication authority transfers.

Track current iteration plans, execution state, verification evidence, and retrospectives. Each
iteration's own document is authoritative for its scope and lifecycle.

The complete pre-closeout index is preserved unchanged at
[`ITERATIONS-INDEX-pre-I170-closeout-2026-08-01.md`](ITERATIONS-INDEX-pre-I170-closeout-2026-08-01.md).
That snapshot is historical evidence and not current activation authority.

## Provider Default Reliability Maintenance - 2026-10-09

[I297](I297-provider-default-retry-and-dispatch-window.md) is a separate urgent maintenance slice for
PROVIDER-007; #694 merged as `97b29bd8`; owner state is Complete / Closed. It
changes only the defaults for retry dispatches (`3 -> 5`) and
request dispatch/header wait (`60 -> 300` seconds), preserving explicit configuration, retry
classification, backoff, stream limits and cancellation behavior. It is deliberately independent of
the I296 toolchain implementation and NET-001's unclaimed generic-resilience architecture.
Full preflight, six exact-head CI jobs, independent Agent review and CAS passed.

## Frame-Aware Browser Selection — 2026-10-06

[I295](I295-web007f-frame-aware-browser-contract.md) delivered WEB-007-F / #618 as a separately
negotiated, opt-in host-executed v2 contract. This owner-first closeout records Complete using
PR #683 merge `06a5f6e6`; exact-head CI and Agent-role security/API review passed. Native browser/CDP/process-carrier
delivery remains a downstream residual. At selection, I293/I294 remain Active under their
separate search claims; the maintainer explicitly authorized non-overlapping parallel I295 work
and owner-first union updates to derived files. At that selection snapshot, I277/I290/I291 were Review, I249 was
deferred Planned and I164 Paused. No status or scope from these owners transfers to I295.

## Rust 1.99 Toolchain Maintenance — 2026-10-09

[I296](I296-rust-199-toolchain-maintenance.md) / TOOLCHAIN-001 is Complete / Closed through
implementation #695 merge `435b6cf5` for a Rust 1.99 development/CI/release pin.
Full local preflight and final exact-head CI `38029259357` (six jobs), independent Agent
APPROVE and CAS passed. The owner preserves the earlier Windows failure and dependency
warning without claiming a timing root-cause repair. It excludes the Rust 1.95 MSRV,
dependency graph, lockfile and release activity. I293/I294 retain independent Search claims;
I290/I291 are now Complete / Closed (locale closure below). DEPENDENCY-003-A remains Review/Claimed,
I249 remains Planned and I164 Paused.

## TUI History Return Recovery — 2026-10-03

[I289](I289-tui-history-return-to-bottom.md) / TUI-062 is Complete / Closed.
Governance-only PR #637 merged as `243b48fc`; the claim is effective. PR #628 was
rebuilt from that merge, with implementation `c931f678`, two new regression tests
and bilingual shortcut documentation. PR #628 merged as `1226f313` after full
preflight, all six CI checks, exact-head Agent review and native acceptance passed.
The recovery-time inventory and dispositions of I249, I277, I288 and paused I164
are recorded in I289; it does not claim a retrospective selection preflight.

## Auto Review Locale Product Closure — 2026-10-11

[I290](I290-auto-review-conversation-locale.md), [I291](I291-auto-review-locale-product-followup.md)
and AUTO-UX-001 / #590 are Complete / Closed. PR #682 merged as
`a3a4753d6e42123e33ead1d7e6f769a96f85f37e` after
[exact-head full CI3109](https://github.com/wjhuang88/talos/actions/runs/38032860943),
independent Agent/API/security review and CAS. The I291 final matrix records real zh/en/ja
REPL/TUI acceptance, bounded session detection, configured fallback, authority/API compatibility
and measured cost. #630 and prior remaining-work checkpoints stay historical evidence.
No permission semantics, GPUI/Cargo dependency version or release behavior changes are claimed.

## Lifecycle

Current cycle (2026-09-22): [four-week Desktop delivery](../tasks/2026-09-22-desktop-four-week-delivery.md),
I282-I285 implementations and I286/I287 follow-ups are merged; H1-H6 observations are recorded.
I282/I284/I285/I287 owners record Complete after #634 closed the ADR-045 projection residual
at merge `8f795d65` with exact-head CI/review. The task records the
non-terminal inventory: I277 remains Review with deferred checks in #29, I249 stays deferred Planned,
I164 stays Paused; I162's recorded review outcome is terminal. MODEL-007 is deferred behind Desktop.

| Iteration | Target | State / activation gate |
|---|---|---|
| [I282](I282-live-runtime-host.md) | Sep 22-28: real model task and host lifecycle | Complete / Closed; implementation `aaa4c015`, H1/H5 recorded |
| [I283](I283-live-tools-and-approval.md) | Sep 29-Oct 5: tools and scoped approvals | Complete; merged `93c8b357`; H2/H3 observations recorded in four-week ledger |
| [I284](I284-durable-task-and-evidence.md) | Oct 6-12: resume and evidence | Complete / Closed; `2845ebdf`, I287 source and H4/H6 recorded; privacy correction `8f795d65` |
| [I285](I285-desktop-integrated-acceptance.md) | Oct 13-19: integrated candidate and acceptance | Complete / Closed; `422729ca`, H1-H6 and #634 CI/review recorded |
| [I286](I286-desktop-provider-error-injection-contract.md) | Follow-up: safe provider failure evidence | Complete / Closed; implementation merged as `c97f35b9`; H1 native evidence recorded 2026-09-30 |
| [I287](I287-desktop-evaluation-evidence-source.md) | Follow-up: authoritative Evaluation evidence | Complete / Closed; #631/#634 merged as `f0e16e85`/`8f795d65`; H6 observed, exact-head CI/security/API review passed |

DESKTOP-001-MISSION-UX is a Refinement / Unclaimed successor candidate for the Mission-first workflow and
high-fidelity design implementation. It is not an activated iteration; shared API mapping
and a separate effective claim remain required.

Completed cycle (2026-09-20): [I278 root Plugin source delivery](I278-root-plugin-source-delivery.md)
is Complete / Closed through #576 merge `1e5a8592`, with exact-head CI, independent review and
merge-time CAS recorded in its acceptance ledger. [I279](I279-tui-history-and-live-activity.md)
is Complete / Closed through #580 merge `52276f55`; native acceptance, exact-head CI
and independent Agent review passed, with completion evidence in its owner.
I277 retains deferred human/device validation; I249 stays Planned and
I164 Paused. I277 implementation handoff is complete; its overall acceptance is not Complete.

1. **Planned** — objective, selected stories, acceptance and activation gate are published.
2. **Active** — explicitly activated work is in progress on a fresh current-main branch.
3. **Review** — implementation exists and required evidence/review is pending.
4. **Complete** — verification, acceptance, completion commit and retrospective are recorded.
5. **Paused / Blocked / Superseded** — non-active states with an explicit resume or replacement gate.

## Rules

- Every iteration has a unique ID.
- Published baselines are not silently repurposed; changed objectives use a new ID.
- Before activation, inventory current Issues, PRs, branches, owner docs and other non-terminal work.
- Ready/Planned does not mean Active.
- Recovery branches and PRs are provenance only unless a new current-main plan explicitly says otherwise.
- Complete requires runtime/acceptance evidence appropriate to the scope, not unit tests alone.

## Current Operating Set

Current cycle: [I281](I281-auto-shell-review-and-windows-timing.md), Complete/Closed.
Model-first shell Ask review, Windows I226 timing repair and UX follow-up merged in
#588/#591 as `a1cb869b`/`bfdf8b67`; code CI, independent Agent security/API review and
composed UI/test/execution-boundary acceptance passed. MODEL-007 was next; Desktop now precedes it;
#590 is Complete / Closed; see the I291 final acceptance matrix above.

I280 / RUNTIME-006 / #234 is Complete/Closed at implementation merge `007ca29d`; closeout `ade0b68c`.
The maintainer selects this SDK slice before unclaimed MODEL-007; I277 deferred acceptance,
I249 Planned and I164 Paused remain unchanged.

| ID | Codename | State | Activation / Completion Gate |
|---|---|---|---|
| I273 | Bounded Model Decisions and Automatic Protocol Selection | Complete / Closed | #559/#562 implementations merged (`e4173caf`/`edc0b09a`); owner closeout recorded. |
| I263 | Interrupted Transcript Projection | Complete / Closed | SESSION-008-C / Issue #45; Completion Commit `0f021a6f`; PR #546 merged `239a01cc`. |
| I264 | Prompt Authority Architecture Baseline | Complete / Closed | PROMPT-001 / Issue #285; baseline and decision boundary recorded at `5fa65d6e`. |
| I269 | Evolution Learned-Pattern Authority | Complete / Closed | PROMPT-001 / Issue #285; advisory boundary and provenance landed in `90970607`; 64 focused tests passed. |
| I277 | Desktop Mock Visual and Localization Slice | Review / Claimed; acceptance Deferred | [I277](I277-desktop-mock-visual-i18n.md) / DESKTOP-001-D3 / #29; #571 merged as 707b538e and Settings #573 as 8caf2b3a; implementation delivered. Maintainer defers remaining human/device validation until conditions exist; non-blocking for I278. |

I158 and I171 completion evidence: `Completion Commit: 56f419f7` (source implementation/audit
closeout evidence; status synchronization commits do not self-certify completion).

| ID | Codename | State | Activation / Completion Gate |
|---|---|---|---|
| I262 | OBeiBuddy Contract Clarification | Complete / Closed | [I262](I262-obeibuddy-contract-clarification.md) / INTEGRATION-001 / #520; Completion Commit `86a7ef76`; browser implementation Deferred. |
| I258 | Bundle Manifest Migration Contract | Complete / Closed | [I258](I258-bundle-manifest-migration-contract.md); #536 merged as `9994397b`; ADR-073 accepted by maintainer. BUNDLE implementation remains separately governed. |
| I256 | UI-Neutral Text Semantics | Complete / Closed | [I256](I256-ui-neutral-text-semantics.md) / TEXT-001 / #511; PR #531 merged with CI 34476929013 and independent approval 5618698607. |
| I257 | Shared Language Provider | Complete / Closed | [I257](I257-lang001-language-provider.md) / LANG-001 / #510; Completion Commit `f6b77b51`; PR #534 merge, CI `34556132023`, independent approval bound to `c9a3f1ce`. |
| I255 | Plugin Capability Lifecycle | Complete / Closed | [I255](I255-plugin-capability-lifecycle.md) / CAP-001-C / #513; claim #527 effective at `07066e76`; Completion Commit `e1b9997a`; #528 merge `9404c338`; CI/review passed. |
| I259 | Bundle Manifest Compatibility | Complete / Closed | [I259](I259-bundle-manifest-implementation.md) / BUNDLE-001 / #514; Completion Commit `137da646`; #539 merged; CI/review passed. |
| I260 | Verified Manual Bundle Installation | Complete / Closed | [I260](I260-dist001a-manual-bundle-installation.md) / DIST-001-A / #509; implementation #541 merged `7e4a0dba`. |
| I261 | Rust WASM Language Provider Vertical Slice | Complete / Closed | [I261](I261-lang002-rust-wasm-provider.md) / LANG-002 / #516; Completion Commit `935c4b86`; PR #543 merged after exact-head CI `34694711467` and independent approval `5646284106`. |
| I254 | Capability Registry And Resolver | Complete / Closed | [I254](I254-capability-registry-resolver.md) / CAP-001-B / #512; Completion Commits `d03da494`, `63328e53`, #525 merge `80b6678b`; library acceptance passed, later children unclaimed. |
| I248 | Dependency Governance Closed Loop | Complete / Closed | [I248](I248-dependency-governance-closed-loop.md); implementation `dbd847ec` merged via #497; #498 merged as `a7d168ee`, acceptance head `5d2e4443`, CI `34074942674`, independent review `5564114577`. Full upgrade remains I250. |
| I250 | Full Workspace Dependency Upgrade | Complete / Closed | [I250](I250-full-workspace-dependency-upgrade.md); implementation #501 merged as `76f0a41b`; accepted baseline advanced, residuals under DEPENDENCY-003 / #502. |
| I251 | Pre-Provider Rejection Terminalization | Complete / Closed | [I251](I251-runtime007-preprovider-terminalization.md) / RUNTIME-007 / Issue #499; implementation merged as `c9225abf`. |
| I252 | Capability/Provider Descriptor Contract | Complete / Closed | [I252](I252-capability-provider-descriptor-contract.md) / CAP-001-A / Issue #466; Completion Commit `71cc03b322d80d19c3767e4ef2014fecb84c1994`; implementation PR #507 merged as `0835afc4b982a5ed409ccfb55538bbeaf6fe5eab`; exact-head CI `34294884578`; independent Agent-role approval `5596471399`. |
| I253 | Capability Architecture Governance Convergence | Complete / Closed | [I253](I253-capability-governance-convergence.md) / CAP-001-G / Issue #519 (parent #466); Completion Commit `60851fb23128a151ecbd17e86ec4730ffebb3135` via PR #521 merge. Child Issues #508-#517 remain separately governed, with no child implementation authority. |
| I158 | Tool Registration Composition Consolidation | Complete | Completion Commit `c88c1d1a`; scheduler/status exceptions and documentation closeout accepted. TUI-037 remains independent. |
| I171 | Workspace Architecture Rebaseline | Complete | Completion Commit `56f419f7`; source v0.7.0 audit/register evidence `c88c1d1a`; bounded remediation owners validated; no production refactor. |
| I159 | `talos-tools` Lightweight Feature Boundary | Complete / Closed | Completion Commit `d886917e45d5ca0f110e111b966cd379485e3580` plus cfg follow-up `34c09b14`; exact head `33a2c6ff` passed CI `31801484313`, approval `5293622712` and CAS, then PR #236 merged as `f79c1ead`. |
| I160 | Shared CLI And Runtime Internal Composition | Complete / Closed | Completion Commit `0524e82f`; PR #240 merged as `97556149`, closeout PR #241 merged as `2d48bd2c`; I161 and I162 are Complete/Closed. |
| I161 | Sandbox Fallback And Coding Preset | Complete / Closed | Completion Commits `74c5502d`/`3ca2ec62`; PRs #250/#251 merged after exact-head independent approvals and CI. I162 is Complete/Closed through Completion Commit `077b347d` and PR #255 merge `16564ba0`. |
| I162 | v0.6 SDK Fixture And Publication Readiness | Complete / Closed | Completion Commit `077b347d`; PR #255 merged as `16564ba0` after exact-head CI `31891263313` and independent approval `5302842269`; reviewed readiness NO-GO keeps I203 blocked. |
| I172 | CLI/TUI Bridge Legacy Projection Decomposition | Complete | Completion Commit `4084138dc0652d3200045847d42518d9ecb66231`; PR #144 merged at `c1dc67ae`; exact-head CI `31137882248` passed. |
| I173 | Todo Module Decomposition | Complete | Completion Commit `e4818e34c1e047c41d41abc1f7859c7984008e83`; PR #149 merged as `506311dc`; exact-head CI `31143057387` passed. |
| I174 | TUI App Coordinator Decomposition | Complete | Completion Commit `e4248bfedd17c91aebb24c80c60580fcbcebec62`; PR #152 merged at `62b09c277713bea8404ed7ef9c7f50354e5a2e17`; exact-head CI `31148908291` passed. |
| I175 | Conversation Engine Decomposition | Complete | Completion Commit `5c45322245788e12316dffbe1f9cfacef390eff8`; PR #156 merged at `73898bdba0d072886c79023c048250190a3b5e04`; exact-head CI `31152972959` passed. R04 remains Refinement; later child status is tracked by its own row. |
| I176 | CLI Session Handler Decomposition | Complete | Completion Commit `1de3243d`; PR #159 merged at `37c557271b906664022476bd2775c5cd77f2b8ea`; exact-head CI `31160309818` passed. R04 remains Refinement; later child status is tracked by its own row. |
| I177 | Agent Session Custody Decomposition | Complete | Completion Commit `f505eea8` (squash merge of implementation `786aa571`); PR #162; exact-head CI `31166594367` passed. |
| I178 | Pending Submission Store Decomposition | Complete | Completion Commit `f92634803560dc50e0b15ca8d7d511e9928c983f` (squash merge of source implementation `c662a7e6`); PR #165; exact-head CI `31180591881` passed. |
| I179 | Core Tool Facade Decomposition | Complete | Completion Commit `dafc9be08736aee91e0f9cdd92e5226930808061` (squash merge of source implementation `63d494c5`); PR #168; exact-head CI `31189425069` passed. |
| I180 | Architecture Documentation Truth | Complete | Completion Commit `10cceec6aeb9089fe9c830355992c8fc60430d63` (squash merge of source implementation `fd8ac75d`); PR #171; exact-head CI `31238721507` passed. R04 remains excluded. |
| I181 | Native And Panic-Boundary Security Review | Complete | Completion Commit `aea26ad011af04396ab8588c9326d309538f31a2`; review/matrix disposition only, with no protected implementation. R04 child owners remain pending. |
| I182 | Symbol Traversal Containment | Complete | Completion Commit `ae31242bdac4807599146bfb4847bcac52712bbf`; exact source head `4b968823`, CI `31266112256`, independent review `5230395611`, and merge-time CAS passed. R04 remains Partial. |
| I183 | Bundled SQLite ADR Reconciliation | Complete | Completion Commit `edf903aa96574043294923ad60b0cefe9730f8c4`; final source `0d9a5a7b`, CI `31349520295`, independent review `5235367999` and merge-time CAS passed. R04 remains Partial; AG-11 remains separate and AG-12 is active under I185. |
 | I184 | TUI-046-A Native Selection Policy | Complete | Completion Commit `f98488277803ee26180100089a48ef850939234b`; reviewed head `24e15db8d9df852c07fe08cc79ccc670fda36d27`; review `5237824299`; CI `31370219799`. B is separately claimable; cross-platform testing is deferred to B acceptance. |
 | I185 | SQLite Validator Policy Integrity | Complete | Completion Commit `af9783229bfc8ee592813440ecfcdb6efc90a3c2`; exact head `45f70802`, CI `31556720252`, independent review `5261491057`. |
 | I186 | TUI Visible-Cell Selection And Copy | Complete | Completion Commit `a5115f5ce6484512ceb83867f72fa9b47ab8f5fc`; final head `313e47e5`, CI `31481069023`, independent review `4905391760`; terminal matrix bound to `70b51e28`. |
 | I187 | SESSION-008-A Partial-Turn Lifecycle Decision | Complete | Completion Commit `e288afb5d97026f7ccb3ce0f519a4a81f99fe104`; final head `46549e82`, CI `31553007431`, proposal review `5261130488`; ADR-058 acceptance is bound to the reviewed closeout. |
| I188 | TOOL-024-A Background Job Lifecycle Contract | Closed / Delivered | Owner Completion Commit `245eddebae762d1d0c7ee796baea50d0bb080bd5`; PR #228 merged as `1db1211e` from exact head `d7d4fe7a` after CI `31995198205`, independent security review `5312482823` and merge-time CAS. Production B remains dependency-gated and Windows remains fail-closed pending D. |
| I189 | PERM-006-A Structured Permission Decisions | Complete / Closed | Completion Commit `6b577d6a`; PR #356 merged as `54241bdd` after exact-head CI `32511672926`, independent Agent-role permission/security/code review `5376591491` and CAS. PERM-006-B/I219 is separately Complete/Closed through PR #368 merge `de79ad46`; no authority transfers back into I189. |
| I190 | Change-Aware CI Routing | Complete | Completion Commit `a69ffa30afed16271885d4ef3d11931ab3189673` implements trusted-base fail-closed routing; probe Completion Commit `01721f683d0c09ad5f5f9e98360da15cd5155c48` proves the real reduced path. GOV-006 separately owns the unclaimed case-normalization residual. |
| I191 | Non-Interactive Terminal Containment | Complete | Completion Commit `512ff32f389167364c02e7058151879b9ce6859a`; final head `6b2dbdb5`, CI `31587076213`, independent review `5274917099`; I188 now consumes its `setsid` evidence without reopening I191. |
| I192 | Session Runtime Recovery Closure | Complete | Completion Commit `512ff32f389167364c02e7058151879b9ce6859a`; final head `6b2dbdb5`, CI `31587076213`, independent review `5274917099`; its SESSION-008-B residual was later completed by I193. |
| I193 | SESSION-008-B Durable Partial-Turn Finalization | Complete | Completion Commit `404d7a4bf5b9c7dedeae479fe91fa5400b42d411`; PR #216 merged as `1b5461cd`; exact-head CI `31691761892`; disclosed role audits `5287961007`/`5287989820`. RUNTIME-005 retains its owner-defined gates. |
| I194 | Desktop Renderer, Host, And Repository Boundary | Complete | Completion Commit `0a47208ce6fad23c706ebede8b3d07111b9303dc`; PR #215 merged as `1beaca68`; exact-head CI `31687636396`; independent approval `5278769979`. ADR-059 remains Proposed and later renderer gates remain separate. |
| I195 | Dashboard Read-Only Visual Shell | Complete / Closed | Completion Commit `490503db`; PR #233 merged after exact-head CI `32087223234`, independent AI technical review, human browser acceptance and merge-time CAS. Excluded live/write/control/remote work remains separately governed. |
| I196 | Canonical Work Domain Decision And Migration Contract | Complete / Closed | Completion Commit `779a4c71`; PR #291 merged as `1467a561` after exact-head CI `32101943484` and independent architecture review. P0 changed no Work Graph, Evaluator, persistence, API, Desktop, Dashboard or TUI behavior. |
| I197 | Permission Prompt Layout Anchor Stability | Complete / Closed | Issue #125 / TUI-045; implementation merged as `d98f37e7`; natural-person layout validation closed 2026-08-28. |
| I198 | Optional Skill Triggers Compatibility | Complete / Closed | Completion Commits `f719ed91`/`fedd6fac`; I198 delivered omitted/empty/list compatibility and I232/SKILL-005 closed malformed-input activation diagnostics with exact-head CI `33141878176` and independent review `5448628671`. |
| I199 | Thinking Preview Wrap And Bounded Height | Complete / Closed | Completion Commits `938c9edb`/`558b76d3`/`14bf4e60`/`add84074`/`de24bffd`; PR #297 merged as `5fc814b5` after exact-head CI `32138003207`, maintainer terminal acceptance and independent review. TUI-056/#298 remains separate. |
| I200 | No-Op History Scroll State Stability | Complete / Closed | Completion Commit `3afeeb28`; automated gates and the maintainer-approved touchpad substitute passed the native-device matrix. TUI-061/#334 separately owns the continuation-padding regression. |
| I201 | Tool-Call Placeholder Suppression | Complete / Closed | Issue #111 / TUI-043; implementation merged as `7f5a6df2`; approval, denial and cancel validation closed 2026-08-28. |
| I202 | Dashboard Availability In The Logo Prefix | Complete / Closed | Completion Commit `6d3f85ea9f7e76f617ec9716f17ecdd0f9dd0772`; PR #230 merged as `e0cc782a`; exact-head CI `31775126382`, independent security approval `5290402214`, real-terminal acceptance and CAS `5290414997` passed. SEC-002 owns the separate opt-in token-delivery decision. |
| I203 | v0.8.0 GitHub And Crates.io Publication | Complete / Closed | Completion Commits `b0354ae6`/`d8e1aa26`/`d5de4a65`; PR #264 merged as `f425e7bc`. Workflow `31953951828` completed the GitHub Release before all 20 crates published; external CLI install and registry-only runtime fixture passed. |
| I204 | v0.8.0 Release-Candidate Registry Readiness | Complete / Closed | Completion Commit `f46094e3`; PR #260 merged as `7c10afe3`; reviewed conditional GO for preparing I203 claim only. Fresh I203 claim remains required; no release or publication was authorized by I204. |
| I206 | Esc-Cancelled Steering Activation | Complete / Closed | Completion Commit `9d7c87cb`; PR #411 merged from exact head `c742eea5` after CI `33063880465` attempt 2, real-terminal evidence, independent approval `5438243363` and CAS. |
| I207 | Steering Wrap Padding Contract | Complete / Closed (proposed closeout) | `TUI-049`; implementation PR #483 merged as `ca3b2fa7` and native-terminal acceptance passed; effective when closeout reaches main. |
| I208 | Steering Boundary Insertion | Complete / Closed | `TUI-050`; implementation PR #489 merged as `442d143b`; exact-head CI `33944840881`, independent review `5550116820`, human acceptance complete. |
| I246 | CAP-001-P0 Compatibility Preparation | Complete / Closed | `CAP-001-P0 / #467`; claim #491 effective at `f913d28b`; Completion Commit `9a3c1d86` via implementation #492. |
| I205 | PR Workflow Throughput Simplification | Complete / Closed | Completion Commit `2e2cf04b`; PR #287 merged as `0394e264`; exact-head CI `32094384772` and independent technical audit `5323234878` passed. Audit selects atomic claim activation as a separately claimable follow-up; no executable governance change. |
| I209 | Resumed Session Interactivity Under Provider Delay | Closed | TUI-051 / Issue #272 is Complete at Completion Commit `2eff6285`, with source implementation `7b82fea6`/`7d90def8`, exact-head CI `32025371877`, real-terminal acceptance and independent agent audit `5316533941`. Retry-progress acceptance remains transferred to I210. |
| I210 | Provider Retry Progress Contract | Complete / Closed | PROVIDER-006 / Issue #278; implementation merged as `9d5c8a71`; live retry-status acceptance closed 2026-08-28. |
| I211 | Deferred Human Review And Acceptance Batch | Complete / Closed | Completion Commits `b7d55a0d`/`7c333d98`; PR #331 merged as `97dbf35f` after CI `32372514265`, independent review and CAS. Four failed source children retain separate corrective owners. |
| I212 | Catalog-Assisted Custom-Model Context Window | Complete / Closed | Completion Commit `5a1709cb`; PR #318 CI/review/CAS and integrated exact/prefix/override/unknown no-request walkthrough passed. |
| I213 | Dashboard Live Activity And Log Viewer | Complete / Closed | Completion Commit `9f963d0ca662f334fe007d0fcfc857640a2a5bd6`; PR #372 merged after CI `32680547034` and review `5390029881`. |
| I214 | Bounded Shutdown Contract Decision | Complete / Closed | Completion Commit `6719c876`; PR #338 merged as `fc70e396` after exact-head CI `32449605985`, independent architecture review `5365529351` and CAS. ADR-063 is Accepted; B/I216 and C/I217 later completed separately. |
| I215 | Local Convergence And Stage Validation | Complete / Closed | Completion Commit `06e61e3c`; PR #341 merged as `81a603b4` after CI `32442052401`, review `5365129718` and CAS. No product/runtime authority. |
| I216 | Bounded Shutdown Coordinator And Admission Fence | Complete / Closed | Completion Commit `c123328d`; PR #345 merged as `020de694` after exact-head CI `32459530911`, independent runtime review `5367434951` and CAS. C/I217 later completed at `44e840d7`. |
| I217 | Ordered Finalizer Registry And Durable Closure | Complete / Closed | Completion Commit `44e840d7`; PR #348 merged as `6e5fa8c3`; exact-head CI `32475052535`; independent runtime architecture review `5369328072`. |
| I218 | Auto Permission Security Decision | Complete / Closed | Completion Commit `a289a07f`; exact-head CI `32505438495`, independent Agent-role security review `5372825090`, CAS and PR #353 merge `c129d4a5` passed. ADR-064 Accepted; no behavior or later child authority. |
| I219 | PERM-006-B First-Class Scoped Grants | Complete / Closed | Completion Commits `56436027`/`d0c96048`; exact head `97028ac0` passed CI `32579790496`, independent Agent-role review `5381051760`, CAS and PR #368 merge `de79ad46`. C and TOOL-024 stay blocked. |
| I220 | PERM-006-C Agent-Owned Pipeline Decision | Complete / Closed | Completion Commits `c21bb7f3`/`820586ea`; PR #373 merged as `5d2d2dcf`; ADR-067 Accepted. I221 separately owns implementation. |
| I221 | PERM-006-C Agent-Owned Pipeline Implementation | Complete / Closed | Completion Commit `49d1546c`; PR #376 merged as `f9e6706d` after exact-head CI `32640691772`, independent permission/security/API approval `5386153429` and CAS. |
| I222 | TOOL-024-B Managed Background Execution Core | Complete / Closed | Completion Commit `8671edf45c168612bfa4a4bbb65a9847026e1b96`; PR #382 merged after exact-head CI `32690533253` and protected-scope reviews. TOOL-024-C/D and I223 remain separate. |
| I223 | Issue #59 Deferred Human Validation Cleanup | Complete / Closed | Completion Commit `a5fbc22e`; evidence merge `00bf2d5d`, Windows device run `32958236636`, and owner-first validation closeout completed. No product behavior authority. |
| I224 | TOOL-024-C Model-Readable Process Job Control | Complete / Closed | Completion Commit `60b0367cf749397bf1167e189e820e82e32baf03`; PR #386 merged after exact-head CI `32719779528`, independent approval `5394777902` and merge-time CAS. D1/D2 and I223 remain separate. |
| I225 | TOOL-024-D1-A Windows Job Object Decision | Complete / Closed | ADR-068 accepted by PR #391 merge `0021690e`; Completion Commit `fca45c46`; D1-B remains separately governed. |
| I226 | TOOL-024-D1-B Windows Job Object Process-Tree Ownership | Complete / Closed | Completion Commit `d4d7cb25`; PR #394 merged from exact candidate `83557863`, CI `32849330531`, independent review `5410840103`. |
| I228 | TOOL-024-D2 Interactive Projection And Cross-Platform Acceptance | Complete / Closed | Completion Commit `a5fbc22e`; PR #403 exact head `e65f9b49` passed CI `32937579899`, independent review `5421558305` and merge-time CAS. I223 remains separate. |
| I229 | Permission-Mediated Tool Activity Correlation | Complete / Closed | Completion Commit `5a9b6589`; PR #414 merged from exact head `b2179d33` after CI `33074348512` attempt 2 and independent approval `5439760729`. |
| I230 | Permission Prompt Composer-Relative Docking | Complete / Closed | Completion Commit `b29a3d92`; PR #418 merged from exact head `1cb595ce` after CI `33130918248` attempt 2 and bounded single-maintainer CAS record `5447132762`. |
| I231 | Initial Connection And Queue Status Sequencing | Complete / Closed | Completion Commit `e4cbb714`; PR #421 exact head `38c4f030` passed CI `33136176771` and bounded single-maintainer CAS `5447796064`. |
| I232 | Invalid Skill Diagnostic Visibility | Complete / Closed | Completion Commit `fedd6fac`; implementation source `fb47b0c2`, exact-head CI `33141878176`, independent Skill/CLI review `5448628671`. Fail-closed invalid-Skill discovery and bounded explicit activation diagnostics are complete. |
| I233 | Auto Configuration And Session Command | Complete / Closed | PERM-007-B / Issue #188; implementation merged as `c536e190`. Config/session `/auto` only; no model or permission-result authority. |
| I234 | Bounded Model-Assisted Permission Resolver | Complete / Closed | PERM-007-C / Issue #188; Completion Commit `7ddba098b5929e593fff94b9d3f5fd10f2fb35c1`, PR #434 merged as `c5be0109b3da4f81e221fa37f734af2431e35255`. |
| I236 | PERM-007-D Cross-Surface Conformance | Complete / Closed | Completion Commit `5cb6ddc5b6e025ca9f116401f85aeb9a90cc8bba`; PR #438 merged after exact-head CI `33291156177` and independent approval `5466806184`. |
| I237 | Canonical Work Domain And Todo Compatibility | Complete / Closed | Completion Commit `f2b0b5c7`; final head `319a1f15`, CI `33323509558` attempt 2 and independent review `5470154364`. P2 remains separately governed. |
| I238 | Completion Claim And Evaluation State Model | Complete / Closed | Completion Commit `209931e5`; PR #445 final head `cc2fa218`, CI `33346629666`, independent approval `5472633260`; P3-P4 remain blocked. |
| I239 | Independent Evaluator Runtime And Evidence Boundary | Complete / Closed | WORK-001-D / Issue #29; Completion Commit `2ff8b9f4`, PR #448 merged as `ac4ce436`, exact-head CI `33359367715`, independent Agent-role review `5063376615`; P4 remains blocked and separately governed. |
| I240 | Mission Final Gate And UI-Neutral Projection | Complete / Closed | WORK-001-E / Issue #29; Completion Commit `29fb900e`; PR #451 merged as `2d667085`; final head `ec136f80`, CI `33412796197` 5/5 and independent Agent-role approval `5481320406`. |
| I235 | PERM-007-C Atomic Create Capability Decision | Complete / Closed | Completion Commit `71acbe0c`; PR #432 accepted the decision-only directory-capability contract. |
| I227 | Tombstone-Pruning Fixture Performance | Complete / Closed | Completion Commit `7b64a08b`; PR #399 merged as `d02915e0` after exact-head CI `32839820741` (5/5) and independent Agent-role approval `5409698923`. |

## Completed This Closeout

| ID | Codename | Final State | Completion Evidence |
|---|---|---|---|
| I169 | Transactional Batched Steering Turn | **Complete (2026-08-06)** | PR #131 merged at `685d3b4f4088a172551f8c844a89f5dee9469430`; exact accepted Head `90165cace4625c0f27616b3e1b9871bcb6a10186`; CI run `31010166558`; rebuilt real-terminal acceptance passed; TUI-044 Complete; ADR-056 Accepted; Issue #119 completed. Issue #136 remains independent and non-blocking. |
| I202 | Dashboard Availability In The Logo Prefix | **Complete (2026-08-14)** | Completion Commit `6d3f85ea9f7e76f617ec9716f17ecdd0f9dd0772`; PR #230 merged as `e0cc782a475c2e5baceb31f2a125f1e268af7ecf`; CI `31775126382`, approval `5290402214`, real-terminal acceptance and CAS `5290414997` passed. SEC-002 owns the unclaimed token-delivery residual. |
| I170 | Windows Workspace Validation Unblocker | Complete (2026-08-01) | PR #126 squash-merged at `592254d73a98166df48da0139a02df67e9cd2cd6`; exact implementation Head `8cfe8edb2dbda581244f583fb809591391a54298`; CI run `30705366763`; walkthrough artifact `8820174164`; TOOL-023-A/C Complete; ADR-057 Accepted. |
| I176 | CLI Session Handler Decomposition | **Complete (2026-08-07)** | Completion Commit `1de3243d`; PR #159 merged at `37c557271b906664022476bd2775c5cd77f2b8ea`; exact-head CI `31160309818` passed Unix/Windows workspace, governance, remote owner reconciliation, installer fixture, and rebuilt CLI smoke. |
| I177 | Agent Session Custody Decomposition | **Complete (2026-08-07)** | Completion Commit `f505eea8` (squash merge of implementation `786aa571`); PR #162; exact-head CI `31166594367` passed Unix/Windows workspace, governance, remote owner reconciliation, installer fixture, and rebuilt CLI smoke. |
| I178 | Pending Submission Store Decomposition | **Complete (2026-08-07)** | Completion Commit `f92634803560dc50e0b15ca8d7d511e9928c983f` (squash merge of source implementation `c662a7e6`); PR #165; exact-head CI `31180591881` passed Unix/Windows workspace, governance, remote owner reconciliation, installer fixture, and rebuilt CLI smoke. |
| I179 | Core Tool Facade Decomposition | **Complete (2026-08-07)** | Completion Commit `dafc9be08736aee91e0f9cdd92e5226930808061` (squash merge of source implementation `63d494c5`); PR #168; exact-head CI `31189425069` passed Unix/Windows workspace, governance, remote owner reconciliation, installer fixture, and rebuilt CLI smoke. |
| I180 | Architecture Documentation Truth | **Complete (2026-08-08)** | Completion Commit `10cceec6aeb9089fe9c830355992c8fc60430d63` (squash merge of source implementation `fd8ac75d`); PR #171; exact-head CI `31238721507` passed Unix/Windows workspace, governance, remote owner reconciliation, installer fixture, and rebuilt CLI smoke. R04 remains excluded. |
| I181 | Native And Panic-Boundary Security Review | **Complete (2026-08-08)** | Completion Commit `aea26ad011af04396ab8588c9326d309538f31a2`; PR #174 exact head `12963970` passed CI `31255683335`, governance validation, and merge-time CAS. Review-only disposition; R04 implementation remains Partial. |
| I182 | Symbol Traversal Containment | **Complete (2026-08-09)** | Completion Commit `ae31242bdac4807599146bfb4847bcac52712bbf`; PR #177 exact source head `4b96882307173ded8264aa1c45cce129707ff65f` passed CI `31266112256`, independent review `5230395611`, and merge-time CAS. R04 remains Partial. |
| I190 | Change-Aware CI Routing | Complete (2026-08-12) | Completion Commit `a69ffa30afed16271885d4ef3d11931ab3189673`; reduced-probe Completion Commit `01721f683d0c09ad5f5f9e98360da15cd5155c48`; exact implementation CI `31560789644`, independent review `5262374485`, and reduced run `31564461023` passed. |

I169's accepted residuals remain explicit:

- Issue #136 owns direct `/delete` cleanup-failure recovery-command wording only;
- queue editing/reordering, persistent cross-Session steering, retry of a started terminal Turn,
  broader shutdown and general persistent tasks remain separately owned;
- no release or REL-002 readiness claim is made.

I170's accepted residuals remain explicit:

- timeout cleanup is guaranteed for the direct shell child, not the complete descendant tree;
- TOOL-023-B still owns timeout default/configuration;
- a PowerShell lexer/parser, PowerShell 7 selection and Job Object lifecycle require separate decisions.

## Recent Non-Terminal / Completed Context

| ID | State | Notes |
|---|---|---|
| I242 | Complete / Closed | PERM-007-E security decision; ADR-069 accepted. Completion Commit `8c570f84`; PR #457 merged as `3e423259`. |
| I241 | Complete / Closed | PERM-007-E bounded model-first triage merged via PR #460 (`b7735ef8`); exact-head CI `33475638936` and independent review `5489739524` passed. |
| I243 | Complete / Closed | PERM-007-F0 decision-only shell classifier context/precedence contract; ADR-070 Accepted. Completion Commit `cc4f22e5`; I244 remains separately blocked/unclaimed. |
| I244 | Complete / Closed | PERM-007-F generic shell auto-classifier completion commits `4342caa6`, `63358c8a`, and `6bcc8eca`; PR #473 merged as `11c6dc28` after CI `33744161881`, independent approval `5525279657`, real-TUI acceptance, and CAS. |
| I245 | v0.9.0 GitHub And Crates.io Publication | Complete / Closed | Completion Commit `fad6e24e`; GitHub workflow `33825995467`, 20 crates.io packages and external CLI/runtime acceptance completed. |
| I168 | Complete (2026-07-30) | Provider terminal outcome integrity; completion commit `86262d02`. |
| I167 | Complete (2026-07-29) | Approval option contrast; implementation `3356aac`. |
| I166 | Complete (2026-07-28) | Interrupt shortcut reliability; automated and maintainer Alacritty acceptance passed. |
| I165 | Complete (2026-07-28) | Growing conversation composer continuity; all human acceptance cases passed. |
| I164 | Paused (2026-07-28) | Startup-inline target superseded; no Completion Commit. |
| I163 | Complete (2026-07-28) | Policy-controlled linked skill discovery. |
| I157 | Complete (2026-07-30 correction) | Provider removal/credential clear stale-snapshot concurrency correction. |
| I156 | Complete (2026-07-27) | Narrow-viewport and resize robustness; maintainer Alacritty walkthrough passed. |

## I169 Completion Evidence

- [x] activated from the recorded current-main architecture baseline;
- [x] recovery PR #120 and its branch remained immutable;
- [x] structured transaction, journal, lifecycle, Scheduler, exact-request and replay behavior implemented;
- [x] independent review findings remediated;
- [x] exact accepted Head `90165cace4625c0f27616b3e1b9871bcb6a10186` passed CI `31010166558`;
- [x] rebuilt release binary completed the real-terminal A/B/C, restart, fork, delete and recovery walkthrough;
- [x] PR #131 merged at `685d3b4f4088a172551f8c844a89f5dee9469430`;
- [x] TUI-044 marked Complete and ADR-056 marked Accepted;
- [x] Issue #119 closed as completed;
- [x] Issue #136 retained as a separately owned non-blocking residual.

## History

The prior full iteration registry and non-terminal inventory remain available at:

- [`ITERATIONS-INDEX-pre-I170-closeout-2026-08-01.md`](ITERATIONS-INDEX-pre-I170-closeout-2026-08-01.md)

Individual plans and completion records remain under `docs/iterations/`; this compact index does not
replace or rewrite them.

### TUI-062 / I289 Closeout — 2026-10-03

Complete / Closed; owner Completion Commit `1226f313e7136f4b2a3d8db6f9179c4ed52072e1` (#628 merge). Full preflight, CI `37115859644`, exact-head Agent review and maintainer native acceptance passed. No remaining slice residuals.

I300 Auto prerequisite amendment (2026-10-23): the governance candidate proposes
only shared prepared-command assessment and Pull integration before T7 activation.
It is ineffective until target-branch merge. I300 remains Active; PERM-007-H's
remaining full built-in coverage stays unclaimed and subsequent. See the I300
owner for scope, acceptance and complete active/review/planned inventory.


## Historical I306 Review — 2026-10-28

[I306](I306-provider008a-openai-responses.md) / [PROVIDER-008-A](../backlog/active/PROVIDER-008-A-openai-responses-protocol.md)
is Review / Claimed after code #749 (`60e27eb6`) and catalog #775 (`6af8654c`) merged.
CI3498/CI3509 each passed all eight jobs with exact-head technical review and CAS.
Code #792 and the separate data stage add 45 reviewed HTTP model endpoint pairs; seven Copilot
endpoints remain unreviewed for vendor auth/transport, while four WSS records are excluded Realtime.
Owner acceptance and #748 closure remain pending; parent #724 and unclaimed B/C/D are not Complete.


## Current I306 Complete — 2026-10-29

[I306](I306-provider008a-openai-responses.md) and its child-A owner are Complete / Closed,
with existing implementation `dd6c5f82ed88cc963b47758dee06fa506cb407a1` (#803) and earlier
merged evidence. Full child acceptance, all 52 reviewed HTTP endpoint pairs, CI3570 8/8 and
independent technical review are recorded owner-first. #748 closes after this closure merges.
All four child implementations are merged, ending with Bedrock #1009.

## I310 Gemini — 2026-10-30

[I310](I310-provider008b-google-gemini.md) is Complete / Closed for #810.
Completion Commit `dbcf6163f34d73def923484ad409814fd4a98039` (#838), exact-head CI4046 all eight
jobs passed, independent technical/document review and merge CAS recorded in the owner.
All four child implementations are merged, ending with Bedrock #1009.

## PROVIDER-008-D / I332

Bedrock #985 / I332 Complete / Closed via #1009. Completion Commit: 1745cd3c4d29dd375e680822ffc86f9cc6a3379e. All four #724 protocol families are complete.

## PROVIDER-003-A / I336

Complete / Closed. ADR-108 and its threat model merged in #1020 (2dcbfb6090aaae3f2f94e5930d28bb56698eea3d) after independent Agent security review and exact-head CI4606 (four applicable jobs passed, four scope skips). #1021 records the sole maintainer’s authorization. Parent #132 remains open for separately claimed implementation slices B–G.

## PROVIDER-003-B / I338

[I338](I338-provider003b-shared-credential-lifecycle.md) / [Owner](../backlog/active/PROVIDER-003-B-shared-credential-lifecycle.md) / [#1024](https://github.com/wjhuang88/talos/issues/1024): Complete / Closed. Shared credential lifecycle implemented in #1034; Completion Commit: 566a6cf121df1f432c3b48c705f495af9858640e. Exact implementation head afc4a5b1db419b290adec19bb15f1f630e75bbdc, CI4749 attempt 1: 11/11 successful. C owns final-request authorization and bounded HTTP replay; D–G own provider acquisition/signing. Parent #132 remains open.

## PROVIDER-003-C / I340 / #1063

[Owner](../backlog/active/PROVIDER-003-C-final-request-authorization.md) / [I340](I340-provider003c-final-request-authorization.md) / [#1063](https://github.com/wjhuang88/talos/issues/1063) **Complete / Closed**. Final request authorization and bounded replay shipped in #1089. Completion Commit: 7f7e123afe7287866a775318cbda1f04de6e7c68. Parent #132 remains open for D–G.

## TUI-055 / #280

[I341](I341-tui-narrow-table-layout.md) completed in #1073 and shipped in v0.11.0. Completion commit `09a5d0437`.

[I353 Session context provenance and SDK admission](I353-session-context-and-sdk-admission.md) — Complete. #1199 and #1197 delivered #612 and #614.

[I354 STORE-002 conformance](I354-store-002-conformance.md) — Complete. #1205 and #1206 delivered F for #670.

[I358 standalone desktop helper](I358-computer-helper.md) — COMPUTER-001-D / #1192, complete via #1219 (mock helper).
[I359 Linux desktop backend](I359-computer-linux.md) — COMPUTER-001-F / #1192. Complete. Linux AT-SPI inventory and focus-race checks in #1239 and #1263.

[I360 Windows and macOS desktop backend](I360-computer-cua.md) — COMPUTER-001-E / #1192. Complete. Standalone Windows and macOS results in #1264 and #1266. The standalone helper exited during real Windows logoff in #1267.

[I361 operator-selected native Git trust study](I361-operator-selected-native-git.md) — HOST-TRUST-002 / #1241, activation via #1245. Complete / Closed upon owner-first closeout publication; #1248 merged; Completion Commit `0feec6746e0bd9d252e550bf1b0fe653958d3102`; CI #5537; maintainer accepted documentary research only, A retained, B production NOT APPROVED; #919 Open.

[I362 Explicit computer executor composition](I362-computer-composition.md) — COMPUTER-001-G / #1192. Complete. Explicit entry points in #1260 and installed Linux interaction in #1483.

## I363 legacy Git command approval

[I363](I363-legacy-git-command-approval.md) / #1268 proposes a new approval objective. Claim effective upon governance merge. ADR acceptance, implementation and native acceptance pending. #919 remains open under I324.

## I365 portable language archive

[I365](I365-portable-language-archive.md) / [PLUGIN-002-C](../backlog/active/PLUGIN-002-C-language-archive.md) completed #1291 (257f805c8) for shared offline schema 2 archive validation under #1189.

## I366 signed offline Bundle installation

[I366](I366-signed-offline-installation.md) / [PLUGIN-002-D](../backlog/active/PLUGIN-002-D-signed-offline-installation.md) completed [#1295](https://github.com/wjhuang88/talos/pull/1295) (ea5d19343) for signed offline candidate installation and rollback under #1189.

## I367 single TBND distribution format

[I367](I367-tbnd.md) / [PLUGIN-002-E](../backlog/active/PLUGIN-002-E-tbnd.md) completed [#1299](https://github.com/wjhuang88/talos/pull/1299) (21ef9304e) under #1189.

## I368 on-demand language download

[I368](I368-language-download.md) / [PLUGIN-002-F](../backlog/active/PLUGIN-002-F-language-download.md) completed [#1302](https://github.com/wjhuang88/talos/pull/1302) (1bc2de430) for operator-approved retrieval and inactive installation of one language under #1189.

## I369 local discovery and diagnostics

[I369](I369-local-discovery.md) / [PLUGIN-002-G](../backlog/active/PLUGIN-002-G-local-discovery.md) completed [#1308](https://github.com/wjhuang88/talos/pull/1308) (bd79e39e) for read-only discovery in CLI, TUI, live Desktop and the opt-in SDK under #1189.

## I370 explicit language routing

[I370](I370-explicit-language-routing.md) / [LANG-004-A](../backlog/active/LANG-004-A-explicit-language-routing.md) completed [#1310](https://github.com/wjhuang88/talos/pull/1310) (`d48d7c44`) for explicit mixed-language TUI highlighting and symbol tools under #616.

## I371 CLI language routing

[I371](I371-cli-language-routing.md) / [LANG-004-B](../backlog/active/LANG-004-B-cli-language-routing.md) completed explicit CLI routing under #616 in [#1313](https://github.com/wjhuang88/talos/pull/1313) at `faa9a16d`.

## I372 Local language capabilities

[I372](I372-language-capabilities.md) / [LANG-004-C](../backlog/active/LANG-004-C-language-capabilities.md) completed [#1315](https://github.com/wjhuang88/talos/pull/1315) (725841d7) for read-only language identity and build diagnostics under #616.

## I373 Manage local Bundle exclusions

[I373](I373-bundle-policy.md) / [PLUGIN-002-J](../backlog/active/PLUGIN-002-J-bundle-policy.md) completed in [#1317](https://github.com/wjhuang88/talos/pull/1317) at `1ae574ee` for explicit operator changes to one managed Bundle exclusion under #1189.

## I374 Use installed languages in one session

[I374](I374-managed-language-session.md#acceptance-on-2026-12-14) / [PLUGIN-002-K](../backlog/active/PLUGIN-002-K-managed-language-session.md#acceptance-on-2026-12-14) completed in [#1320](https://github.com/wjhuang88/talos/pull/1320) at `a7e65467` under #1189.

## I375 Uninstall one managed Bundle

[I375](I375-managed-bundle-uninstall.md#acceptance-on-2026-12-15) / [PLUGIN-002-L](../backlog/active/PLUGIN-002-L-managed-bundle-uninstall.md#acceptance-on-2026-12-15) completed in [#1323](https://github.com/wjhuang88/talos/pull/1323) at `28013c37` under #1189 for confirmed uninstall, version leases and recovery.

## I376 Remember local language revocation

[I376](I376-managed-language-revocation.md) / [PLUGIN-002-M](../backlog/active/PLUGIN-002-M-managed-language-revocation.md) completed in [#1340](https://github.com/wjhuang88/talos/pull/1340) at `e805d3f5` under #1189 and [ADR-127](../decisions/127-managed-language-revocation.md). See the [acceptance](I376-managed-language-revocation.md#acceptance-on-2026-12-15).

## Vertex ADC integration (I424)

[PROVIDER-003-F](../backlog/active/PROVIDER-003-F-vertex-adc.md) / [I424](I424-vertex-adc.md) / [#1539](https://github.com/wjhuang88/talos/issues/1539) — Complete / Closed. #1541 merged at `ee5a8194` after CI #6536. File ADC uses shared leases and final admission. Metadata remains opt-in. Parent #132 stays open.

## Bedrock credential integration (I447)

[PROVIDER-003-E](../backlog/active/PROVIDER-003-E-bedrock-credentials.md) / [I447](I447-bedrock-credentials.md) / [#1638](https://github.com/wjhuang88/talos/issues/1638) — In Progress / Claimed and Active only on merge of #1639. Bedrock credential resolution and final SigV4 admission. Parent #132 stays open.
