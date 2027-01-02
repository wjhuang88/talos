[PROVIDER-010](backlog/active/PROVIDER-010-streamed-tool-recovery.md) / [I448](iterations/I448-streamed-tool-recovery.md) / [#1641](https://github.com/wjhuang88/talos/issues/1641) · Complete / Closed. One bounded correction with preserved receipts and redacted SDK evidence in [PR #1646](https://github.com/wjhuang88/talos/pull/1646) at `58d7e2a92`. [Required reads](backlog/active/PROVIDER-010-streamed-tool-recovery.md#required-reads).

[PROMPT-002](backlog/active/PROMPT-002-task-continuity.md) · [I422](iterations/I422-system-prompt.md) · [#1536](https://github.com/wjhuang88/talos/issues/1536) · Complete / Closed via [#1548](https://github.com/wjhuang88/talos/pull/1548) at `38e5f26b7` under claim #1537. The shared prompt follows tool visibility and notebook scope. Paired observations include missed facts and competing answers. [Required reads](backlog/active/PROMPT-002-task-continuity.md#required-reads).

[I421](iterations/I421-notebook.md) · [MEM-012](backlog/active/MEM-012-evolving-memory-experience.md) / [#475](https://github.com/wjhuang88/talos/issues/475) · Complete / Closed via [#1531](https://github.com/wjhuang88/talos/pull/1531) at `6310b9a3c` under claim #1525. [Pages](backlog/active/MEM-012-B-pages.md) and [hosts](backlog/active/MEM-012-C-hosts.md) implement the [ADR-161](decisions/161-model-managed-notebook.md) transition with MEM-010 and MEM-011. The opt-in notebook supports a host-supplied SDK store. Release requires 0.13 or later. [Required reads](backlog/active/MEM-012-evolving-memory-experience.md#required-reads).

[WEB-007-G](backlog/active/WEB-007-G-browser-session.md) / [#452](https://github.com/wjhuang88/talos/issues/452) · [I420](iterations/I420-browser-session.md#verified-merge) · **Complete** in [#1526](https://github.com/wjhuang88/talos/pull/1526) at `51195ea10`. Verified the optional Linux x86_64 Browser session. The parent stays open. [Required reads](backlog/active/WEB-007-G-browser-session.md#required-reads).

[CI workflow gates](tasks/2026-12-26-ci-workflow-gates.md) · **Complete** in [#1528](https://github.com/wjhuang88/talos/pull/1528) at `cfd4ad0c0`. Failed prerequisites block dependent tests. Only verified PR results qualify for reuse.

[COMPUTER-005](backlog/active/COMPUTER-005-gnu-musl-helper.md) / [I418](iterations/I418-computer-gnu-musl.md) / [#1512](https://github.com/wjhuang88/talos/issues/1512) · Explicit static musl helper selection by Linux GNU embedding hosts. **Complete** in [#1515](https://github.com/wjhuang88/talos/pull/1515) at `79d2f0c41`. Default selection stays strict. [Required reads](backlog/active/COMPUTER-005-gnu-musl-helper.md#required-reads).

[MEM-013](backlog/active/MEM-013-single-turn-compaction.md) / [#1550](https://github.com/wjhuang88/talos/issues/1550) · [I426](iterations/I426-single-turn-compaction.md) · Complete / Closed via [#1559](https://github.com/wjhuang88/talos/pull/1559) at `3173bdbc9` under #1553. Recover space from completed tool exchanges and continue a single long turn in the TUI and Rust SDK. [Required reads](backlog/active/MEM-013-single-turn-compaction.md#required-reads).

[COMPUTER-010](backlog/active/COMPUTER-010-visual.md) / [#1650](https://github.com/wjhuang88/talos/issues/1650) · [I450](iterations/I450-computer-visual.md) · Review / Claimed under #1651. #1652 merged. Installed client checks partial. [Required reads](backlog/active/COMPUTER-010-visual.md#required-reads).

[COMPUTER-009](backlog/active/COMPUTER-009-unix-actions.md) / [#1629](https://github.com/wjhuang88/talos/issues/1629) · Complete / Closed. [I445](iterations/I445-unix-computer-actions.md#verified-merge) · Linux and macOS semantic actions in [PR #1631](https://github.com/wjhuang88/talos/pull/1631) at `ed610f78e`. [Required reads](backlog/active/COMPUTER-009-unix-actions.md#required-reads).

[COMPUTER-008](backlog/active/COMPUTER-008-task-observation.md) / [#1583](https://github.com/wjhuang88/talos/issues/1583) · Complete / Closed. [I436](iterations/I436-computer-actions.md) · [PR #1608](https://github.com/wjhuang88/talos/pull/1608) at `f70cf124e`. Verified Windows x64 tasks in TUI and SDK chat. [Required reads](backlog/active/COMPUTER-008-task-observation.md#required-reads).

[COMPUTER-007](backlog/active/COMPUTER-007-task-package-target.md) / [I430](iterations/I430-computer-task-target.md#verified-merge) / [#1568](https://github.com/wjhuang88/talos/issues/1568) · Complete / Closed. [PR #1570](https://github.com/wjhuang88/talos/pull/1570) at `f358b48bb` added host-only static musl selection for Rust tasks. Verified both GNU architectures and the merged SDK. Default setup and TUI stay strict.

[COMPUTER-006](backlog/active/COMPUTER-006-task-access.md) / [#1546](https://github.com/wjhuang88/talos/issues/1546) · [I427](iterations/I427-computer-tasks.md#verified-merge) · Complete / Closed via [#1561](https://github.com/wjhuang88/talos/pull/1561) at `472b986a0` under claim #1555. Task-based application selection and approval in ordinary TUI chat and the Rust SDK. [Required reads](backlog/active/COMPUTER-006-task-access.md#required-reads).

[CI-001](backlog/active/CI-001-ci-reliability-follow-up.md) / [#1543](https://github.com/wjhuang88/talos/issues/1543) · [W1–W6](tasks/2027-01-01-ci-workspace-validation.md) Review / Claimed under #1656. Eight performance limits passed. Main verification pending. Windows Desktop timeouts, Action versions and script extraction remain Intake / Unclaimed. [Required reads](backlog/active/CI-001-ci-reliability-follow-up.md#required-reads).

[OHOS-001](backlog/active/OHOS-001-build-support.md) / [#1514](https://github.com/wjhuang88/talos/issues/1514) is in Intake and unclaimed for OHOS build support. [Required reads](backlog/active/OHOS-001-build-support.md#required-reads).

[OBS-003](backlog/active/OBS-003-automation-traces.md) / [I449](iterations/I449-automation-traces.md) / [#1632](https://github.com/wjhuang88/talos/issues/1632) · Complete / Closed. Verified the standalone Rust recorder across retry, lost response and process recovery in [PR #1649](https://github.com/wjhuang88/talos/pull/1649) at `20c1d8b6e`. [Required reads](backlog/active/OBS-003-automation-traces.md#required-reads).

[TOOL-036](backlog/active/TOOL-036-command-output-retention.md) / [#1614](https://github.com/wjhuang88/talos/issues/1614) · Complete / Closed through [#1621](https://github.com/wjhuang88/talos/pull/1621) at [`1c99a66f5`](https://github.com/wjhuang88/talos/commit/1c99a66f57842a1473b78497a0f3524dd15e3cd0). [I444](iterations/I444-command-output-retention.md) verified that built-in tools and SDK wrappers can finish reading a captured report without replay. [Required reads](backlog/active/TOOL-036-command-output-retention.md#required-reads).

[TOOL-032](backlog/active/TOOL-032-windows-powershell-output.md) / [#1516](https://github.com/wjhuang88/talos/issues/1516) · Redirected Windows PowerShell 5.1 diagnostics. [I419](iterations/I419-command-utf8.md) · **Complete** in [#1522](https://github.com/wjhuang88/talos/pull/1522) at `af1c393f6`. [Required reads](backlog/active/TOOL-032-windows-powershell-output.md#required-reads).

[TOOL-035](backlog/active/TOOL-035-native-text-defaults.md) · [I440](iterations/I440-native-text-defaults.md) · Complete / Closed. Windows PowerShell text defaults verified in [#1604](https://github.com/wjhuang88/talos/pull/1604) at `3ae628a9b`. Follow-up to [#1557](https://github.com/wjhuang88/talos/issues/1557). [Required reads](backlog/active/TOOL-035-native-text-defaults.md#required-reads).

[TOOL-034](backlog/active/TOOL-034-powershell-native-pipeline.md) / [#1557](https://github.com/wjhuang88/talos/issues/1557) · Complete / Closed. [I434](iterations/I434-powershell-native-pipeline.md) · Windows PowerShell native UTF-8 and shell status verified in [#1591](https://github.com/wjhuang88/talos/pull/1591) at `f3a87ddfe`. [Required reads](backlog/active/TOOL-034-powershell-native-pipeline.md#required-reads).

[TOOL-033](backlog/active/TOOL-033-utf8-capture-boundaries.md) / [#1517](https://github.com/wjhuang88/talos/issues/1517) · UTF-8 at shell and exec capture boundaries. [I419](iterations/I419-command-utf8.md) · **Complete** in [#1522](https://github.com/wjhuang88/talos/pull/1522) at `af1c393f6`. [Required reads](backlog/active/TOOL-033-utf8-capture-boundaries.md#required-reads).

[COMPUTER-004](backlog/active/COMPUTER-004-musl-download.md) / [#1496](https://github.com/wjhuang88/talos/issues/1496) · [I415](iterations/I415-computer-musl.md) is **Complete** in [#1498](https://github.com/wjhuang88/talos/pull/1498) at [`e3a2384b`](https://github.com/wjhuang88/talos/commit/e3a2384b7cf68796823d6f4ef83690efbea39b3d). Request the matching Linux musl package with `/computer enable`. [Required reads](backlog/active/COMPUTER-004-musl-download.md#required-reads).

[COMPUTER-003](backlog/active/COMPUTER-003-platform-host.md) / [#1492](https://github.com/wjhuang88/talos/issues/1492) · [I413](iterations/I413-computer-platforms.md) is **Complete** in [#1494](https://github.com/wjhuang88/talos/pull/1494) at [`83d4262f`](https://github.com/wjhuang88/talos/commit/83d4262f34b5f5420d242d95e79df95a6f90d1c6). Select a local Computer package on Windows or macOS in CLI and TUI. [Required reads](backlog/active/COMPUTER-003-platform-host.md#required-reads).

[COMPUTER-002](backlog/active/COMPUTER-002-tui-session.md) / [#1486](https://github.com/wjhuang88/talos/issues/1486) · [I412](iterations/I412-tui-computer.md) is **Complete** for Linux x86_64 GNU in [#1490](https://github.com/wjhuang88/talos/pull/1490) at [`78570d5a`](https://github.com/wjhuang88/talos/commit/78570d5ab2eaf43a8aa6bd1b89d310fd1cdae35e). Choose a Linux application and approve Computer operations in ordinary TUI chat. [Required reads](backlog/active/COMPUTER-002-tui-session.md#required-reads).

[SESSION-012](backlog/active/SESSION-012-reopen-parallel-tools.md) / [#1463](https://github.com/wjhuang88/talos/issues/1463) is **Complete** in [I408](iterations/I408-reopen-parallel-tools.md). [#1468](https://github.com/wjhuang88/talos/pull/1468) merged at [`2b3e3724`](https://github.com/wjhuang88/talos/commit/2b3e37245361d02818120a70f8d81fbd94fe1cd3). Reopened sessions retain recorded calls and results without replay.

[I390](iterations/I390-rmcp-upgrade.md) completed in [#1397](https://github.com/wjhuang88/talos/pull/1397) at `bae81dce` under claim #1395. The workspace and both external fixtures use rmcp 3.15.0.

[PROVIDER-009](backlog/active/PROVIDER-009-openai-sse-tool-call-identity.md) / [#1427](https://github.com/wjhuang88/talos/issues/1427) is **Complete** in [I402](iterations/I402-chat-tool-identity.md#acceptance-on-2026-12-21). [#1440](https://github.com/wjhuang88/talos/pull/1440) merged at [`4bb0c800`](https://github.com/wjhuang88/talos/commit/4bb0c800e15eac5643222c4503324d734ee3b929). Chat Completions preserves tool IDs and names across empty continuations.

[SEARCH-001-M](backlog/active/SEARCH-001-M-provider-plugins.md) / [#1392](https://github.com/wjhuang88/talos/issues/1392) is in Intake and unclaimed under #624. Reuse #1189 for delivery. No provider or network authorization.

[SEARCH-001-M2-A](backlog/active/SEARCH-001-M2-A-offline-contract.md) / [I414](iterations/I414-search-offline-contract.md) completed offline Search contract verification under [#1392](https://github.com/wjhuang88/talos/issues/1392). Implemented in [#1499](https://github.com/wjhuang88/talos/pull/1499). No live delegation.

[SEARCH-001-M2-B](backlog/active/SEARCH-001-M2-B-offline-wasm.md) / [I416](iterations/I416-search-offline-wasm.md) completed offline WASM isolation evaluation under [#1392](https://github.com/wjhuang88/talos/issues/1392) in [#1503](https://github.com/wjhuang88/talos/pull/1503). NO-GO for live delegation; M2 remains open.

[SEARCH-001-M2-C](backlog/active/SEARCH-001-M2-C-offline-observation.md) / [I417](iterations/I417-search-offline-observation.md) is Cancelled / Closed by scope reduction under [#1392](https://github.com/wjhuang88/talos/issues/1392). Independent observation remains inconclusive. Live delegation remains NO-GO.

[SEARCH-001-M2-H](backlog/active/SEARCH-001-M2-H-wasm-bridge.md) / [I446](iterations/I446-search-wasm-bridge.md) is Complete / Closed for the offline WASM bridge in [#1642](https://github.com/wjhuang88/talos/pull/1642). M2 remains open. Live delegation stays NO-GO.

[SEARCH-001-M2-I](backlog/active/SEARCH-001-M2-I-offline-matrix.md) / [I451](iterations/I451-search-matrix.md) is Active / Claimed on merge of [#1662](https://github.com/wjhuang88/talos/pull/1662) for offline conformance only. Live delegation stays NO-GO.

[SEARCH-001-M2-G](backlog/active/SEARCH-001-M2-G-parser-adapter.md) / [I441](iterations/I441-search-parser-adapter.md) is Complete / Closed for offline parser conformance in [#1625](https://github.com/wjhuang88/talos/pull/1625). M2 remains open. Live delegation stays NO-GO.

[SEARCH-001-M2-F](backlog/active/SEARCH-001-M2-F-host-parity.md) / [I435](iterations/I435-search-host-parity.md) is Complete / Closed for offline host checks in [#1588](https://github.com/wjhuang88/talos/pull/1588). M2 remains open. Live delegation stays NO-GO.

[SEARCH-001-M2-E](backlog/active/SEARCH-001-M2-E-proxy-budget.md) / [I428](iterations/I428-search-proxy-budget.md) is Complete / Closed for offline proxy budget parity in [#1573](https://github.com/wjhuang88/talos/pull/1573). M2 remains open. Live delegation stays NO-GO.

[SEARCH-001-M2-D](backlog/active/SEARCH-001-M2-D-offline-dispatch.md) / [I423](iterations/I423-search-offline-dispatch.md) is Complete / Closed for offline dispatch in [#1545](https://github.com/wjhuang88/talos/pull/1545). M2 and #1392 stay open. Live delegation stays NO-GO.

[SEARCH-001-M1](backlog/active/SEARCH-001-M1-search-plugin-design.md) / [I405](iterations/I405-search-plugin-design.md) completed the [offline proposal](https://github.com/wjhuang88/talos/pull/1475) at [a1ddb0e4](https://github.com/wjhuang88/talos/commit/a1ddb0e4b35adb9b92edf5702cf2ab325ae88d9d). [#1392](https://github.com/wjhuang88/talos/issues/1392) remains open. No live delegation.

[TOOL-031](backlog/active/TOOL-031-redirect-confirmation.md) / [#1389](https://github.com/wjhuang88/talos/issues/1389) is **Complete** in [#1404](https://github.com/wjhuang88/talos/pull/1404) at [`79dbe4e6`](https://github.com/wjhuang88/talos/commit/79dbe4e6ebc1bdd1d5d2f9dde4a73a7f5934f31e). Each ordinary tool HTTP 302 requires a fresh user decision. Official package downloads keep their own policy. [I391 verification](iterations/I391-confirm-http-redirect.md#acceptance-on-2026-12-18).

[I386](iterations/I386-repeated-tool-calls.md) / [AGENT-006](backlog/active/AGENT-006-repeated-tool-calls.md) / #1375 completed in #1377 (`50d8a79c`). Allow twenty consecutive identical calls. A different request restarts the count.

[TOOL-030](backlog/active/TOOL-030-windows-console-visibility.md) / [#1363](https://github.com/wjhuang88/talos/issues/1363) uses [I384](iterations/I384-windows-console-visibility.md) to verify Windows command focus in GUI hosts. Complete via #1368. Local Windows verification passed. [Required reads](backlog/active/TOOL-030-windows-console-visibility.md#required-reads).

[I380](iterations/I380-language-mirror.md) / [PLUGIN-002-N](backlog/active/PLUGIN-002-N-language-mirror.md) / #1189 covers one approved alternate for an explicit language download. Completed with [implementation #1350](https://github.com/wjhuang88/talos/pull/1350) at `3f654982` under claim [#1345](https://github.com/wjhuang88/talos/pull/1345). Regional publication and mainland network trials remain open.

[I389](iterations/I389-github-releases.md) / [PLUGIN-002-R](backlog/active/PLUGIN-002-R-github-releases.md) completed in [#1396](https://github.com/wjhuang88/talos/pull/1396) at `807396b4` under claim #1391 for GitHub Releases as the initial official channel under #1189. [Plugin #81](https://github.com/wjhuang88/talos-plugins/issues/81) defers other platforms.

[I379](iterations/I379-windows-child-environment.md) / [TOOL-029](backlog/active/TOOL-029-windows-child-environment.md) / #1341 completed in [#1347](https://github.com/wjhuang88/talos/pull/1347) at `c74e4094`. Windows launches skip private inherited entries and preserve drive directories.

[PLUGIN-002-AE](backlog/active/PLUGIN-002-AE-direct-releases.md) / [I406](iterations/I406-direct-releases.md) under #1189 is **Complete** in [#1451](https://github.com/wjhuang88/talos/pull/1451) at [`56b45f39`](https://github.com/wjhuang88/talos/commit/56b45f39cbb36f14336d3860eb6c740c4685838a). Direct GitHub Release language installation and producer transfer closed claim [#1448](https://github.com/wjhuang88/talos/pull/1448). [Required reads](backlog/active/PLUGIN-002-AE-direct-releases.md#required-reads).

[PLUGIN-003](backlog/active/PLUGIN-003-publisher-trust.md) / [#1447](https://github.com/wjhuang88/talos/issues/1447) is Deferred / Unclaimed. [PLUGIN-002-AD](backlog/active/PLUGIN-002-AD-signed-store-locks.md) / [I404](iterations/I404-signed-store-locks.md) is paused. Claim #1444 is released with [#1445](https://github.com/wjhuang88/talos/pull/1445) retained as a draft. [Additional channels](https://github.com/wjhuang88/talos-plugins/issues/81) remain deferred.

[PLUGIN-002-AC](backlog/active/PLUGIN-002-AC-released-language-check.md) / [I403](iterations/I403-released-language-check.md) is **Complete** under #1189 in [#1443](https://github.com/wjhuang88/talos/pull/1443) at [321c7f78](https://github.com/wjhuang88/talos/commit/321c7f78d88a162d47eea3e2b06039ec830afc2b). The offline host check verified both public previews without guest sources. I406 subsequently verified replacement and restoration using the ordinary builds and retired the duplicate producer.

[PLUGIN-002-AB](backlog/active/PLUGIN-002-AB-preview-publisher-review.md) / [I401](iterations/I401-preview-publisher-review.md) is **Complete** under #1189 in [#1437](https://github.com/wjhuang88/talos/pull/1437) at [a4846cde](https://github.com/wjhuang88/talos/commit/a4846cdefc5c868303d6ef8d26e0b049cd864cd7). The two offline preview grants leave installed trust empty. The grants remain separate from I406 direct installation.

[PLUGIN-002-AA](backlog/active/PLUGIN-002-AA-portable-history.md) / [I400](iterations/I400-portable-history.md) is **Complete** under #1189 in [#1433](https://github.com/wjhuang88/talos/pull/1433) at [`cee0b435`](https://github.com/wjhuang88/talos/commit/cee0b435ea7a59019a6cf891eca54f8017e19bd3). Talos refuses a new portable version beyond the 64-directory uninstall limit.

[PLUGIN-002-Z](backlog/active/PLUGIN-002-Z-wasm-cancellation.md) / [I399](iterations/I399-wasm-cancellation.md) is **Complete** under #1189 in [#1431](https://github.com/wjhuang88/talos/pull/1431) at [`336ff24c`](https://github.com/wjhuang88/talos/commit/336ff24ce0bef5598b92e6215f4032054a12f2ca). The Kit can cancel one WASM language probe.

[PLUGIN-002-Y](backlog/active/PLUGIN-002-Y-tui-snapshots.md) / [I398](iterations/I398-tui-snapshots.md) is **Complete** under #1189 in [#1425](https://github.com/wjhuang88/talos/pull/1425) at [`413149d4`](https://github.com/wjhuang88/talos/commit/413149d4f4c2dbaf3c3372256131c9ddf0b0473f). The TUI verifies the reviewed GitHub tag separately from the language package version. Publisher enrollment is deferred to #1447.

[PLUGIN-002-X](backlog/active/PLUGIN-002-X-helper-protocol.md) / [I397](iterations/I397-helper-protocol.md) is **Complete** under #1189 in [#1422](https://github.com/wjhuang88/talos/pull/1422) at [`4b02f1c3`](https://github.com/wjhuang88/talos/commit/4b02f1c30ac539d966f4655cb0101b28300cb747). Talos and the Kit check recorded helper exchanges offline. Live transport and recovery remain open.

[PLUGIN-002-W](backlog/active/PLUGIN-002-W-snapshot-download.md) / [I396](iterations/I396-snapshot-download.md) is **Complete** under #1189 in [#1420](https://github.com/wjhuang88/talos/pull/1420) at [`4862e234`](https://github.com/wjhuang88/talos/commit/4862e234e67c4d01938b4e3e43d5fabf6cf12089). A CLI download can select an exact GitHub snapshot and language version separately.

[PLUGIN-002-V](backlog/active/PLUGIN-002-V-refresh.md) / [I395](iterations/I395-bundle-refresh.md) is **Complete** under #1189 in [#1418](https://github.com/wjhuang88/talos/pull/1418) at [`46ee39e0`](https://github.com/wjhuang88/talos/commit/46ee39e05bfc83667637bc5384504c5f4148a9ca). The CLI can apply a signed renewal or withdrawal for one installed language.

[I394](iterations/I394-desktop-languages.md) / [PLUGIN-002-U](backlog/active/PLUGIN-002-U-desktop-languages.md) is **Complete** under #1189 in [#1409](https://github.com/wjhuang88/talos/pull/1409) at [`98a4322b`](https://github.com/wjhuang88/talos/commit/98a4322b9f1365ab241d16b24b508369a9e83abd). [Acceptance](iterations/I394-desktop-languages.md#acceptance-on-2026-12-18) covers installed languages in one Desktop task.

[I393](iterations/I393-sdk-languages.md) / [PLUGIN-002-T](backlog/active/PLUGIN-002-T-sdk-languages.md) is **Complete** under #1189 in [#1406](https://github.com/wjhuang88/talos/pull/1406) at [`ebd0f6bb`](https://github.com/wjhuang88/talos/commit/ebd0f6bbdb9b8871ab26652dbafaf5e02cba7bcc) for one explicitly approved runtime. [SDK acceptance](iterations/I393-sdk-languages.md#acceptance-on-2026-12-18).

[I392](iterations/I392-saved-languages.md) / [PLUGIN-002-S](backlog/active/PLUGIN-002-S-saved-languages.md) completed in [#1402](https://github.com/wjhuang88/talos/pull/1402) at `08d64ff0` under claim #1400 for saved CLI and TUI language choices under #1189. Installation alone keeps packages inactive.

[I378](iterations/I378-turn-tool-count.md) / [AGENT-004](backlog/active/AGENT-004-turn-tool-count.md) / #1336 is Complete in #1342 (`3e0e06f5`). The CLI finished 65 calls in one turn. Cancellation and repeated-call protection still work.

[TOOL-028](backlog/active/TOOL-028-tool-output-continuation.md) / [#1338](https://github.com/wjhuang88/talos/issues/1338) and [I383](iterations/I383-tool-output-continuation.md) completed in #1373 (`93b45517`). Large file reads and authorized command pages passed native checks. [Required reads](backlog/active/TOOL-028-tool-output-continuation.md#required-reads).

[I382](iterations/I382-installed-publisher.md) / [PLUGIN-002-O](backlog/active/PLUGIN-002-O-installed-publisher.md) / #1189 covers an offline publisher check for one installed language. Completed in [#1362](https://github.com/wjhuang88/talos/pull/1362) at `093d2a07` under claim #1360. The host table is empty.

[I381](iterations/I381-tool-failure-feedback.md) / [AGENT-005](backlog/active/AGENT-005-deterministic-tool-failures.md) / #1346 completed in [#1352](https://github.com/wjhuang88/talos/pull/1352) at `121567a2`. The threshold result explains the failure and the model can recover in the same turn.

[WORKSPACE-001](backlog/active/WORKSPACE-001.md) / #1487 — Intake / Unclaimed.

[DESKTOP-EXTRACT-001](backlog/active/DESKTOP-EXTRACT-001.md) / #1479 — Intake / Unclaimed.

[TUI-063 inline attachment markers](backlog/active/TUI-063-inline-attachment-markers.md) / [#1277](https://github.com/wjhuang88/talos/issues/1277) is **Complete** in [I410](iterations/I410-inline-attachment-markers.md). [#1482](https://github.com/wjhuang88/talos/pull/1482) merged at [`2a11183f`](https://github.com/wjhuang88/talos/commit/2a11183fa318713ff6ca6fc4070b706466d29750). The TUI keeps text and numbered images in order. Reopening a session restores the labels only.

## v0.11.7 / #1252

[Patch release owner](tasks/2026-12-10-v0117-publication.md). Release candidate in #1256.

[I357 managed desktop host](backlog/active/COMPUTER-001-C-host-admission.md) — COMPUTER-001-C complete; implementation merged in #1218.

[I356 desktop executor contract](backlog/active/COMPUTER-001-B-domain-contract.md) — COMPUTER-001-B complete; implementation merged in #1214.

## COMPUTER-001 / #1192 — managed computer use

[PLUGIN-002-C](backlog/active/PLUGIN-002-C-language-archive.md) / I365 completed #1291 (257f805c8) for offline portable language ZIP validation under #1189.

[PLUGIN-002-D](backlog/active/PLUGIN-002-D-signed-offline-installation.md) / I366 completed [#1295](https://github.com/wjhuang88/talos/pull/1295) (ea5d19343) for signed offline candidate installation and rollback under #1189.

[PLUGIN-002-E](backlog/active/PLUGIN-002-E-tbnd.md) / I367 completed [#1299](https://github.com/wjhuang88/talos/pull/1299) (21ef9304e) for the single `.tbnd` distribution format under #1189.

[PLUGIN-002-F](backlog/active/PLUGIN-002-F-language-download.md) / I368 completed [#1302](https://github.com/wjhuang88/talos/pull/1302) (1bc2de430) for operator-approved retrieval and inactive installation of one language under #1189. [First-run installation and language demand](backlog/active/PLUGIN-002-official-bundle-delivery.md#official-installation-and-language-demand) remain separate from activation and #616 routing.

[I388](iterations/I388-native-offline.md) / [PLUGIN-002-Q](backlog/active/PLUGIN-002-Q-native-offline.md) completed in [#1388](https://github.com/wjhuang88/talos/pull/1388) at `7b5bf2e8` for automatic host target selection, signed offline installation and inactive rollback under #1189. Claim [#1387](https://github.com/wjhuang88/talos/pull/1387) reached main at `95ebd8f5`. No process execution, device acceptance or production release.

[I387](iterations/I387-native-tbnd-inspection.md) / [PLUGIN-002-P](backlog/active/PLUGIN-002-P-native-tbnd-inspection.md) completed in [#1384](https://github.com/wjhuang88/talos/pull/1384) at `8a523ac3` under #1189 and claim [#1382](https://github.com/wjhuang88/talos/pull/1382). Inspect a native TBND against the expected target without installation or execution.

[PLUGIN-002-G](backlog/active/PLUGIN-002-G-local-discovery.md) / I369 completed [#1308](https://github.com/wjhuang88/talos/pull/1308) (bd79e39e) for read-only discovery in CLI, TUI, live Desktop and the opt-in SDK under #1189. Installed packages remain inactive.

[Interactive language demand](backlog/active/PLUGIN-002-H-interactive-language-demand.md) / [I385](iterations/I385-language-request.md) / #1189 completed in [#1372](https://github.com/wjhuang88/talos/pull/1372) at `aeed7cd5` under claim [#1369](https://github.com/wjhuang88/talos/pull/1369). Inspect one TUI language locally and require separate review and installation choices. The publisher table is empty. [First setup](backlog/active/PLUGIN-002-I-official-starter-installation.md) remains Intake / Unclaimed with an empty starter set.

[PLUGIN-002-J](backlog/active/PLUGIN-002-J-bundle-policy.md) / [I373](iterations/I373-bundle-policy.md) completed in [#1317](https://github.com/wjhuang88/talos/pull/1317) (1ae574ee) under #1189 for an explicit change to one local exclusion. No change to installed files, trust or live providers.

[PLUGIN-002-K](backlog/active/PLUGIN-002-K-managed-language-session.md#acceptance-on-2026-12-14) / [I374](iterations/I374-managed-language-session.md#acceptance-on-2026-12-14) completed in [#1320](https://github.com/wjhuang88/talos/pull/1320) at `a7e65467` under #1189 for explicit session use of installed Rust and Python.

[PLUGIN-002-L](backlog/active/PLUGIN-002-L-managed-bundle-uninstall.md#acceptance-on-2026-12-15) / [I375](iterations/I375-managed-bundle-uninstall.md#acceptance-on-2026-12-15) completed in [#1323](https://github.com/wjhuang88/talos/pull/1323) at `28013c37` under #1189 for confirmed uninstall, version leases and recovery.

[PLUGIN-002-M](backlog/active/PLUGIN-002-M-managed-language-revocation.md) / [I376](iterations/I376-managed-language-revocation.md) / #1189 completed in [#1340](https://github.com/wjhuang88/talos/pull/1340) at `e805d3f5`. Only the revoked language needs a new approval. [Acceptance](iterations/I376-managed-language-revocation.md#acceptance-on-2026-12-15).

[PLUGIN-002-A standalone WASM Test Kit](backlog/active/PLUGIN-002-A-wasm-testkit.md) completed stage 1 directory and WASM developer validation in #1282 (42e179c5).

[PLUGIN-002-B Test Kit binary distribution](backlog/active/PLUGIN-002-B-testkit-distribution.md) is Complete at `bd9248f79`. [v0.12.0-preview.2](https://github.com/wjhuang88/talos/releases/tag/v0.12.0-preview.2) includes five verified Kit binaries. [Plugin CI](https://github.com/wjhuang88/talos-plugins/actions/runs/50249060028) passed with the pinned Linux Kit. See I406 for the later migration.

[Computer owner](backlog/active/COMPUTER-001-managed-computer-use.md) / [#1192](https://github.com/wjhuang88/talos/issues/1192) is **Complete** for the agreed Linux host scope. [H](backlog/active/COMPUTER-001-H-managed-session.md) / [I411](iterations/I411-computer-session.md) completed in [#1483](https://github.com/wjhuang88/talos/pull/1483) at `0d67b7ae`. The installed CLI passed isolated Linux interaction and recovery checks. A Rust application exercised the backend in process. [Feasibility](backlog/active/COMPUTER-001-A-upstream-feasibility.md) completed in I355 (#1211). [PLUGIN-002](backlog/active/PLUGIN-002-official-bundle-delivery.md) / [#1189](https://github.com/wjhuang88/talos/issues/1189) is **Complete** for [direct language delivery and source transfer](backlog/active/PLUGIN-002-AE-direct-releases.md#acceptance-on-2026-12-22). Formal release and new macOS and Windows device acceptance belong to [plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10). Publisher trust is deferred to #1447 and platform selection to [plugin #81](https://github.com/wjhuang88/talos-plugins/issues/81).

## HOST-TRUST-001 / #1154 — external native-program trust research

[Owner](backlog/active/HOST-TRUST-001-external-native-program-trust.md) / [#1154](https://github.com/wjhuang88/talos/issues/1154): Complete / Closed upon owner-first closeout publication; #1157 effective, [I350 proposal](proposals/i350-external-native-program-trust-boundary.md), documentary research only; no operative policy or runtime implementation. #919 retains targeted compatibility scope and current refusal, A retained, B1/runtime NOT APPROVED. #1162 merged; Completion Commit `aeb65a55d338649edb2e851e61c55ea94a03ffba`; CI #5187 and independent documentary APPROVE; #919 Open, A retained, B1/runtime NOT APPROVED.

## INTEGRATION-002 / #623

[I349](iterations/I349-embedded-runtime-auto-review.md) Complete / Closed; implementation #1142, Completion Commit `4096be765c85bf535af95d72e76b4fbc6f661932`, published SDK 0.11.5 verified.

## Remote MCP session recovery / #1611

[MCP-004](backlog/active/MCP-004-remote-transport-recovery.md) / [#1611](https://github.com/wjhuang88/talos/issues/1611) · Complete / Closed through [#1619](https://github.com/wjhuang88/talos/pull/1619) at [`987282f7f`](https://github.com/wjhuang88/talos/commit/987282f7f7c9d329b293294f90fe9e6001d4c200). [I443](iterations/I443-mcp-remote-recovery.md) verified recovery without replay after possible delivery. [Required reads](backlog/active/MCP-004-remote-transport-recovery.md#required-reads).

## MCP client transport migration / #1079

[Owner](tasks/rmcp-client-session-migration.md). Complete. Implementation #1080 merged as `63f8712da8a6cf6cae6b4fc868fc3960395114a5`; rmcp sessions and legacy SSE compatibility delivered.

## TEST-005 / #1069 — deterministic testing and CI reliability

All seven work items are complete. The [Epic acceptance record](backlog/active/TEST-005-deterministic-testing-ci-reliability.md) links the child owners, implementation commits and remaining independently tracked findings. [Closeout #1174](https://github.com/wjhuang88/talos/pull/1174)

## PROVIDER-TEMPERATURE-001 / #1046 — Active upon merge

[Owner](tasks/openai-chat-sampling-temperature.md) / [#1046](https://github.com/wjhuang88/talos/issues/1046): OpenAI Chat Completions sampling temperature; claim #1047 merged. Implementation #1085 is in review.


## SEARCH-001-D2 / #848 — default admission NO-GO

[Owner](backlog/active/SEARCH-001-D2-keyless-mcp-admission.md): documentary closeout only. Exa and Parallel are not admitted; close #848 after owner-first publication. Accepted offline evidence remains intact. No runtime, Auto, or Network change; #624 stays open.

## SEARCH-001-D2-T5 / I364 / #1287

[Offline hosted MCP contracts](backlog/active/SEARCH-001-D2-T5-mcp-contracts.md) under #848. Complete / Closed upon closeout merge (#1293). No live traffic or supplier admission.

## SEARCH-001-D2-T4 / I339 / #1039 — bounded MCP execution

[Owner](backlog/active/SEARCH-001-D2-T4-mcp-bounded-execution.md) / [I339](iterations/I339-search-mcp-bounded-execution.md) / [#1039](https://github.com/wjhuang88/talos/issues/1039): **Complete / Closed**. #1040 activated the claim. #1059 and #1275 delivered bounded execution at `58c26fd9024629b9fc8f4e750be638ab9c57b588`. No supplier admission or default routing change.

## GIT-FEATURE-001 / #1041 — standalone Git feature regression

[Owner](backlog/active/GIT-FEATURE-001-standalone-ignore-dependency.md) / [#1041](https://github.com/wjhuang88/talos/issues/1041): Complete. Implementation `d0168b12` passed native CI and independent retrospective review. #1034 integrated the fix.

## MCP-002 / #1033 — stdio MCP process supervision

[Owner](backlog/active/MCP-002-stdio-process-supervision.md) / [#1033](https://github.com/wjhuang88/talos/issues/1033): Complete / Closed upon publication. [I352](iterations/I352-supervised-stdio-mcp.md) records native macOS acceptance and [implementation #1198](https://github.com/wjhuang88/talos/pull/1198). Completion Commit `fe9bd8871038b20b01ac7af4b48441559c1c7aca`.

## GIT-002 — Fetch / Rebase / Pull strategy planning

Refinement / Unclaimed; implementation not started. [Owner and acceptance](backlog/active/GIT-002-fetch-rebase-pull-strategy.md). Prior Git/TUI repairs are on main through `c7153ab`, with successful preflight and actual push. [Saved progress, limitations and resume steps](tasks/2026-11-27-git-tools-handoff.md).

## 会话恢复归并与剩余验收

后台续跑已合入 #1030。SESSION-UI-001 补充回归进入复审；#923 等待原生 Windows 验收。权限分类待认领，审批、恢复诊断和编辑预览按原 owner 复核。[任务与验收](tasks/2026-11-11-session-recovery-handoff.md)

## BG-CONTINUE-001 — default background continuation

[Owner](tasks/background-job-default-continuation.md). Complete upon merge of #1030. Installed Linux CLI passed success, failure, timeout and overlapping user input with separate tool approval. Completion Commit: a37f9f36.

## Desktop relative workspace approval (2026-11-21)

Complete / Closed. Desktop shell approval and execution resolve the same workspace. Implementation commit `4462a35b` merged in #990. [Task and acceptance](tasks/desktop-relative-workspace-approval.md)

## SEARCH-001-D2-T3 / I337 — Complete / Closed

[Owner](backlog/active/SEARCH-001-D2-T3-mcp-offline-observation.md) / [I337](iterations/I337-search-mcp-offline-observation.md) / [#1015](https://github.com/wjhuang88/talos/issues/1015): Complete / Closed upon owner-first publication; [source #1018](https://github.com/wjhuang88/talos/pull/1018), completion commit `9eddf0c5703d77f89bd754c5bf22c5b26bc84a6f`; exact-head CI 8/8 and independent review recommends approval with no open issues. Offline-only synthetic search protocol/replay; #848/#624 remain open and neither provider is admitted.

## GIT-ENV-001 / #1004 — Scoop Git environment admission

[Owner](backlog/active/GIT-ENV-001-scoop-install-root.md). Complete / Closed via #1007, f4eb947c. Git 2.36.1 query support remains with #919.

## SEARCH-001-D3-T5 / I335 — Complete / Closed (explicit opt-in only)

[Owner](backlog/active/SEARCH-001-D3-T5-bing-dual-runtime.md) / [I335](iterations/I335-search-bing-dual-runtime.md) / [Issue #1001](https://github.com/wjhuang88/talos/issues/1001): governance claim #1002 effective, [source PR #1003](https://github.com/wjhuang88/talos/pull/1003) **Completion Commit `bab2bdf31fc8200758397d38077dab57b9dd1aa4`**. Exact-head [CI #45160764389](https://github.com/wjhuang88/talos/actions/runs/45160764389) **8/8 SUCCESS**, Copilot independent [APPROVE](https://github.com/wjhuang88/talos/pull/1003#issuecomment-7103434725), merge-time CAS. Real preapproved bounded `SearchTransport` with explicit `backend = "bing-dual"` opt-in, WWW-first/CN only on typed source-local outage, fail-closed security/proxy/budget/cancel; original DDG-first/CN-only Auto and public schema unchanged. Technical slice Closed; [#1011](https://github.com/wjhuang88/talos/pull/1011) merged `87404cc5dfd91369ab40110714ef2f20a8acaf23`; #1001 Closed. **No** vendor/output rights or default/live activation: [#1000](https://github.com/wjhuang88/talos/issues/1000) remains unverified, #957 T3b blocked, #937/#624 remain Open.

## SEARCH-001-D3-T4 / I333 — Complete / Closed upon owner-first closeout (offline-only)

[Canonical owner](backlog/active/SEARCH-001-D3-T4-bing-prepared-dual-host-integration.md) / [I333](iterations/I333-search-bing-prepared-dual-host-integration.md) / [#991](https://github.com/wjhuang88/talos/issues/991): effective claim #992 merged before implementation; [source PR #994](https://github.com/wjhuang88/talos/pull/994) **Completion Commit `c3b75e1e118dff37f29d7f028c99ac2336ba7b59`**, exact-head [CI #4483](https://github.com/wjhuang88/talos/actions/runs/44868769900) attempt 4 **8/8 SUCCESS**, [independent Agent APPROVE](https://github.com/wjhuang88/talos/pull/994#issuecomment-7075229507) and single-maintainer merge-time CAS. Private prepared dual-Bing-host WWW-first/CN-fallback integration and **9 offline synthetic Rust tests** are Complete/Closed only upon owner-first closeout publication. No production WWW route, vendor rights/region or new provider admission. #957 T3b BLOCKED / Unclaimed; #937/#624 Open; #644 ZERO-ADMISSION unchanged. Separate Windows WAL contention tracked under DATA-002/#141.

## SEARCH-001-A / I288 + SEARCH-001-B / I292 — historical owner-first claim closure (2026-11-19)

Accepted architecture and compatibility source work was merged months earlier: A source [#629](https://github.com/wjhuang88/talos/pull/629) Completion Commit `4567bf85ef1fb151fbb07a30e1f5f26a81feeed7`, exact-head CI #2965 SUCCESS; B source [#660](https://github.com/wjhuang88/talos/pull/660) Completion Commit `7728f7681df11a9d715a0e479590c1002c53a26f`, exact-head CI #3009 SUCCESS after #653/#656 seam/adapter work and prior #663 documentation. Canonical A/B owners and I288/I292 are now **Complete / Closed for only their bounded slices** on publication of this owner-first reconciliation; close Issue #625/#642 only after it merges. Legacy B `SEARCH-001-B-search-backend-compatible-adapters.md` is a non-authoritative alias to `SEARCH-001-B-compatible-search-backends.md`. **Epic #624 remains Open**; original D/#644 ZERO-ADMISSION remains closed, no independent zero-key providers or China-region guarantees admitted, no E/F/G/I or product release implied.

## SEARCH-001-D2 / I331 — hosted keyless MCP source-rights delta (Complete / Closed for D2.2 only)

[Owner](backlog/active/SEARCH-001-D2-keyless-mcp-admission.md) / [I331](iterations/I331-search-keyless-mcp-rights-evidence.md) / [Issue #848](https://github.com/wjhuang88/talos/issues/848): **Complete / Closed for I331 documentary D2.2 only**, upon owner-first closeout publication. Governance claim [#980](https://github.com/wjhuang88/talos/pull/980) merged/effective `e290e8882e5a8be23e90f962f444d71861c6eca6`; accepted source-documentary [PR #981](https://github.com/wjhuang88/talos/pull/981) is **MERGED**, Completion Commit `74caf947521bca51f7e3ff0a71509da78a237365` (CI #4400 exact-head SUCCESS, independent APPROVE/CAS). D2.2 records published Exa/Parallel MCP tool/contract source deltas, distributed-default/rightsholder and LLM/output-use blockers, privacy/independence gaps, vendor clarification **questions only (no outreach)**, and future separately governed MCP fixture/real-region preconditions; prior D2.1/#849 not repeated. **Both Exa and Parallel BLOCKED / NOT ADMITTED**. #848 and parent #624 remain **OPEN** for external rights, actual protocol and genuine region validation; #644 historical ZERO-ADMISSION Closed. No live MCP call, code, Network, Auto or E/F/G/I activation.

## SEARCH-001-D3-T3 / I329 — T3a offline Complete / Closed; T3b production BLOCKED

[Owner](backlog/active/SEARCH-001-D3-T3-bing-dual-host-zero-key-route.md) / [I329](iterations/I329-search-bing-dual-host-offline.md) / [Issue #957](https://github.com/wjhuang88/talos/issues/957): **T3a Complete / Closed upon owner-first closeout merge**. Offline-only failover policy and seven synthetic tests accepted via source [PR #959](https://github.com/wjhuang88/talos/pull/959), actual **Completion Commit `18c3ce58553b8e2c4b6ac37f056e536aa2cc2e8a`**, exact-head CI #4333 8/8 SUCCESS and independent APPROVE/CAS. **T3b BLOCKED / Unclaimed**: no production `www.bing.com` request, new Network/redirect budget permission, Browser/CDP, vendor access/output rights, or real mainland-China/comparator evidence. Keep #957, parent D3/#937 and Epic #624 Open; #644 ZERO-ADMISSION and E/F/G/I gates unchanged.

## AUTO-HISTORY-001 — Review / Claimed

[Approval history owner](tasks/auto-approval-rolling-history.md): effective claim #916;
bounded same-session history and correlated fallback observations implemented in isolated
[draft PR #964](https://github.com/wjhuang88/talos/pull/964). Final local preflight passed (5385 summed test passes,0failed/ignored,2SDK
fixtures), with four-host denial-chain evidence. Source `3b0455a6` independent review
approved; remote/native CI
and delivery remain pending; stopped Desktop Windows cross-check is not a pass.
No default background continuation or product release authorization.

## Azure C / PROVIDER-008-C

[Owner](backlog/active/PROVIDER-008-C-azure-openai.md) / #914 / I323 is Complete / Closed via #978 (d1e07b59), CI4411 8/8. All four child implementations are merged, ending with Bedrock #1009.

# Talos Board

## EDIT-LOCATIONS-001 — edit and diff line locations

[Line-location owner](tasks/edit-diff-line-locations.md): Review; claim #921 effective.
Implementation fa8edabb passed focused regressions and rebased standard preflight
(5360 summed test passes and both external SDK fixtures). Draft PR #963 published after final
independent review; native CI and terminal acceptance remain open; no merge/install claim.

## SESSION-UI-001 — session UI continuity repair

[Owner](tasks/session-ui-continuity-repair.md): Review / Claimed. Claim #952 is effective
on main. Queue custody visibility, external user-background spacing and lifecycle
regressions passed local standard preflight and controlled-provider ANSI PTY checks.
Draft implementation #962: exact-head review, native CI and native terminal acceptance remain open.
Recovery PR #917, approval history, edit locations and background retain separate owners.

## SEARCH-001-D3-T2 / I327 — Complete / Closed upon owner-first closeout merge

[SEARCH-001-D3-T2](backlog/active/SEARCH-001-D3-T2-bing-sponsored-ancestor-rejection.md) / [I327](iterations/I327-search-bing-sponsored-ancestor-rejection.md) / [#947](https://github.com/wjhuang88/talos/issues/947): I327 claim #948 effective on main; [source #949](https://github.com/wjhuang88/talos/pull/949) merged Completion Commit `5b2fa4358b83698ca4c0e517ce24a6dbba021d99` with exact-head CI43465355386 attempt 2, 8/8 SUCCESS, independent no-blocker parser/API/security review and CAS. Explicit `b_ad` ancestor only, synthetic offline tests; no live Bing, endpoint, permission, default SearchRouter routing, native provider or rights/region assurance. #947 closes after owner-first doc merge. D3/#937 and Epic #624 stay Open.

## SEARCH-001-D3-T1 / I326 — Complete / Closed upon closeout merge

[SEARCH-001-D3-T1](backlog/active/SEARCH-001-D3-T1-bing-synthetic-negative-conformance.md) / [I326](iterations/I326-search-bing-synthetic-negative-conformance.md) / [#941](https://github.com/wjhuang88/talos/issues/941): claim [#943](https://github.com/wjhuang88/talos/pull/943) merged; bounded test implementation [#944](https://github.com/wjhuang88/talos/pull/944) merged at Completion Commit `9cbc615cebb119ead9706a4d00159d7151639606` after exact-head CI43428872719 8/8, independent review and CAS. Five synthetic-only cases characterize ad/organic false positive, DOM drift, unadmitted new Bing hosts and root-reachability/query-403 distinction. Parser false-positive **not fixed**; new Bing hosts, real regional reachability or provider rights not admitted. #937/#624 remain Open; #941 close only after owner-first record merges.

## GIT-COMPAT-001 / I324 — targeted old-Git query compatibility (Active / Claimed; production decision-blocked)

[November 21 native handoff](reference/WINDOWS-VALIDATION-2026-11-21-I324.md), tested
`2bbd3c34`: official MinGit and installed Scoop Git 2.36.1 confirm five unsupported
var forms and unsupported target-tree source option. Fixed test-fixture read-only
cleanup; both matrix reruns exit 0. Format and 15 candidate tests pass; original
17 MiB Checkout/Commit preparation still fails on environment guard. Product
acceptance remains failed; no permission change or Complete claim.

[GIT-COMPAT-001](backlog/active/GIT-COMPAT-001-gix-preflight-host-git-compatibility.md) / [I324](iterations/I324-git-236-preflight-compatibility.md) / [#919](https://github.com/wjhuang88/talos/issues/919): **In Progress / Claimed; production decision-blocked**, #920 effective. Six test-only candidates merged (#928/#1138/#1140/#1148/#1151/#1152); #931 non-operative proposal and #1153 decision evidence merged. I350 closed via #1162/#1180; A retained, B1/runtime NOT APPROVED, no ordinary Scoop closure evidence or original 17 MiB product acceptance. Existing supported CLI and final writer unchanged. Explicit security/support-scope decision or concrete new evidence required before production. #919 Open.

Native Windows follow-up (2026-11-10, source `c065236a`):
[validation evidence](reference/WINDOWS-VALIDATION-2026-11-10.md) records TUI 652,
process-boundary 58 and Skill 71 passing tests. Git-enabled tools remain failing
on Git 2.36.1; [gix-assisted compatibility](proposals/gix-preflight-system-git-compatibility.md)
is a proposal, not an activated repair. Owner statuses and manual/native residuals remain unchanged.

## Session recovery integration

- Windows concurrent binding initialization follow-up remains Partial: deterministic
  stale-schema contention reproduced; Linux package tests and full preflight5624/0/0
  passed. Native Windows validation and review pending. PR #965 remains blocked
  until a validated repair merge SHA is available. See the recovery owner below.

- Partial / Emergency override: [recovery owner](tasks/session-archive-recovery-emergency.md) and
  [checkpoint admission](tasks/compact-context-admission-emergency.md). Isolated CLI/Actor candidate
  builds and passes three provider-path regressions; full validation and independent review pending.
  Archived fork remains refused; default background continuation is unchanged.

## Session recovery storage prerequisite

- Partial / Emergency override: [isolated storage candidate](tasks/session-recovery-storage-candidate.md).
  Parent repair and bounded archive evidence only; integration, independent review and delivery remain pending.

Native Windows follow-up (2026-11-10, source `c065236a`):
[validation evidence](reference/WINDOWS-VALIDATION-2026-11-10.md) records TUI 652,
process-boundary 58 and Skill 71 passing tests. Git-enabled tools remain failing
on Git 2.36.1; [gix-assisted compatibility](proposals/gix-preflight-system-git-compatibility.md)
is a proposal, not an activated repair. Owner statuses and manual/native residuals remain unchanged.

## STORE-002 / I322 C — Complete / Closed; parent #670 Open

[STORE-002](backlog/active/STORE-002-storage-capability-contracts.md) / [I322](iterations/I322-store-002-domain-contract-extraction.md) / #670: A/B completed via #909 `a9914b7`; C claim #911 merged `60da1bb`, implementation [#912](https://github.com/wjhuang88/talos/pull/912) merged `3df409ef9ed707756350f2c7d4b2c8819f157222` after [exact-head CI #4127](https://github.com/wjhuang88/talos/actions/runs/43249945758), both governance validators, independent no-blocker API/doc review and merge CAS. Minimal domain-owned Session Pending/Todo, Memory, Evolution and Exploration traits forward to unchanged stores with no runtime/SQL/schema/Host changes. Global closed #901 Issue-matrix warning is separate ADR-071 advisory, not a passed job. **I322 C complete; D selected for separate I325/#932 governance, E/F unclaimed, #897 E2/E3 gated, #670 Open.**

## STORE-002 / I325 D — Complete / Closed; #670 E/F Open

[STORE-002](backlog/active/STORE-002-storage-capability-contracts.md) / [I325](iterations/I325-store-002-local-delegation.md) / [#670](https://github.com/wjhuang88/talos/issues/670): D claim #932 merged; D implementation [#935](https://github.com/wjhuang88/talos/pull/935) accepted with **Completion Commit `027b8a59194f5ba496b0048c7183ad236e2e2dd2`**, [CI #4223](https://github.com/wjhuang88/talos/actions/runs/43552408748) all seven applicable jobs success, independent no-blocker technical/Copilot review and final CAS. Real SQLite/FTS5/TLOG/JSONL trait delegation tested; no production/API/SQL/schema/default/Host change. **I325 D Complete / Closed, D parent claim Released; #670 Open for E/F, #897 Host gated.** Failed global #941/#947 remote matrix job is separately corrected in this governance batch, not counted green on #935.

## STORE-002 / I328 E — Complete / Closed (#956)

[STORE-002](backlog/active/STORE-002-storage-capability-contracts.md) / [I328](iterations/I328-store-002-default-local-composition.md) / [#670](https://github.com/wjhuang88/talos/issues/670): governance #955 effective; [implementation #956](https://github.com/wjhuang88/talos/pull/956) merged **Completion Commit `a28c1cccebad71eb5785d149129a640ceec3d098`**, [exact-head CI #4339](https://github.com/wjhuang88/talos/actions/runs/44040504951) **8/8 Success**, independent API/protected review and merge CAS. **I328 E Complete / Closed**, released E owner; opt-in local-default Session/Pending/Todo/Memory/Evolution/Exploration selection only. No Host/SDK/default/SQL/schema/format change. Parent #670 stays **Open for F**, not fully Complete; #897 E2/E3 requires a separate effective Host implementation claim, not implicitly activated.

## I409 / ARCH-035 E4 — Complete / Closed

[I409](iterations/I409-arch-035-e4-cross-host-acceptance.md) / [#897](https://github.com/wjhuang88/talos/issues/897). I409 E4 and ARCH-035 Complete / Closed at `dd681309` (#1474). No dependent activation or Desktop extraction.

## I407 / ARCH-035 E3b — Complete / Closed

[I407](iterations/I407-arch-035-e3b-desktop-host-parity.md) / [#897](https://github.com/wjhuang88/talos/issues/897). I407 E3b Complete / Closed under #1456 at `4de38c6a`. At E3b handoff #897 was released for a separate E4 claim. No Desktop extraction.

## ARCH-035 / I334 E3a — Complete / Closed

[I377](iterations/I377-session-lease-release.md) / ARCH-035-A / #1305 is Complete / Closed under #1335. [#1349](https://github.com/wjhuang88/talos/pull/1349) merged as `7a2f79fd`. The [native results](https://github.com/wjhuang88/talos/issues/1305#issuecomment-7729966787) cover both SDK interrupt paths and both bindings. I377 covered lease release only.


[ARCH-035](backlog/active/ARCH-035-behavior-preserving-host-composition.md) / [I334](iterations/I334-arch-035-e3a-cli-sdk-host-parity.md) / [#897](https://github.com/wjhuang88/talos/issues/897): I334 E3a Complete / Closed under #995. CLI/TUI and embedded SDK acceptance ends at `41b8d25f` (#1452). At I334 closeout #897 was released for separate E3b and E4 claims. STORE-002 F and ServerHost remain separately gated.
## ARCH-035 / I330 E2 — Complete / Closed; parent #897 Open / Blocked / Released

[ARCH-035](backlog/active/ARCH-035-behavior-preserving-host-composition.md) / [I330](iterations/I330-arch-035-e2-host-storage-selection.md) / [#897](https://github.com/wjhuang88/talos/issues/897): governance #975 merged/effective `799e3c35`; opt-in runtime-facing Host durable local selection [implementation #979](https://github.com/wjhuang88/talos/pull/979) **MERGED**, **Completion Commit `21589346d99263c5675ad0b648df684801d2e861`**, [exact-head native CI #4412](https://github.com/wjhuang88/talos/actions/runs/44457476055) **8/8 SUCCESS**, independent exact-head [Copilot APPROVE](https://github.com/wjhuang88/talos/pull/979#issuecomment-6999596024), single-maintainer [authorization/CAS](https://github.com/wjhuang88/talos/pull/979#issuecomment-7002828221). I330 E2 **Complete / Closed**, former E2 claim Released at parent. Built on accepted STORE-002 E `LocalStorageProfile`; no CLI/TUI/Desktop/SDK default change, SQL/schema/format change or ServerHost. E3 multi-host integration, E4 cross-host equivalence and #670 F remain **unclaimed/separately gated**; parent #897 **OPEN / Blocked / Released** and #670 OPEN. Historical native CI #4383 failed an incorrect new test TLOG path assertion; repaired #4402 and final #4412 both 8/8 green; project governance 0 warnings, collaboration PASS with 1 unrelated SEARCH intake warning.
## ARCH-035 / I320 — E0/E1 Complete; parent E2/E3 Blocked

[ARCH-035](backlog/active/ARCH-035-behavior-preserving-host-composition.md) / [I320](iterations/I320-arch-035-host-composition-baseline.md) / #897: bounded E0/E1 documentation **Complete / Closed**, claim #905 effective; #906 E0 evidence `70c0f7cd`, #934 domain-contract reconciliation `d92aaba`, ADR-104 **Accepted placement-only** in #936 merge **`07c99a8c2aeff615caeb62d38318cc2ca3c7bb3b`** (I320 documentary Completion Commit). Parent #897 is **Open / Blocked / Released**, no E2/E3 claim. #670 D #935 remains separate/open; #670 E profile/F parity, future cross-host SDK/native conformance and ServerHost/#361 remain gated. No new API, executable provider, storage behavior or runtime code was delivered.

## SEARCH-001-L / I319 — Complete / Closed (owner-first closeout)

[SEARCH-001-L](backlog/active/SEARCH-001-L-legacy-dependency-retirement.md) / [I319](iterations/I319-search-legacy-dependency-retirement.md) / #901: claim/ADR A1 effective via #902, frozen upstream oracle #904, and implementation [#907](https://github.com/wjhuang88/talos/pull/907) merged as **`3cfe8927ac7c71976e8cb3aa02a44ad21c3ca970`**. Exact-head [CI4121](https://github.com/wjhuang88/talos/actions/runs/43195189353) **8/8 SUCCESS**, independent source/API/security review no blockers, expected-head CAS passed. This owner-first documentation closeout precedes the final #901 closure. Protected SearchRouter, parent #624, E/F/G/I gate, release qualification and external dependency owners remain untouched.


## Large approval previews / TUI-APPROVAL-001

- Review / Claimed (emergency local candidate): [local compact-summary candidate](tasks/2026-11-10-approval-scope-display.md).
  Bounded summary, exact paginated details and preserved reusable-approval display gate;
  local emergency commits authorized; merge review and real-terminal acceptance remain pending.

## Structured Git snapshot capacity / GIT-SNAPSHOT-001

- Review / Claimed (emergency local candidate): [local repair candidate](tasks/2026-11-10-git-tracked-snapshot-capacity.md).
  Streaming tracked-source evidence fixes the 16 MiB Checkout/Commit preparation failure;
  local emergency commits authorized; target-branch reconciliation and independent safety review remain pending.

## TUI rendering performance / TUI-PERF-001

- Complete / Closed. Implementation #922, #929 and #960; Windows acceptance #1068. [Owner and completion evidence](tasks/2026-11-10-tui-render-performance.md). Earlier milestones follow.
  Reproducible profiling, event-driven drawing, asynchronous Git snapshots, and layout/component
  caching and incremental history are delivered. Full local preflight passed (5317 tests),
  MSVC xwin and exact-head Linux/Windows code CI passed; independent Agent code review approved.
  Focused resize/heap evidence is archived; baseline concurrent-input resize P95 fails.
  Follow-up PR #929 merged as `a8dc7fb0`, exact candidate `4d9e5cfc`; code CI
  `43360750041` and independent Agent review passed. Bounded scan passes three
  Debug and three Release resize/input rounds. Corrected heap coverage570/570
  and finite allocation-path evidence are archived. Original Debug479ms tail was accepted on repeated passing validation by the
  maintainer (#970); native/platform evidence limits remain tracked in #923. Basic Ghostty
  operations and Git display passed maintainer retest; missing platforms are not passed.
  Git notification follow-up #960 merged as `3b1b1f67`: healthy 30s reconciliation
  accepted, failure 2s polling retained; bounded watcher and early-exit scan delivered.
  Exact-head code/platform CI `43861152146` and independent Agent review passed;
  native platform gates remain open. macOS retains polling.
  Ghostty external Git and replay workspace/approval observations are recorded;
  second-terminal testing is maintainer-waived, not passed. Installed binary/source
  receipt and three quiet CPU windows are archived (#967); production approval
  deny/resume and approve-once stat passed (#971, `773b480a`). Native Windows
  remains unavailable/unwaived; observation limits remain in the owner evidence.
  Stage delivery was authorized by the maintainer; whole-task completion is not claimed.

## Interrupted session recovery / SESSION-CRASH-001

- Complete / Closed: [owner](tasks/2026-11-08-crash-resume.md), #884 (`c7a4b28e`). User confirmed original cargo-run session continues; full preflight, MSVC tests, independent safety/API review and native CI passed.

## Validation result presentation / VALIDATION-DISPLAY-001

- Complete / Closed: [owner](tasks/2026-11-08-validation-result-display.md), #883 (`bbea3dcf`). Readable plan/run and real history replay passed full preflight, MSVC checks, independent review and native CI; excludes clipping/theme and execution behavior.

## Protection stops / AGENT-PAUSE-001

[Owner](tasks/2026-11-08-silent-protection-pause.md) is Complete / Closed through
#881 (`7a439172`); local preflight, MSVC tests, independent review and native CI passed.

## Tool result clipping / TUI-ELLIPSIS-001

[Owner](tasks/2026-11-08-tui-result-ellipsis.md) is Complete / Closed through #886
(`b7706d64`). Local preflight, cargo-xwin, independent review and Linux/Windows CI
passed; user confirmed the deferred real-terminal visual acceptance on 2026-11-08.

## Tool routing / TOOL-ROUTE-001

[Owner](tasks/2026-11-08-tool-routing-guidance.md) is Complete / Closed through #877 (`25c7769b`).
Dedicated-tool routing and foreground defaults passed preflight/xwin, independent review and exact-head CI.
Owner retains the unrelated first-attempt macOS storage-test diagnostic observation.

## Background process polling / TUI-POLL-001

[Owner](tasks/2026-11-08-process-poll-grouping.md) is Complete / Closed.
Same-job summaries and expansion shipped in #875 (`ae66e309`); preflight/xwin, independent review and native CI passed.

## I318 / TUI-054 native key repeat — Review

[I318](iterations/I318-native-key-repeat.md) / #269 has implementation PR #872 for editing/navigation repeat routing with
one-shot approval/submission and focus isolation locally validated. Claim #869 is merged; physical
Ghostty/second-terminal hold and IME acceptance is explicitly deferred and remains required. #38 is closed independently by supersession.

## Issue #38 persistent-task proposal — 2026-11-07

[TASK-001](backlog/active/TASK-001-persistent-task-runtime-spike.md) is Cancelled / Superseded.
Reuse shared Goal/Work/Mission and Session foundations instead of a parallel engine. Phase checkpoint
recovery, durable lifecycle/scheduling and concurrent task recovery remain explicitly deferred in
the owner; no persistent engine implementation or automatic execution is claimed.

## Issue #22 workspace-trust reconciliation — 2026-11-07

[PERM-004](backlog/active/PERM-004-workspace-trust-sandbox.md) is Cancelled / Superseded.
Bounded trust, exact external-path grants and I308 Auto admission replace the old umbrella.
Unimplemented discovery/DSL/universal confinement options remain explicitly deferred in the owner;
PERM-006-D/E retain their separate scope. No runtime or permission-policy change.

## Delivery quality repairs / QUALITY-001

[Repair owner](tasks/2026-11-06-quality001-delivery-repair.md) is Complete / Closed.
Completion Commit `95546b1f91e06ba969554fd602faf0d01c60f25a` (#865); local preflight,
cargo-xwin MSVC tests, independent Agent review and CI42227450980 passed,
including native Windows/macOS and Desktop gates.

## SEARCH-001-K / I317 complete — 2026-11-07

[SEARCH-001-K](backlog/active/SEARCH-001-K-compat-fallback-ownership.md) /
[I317](iterations/I317-search-compat-fallback-ownership.md) / #850 is
**Complete / Closed** on governance closeout merge. Existing K1 implementation
Completion Commit `e32ea0a6220889e8346676d368110310171e2cce` (#860),
[CI3862](https://github.com/wjhuang88/talos/actions/runs/42340480867) 8/8, [independent security/API review](https://github.com/wjhuang88/talos/pull/860#issuecomment-6702564750)
no blockers, latest-main CAS. Original legacy rollback/Cargo dependency remains.
QUALITY-001, #768 and PERM-004/#22 remain separately governed;
D/#644 ZERO-ADMISSION, D2/#848 research only, E/F/G/I gated, #624 Open.

## Issue #768 fixture repair

[Independent task](tasks/2026-11-06-issue768-search-refusal-fixtures.md) is Complete / Closed. Implementation #862 merged as `317934290` after exact-head native CI and independent review. Historical cause and external-binder limits remain in the owner; production policy unchanged.

## Completed session handoff

I309 → I308/T8 → MODEL-014 → T4 → T5 → T1 → T6, including C0/T7 carryover,
are complete in their owners. See [implementation, validation and audit evidence](tasks/2026-10-10-session-todo-final-audit.md).
Final status publication merged in PR #857 (`748557edc`); platform and API limits
remain in the linked audit and owners.

## SEARCH-001-H explicit override completed — 2026-11-04

[SEARCH-001-H](backlog/active/SEARCH-001-H-explicit-search-overrides.md) / #832
and [I314](iterations/I314-search-explicit-overrides.md) are **Complete / Closed**.
Completion Commit: `9ba327728bfc87775ed31740d58636ba73a5c68e` (#842 implementation merge).
CI3800 passed all eight exact-head jobs; the independent security/API review
reported no blocking findings; merge CAS passed. SEARCH-001 parent #624 stays
open, D still admitted zero native providers, E/F/G/I remain separately gated;
I310 and other claim owners are not modified. Earlier snapshots remain historical.


[I307](iterations/I307-bubblewrap-workspace-visibility.md) / #757 is Complete
at #762 (`f643d8775`) with native isolation evidence. I300/T7 is also Complete / Closed
at #735 (`ee84889fd`); its owner records final validation and review.

This board is a derived operating view. It is not the source of truth for story scope,
acceptance criteria, verification evidence, or iteration state.

## Rules

- Owner docs define truth; this board only summarizes the current operating view.
- Every row must link to an owner doc.
- Every row must have a gate: exit, resume, activation, or deferral condition.
- Status changes must be made in owner docs first, then reflected here.
- Do not add story details, acceptance checklists, execution logs, or new requirements here.
- Keep each table to these four columns only: `Item`, `State`, `Owner Doc`, `Gate`.

## Now

Current cycle: [I281](iterations/I281-auto-shell-review-and-windows-timing.md),
Complete/Closed. Implementations #588/#591 merged as `a1cb869b`/`bfdf8b67`;
exact-head code CI, independent review and composed UI/test/execution-boundary acceptance passed.
Next selected plan: [four-week Desktop cycle](tasks/2026-09-22-desktop-four-week-delivery.md),
I282-I285 implementations are merged. H1-H6 observations are recorded in the four-week ledger;
I286 closed H1 and I287's authoritative source merged as `f0e16e85` with exact-head CI/review.
I282/I284/I285/I287 owners now record Complete after #634 privacy correction merged as
`8f795d65` with all six CI jobs and independent Agent-role review passed. Mission-level Delivery
success is not an additional H6 requirement; I277 deferred device rows are non-blocking. MODEL-007 is
deferred behind Desktop. Locale #590 / AUTO-UX-001 / I290 / I291 are Complete / Closed;
PR #682 merged as `a3a4753d6e42123e33ead1d7e6f769a96f85f37e`, with final acceptance in I291.

| Item | State | Owner Doc | Gate |
|---|---|---|---|
| External BrowserHost example / #452 | Complete / Closed | [WEB-007-F1](backlog/active/WEB-007-F1-browser-host-lock.md#acceptance-on-2026-12-15) | #1331 at `e9b6d7cf` passed locked execution with all 371 previous versions retained. Real browser delivery remains open. |
| Protected zero-key compatibility helpers / SEARCH-001-K | Complete / Closed | [SEARCH-001-K](backlog/active/SEARCH-001-K-compat-fallback-ownership.md) / [I317](iterations/I317-search-compat-fallback-ownership.md) / #850 | Existing Completion Commit `e32ea0a6220889e8346676d368110310171e2cce` (#860); CI3862 8/8, independent security review no blockers and CAS passed; #624 remains Open, legacy dependency retained. |
| Explicit search provider overrides / SEARCH-001-H | Complete / Closed | [SEARCH-001-H](backlog/active/SEARCH-001-H-explicit-search-overrides.md) / [I314](iterations/I314-search-explicit-overrides.md) / #832 | Completion Commit `9ba327728bfc87775ed31740d58636ba73a5c68e` (#842); CI3800 8/8, independent security review no blockers, CAS passed. Parent #624 and E/F/G/I remain separate. |
| Whole-request compaction / T4 | Complete / Closed | [I312](iterations/I312-whole-request-compaction.md) | #818 merged `65500a869`; eight CI jobs, independent review and CAS passed. |
| Actor checkpoint/history / T5 | Complete / Closed | [I313](iterations/I313-model-checkpoint-history.md) | Completion Commit `322574bc9707492ea6e9d5232794f73e687071d9` (#837); CI41608342151 and independent API/privacy/storage/security review passed. Later quality repairs are separately owned by QUALITY-001. |
| Protocol architecture / OpenAI Responses | Complete / Closed | [PROVIDER-008-A](backlog/active/PROVIDER-008-A-openai-responses-protocol.md) / [I306](iterations/I306-provider008a-openai-responses.md) / #748 | Implementation through #803 `dd6c5f8`; all 52 reviewed HTTP pairs active. CI3570 8/8 and technical acceptance review passed. All four child implementations are merged, ending with Bedrock #1009. |
| Windows known-resource acceptance | Complete / Closed | [TEST-004](backlog/active/TEST-004-windows-known-resource-acceptance.md) / [I305](iterations/I305-windows-known-resource-acceptance.md) / #729 | #716 merged `b5b8241e`; I305/TEST004 cite existing Completion Commit. CI3221 all6jobs and protected review/CAS passed; only known-resource criterion closed, #717 residual open. |
| Absent-journal pause without initialization | Complete / Closed | [RUNTIME-011](backlog/active/RUNTIME-011-absent-journal-pause.md) / [I304](iterations/I304-absent-journal-pause.md) | #726 implementation `aa1c477f` merged `c869a9af`; CI3203/review/CAS and CI3206 post-repair2220/2220 passed. I304 retains local failures; #705 retains broader timeout residuals. |
| Embedded Skill progressive disclosure | Complete / Closed | [SKILL-006](backlog/active/SKILL-006-embedded-skill-progressive-disclosure.md) / [I303](iterations/I303-embedded-skill-progressive-disclosure.md) / #719 | #721 merged as `6d72975e`; exact-head CI, independent security/API review and CAS passed. |
| Windows self-only handle evidence | Review / Claimed | [TEST-003](backlog/active/TEST-003-windows-owned-handle-evidence.md) / [I302](iterations/I302-windows-owned-handle-evidence.md) / #717 | #718 merged f4313237; CI3213 failed cold73→76 while modes1–7 passed, direct mode7 counts73/74/76/76. #716 mergedb5b8241e; CI3221 known-resource gate passed. I305 narrow criterion closed; unexplained resources remain OPEN. |
| Missing pending-sidecar startup recovery | Complete / Closed | [RUNTIME-010](backlog/active/RUNTIME-010-missing-pending-sidecar-startup.md) / [I301](iterations/I301-missing-pending-sidecar-startup.md) | #711 implementation98fa04cb merged9cad344b after CI3161/review/CAS; post-merge startup comparisons recorded in I301. Broader timeout residuals remain#705. |
| I300 structured Git repair / T7 | Complete / Closed | [I300](iterations/I300-structured-git-repair.md) | #735 merged `ee84889fd`; existing Completion Commit, final all-success CI 40251434249, full locked preflight and independent exact-head/base review recorded in owner. |
| All-built-in Auto review | Complete / Closed | [I308](iterations/I308-builtin-auto-review.md) | Completion Commit `5dea4925a143151071ea231779c100a75734e6fe`; #809 CI/review and seven-row acceptance closed. |
| I299 preserved presentation recovery / C0 | Complete / Closed | [I299](iterations/I299-preserved-presentation-recovery.md) | #701 merged as `69092675`; full preflight, independent API/privacy review, all four native observations, exact-head CI and CAS passed. Seven handoff requirements remain incomplete and separately scheduled. |
| I298 context budget recovery / MEM-005-A | Complete / Closed | [I298](iterations/I298-context-budget-recovery.md) | #691 merged as `8d4ad50e`; full preflight, six CI jobs, independent Agent review and CAS passed; next-minor only, no parent MEM-005 completion. |
| I292 Search compatible backend boundary / SEARCH-001-B | Complete / Closed — historical owner-first reconciliation on this governance batch merge | [I292](iterations/I292-search-compatible-backend-boundary.md) / [SEARCH-001-B](backlog/active/SEARCH-001-B-compatible-search-backends.md) / #642 | Accepted final **Completion Commit `7728f7681df11a9d715a0e479590c1002c53a26f`** (#660), exact-head CI #3009 SUCCESS, prior docs #663; no production routing change. #642 closes only after this status PR merges; #624 stays Open. |
| I293 Talos-owned SearchRouter / SEARCH-001-C | Complete / Closed | [I293](iterations/I293-search-router.md) / [SEARCH-001-C](backlog/active/SEARCH-001-C-search-router.md) / #643 | Completion Commit `eb870cdf0a63f45f20d89f1a50eba276f9198643` (#808 merge); CI3676/run `41281303499` green, including successful Windows rerun/dependent workspace jobs; independent review `6554584202` found no security/API/#814 parity blocker; final CAS compare 7 ahead / 0 behind pre-merge `main` `8b11e5f49794ea17f09c96eff8d59a6bf8f9a3d6`. SEARCH-001-D/#644 is Complete / Closed with BLOCKED / ZERO-ADMISSION; no provider was admitted, and E/F remain unauthorized. |
| I294 Native provider evidence / SEARCH-001-D | Complete / Closed | [I294](iterations/I294-search-provider-evidence.md) / [SEARCH-001-D](backlog/active/SEARCH-001-D-provider-evidence-gate.md) / #644 | #831 merge `bdb98b2b47dbb76111f5b053a226efbb033c6b34`; pre-existing Completion Commit `0afeb5b1a0d228d414a53ca2947bfd835c3f598b` (#830); research/evidence gate closed BLOCKED / ZERO-ADMISSION, no provider admitted; SEARCH-001-E/F remain unauthorized and parent #624 remains open. |
| I296 Rust 1.99 toolchain maintenance / TOOLCHAIN-001 | Complete / Closed | [I296](iterations/I296-rust-199-toolchain-maintenance.md) / [TOOLCHAIN-001](backlog/active/TOOLCHAIN-001-rust-199-pinned-toolchain.md) | #695 merged as `435b6cf5`; six exact-head CI jobs, independent Agent review and CAS passed. MSRV, dependencies, lockfile and release version unchanged; dependency warning retained. |
| I297 Provider default retry and dispatch window / PROVIDER-007 | Complete / Closed | [I297](iterations/I297-provider-default-retry-and-dispatch-window.md) / [PROVIDER-007](backlog/active/PROVIDER-007-default-retry-and-dispatch-window.md) | #694 merged as `97b29bd8`; defaults 300/5 with explicit overrides preserved. Six CI jobs, independent Agent review and CAS passed; no publication. |
| v0.10.0 consolidation and publication | Complete / Released | [Release task](tasks/2026-09-20-v0100-publication.md) | Completion Commit `227d735f`; tag `v0.10.0`; GitHub workflow `35520769399` published five verified archives; 21 registry-enabled crates published after GitHub. |
| v0.10.1 publication | Complete / Released | [Release task](tasks/2026-09-22-v0101-publication.md) | Completion Commit `ab71e02a`; tag `v0.10.1`; GitHub workflow `35692271800` succeeded; five archive checksums verified; 21 crates published and externally retrieved through Cargo. Yanked transitive dependency warning retained in owner. |
| v0.12.0-preview.5 | Complete / Closed | [REL-0120-P5](tasks/2026-12-24-v0120-preview5.md) | Completion Commit `bcc02b959`. Verified 16 [GitHub prerelease](https://github.com/wjhuang88/talos/releases/tag/v0.12.0-preview.5) files and 22 crates. Both Linux x86_64 installs passed image and Computer checks. Stable stays at v0.11.7. |
| v0.12.0-preview.4 | Complete / Closed | [REL-0120-P4](tasks/2026-12-22-v0120-preview4.md) | Completion Commit `c6d4d1d3f`. Verified 16 [GitHub prerelease](https://github.com/wjhuang88/talos/releases/tag/v0.12.0-preview.4) assets and 22 crates. Both installations restored preview.2 and preview.3 sessions for #1463. Stable stays at v0.11.7. |
| v0.12.0-preview.3 | Complete / Closed | [REL-0120-P3](tasks/2026-12-22-v0120-preview3.md) | Completion Commit `3b85aaff4`. Verified all 16 [GitHub prerelease](https://github.com/wjhuang88/talos/releases/tag/v0.12.0-preview.3) assets and 22 crates. Rust and Python direct downloads passed on both installation paths. Stable stays at v0.11.7. |
| v0.12.0-preview.2 | Complete / Closed | [REL-0120](tasks/2026-12-18-v0120-preview.md) | Completion Commit `bd9248f79`. [GitHub prerelease](https://github.com/wjhuang88/talos/releases/tag/v0.12.0-preview.2) verified on run `50236132740` with 16 assets. All 22 crates verified. Stable stays at v0.11.7. This preview predates the I406 direct commands. |
| v0.11.0 publication | Complete / Released | [Release task](tasks/2026-11-30-v0110-publication.md) | Completion Commit `8956bb523`. Five verified GitHub archives and 21 published crates. |
| v0.11.2 publication | Complete / Released | [Release task](tasks/2026-12-01-v0112-publication.md) | Completion Commit `f2ba81f2`; tag `v0.11.2`; workflow `46563589183`; five archive checksums verified; 21 crates published. |
| v0.11.5 publication | Complete / Released | [Release task](tasks/2026-12-05-v0115-publication.md) | Completion Commit `7d5e2087`. Five archives verified and 21 crates published. |
| v0.11.1 publication | Complete / Released | [Release task](tasks/2026-11-30-v0111-publication.md) | Completion Commit `83c5cc8f`; tag `v0.11.1`; release workflow `46458464813`; five archive checksums verified; all 21 registry-enabled crates published and Cargo lookup verified. |
| I273 Bounded Model Decisions | Complete / Closed | [I273](iterations/I273-bounded-model-decisions.md) / #285 | Implementations #559/#562 merged as `e4173caf`/`edc0b09a`; exact-head CI runs `34838903222`/`34918446844` 5/5; owner closeout recorded. |
| I277 Desktop Mock Visual and Localization Slice | Implementation delivered; acceptance Deferred | [I277](iterations/I277-desktop-mock-visual-i18n.md) / [DESKTOP-001-D3](backlog/active/DESKTOP-001-D3-mock-visual-i18n.md) / #29 | #571/#573 merged as 707b538e/8caf2b3a. Maintainer defers remaining human/device checks because conditions are unavailable; resume when available, non-blocking for I282. Owner evidence state remains Review / Claimed. |
| I262 OBeiBuddy Contract Clarification | Complete / Closed | [I262](iterations/I262-obeibuddy-contract-clarification.md) / [INTEGRATION-001](backlog/active/INTEGRATION-001-obeibuddy-upstream-contract-clarification.md) / #520 | Completion Commit `86a7ef76`; Request A clarified, Request B Deferred. |
| I258 Bundle Migration Decision | Complete / Closed | [I258](iterations/I258-bundle-manifest-migration-contract.md) | #536 merged as `9994397b`; ADR-073 accepted by maintainer. BUNDLE implementation requires separate claim and review. |
| I248 Dependency Governance | Complete / Closed | [DEPENDENCY-001](backlog/active/DEPENDENCY-001-dependency-upgrade-governance.md) / [I248](iterations/I248-dependency-governance-closed-loop.md) | #497 implementation `dbd847ec`; #498 merged as `a7d168ee`, acceptance head `5d2e4443`, CI `34074942674`, independent review `5564114577`. Full dependency upgrade remains I250. |
| I250 Full Workspace Dependency Upgrade | Complete / Closed | [DEPENDENCY-002](backlog/active/DEPENDENCY-002-full-workspace-dependency-upgrade.md) / [I250](iterations/I250-full-workspace-dependency-upgrade.md) / Issue #474 | #501 merged as `76f0a41b`; accepted baseline records 71 identity rows; residuals continue under DEPENDENCY-003 / #502. |
| DEPENDENCY-003-A libc Stable Baseline Migration | Active / Claimed | [DEPENDENCY-003-A](backlog/active/DEPENDENCY-003-A-libc-stable-baseline-migration.md) / Issue #502 | Governance claim #604 selects Talos-direct `libc` 1.0 prerelease -> stable `0.2`, resulting lock/fixture refresh and platform evidence only. Independent ADR-007/ADR-082 native/escape-vector review required; dependency-SOP validation and post-merge baseline closeout are mandatory; no Rust hardening behavior or advisory-evidence implementation. |
| I251 Pre-Provider Rejection Terminalization | Complete / Closed | [RUNTIME-007](backlog/active/RUNTIME-007-preprovider-rejection-terminalization.md) / [I251](iterations/I251-runtime007-preprovider-terminalization.md) / Issue #499 | Implemented and merged as `c9225abf`; #466 remains a separate architecture parent. |
| I252 Capability/Provider Descriptor Contract | Complete / Closed | [CAP-001](backlog/active/CAP-001-progressive-capability-provider-architecture.md) / [I252](iterations/I252-capability-provider-descriptor-contract.md) / Issue #466 | Completion Commit `71cc03b322d80d19c3767e4ef2014fecb84c1994`; PR #507 merged as `0835afc4b982a5ed409ccfb55538bbeaf6fe5eab`; CI `34294884578`; independent Agent-role approval `5596471399`. Parent CAP-001 remains Refinement / Unclaimed. |
| I253 Capability Architecture Governance Convergence | Complete / Closed | [CAP-001-G](backlog/active/CAP-001-G-governance-convergence.md) / [I253](iterations/I253-capability-governance-convergence.md) / Issue #519 (parent #466) | Completion Commit `60851fb23128a151ecbd17e86ec4730ffebb3135` via PR #521 merge. Child Issue map #508-#517 remains separately governed; I254 owns CAP-001-B/#512. |
| I254 Capability Registry And Resolver | Complete / Closed | [CAP-001-B](backlog/active/CAP-001-B-capability-registry-resolver.md) / [I254](iterations/I254-capability-registry-resolver.md) / Issue #512 | Completion Commits `d03da494`, `63328e53`; #525 merged at `80b6678b`, CI `34441380091` 5/5 and independent review `5613682105`. Library-only; no child activation. |
| I256 UI-Neutral Text Semantics | Complete / Closed | [TEXT-001](backlog/active/TEXT-001-ui-neutral-text-semantics.md) / [I256](iterations/I256-ui-neutral-text-semantics.md) / #511 | Completion Commit `a1a215e02635a984c4ee3524d18f4c096eb83fa9`; PR #531 merged, CI `34476929013`, independent approval `5618698607`. |
| I255 Plugin Capability Lifecycle | Complete / Closed | [CAP-001-C](backlog/active/CAP-001-C-plugin-capability-carriers.md) / [I255](iterations/I255-plugin-capability-lifecycle.md) / #513 | Claim #527 effective at `07066e76`; installed Plugin declarations/lifecycle/CLI integration only. Completion Commit `e1b9997a`; #528 merge `9404c338`; CI `34471207754` and independent API/security review `5617962523` passed. |
| I261 Rust WASM Language Provider Vertical Slice | Complete / Closed | [LANG-002](backlog/active/LANG-002-rust-language-provider-vertical-slice.md) / [I261](iterations/I261-lang002-rust-wasm-provider.md) / #516 | Completion Commit `935c4b86`; PR #543 merged after exact-head CI `34694711467` and independent security/dependency approval `5646284106`. |
| I219 First-Class Scoped Grants | Complete / Closed | [PERM-006-B](backlog/active/PERM-006-B-scoped-grant-store.md) / [I219](iterations/I219-perm006b-first-class-scoped-grants.md) / [PERM-006](backlog/active/PERM-006-permission-pipeline-convergence.md) | Completion Commits `56436027`/`d0c96048`; exact head `97028ac0`, CI `32579790496`, review `5381051760`, CAS and PR #368 merge `de79ad46`. C-E remain separately blocked. |
| I213 Dashboard Live Activity And Log Viewer | Complete / Closed | [WEB-001-B](backlog/active/WEB-001-B-dashboard-live-activity-log-viewer.md) / [I213](iterations/I213-dashboard-live-activity-log-viewer.md) / [WEB-001](backlog/active/WEB-001-embedded-web-control-surface.md) | Completion Commit `9f963d0ca662f334fe007d0fcfc857640a2a5bd6`; PR #372 merge after exact-head CI `32680547034`, independent security review `5390029881` and merge-time CAS. |
| I215 Local Convergence And Stage Validation | Complete / Closed | [GOV-008](backlog/active/GOV-008-local-convergence-stage-validation.md) / [I215](iterations/I215-local-convergence-stage-validation.md) / [Issue #339](https://github.com/wjhuang88/talos/issues/339) | Completion Commit `06e61e3c`; PR #341 merged as `81a603b4` after CI `32442052401`, review `5365129718` and CAS. Resume I214/#338 under the revised workflow. |
| I169 Transactional Batched Steering Turn | **Complete — PR #131 merged (2026-08-06)** | [TUI-044](backlog/active/TUI-044-transactional-batched-steering-turn.md) / [I169](iterations/I169-batched-steering-turn.md) / [ADR-056](decisions/056-transactional-steering-submission-boundary.md) / [Issue #119](https://github.com/wjhuang88/talos/issues/119) | Completion merge `685d3b4f4088a172551f8c844a89f5dee9469430`; exact accepted Head `90165cace4625c0f27616b3e1b9871bcb6a10186`; CI `31010166558`; rebuilt real-terminal acceptance passed. ADR-056 Accepted and Issue #119 completed. Issue #136 remains independent and non-blocking. |
| I170 Windows Shell And Portability Recovery | Complete — PR #126 merged (2026-08-01) | [I170](iterations/I170-windows-workspace-validation-unblocker.md) / [TOOL-023-A](backlog/active/TOOL-023-A-bash-timeout-fix.md) / [TOOL-023-C](backlog/active/TOOL-023-C-windows-powershell.md) / [ADR-057](decisions/057-windows-powershell-process-boundary.md) | Completion merge `592254d73a98166df48da0139a02df67e9cd2cd6`; exact Head `8cfe8edb2dbda581244f583fb809591391a54298`, CI `30705366763`, artifact `8820174164`. Direct-child-only timeout residual remains separately owned; archival PR #121 stays immutable. |
| Four-Month Trust And Productization Plan | Complete (2026-07-12) | [developer long task](tasks/2026-07-12-developer-trust-productization-long-task.md) / [2026-07-12 plan](tasks/2026-07-12-four-month-trust-productization-plan.md) / [security review](reference/I117-PERMISSION-SECURITY-REVIEW-2026-07-12.md) / [REL-002 report](reference/REL-002-READINESS-REPORT-2026-07-12.md) | I116-I119 and LT002 complete. Permission evidence remains diagnostic-only; installer local fixture and socket-capable preflight pass; I085 terminal walkthrough passed. REL-002 remains NO-GO and no release is authorized. |
| Four-Month Scheduled Follow-Ups | Complete — I124-I127 (2026-07-15) | [execution package](tasks/2026-07-13-scheduled-followups-execution-package.md) / [program plan](tasks/2026-07-13-four-month-scheduled-followups-plan.md) / [I127](iterations/I127-scheduler-reliability-closeout.md) | I127 closes production full-queue handling (`try_send` → bounded tool error) and an independently replayed clean-HOME register/fire/list/cancel/shutdown packet. Full locked validation and governance pass. REL-002 remains NO-GO; no release action. |
| Embedded Durable Runtime Sessions | Complete — I128 (2026-07-15) | [I128](iterations/I128-embedded-durable-runtime-sessions.md) / [ADR-042](decisions/042-embedded-durable-runtime-session-boundary.md) | Host-selected directory and opaque external ID bind to UUID TLOG state; atomic successful-turn persistence, transcript filtering, runtime rebuild, lifecycle, and locked workspace evidence are complete. |
| Four-Month Product And Risk Plan | P100-P150 Complete — Program Delivered (2026-07-16) | [program plan](tasks/2026-07-15-four-month-product-risk-plan.md) / [execution package](tasks/2026-07-15-product-risk-execution-package.md) / [I132](iterations/I132-task001-persistent-task-defer.md) / [ADR-043](decisions/043-defer-persistent-task-runtime.md) | I129-I133 Complete. SESSION-006 and Issue #36 were subsequently closed by I135 on 2026-07-17. TASK-001/#38 is now superseded with deferred differences retained in its owner; A2A-001/#40 remains Deferred under ADR-044. |
| I134 Snapshot-Anchored File Edits | Complete (2026-07-16) | [I134](iterations/I134-model-private-snapshot-anchored-file-edits.md) / [TOOL-022](backlog/active/TOOL-022-model-private-snapshot-anchored-edits.md) / [ADR-045](decisions/045-transient-model-private-tool-projection.md) | Two-hex model anchors, full-revision atomic edit, current permission enforcement, sanitized UI/Hook/TLOG projections, legacy compatibility, real allowed/denied Runtime flows, and the full locked validation ladder pass. |
| Four-Month Reliability, Extensibility, And Memory Quality | Complete — v0.3.8 (2026-07-17) | [program](tasks/2026-07-16-four-month-reliability-extensibility-plan.md) / [execution package](tasks/2026-07-16-reliability-extensibility-execution-package.md) / [I139](iterations/I139-four-month-reliability-closeout.md) | N200-N250 Complete. I135-I139, SEC-001, RUNTIME-001 all delivered. v0.3.8 tagged and pushed. All validation green. REL-002 remains NO-GO. |
| I140 SEC-001 External-Path Authorization | Complete (2026-07-17) | [I140](iterations/I140-sec001-external-path-authorization.md) / [SEC-001](backlog/active/SEC-001-external-path-authorization.md) / [security review](reference/I140-SEC001-SECURITY-REVIEW-2026-07-17.md) | Exact tool/nature/path approval across Runtime/CLI/TUI and all five file operations accepted after Deny/headless/symlink fail-closed review and the full locked validation ladder. |
| Model Picker And Status-Bar Intake | Complete — MODEL-007 + TUI-031 (2026-07-18) | [MODEL-007](backlog/active/MODEL-007-hierarchical-model-variant-selection.md) / [TUI-031](backlog/active/TUI-031-contextual-workspace-status-bar.md) / [I141](iterations/I141-model-variant-picker-and-status-bar.md) / [ADR-048](decisions/048-model-variant-representation.md) | Three-stage Provider → Model → Variant picker (variant stage conditional, mirrors `/connect` UX), Recent group persisted at `~/.talos/recent_models.json` with LRU ≤5, contextual status bar with `gix`-based git branch/dirty + platform label + width-aware tiers. Full locked validation, release preflight, and governance validation all green. |
| Composer Multiline Wrap | Complete — TUI-032/I142 (2026-07-20; regression corrected 2026-07-28) | [TUI-032](backlog/active/TUI-032-composer-multiline-wrap.md) / [I142](iterations/I142-composer-multiline-wrap.md) | Maintainer Alacritty acceptance passed. Post-completion commit `4a2d31a` restores modified Enter after the Alternate-Screen migration by owning keyboard mode on the active screen; Ctrl+J remains the fallback. |
| Release 0.4.0 Closeout | Complete — validated tag pushed; CI tracking waived (2026-07-20) | [release task](tasks/2026-07-20-release-0.4.0-closeout.md) | Release commit `fa276fd` and annotated `v0.4.0` tag are on origin; [Release workflow 29695174756](https://github.com/wjhuang88/talos/actions/runs/29695174756) was triggered. CI completion is intentionally not tracked. |
| Release 0.5.0 Closeout | Complete — validated tag pushed; CI tracking waived (2026-07-22) | [release task](tasks/2026-07-22-release-0.5.0-closeout.md) / [release highlights](releases/v0.5.0.md) | Release commit `3eec574` and annotated `v0.5.0` tag are on origin. The tag-driven Release workflow was handed off without waiting for CI. The release notes lead with compatible-provider discovery/activation and safe local-image attachments. |
| Release 0.6.0 Closeout | Complete — validated tag pushed; CI tracking waived (2026-07-28) | [release task](tasks/2026-07-28-release-0.6.0-closeout.md) / [release highlights](releases/v0.6.0.md) | Release commit `8eaa8dd` and annotated `v0.6.0` tag are on origin. [Release workflow 30325480105](https://github.com/wjhuang88/talos/actions/runs/30325480105) passed remote preflight and was handed off during platform builds at the maintainer's direction. No completed asset claim is made. This product snapshot does not complete the active v0.6 Program or change REL-002 NO-GO. |
| Release 0.6.1 Closeout | Complete — validated tag and GitHub Release published (2026-07-31) | [release task](tasks/2026-07-31-release-0.6.1-closeout.md) / [release highlights](releases/v0.6.1.md) | Annotated `v0.6.1` and all five platform archives plus checksums were published by the one-shot GitHub workflow. Talos remains pre-1.0; REL-002 remains NO-GO. |
| Release 0.7.0 Closeout | Complete — validated tag and GitHub Release published (2026-08-06) | [release task](tasks/2026-08-06-release-0.7.0-closeout.md) / [release highlights](releases/v0.7.0.md) | Initial tag at `95351f64` failed CI preflight (closeout task had active "In progress" status without Collaboration Claim). Fixed closeout task status, re-pushed tag to `58e48fed`. Workflow [31074546153](https://github.com/wjhuang88/talos/actions/runs/31074546153) completed: all 5 platform archives + checksums published. Talos remains pre-1.0; REL-002 remains NO-GO. |
| I156 TUI Narrow-Viewport And Resize Robustness | Complete — maintainer Alacritty walkthrough passed 2026-07-27 | [I156](iterations/I156-tui-narrow-viewport-resize.md) / [TUI-035](backlog/active/TUI-035-narrow-viewport-and-resize-rendering-robustness.md) | All 4 walkthrough cases passed (tool-call width matrix, extreme narrow, continuous wide→narrow drag, height-only shrink). Completion commits include `6909675` and the accepted Alternate-Screen correction chain through `d4d95ad`. |
| I163 Policy-Controlled Linked Skill Discovery | Complete (2026-07-28) | [I163](iterations/I163-policy-controlled-linked-skill-discovery.md) / [SKILL-003](backlog/active/SKILL-003-policy-controlled-linked-skill-discovery.md) / [ADR-022](decisions/022-agent-config-compatibility-boundary.md) | Existing implementation commits `04999f1`, `bfb8c22`, `b7e3704`, `a0079dd`, `e11481d`, and `12ef1e3` are the completion evidence. Windows link behavior and Level-2 containment remain explicit residuals. |
| I164 Startup Inline Composer Continuity | Paused — superseded target | [I164](iterations/I164-startup-inline-composer-continuity.md) / [TUI-038](backlog/active/TUI-038-startup-inline-composer-continuity.md) | Published first-submit-to-bottom baseline remains historical evidence; no Completion Commit. |
| I165 Growing Conversation Composer Continuity | Complete — maintainer rebuilt-binary acceptance passed 2026-07-28 | [I165](iterations/I165-growing-conversation-composer-continuity.md) / [TUI-039](backlog/active/TUI-039-growing-conversation-composer-continuity.md) | `8e6ffe9`, `dc52b21`, `97267a` keep composer beside short Logo/history flow; switch to bounded bottom layout only on overflow or anchored history. 466 TUI tests pass. All 9 human acceptance cases (A–I) PASS. |
| I166 Interrupt Shortcut Reliability | Complete — maintainer Alacritty acceptance passed 2026-07-28 | [I166](iterations/I166-interrupt-shortcut-reliability.md) / [TUI-036](backlog/active/TUI-036-interrupt-shortcut-reliability.md) | Completion commits `d1a8759e`, `d85514ef`, and `264ba8c0`. 483 TUI + 2545 workspace tests pass; all guided Esc/Ctrl+C, queued-turn, modal-priority, multiline, exit, and terminal-restore cases passed. |
| I157 Provider Removal And Credential Clear | Complete — stale-snapshot correction verified 2026-07-30 | [I157](iterations/I157-provider-removal-credential-clear.md) / [MODEL-010](backlog/active/MODEL-010-provider-removal-and-credential-clear.md) | Completion commit `5aac6756`: shared mutation lock plus latest-state semantic updates prevent stale interactive snapshots from restoring removed providers or credentials. |
| I167 Approval Option Contrast | Complete — maintainer real-terminal review passed 2026-07-29 | [I167](iterations/I167-approval-option-contrast.md) / [TUI-040](backlog/active/TUI-040-approval-option-contrast.md) | Completion implementation `3356aac`: readable unselected approval choices with selected styling and approval behavior preserved. |
| I168 Provider Terminal Outcome Integrity | Complete (2026-07-30) | [I168](iterations/I168-provider-terminal-outcome-integrity.md) / [RUNTIME-003](backlog/active/RUNTIME-003-provider-terminal-outcome-integrity.md) | Completion Commit `86262d02`; reviewed known-terminal policies, bounded diagnostics, stdout/stderr ordering, 2681 workspace tests, and negative dual-protocol fixtures pass. |
| v0.6 Runtime Productization Program | I159 Complete / I160 Complete / I161 Complete / I162 Complete/Closed (2026-08-15) | [four-month package](tasks/2026-07-28-four-month-v06-execution-package.md) / [program](tasks/2026-07-26-v0.6-runtime-productization-program.md) / [ARCH-031](backlog/active/ARCH-031-crate-publication-boundary.md) / [ADR-053](decisions/053-tool-registration-composition.md) / [I159](iterations/I159-talos-tools-feature-boundary.md) / [I160](iterations/I160-shared-cli-runtime-composition.md) / [I161](iterations/I161-sandbox-fallback-and-coding-preset.md) / [I162](iterations/I162-v0.6-sdk-publication-readiness.md) | I159 Completion Commit `d886917e`; I160 Completion Commit `0524e82f`; I161 Completion Commits `74c5502d`/`3ca2ec62`; I162 Completion Commit `077b347d`, PR #255 merged as `16564ba0`, reviewed NO-GO. |
| v0.8.0 GitHub-First Crates Publication | Complete / Closed | [long task](tasks/2026-08-14-v080-github-first-crates-publication.md) / [ARCH-031](backlog/active/ARCH-031-crate-publication-boundary.md) / [I159](iterations/I159-talos-tools-feature-boundary.md) / [I160](iterations/I160-shared-cli-runtime-composition.md) / [I161](iterations/I161-sandbox-fallback-and-coding-preset.md) / [I162](iterations/I162-v0.6-sdk-publication-readiness.md) / [I204](iterations/I204-v080-release-candidate-readiness.md) / [REL-003](backlog/active/REL-003-v080-github-and-crates-publication.md) / [I203](iterations/I203-v080-github-and-crates-publication.md) | I203 Completion Commits `b0354ae6`/`d8e1aa26`/`d5de4a65`; PR #264 merge `f425e7bc`; tag/Release workflow `31953951828` succeeded before all 20 crates published. External install returned `talos 0.8.0`; registry-only runtime fixture passed. |
| v0.9.0 GitHub-First Crates Publication | Complete / Closed | [task](tasks/2026-09-03-v090-github-first-crates-publication.md) / [REL-005](backlog/active/REL-005-v090-github-and-crates-publication.md) / [I245](iterations/I245-v090-github-and-crates-publication.md) | Completion Commit `fad6e24e`; tag `v0.9.0`, GitHub workflow `33825995467`, 20 crates.io packages and external CLI/runtime acceptance completed. `talos-models` remains unpublished. |
| Steering and Capability Seam Serial Plan | I207 Complete / Closed; I208 Complete / Closed; I246 Complete / Closed | [task](tasks/2026-09-04-steering-and-capability-seam-serial-plan.md) / [I207](iterations/I207-tui049-steering-wrap-padding.md) / [I208](iterations/I208-tui050-steering-insertion-boundary.md) / [I246](iterations/I246-cap001-p0-compatibility-preparation.md) | I246 claim #491 merged as `f913d28b`; implementation #492 merged as `9a3c1d86`; I246 completion evidence recorded. |
| I204 v0.8.0 Release-Candidate Registry Readiness | Complete / Closed | [ARCH-031-E](backlog/active/ARCH-031-E-v080-release-candidate-readiness.md) / [I204](iterations/I204-v080-release-candidate-readiness.md) / [I162](iterations/I162-v0.6-sdk-publication-readiness.md) / [I204 packet](reference/I204-V080-READINESS-2026-08-16.md) | Completion Commit `f46094e3`; PR #260 merged as `7c10afe3`; reviewed conditional GO only for preparing I203 claim. No version bump, tag, GitHub Release, or Cargo publish is authorized by I204. |

## Review

| Item | State | Owner Doc | Gate |
|---|---|---|---|
| Provider Streaming UTF-8 Integrity | Complete / Closed | [PROVIDER-005](backlog/active/PROVIDER-005-streaming-utf8-chunk-boundary.md) / [Issue #270](https://github.com/wjhuang88/talos/issues/270) / [PR #271](https://github.com/wjhuang88/talos/pull/271) | Completion Commit `1d31847a`; PR #271 merged as `89523dbc` after exact-head CI `32002811484`, indepe…3139 tokens truncated…ng88/talos/issues/285) | Authority/precedence ADR, child implementations, behavior harness, bounded decisions and protocol automation merged; acceptance matrix and closeout recorded. |
| Workspace Architecture Rebaseline | P1 Complete / I171 | [ARCH-034-D](backlog/active/ARCH-034-D-current-state-architecture-rebaseline.md) / [I171](iterations/I171-workspace-architecture-rebaseline.md) / [August audit](reference/ARCHITECTURE-AUDIT-2026-08.md) | Completion Commit `56f419f7`; source audit/register evidence `c88c1d1a`; R02-R11 owners validated. I159-I162 are Complete/Closed; I162 readiness Completion Commit is `077b347d` and PR #255 merged as `16564ba0`. Production remediation remains separately claimed. |
| ARCH-034-R02 Legacy Projection | P2 Complete / I172 | [ARCH-034-R02](backlog/active/ARCH-034-R02-cli-tui-bridge-decomposition.md) / [I172](iterations/I172-cli-tui-bridge-legacy-projection.md) | Completion Commit `4084138dc0652d3200045847d42518d9ecb66231`; PR #144 merged at `c1dc67ae`; exact-head CI `31137882248` passed. |
| ARCH-034-R03 Todo Decomposition | P2 Complete / I173 | [ARCH-034-R03](backlog/active/ARCH-034-R03-todo-module-decomposition.md) / [I173](iterations/I173-todo-module-decomposition.md) / PR #149 | Completion Commit `e4818e34c1e047c41d41abc1f7859c7984008e83`; PR #149 merged as `506311dc`; exact-head CI `31143057387` passed. |
| ARCH-034-R05 TUI App Coordinator | P2 Complete / I174 | [ARCH-034-R05](backlog/active/ARCH-034-R05-tui-app-coordinator-decomposition.md) / [I174](iterations/I174-tui-app-coordinator-decomposition.md) / PR #152 | Completion Commit `e4248bfedd17c91aebb24c80c60580fcbcebec62`; PR #152 merged at `62b09c277713bea8404ed7ef9c7f50354e5a2e17`; exact-head CI `31148908291` passed. |
| ARCH-034-R06 Conversation Engine | P2 Complete / I175 | [ARCH-034-R06](backlog/active/ARCH-034-R06-conversation-engine-decomposition.md) / [I175](iterations/I175-conversation-engine-decomposition.md) / PR #156 | Completion Commit `5c45322245788e12316dffbe1f9cfacef390eff8`; PR #156 merged at `73898bdba0d072886c79023c048250190a3b5e04`; exact-head CI `31152972959` passed. R04 remains Refinement. |
| ARCH-034-R07 CLI Session Handlers | P2 Complete / I176 | [ARCH-034-R07](backlog/active/ARCH-034-R07-session-handler-decomposition.md) / [I176](iterations/I176-cli-session-handler-decomposition.md) / PR #159 | Completion Commit `1de3243d`; PR #159 merged at `37c557271b906664022476bd2775c5cd77f2b8ea`; exact-head CI `31160309818` passed. R04 remains Refinement; later child status is tracked by its own row. |
| ARCH-034-R08 Agent Session Custody | P2 Complete / I177 / PR #162 | [ARCH-034-R08](backlog/active/ARCH-034-R08-agent-session-custody-decomposition.md) / [I177](iterations/I177-agent-session-custody-decomposition.md) / PR #162 | Completion Commit `f505eea8` (squash merge of implementation `786aa571`); exact-head CI `31166594367` passed. R04 remains Refinement; later child status is tracked by its own row. |
| ARCH-034-R09 Pending Submission Store | P2 Complete / I178 / PR #165 | [ARCH-034-R09](backlog/active/ARCH-034-R09-pending-submission-store-decomposition.md) / [I178](iterations/I178-pending-submission-store-decomposition.md) / PR #165 | Completion Commit `f92634803560dc50e0b15ca8d7d511e9928c983f` (squash merge of source implementation `c662a7e6`); exact-head CI `31180591881` passed. R04 remains Refinement; later child status is tracked by its own row. |
| ARCH-034-R10 Core Tool Facade | P2 Complete / I179 / PR #168 | [ARCH-034-R10](backlog/active/ARCH-034-R10-core-tool-facade-decomposition.md) / [I179](iterations/I179-core-tool-facade-decomposition.md) / PR #168 | Completion Commit `dafc9be08736aee91e0f9cdd92e5226930808061` (squash merge of source implementation `63d494c5`); exact-head CI `31189425069` passed. R04 remains Refinement; R11 current status is tracked separately. |
| ARCH-034-R11 Architecture Documentation Truth | P1 Complete / I180 / PR #171 | [ARCH-034-R11](backlog/active/ARCH-034-R11-architecture-documentation-truth.md) / [I180](iterations/I180-architecture-documentation-truth.md) / PR #171 | Completion Commit `10cceec6aeb9089fe9c830355992c8fc60430d63` (squash merge of source implementation `fd8ac75d`); exact-head CI `31238721507` passed. R04 is tracked by its own current row. |
| ARCH-034-R04 Native/Panic Boundary Remediation | P1 Partial / I183 Complete | [ARCH-034-R04](backlog/active/ARCH-034-R04-native-boundary-containment.md) / [AG-7](backlog/active/ARCH-034-R04-AG7-sqlite-adr-reconciliation.md) / [I183](iterations/I183-sqlite-adr-reconciliation.md) | AG-4/I182 completed at `ae31242b`; AG-7/I183 completed at `edf903aa96574043294923ad60b0cefe9730f8c4`. Other R04 children and AG-11/12 residuals remain unclaimed. |
| Memory Admission Safety | P0 Complete / Closed I421 | [MEM-010](backlog/active/MEM-010-user-origin-memory-admission.md) / [Issue #114](https://github.com/wjhuang88/talos/issues/114) | Verified user-only admission before retirement. Model global writes require current-user text. #1531 `6310b9a3c`. |
| Permission Pipeline Convergence | P0 A/B/C Complete; D Ready; E Blocked | [PERM-006-C](backlog/active/PERM-006-C-agent-owned-permission-pipeline.md) / [I221](iterations/I221-perm006c-agent-owned-pipeline.md) / [I220](iterations/I220-perm006c-agent-owned-pipeline-decision.md) / [PERM-006](backlog/active/PERM-006-permission-pipeline-convergence.md) | I221 Completion Commit `49d1546c`; PR #376 merged as `f9e6706d` after CI `32640691772`, independent permission/security/API approval `5386153429` and CAS. D is Ready/Unclaimed; E remains Blocked/Unclaimed on D. `/auto` and TOOL-024 remain separately governed. |
| Model-Assisted Auto Permission Decisions | Complete / Closed — A/I218, B/I233, C0/I235, C/I234 and D/I236 | [PERM-007](backlog/active/PERM-007-model-assisted-goal-permission-decisions.md) / [I236](iterations/I236-perm007d-cross-surface-conformance.md) / [Issue #188](https://github.com/wjhuang88/talos/issues/188) | I236 Completion Commit `5cb6ddc5b6e025ca9f116401f85aeb9a90cc8bba`; PR #438 merged after exact-head CI `33291156177` and independent approval `5466806184`. |
| PERM-007-C capability decision | Complete / Closed | [PERM-007-C0](backlog/active/PERM-007-C0-atomic-create-capability-decision.md) / [I235](iterations/I235-perm007c-atomic-create-capability-decision.md) / [Issue #188](https://github.com/wjhuang88/talos/issues/188) | Completion Commit `71acbe0c`; PR #432 accepted the decision-only capability contract. I234 remains separately responsible for implementation. |
| Dashboard Read-Only Visual Shell | P1 Complete / I195 Closed | [WEB-001-A](backlog/active/WEB-001-A-dashboard-read-only-visual-shell.md) / [I195](iterations/I195-dashboard-read-only-visual-shell.md) / [WEB-001](backlog/active/WEB-001-embedded-web-control-surface.md) | Completion Commit `490503db`; PR #233 merged after exact-head CI `32087223234`, accepted independent AI review, human browser acceptance and merge-time CAS. Excluded live/write/control/remote capabilities remain separately governed. |
| Dashboard Live Activity And Log Viewer | P1 Complete / Closed | [WEB-001-B](backlog/active/WEB-001-B-dashboard-live-activity-log-viewer.md) / [I213](iterations/I213-dashboard-live-activity-log-viewer.md) / [WEB-001](backlog/active/WEB-001-embedded-web-control-surface.md) | Completion Commit `9f963d0ca662f334fe007d0fcfc857640a2a5bd6`; implementation PR #372 merged after CI `32680547034` and review `5390029881`. |
| Desktop D0 Renderer/Host Boundary | Complete / I194 | [DESKTOP-001-D0](backlog/active/DESKTOP-001-D0-renderer-host-boundary.md) / [I194](iterations/I194-desktop-renderer-host-boundary.md) / [DESKTOP-001](backlog/active/DESKTOP-001-desktop-product-direction.md) | Completion Commit `0a47208ce6fad23c706ebede8b3d07111b9303dc`; persistent source evidence is in the [dependency/security matrix](reference/DESKTOP-I194-DEPENDENCY-SECURITY-MATRIX.md). Subsequent ADR-059 acceptance governs I277's isolated renderer work; D0 completion is not implementation evidence. |
| Runtime Session And Protocol Foundations | RUNTIME-005 Complete / Closed | [SESSION-008](backlog/active/SESSION-008-interrupted-turn-partial-persistence.md) / [RUNTIME-005](backlog/active/RUNTIME-005-bounded-graceful-shutdown.md) / [RUNTIME-005-C](backlog/active/RUNTIME-005-C-ordered-finalizer-durable-closure.md) / [I217](iterations/I217-runtime005c-ordered-finalizer-durable-closure.md) | A/B/C Completion Commits `6719c876`/`c123328d`/`44e840d7`; Issue #45 closed after I263 evidence `0f021a6f` and merge `239a01cc`; Issue #49 closed after evidence-bearing closeout. |
| Runtime Single-Direct-Dependency SDK Facade | Complete / Closed | [RUNTIME-006](backlog/active/RUNTIME-006-single-dependency-sdk-facade.md) / [I280](iterations/I280-runtime006-single-dependency-sdk.md) / [Issue #234](https://github.com/wjhuang88/talos/issues/234) | Completion Commit `007ca29d`; implementation #584 and owner closeout #585 merged; no release. |
| Session Semantic Rebaseline | Complete / Closed (I353) | [SESSION-011](backlog/active/SESSION-011-session-semantic-rebaseline.md) / Issue #612 | Architecture/coordination owner only; preserve TLOG/durable-session invariants and decompose bounded child migrations before implementation. |
| Runtime Event Compatibility Closeout | Refinement / Unclaimed | [RUNTIME-008](backlog/active/RUNTIME-008-runtime-event-compatibility-closeout.md) / Issue #613 | Deprecation/removal owner for legacy SessionEvent/UI compatibility; no canonical event redesign or public removal is authorized. |
| Structured Submission SDK Migration | Complete / Closed | [RUNTIME-009](backlog/active/RUNTIME-009-structured-submission-sdk-migration.md) / Issue #614 | #1197 merged at `1f7cf730`. |
| Parser selection | Planned / Released | [TOOL-008](backlog/active/TOOL-008-tree-sitter-on-demand.md#cli-size-decision) | The CLI size limit was withdrawn. [Size comparisons](decisions/172-language-distribution-footprint.md#measurement) continue. Default languages and test coverage remain open. |
| Language Provider Composition Closure | Complete / Closed | [LANG-004](backlog/active/LANG-004-language-provider-composition-migration-closure.md#migration-decision) / [#616](https://github.com/wjhuang88/talos/issues/616) | Verified all 12 children through [#1617](https://github.com/wjhuang88/talos/pull/1617) at `5a628f34d`. The standalone CLI and TUI share one router, with 23 optional language packages and no default grammars. Desktop and selected SDK features keep native support. See [LANG-004-G](https://github.com/wjhuang88/talos/blob/56713a937dfd974f097e84dac9a6b74f9269dc8c/docs/backlog/active/LANG-004-G-native-language-highlights.md#migration-acceptance-for-616), [I442](https://github.com/wjhuang88/talos/blob/56713a937dfd974f097e84dac9a6b74f9269dc8c/docs/iterations/I442-native-language-highlights.md#verified-merge) and the [distribution matrix](reference/LANGUAGE-PROVIDER-DISTRIBUTION.md). |
| Supervised Background Command Jobs | Complete / Closed; B-D2 and I223 terminal | [TOOL-024](backlog/active/TOOL-024-background-command-jobs.md) / [I228](iterations/I228-tool024d2-interactive-projection-and-acceptance.md) / [I223](iterations/I223-issue59-deferred-human-validation-cleanup.md) / [Issue #378](https://github.com/wjhuang88/talos/issues/378) | All V59-B1/C1/D1/D2/FINAL passed; evidence merge `00bf2d5d` and I223 Completion Commit `a5fbc22e` recorded. |
| TUI Native Selection And Copy | Complete | [TUI-046](backlog/active/TUI-046-native-text-selection-copy.md) / [I186](iterations/I186-tui-visible-cell-selection.md) / [matrix](reference/TUI-NATIVE-SELECTION-MATRIX.md) / Issue #134 | A completion `f9848827` plus B completion `a5115f5c`; final CI `31481069023`, independent review `4905391760` and both terminal rows passed. |
| TUI Regression Intake | P1 / I197 / I199 / I200 / I201 Complete | [TUI-041](backlog/active/TUI-041-thinking-preview-wrap-and-height.md) / [I199](iterations/I199-tui041-thinking-preview-wrap-height.md) / [TUI-042](backlog/active/TUI-042-noop-history-scroll-stability.md) / [TUI-043](backlog/active/TUI-043-tool-placeholder-suppression.md) / [TUI-045](backlog/active/TUI-045-permission-prompt-layout-anchor.md) | I197, I199, I200 and I201 are Complete/Closed after corrective implementations and human validation. TUI-061/#334 separately owns the continuation-padding regression discovered during I200 validation. |
| Steering Follow-up Sequence | P1; I206/TUI-048 Complete / Closed; I207 Complete / Closed; I208 Complete / Closed | [task](tasks/2026-08-17-steering-follow-up-sequence.md) / [TUI-048](backlog/active/TUI-048-steering-esc-activation.md) / [I206](iterations/I206-tui048-steering-esc-activation.md) / [TUI-049](backlog/active/TUI-049-steering-wrap-padding.md) / [TUI-050](backlog/active/TUI-050-steering-insertion-boundary.md) | PR #411 and I207 closeout PR #485 are merged; I208 claim/activation PR #487 merged as `75ca8057`; implementation #489 merged as `442d143b`. Legacy ledger superseded by the 2026-09-04 serial plan. |
| `/delete` Cleanup-Failure Actionability | P1 Open follow-up | [Issue #136](https://github.com/wjhuang88/talos/issues/136) / [ADR-056](decisions/056-transactional-steering-submission-boundary.md) | Add exact executable retry and maintenance guidance while preserving accepted transcript-last cleanup, retryability and no-false-success behavior. |
| Storage Topology And Runtime Ownership | P0 Intake | [DATA-002](backlog/active/DATA-002-storage-topology-and-runtime-ownership.md) / [Issue #141](https://github.com/wjhuang88/talos/issues/141) | ADR and ownership/handoff refinement before any implementation selection. |
| Behavior-Preserving Host Composition | P1 Complete / Closed I409 E4 | [ARCH-035](backlog/active/ARCH-035-behavior-preserving-host-composition.md) / [Issue #897](https://github.com/wjhuang88/talos/issues/897) | Prerequisite to production ServerHost integration: equivalently reuse STORE-002 contracts across CLI/SDK/Desktop/Server without changing existing storage behavior. |
| Serve/Connect Protocol Adapter Architecture | P1 Intake | [SERVER-001](backlog/active/SERVER-001-serve-connect-protocol-adapters.md) / [Issue #142](https://github.com/wjhuang88/talos/issues/142) | Single-runtime and protocol dependency refinement before implementation selection. |
| RTK-Derived Semantic Shell Output Filters | P1 Intake | [TOOL-025](backlog/active/TOOL-025-rtk-derived-semantic-output-filters.md) / [Issue #143](https://github.com/wjhuang88/talos/issues/143) | Source/provenance and behavior-boundary review before implementation selection. |
| Utility Model Role And Bounded Routing | P2 Intake | [MODEL-012](backlog/active/MODEL-012-utility-model-role-and-bounded-routing.md) / [Issue #146](https://github.com/wjhuang88/talos/issues/146) | ADR, compatibility, routing, TUI, and evaluation refinement before implementation selection. |
| Optional Skill Triggers Compatibility | P1 Complete / I198 Closed | [SKILL-004](backlog/active/SKILL-004-optional-skill-triggers-compatibility.md) / [I198](iterations/I198-skill004-optional-triggers-compatibility.md) / [Issue #155](https://github.com/wjhuang88/talos/issues/155) | Completion Commits `f719ed91`/`fedd6fac`; omitted/empty/list compatibility and bounded malformed-input activation diagnostics are complete while invalid discovery stays fail-closed. |
| Network Resilience Policy | P1 Intake / Unclaimed | [NET-001](backlog/active/NET-001-network-resilience-policy.md) / [Issue #199](https://github.com/wjhuang88/talos/issues/199) | Inventory outbound paths and accept replay-safety, retry/deadline/cancellation, streaming-commit and per-target circuit-breaker decisions before implementation selection. |
| Change-Aware CI Routing | Complete | [GOV-005](backlog/active/GOV-005-change-aware-ci-routing.md) / [I190](iterations/I190-change-aware-ci-routing.md) | Implementation merge `a69ffa30` and reduced-probe merge `01721f68` satisfy the frozen route contract; exact-head full CI, independent review, CAS and the real skipped-workspace probe passed. |
| Emergency Terminal Containment | Closed / Delivered | [TOOL-026](backlog/active/TOOL-026-noninteractive-terminal-containment.md) / [I191](iterations/I191-noninteractive-terminal-containment.md) / ADR-007 | Owner evidence `512ff32f389167364c02e7058151879b9ce6859a`; final head `6b2dbdb5`, CI `31587076213`, independent review `5274917099`. I188 later completed its separate decision-only scope at `245eddeb`. |
| Emergency Session Recovery Closure | Complete | [SESSION-010](backlog/active/SESSION-010-runtime-resume-empty-artifact-closure.md) / [I192](iterations/I192-session-runtime-recovery-closure.md) | Completion Commit `512ff32f389167364c02e7058151879b9ce6859a`; final head `6b2dbdb5`, CI `31587076213`, independent review `5274917099`. Its historical SESSION-008 residual was completed later by I193; RUNTIME-005 remains independently governed. |
| CI Documentation Path Case Normalization | P2 Refinement / Unclaimed | [GOV-006](backlog/active/GOV-006-ci-doc-path-case-normalization.md) | Separately claim case-normalized `docs/sop/` exclusion matching and fixtures; do not reopen I190 or broaden the reduced allowlist. |
| I182 Independent Review Residuals | P0/P2 Refinement | [AG-8](backlog/active/ARCH-034-R04-AG8-symbol-workspace-path-containment.md) / [AG-9](backlog/active/ARCH-034-R04-AG9-symbol-decoding-consistency.md) / [AG-10](backlog/active/ARCH-034-R04-AG10-symbol-notice-admissibility.md) | I182 is Complete; residual owners remain unclaimed and require separate selection, change control, and claims. |
| SQLite Containment Evidence | P1 Refinement | [AG-11](backlog/active/ARCH-034-R04-AG11-sqlite-containment-evidence.md) / [inventory](reference/SQLITE-CONSUMER-INVENTORY.md) | I183 records uneven five-consumer failure evidence without changing runtime behavior; classify and claim any containment work separately. |
| SQLite Validator Policy Integrity | Complete | [AG-12](backlog/active/ARCH-034-R04-AG12-sqlite-validator-integrity.md) / [I185](iterations/I185-sqlite-validator-policy-integrity.md) | Completion Commit `af978322`; final head `45f70802`, CI `31556720252`, independent review `5261491057`; R04 remains Partial and AG-11 remains separate. |
| Shared-Account Review Attestation | P1 Refinement | [GOV-004](backlog/active/GOV-004-shared-account-review-attestation.md) / PR #177 review `5230395611` | Define explicit natural-person separation evidence and validator limits without weakening independent review or overstating GitHub-native identity. |
| Memory Scope Architecture | P1 Complete / Closed I421 | [MEM-011](backlog/active/MEM-011-extensible-memory-scopes.md) / [Issue #116](https://github.com/wjhuang88/talos/issues/116) | First enable classifies v1–v3 without automatic publication. #1531 `6310b9a3c`. |
| Deferred Product Architecture Parents | P2/P3 Deferred/Refinement | [DESKTOP-001](backlog/active/DESKTOP-001-desktop-product-direction.md) / [AGENT-003](backlog/active/AGENT-003-multi-agent-architecture.md) / [RUNTIME-004](backlog/active/RUNTIME-004-session-health-monitoring.md) | DESKTOP-001 remains Deferred/Unclaimed while its D0 child is separately proposed in PR #211; other parent directions remain unclaimed. Directional proposals do not authorize implementation. |
| Dashboard Opt-In Token Delivery Boundary | P2 Refinement / Unclaimed | [SEC-002](backlog/active/SEC-002-dashboard-token-delivery-boundary.md) / [ADR-031](decisions/031-web-loopback-dashboard-boundary.md) | Decide safe ephemeral delivery, authentication redesign or mode deprecation before selection. No I202/I195 authorization is reused and no current behavior changes. |
| TUI-037 Dashboard Availability In Logo Prefix | P1 Complete / I202 Complete / Closed | [TUI-037](backlog/active/TUI-037-dashboard-logo-link.md) / [I202](iterations/I202-tui037-dashboard-logo-link.md) / [Issue #104](https://github.com/wjhuang88/talos/issues/104) / [PR #230](https://github.com/wjhuang88/talos/pull/230) | Completion Commit `6d3f85ea`; implementation merged as `e0cc782a` after exact-head CI, independent security approval, real-terminal acceptance and CAS. SEC-002 owns the separate token-delivery residual; its disposition gate lets ARCH-031-A/I159 proceed to claim review. |
| I143 Public Documentation Hub | Complete — maintainer acceptance (2026-07-20) | [I143](iterations/I143-public-documentation-hub.md) / [WEB-006](backlog/active/WEB-006-public-documentation-hub.md) | v0.4.0 truth, EN/zh-CN docs hubs, CTA contrast/focus, static gates and manual browser QA accepted. Pages deployment remains a separate workflow observation. |
| I144 Architecture Sustainability Audit | Complete (2026-07-20) | [I144](iterations/I144-architecture-sustainability-audit.md) / [ARCH-034](backlog/active/ARCH-034-architecture-sustainability-audit.md) | ARCH-034-A accepted: item-scoped non-test LOC, 20-item finding register, 21-crate/7-scenario evidence, and governance checks complete. Production remediation remains finding-specific, Proposed, and unselected. |

## Done This Cycle

| Item | State | Owner Doc | Gate |
|---|---|---|---|
| I169 Transactional Batched Steering Turn | **Complete (2026-08-06)** | [I169](iterations/I169-batched-steering-turn.md) / [TUI-044](backlog/active/TUI-044-transactional-batched-steering-turn.md) / [ADR-056](decisions/056-transactional-steering-submission-boundary.md) | PR #131 merged at `685d3b4f4088a172551f8c844a89f5dee9469430`; exact Head `90165cace4625c0f27616b3e1b9871bcb6a10186`, CI `31010166558`, real-terminal acceptance passed; Issue #119 completed. |
| I170 Windows Shell And Portability Recovery | Complete (2026-08-01) | [I170](iterations/I170-windows-workspace-validation-unblocker.md) / [ADR-057](decisions/057-windows-powershell-process-boundary.md) | PR #126 merged at `592254d73a98166df48da0139a02df67e9cd2cd6`; TOOL-023-A/C Complete and ADR-057 Accepted. |
| I190 Change-Aware CI Routing | Complete (2026-08-12) | [I190](iterations/I190-change-aware-ci-routing.md) / [GOV-005](backlog/active/GOV-005-change-aware-ci-routing.md) | Completion commits `a69ffa30afed16271885d4ef3d11931ab3189673` and `01721f683d0c09ad5f5f9e98360da15cd5155c48`; reduced run `31564461023` retained governance/portability gates while skipping Rust workspaces. GOV-006 remains independent and unclaimed. |
| I202 Dashboard Availability In The Logo Prefix | Complete (2026-08-14) | [I202](iterations/I202-tui037-dashboard-logo-link.md) / [TUI-037](backlog/active/TUI-037-dashboard-logo-link.md) / [SEC-002](backlog/active/SEC-002-dashboard-token-delivery-boundary.md) | Completion Commit `6d3f85ea`; PR #230 merge `e0cc782a`, CI `31775126382`, approval `5290402214`, terminal matrix and CAS `5290414997` passed. Issue #104 closes after closeout merge. |
| I244 Generic Shell Auto Classifier | Complete / Closed (2026-09-03) | [PERM-007-F](backlog/active/PERM-007-F-generic-shell-effect-classification.md) / [I244](iterations/I244-perm007f-shell-auto-classifier-implementation.md) / [ADR-070](decisions/070-shell-auto-classifier-context.md) / [Issue #462](https://github.com/wjhuang88/talos/issues/462) / [PR #473](https://github.com/wjhuang88/talos/pull/473) | Completion commits `4342caa6`, `63358c8a`, and `6bcc8eca`; corrective merge `11c6dc28`, CI `33744161881`, independent approval `5525279657`, real-TUI matrix, and CAS passed. |

## Later

| Item | State | Owner Doc | Gate |
|---|---|---|---|
| Frame-aware browser contract / #618 | Complete / Closed | [WEB-007-F](backlog/active/WEB-007-F-frame-aware-contract.md) | PR #683 merged as `06a5f6e6`; exact-head CI and Agent-role security/API review passed. Native browser/CDP/process-carrier remains downstream residual. |
| SEARCH-001 global zero-config web search / #624 | Epic Open — E/F/G/I provider admission remains Blocked | [SEARCH-001](backlog/active/SEARCH-001-zero-config-global-search.md) / [A](backlog/active/SEARCH-001-A-architecture-migration-contract.md) / [B](backlog/active/SEARCH-001-B-compatible-search-backends.md) | A/I288 architecture **Complete / Closed** via source #629 `4567bf85`; B/I292 private seam/fixtures **Complete / Closed** via source #660 `7728f768`, on owner-first reconciliation publication. Parent #624 Open, #644 ZERO-ADMISSION Closed, #848/#957 blocked external rights/regional gates. No default-provider or production routing activation. |
| See owner documents and Product Backlog for the full retained historical and future inventory. | Reference | [Product Backlog](backlog/PRODUCT-BACKLOG.md) | Owner docs remain authoritative. |

## Auto Review Locale — 2026-10-11

AUTO-UX-001 / #590 / I290 / I291: Complete / Closed. PR #682 merged as
`a3a4753d6e42123e33ead1d7e6f769a96f85f37e` after
[full exact-head CI3109](https://github.com/wjhuang88/talos/actions/runs/38032860943),
independent Agent/API/security review and CAS. [Story](backlog/active/AUTO-UX-001-review-language.md),
[I290](iterations/I290-auto-review-conversation-locale.md) and
[I291 final matrix](iterations/I291-auto-review-locale-product-followup.md#final-product-acceptance-and-closure)
record all published acceptance and measured cost boundaries. #630 remains historical draft evidence.

I300 Auto prerequisite amendment (2026-10-23): the governance candidate proposes
only shared prepared-command assessment and Pull integration before T7 activation.
It is ineffective until target-branch merge. I300 remains Active; PERM-007-H's
remaining full built-in coverage stays unclaimed and subsequent. See the I300
owner for scope, acceptance and complete active/review/planned inventory.

## Gemini implementation checkpoint — 2026-11-02

PROVIDER-008-B / #810 / I310 is Complete / Closed.
Owner: [Gemini](backlog/active/PROVIDER-008-B-google-gemini.md); implementation #838 merged
as `dbcf6163f34d73def923484ad409814fd4a98039`. CI4046 all eight jobs passed; independent technical/document
review and merge CAS passed. All four child implementations are merged, ending with Bedrock #1009.

## Session-owned worktrees / WORKTREE-001

[Owner](tasks/2026-11-08-session-owned-worktrees.md) is Complete / Closed (PR #890;
completion 2fa9b188). CLI/TUI Session-created worktree admission, resume/revocation
and external approval execution passed full local preflight, MSVC cross-check and
exact-head native CI. Independent OS-sandbox registration remains explicitly deferred
to [WORKTREE-SANDBOX-001](tasks/2026-11-08-sandbox-owned-worktrees.md)
(Planned / Unclaimed).

## Clipboard image input / CLIPBOARD-IMAGE-001

[Owner](tasks/2026-11-09-clipboard-image-input.md) is Review / Claimed under #894.
Implementation validation is in progress for explicit native clipboard image paste
into pending TUI attachments, focused on Linux Wayland+niri+Ghostty, following Codex
interaction logic while retaining Talos ingestion and permission boundaries.

## Prior intake registration

#915 registered this same owner before #918; no competing implementation claim.

## PROVIDER-008-D / I332

Bedrock #985 / I332 Complete / Closed via #1009. Completion Commit: 1745cd3c4d29dd375e680822ffc86f9cc6a3379e. All four #724 protocol families are complete.

## PROVIDER-003-A / I336

Complete / Closed. ADR-108 and its threat model merged in #1020 (2dcbfb6090aaae3f2f94e5930d28bb56698eea3d) after independent Agent security review and exact-head CI4606 (four applicable jobs passed, four scope skips). #1021 records the sole maintainer’s authorization. Parent #132 remains open for separately claimed implementation slices B–G.

## PROVIDER-003-B / I338

[Owner](backlog/active/PROVIDER-003-B-shared-credential-lifecycle.md) / [I338](iterations/I338-provider003b-shared-credential-lifecycle.md) / [#1024](https://github.com/wjhuang88/talos/issues/1024): Complete / Closed. Shared credential lifecycle implemented in #1034; Completion Commit: 566a6cf121df1f432c3b48c705f495af9858640e. Exact implementation head afc4a5b1db419b290adec19bb15f1f630e75bbdc, CI4749 attempt 1: 11/11 successful. C owns final-request authorization and bounded HTTP replay; D–G own provider acquisition/signing. Parent #132 remains open.

## PROVIDER-003-C / I340 / #1063 — final request authorization

[Owner](backlog/active/PROVIDER-003-C-final-request-authorization.md) / [I340](iterations/I340-provider003c-final-request-authorization.md) / [#1063](https://github.com/wjhuang88/talos/issues/1063) **Complete / Closed**. Final request authorization and bounded replay shipped in #1089. Completion Commit: 7f7e123afe7287866a775318cbda1f04de6e7c68. Parent #132 remains open for D–G.

## TUI-055 / #280

[I341](iterations/I341-tui-narrow-table-layout.md) completed in #1073 and shipped in v0.11.0. Completion commit `09a5d0437`.

[SESSION-011-A](backlog/active/SESSION-011-A-context-snapshot.md) owns I353-A context implementation under #612. Parent SESSION-011 coordinates architectural acceptance.

## STORE-002 / I354 completion

A–F complete for #670. Implementation #1205 (`e3e2b32b9`) and tests #1206 (`dd7177125`) reached main.

[I358 standalone desktop helper](backlog/active/COMPUTER-001-D-standalone-helper.md) — COMPUTER-001-D / #1192, complete via #1219 (mock helper).
[I359 Linux desktop backend](backlog/active/COMPUTER-001-F-linux-backend.md) — COMPUTER-001-F / #1192. Complete. Linux AT-SPI inventory and focus-race checks in #1239 and #1263.

[I360 Windows and macOS desktop backend](backlog/active/COMPUTER-001-E-cua-backend.md) — COMPUTER-001-E / #1192. Complete. Standalone Windows and macOS results in #1264 and #1266. The standalone helper exited during real Windows logoff in #1267.

[I361 operator-selected native Git trust study](iterations/I361-operator-selected-native-git.md) — HOST-TRUST-002 / #1241, activation via #1245. Complete / Closed upon owner-first closeout publication; #1248 merged; Completion Commit `0feec6746e0bd9d252e550bf1b0fe653958d3102`; CI #5537; maintainer accepted documentary research only, A retained, B production NOT APPROVED; #919 Open.

[I362 Explicit computer executor composition](backlog/active/COMPUTER-001-G-product-composition.md) — COMPUTER-001-G / #1192. Complete. Explicit entry points in #1260 and installed Linux interaction in #1483.

## I363 legacy Git command approval

[I363](iterations/I363-legacy-git-command-approval.md) / #1268 proposes a new approval objective. Claim effective upon governance merge. ADR acceptance, implementation and native acceptance pending. #919 remains open under I324.

## Vertex ADC integration (I424)

[PROVIDER-003-F](backlog/active/PROVIDER-003-F-vertex-adc.md) / [I424](iterations/I424-vertex-adc.md) / [#1539](https://github.com/wjhuang88/talos/issues/1539) — Complete / Closed. #1541 merged at `ee5a8194` after CI #6536. File ADC uses shared leases and final admission. Metadata remains opt-in. Parent #132 stays open.

## Bedrock credential integration (I447)

[PROVIDER-003-E](backlog/active/PROVIDER-003-E-bedrock-credentials.md) / [I447](iterations/I447-bedrock-credentials.md) / [#1638](https://github.com/wjhuang88/talos/issues/1638) — In Progress / Claimed and Active only on merge of #1639. Bedrock credential resolution and final SigV4 admission. Parent #132 stays open.
