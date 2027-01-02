[PROVIDER-010](active/PROVIDER-010-streamed-tool-recovery.md) / [I448](../iterations/I448-streamed-tool-recovery.md) / [#1641](https://github.com/wjhuang88/talos/issues/1641) · Complete / Closed. One bounded correction with preserved receipts and redacted SDK evidence in [PR #1646](https://github.com/wjhuang88/talos/pull/1646) at `58d7e2a92`. [Required reads](active/PROVIDER-010-streamed-tool-recovery.md#required-reads).

[PROMPT-002](active/PROMPT-002-task-continuity.md) · [I422](../iterations/I422-system-prompt.md) · [#1536](https://github.com/wjhuang88/talos/issues/1536) · Complete / Closed via [#1548](https://github.com/wjhuang88/talos/pull/1548) at `38e5f26b7` under claim #1537. The shared prompt follows tool visibility and notebook scope. Paired observations include missed facts and competing answers. [Required reads](active/PROMPT-002-task-continuity.md#required-reads).

[I421](../iterations/I421-notebook.md) · [MEM-012](active/MEM-012-evolving-memory-experience.md) / [#475](https://github.com/wjhuang88/talos/issues/475) · Complete / Closed via [#1531](https://github.com/wjhuang88/talos/pull/1531) at `6310b9a3c` under claim #1525. [Pages](active/MEM-012-B-pages.md) and [hosts](active/MEM-012-C-hosts.md) implement the [ADR-161](../decisions/161-model-managed-notebook.md) transition with MEM-010 and MEM-011. The opt-in notebook supports a host-supplied SDK store. Release requires 0.13 or later. [Required reads](active/MEM-012-evolving-memory-experience.md#required-reads).

[WEB-007-G](active/WEB-007-G-browser-session.md) / [#452](https://github.com/wjhuang88/talos/issues/452) · [I420](../iterations/I420-browser-session.md#verified-merge) · **Complete** in [#1526](https://github.com/wjhuang88/talos/pull/1526) at `51195ea10`. Verified the optional Linux x86_64 Browser session. The parent stays open. [Required reads](active/WEB-007-G-browser-session.md#required-reads).

[COMPUTER-005](active/COMPUTER-005-gnu-musl-helper.md) / [I418](../iterations/I418-computer-gnu-musl.md) / [#1512](https://github.com/wjhuang88/talos/issues/1512) · Explicit static musl helper selection by Linux GNU embedding hosts. **Complete** in [#1515](https://github.com/wjhuang88/talos/pull/1515) at `79d2f0c41`. Default selection stays strict. [Required reads](active/COMPUTER-005-gnu-musl-helper.md#required-reads).

[MEM-013](active/MEM-013-single-turn-compaction.md) / [#1550](https://github.com/wjhuang88/talos/issues/1550) · [I426](../iterations/I426-single-turn-compaction.md) · Complete / Closed via [#1559](https://github.com/wjhuang88/talos/pull/1559) at `3173bdbc9` under #1553. Recover space from completed tool exchanges and continue a single long turn in the TUI and Rust SDK. [Required reads](active/MEM-013-single-turn-compaction.md#required-reads).

[COMPUTER-010](active/COMPUTER-010-visual.md) / [#1650](https://github.com/wjhuang88/talos/issues/1650) · [I450](../iterations/I450-computer-visual.md) · Review / Claimed under #1651. #1652 merged. Installed client checks partial. [Required reads](active/COMPUTER-010-visual.md#required-reads).

[COMPUTER-009](active/COMPUTER-009-unix-actions.md) / [#1629](https://github.com/wjhuang88/talos/issues/1629) · Complete / Closed. [I445](../iterations/I445-unix-computer-actions.md#verified-merge) · Linux and macOS semantic actions in [PR #1631](https://github.com/wjhuang88/talos/pull/1631) at `ed610f78e`. [Required reads](active/COMPUTER-009-unix-actions.md#required-reads).

[COMPUTER-008](active/COMPUTER-008-task-observation.md) / [#1583](https://github.com/wjhuang88/talos/issues/1583) · Complete / Closed. [I436](../iterations/I436-computer-actions.md) · [PR #1608](https://github.com/wjhuang88/talos/pull/1608) at `f70cf124e`. Verified Windows x64 tasks in TUI and SDK chat. [Required reads](active/COMPUTER-008-task-observation.md#required-reads).

[COMPUTER-007](active/COMPUTER-007-task-package-target.md) / [I430](../iterations/I430-computer-task-target.md#verified-merge) / [#1568](https://github.com/wjhuang88/talos/issues/1568) · Complete / Closed. [PR #1570](https://github.com/wjhuang88/talos/pull/1570) at `f358b48bb` added host-only static musl selection for Rust tasks. Verified both GNU architectures and the merged SDK. Default setup and TUI stay strict. [Required reads](active/COMPUTER-007-task-package-target.md#required-reads).

[COMPUTER-006](active/COMPUTER-006-task-access.md) / [#1546](https://github.com/wjhuang88/talos/issues/1546) · [I427](../iterations/I427-computer-tasks.md#verified-merge) · Complete / Closed via [#1561](https://github.com/wjhuang88/talos/pull/1561) at `472b986a0` under claim #1555. Task-based application selection and approval in ordinary TUI chat and the Rust SDK. [Required reads](active/COMPUTER-006-task-access.md#required-reads).

[CI-001](active/CI-001-ci-reliability-follow-up.md) / [#1543](https://github.com/wjhuang88/talos/issues/1543) · [W1–W6](../tasks/2027-01-01-ci-workspace-validation.md) Review / Claimed under #1656. Eight performance limits passed. Main verification pending. Windows Desktop timeouts, Action versions and script extraction remain Intake / Unclaimed. [Required reads](active/CI-001-ci-reliability-follow-up.md#required-reads).

[OHOS-001](active/OHOS-001-build-support.md) / [#1514](https://github.com/wjhuang88/talos/issues/1514) is in Intake and unclaimed for OHOS build support. [Required reads](active/OHOS-001-build-support.md#required-reads).

[OBS-003](active/OBS-003-automation-traces.md) / [I449](../iterations/I449-automation-traces.md) / [#1632](https://github.com/wjhuang88/talos/issues/1632) · Complete / Closed. Verified the standalone Rust recorder across retry, lost response and process recovery in [PR #1649](https://github.com/wjhuang88/talos/pull/1649) at `20c1d8b6e`. [Required reads](active/OBS-003-automation-traces.md#required-reads).

[TOOL-036](active/TOOL-036-command-output-retention.md) / [#1614](https://github.com/wjhuang88/talos/issues/1614) · Complete / Closed through [#1621](https://github.com/wjhuang88/talos/pull/1621) at [`1c99a66f5`](https://github.com/wjhuang88/talos/commit/1c99a66f57842a1473b78497a0f3524dd15e3cd0). [I444](../iterations/I444-command-output-retention.md) verified that built-in tools and SDK wrappers can finish reading a captured report without replay. [Required reads](active/TOOL-036-command-output-retention.md#required-reads).

[TOOL-032](active/TOOL-032-windows-powershell-output.md) / [#1516](https://github.com/wjhuang88/talos/issues/1516) · Redirected Windows PowerShell 5.1 diagnostics. [I419](../iterations/I419-command-utf8.md) · **Complete** in [#1522](https://github.com/wjhuang88/talos/pull/1522) at `af1c393f6`. [Required reads](active/TOOL-032-windows-powershell-output.md#required-reads).

[TOOL-035](active/TOOL-035-native-text-defaults.md) · [I440](../iterations/I440-native-text-defaults.md) · Complete / Closed. Windows PowerShell text defaults verified in [#1604](https://github.com/wjhuang88/talos/pull/1604) at `3ae628a9b`. Follow-up to [#1557](https://github.com/wjhuang88/talos/issues/1557). [Required reads](active/TOOL-035-native-text-defaults.md#required-reads).

[TOOL-034](active/TOOL-034-powershell-native-pipeline.md) / [#1557](https://github.com/wjhuang88/talos/issues/1557) · Complete / Closed. [I434](../iterations/I434-powershell-native-pipeline.md) · Windows PowerShell native UTF-8 and shell status verified in [#1591](https://github.com/wjhuang88/talos/pull/1591) at `f3a87ddfe`. [Required reads](active/TOOL-034-powershell-native-pipeline.md#required-reads).

[TOOL-033](active/TOOL-033-utf8-capture-boundaries.md) / [#1517](https://github.com/wjhuang88/talos/issues/1517) · UTF-8 at shell and exec capture boundaries. [I419](../iterations/I419-command-utf8.md) · **Complete** in [#1522](https://github.com/wjhuang88/talos/pull/1522) at `af1c393f6`. [Required reads](active/TOOL-033-utf8-capture-boundaries.md#required-reads).

[COMPUTER-004](active/COMPUTER-004-musl-download.md) / [#1496](https://github.com/wjhuang88/talos/issues/1496) · [I415](../iterations/I415-computer-musl.md) is **Complete** in [#1498](https://github.com/wjhuang88/talos/pull/1498) at [`e3a2384b`](https://github.com/wjhuang88/talos/commit/e3a2384b7cf68796823d6f4ef83690efbea39b3d). Request the matching Linux musl package with `/computer enable`. [Required reads](active/COMPUTER-004-musl-download.md#required-reads).

[COMPUTER-003](active/COMPUTER-003-platform-host.md) / [#1492](https://github.com/wjhuang88/talos/issues/1492) · [I413](../iterations/I413-computer-platforms.md) is **Complete** in [#1494](https://github.com/wjhuang88/talos/pull/1494) at [`83d4262f`](https://github.com/wjhuang88/talos/commit/83d4262f34b5f5420d242d95e79df95a6f90d1c6). Select a local Computer package on Windows or macOS in CLI and TUI. [Required reads](active/COMPUTER-003-platform-host.md#required-reads).

[COMPUTER-002](active/COMPUTER-002-tui-session.md) / [#1486](https://github.com/wjhuang88/talos/issues/1486) · [I412](../iterations/I412-tui-computer.md) is **Complete** for Linux x86_64 GNU in [#1490](https://github.com/wjhuang88/talos/pull/1490) at [`78570d5a`](https://github.com/wjhuang88/talos/commit/78570d5ab2eaf43a8aa6bd1b89d310fd1cdae35e). Choose a Linux application and approve Computer operations in ordinary TUI chat. [Required reads](active/COMPUTER-002-tui-session.md#required-reads).

[SESSION-012](active/SESSION-012-reopen-parallel-tools.md) / [#1463](https://github.com/wjhuang88/talos/issues/1463) is **Complete** in [I408](../iterations/I408-reopen-parallel-tools.md). [#1468](https://github.com/wjhuang88/talos/pull/1468) merged at [`2b3e3724`](https://github.com/wjhuang88/talos/commit/2b3e37245361d02818120a70f8d81fbd94fe1cd3). Both readers recover parallel calls and matching results. [Required reads](active/SESSION-012-reopen-parallel-tools.md#required-reads).

[PROVIDER-009](active/PROVIDER-009-openai-sse-tool-call-identity.md) / [#1427](https://github.com/wjhuang88/talos/issues/1427) is **Complete** in [I402](../iterations/I402-chat-tool-identity.md) at [`4bb0c800`](https://github.com/wjhuang88/talos/commit/4bb0c800e15eac5643222c4503324d734ee3b929) ([#1440](https://github.com/wjhuang88/talos/pull/1440)). Chat Completions preserves tool identities across empty deltas and rejects ambiguous calls. [Required Reads](active/PROVIDER-009-openai-sse-tool-call-identity.md#required-reads).

[SEARCH-001-M](active/SEARCH-001-M-provider-plugins.md) / [#1392](https://github.com/wjhuang88/talos/issues/1392) is in Intake and unclaimed for provider plugins under #624. [Required reads](active/SEARCH-001-M-provider-plugins.md#required-reads).

[SEARCH-001-M2-A](active/SEARCH-001-M2-A-offline-contract.md) / [I414](../iterations/I414-search-offline-contract.md) completed offline Search contract verification under [#1392](https://github.com/wjhuang88/talos/issues/1392). Implemented in [#1499](https://github.com/wjhuang88/talos/pull/1499). No live delegation. [Required reads](active/SEARCH-001-M2-A-offline-contract.md#required-reads).

[SEARCH-001-M2-B](active/SEARCH-001-M2-B-offline-wasm.md) / [I416](../iterations/I416-search-offline-wasm.md) completed offline WASM isolation evaluation under [#1392](https://github.com/wjhuang88/talos/issues/1392) in [#1503](https://github.com/wjhuang88/talos/pull/1503). NO-GO for live delegation; M2 remains open. [Required reads](active/SEARCH-001-M2-B-offline-wasm.md#required-reads).

[SEARCH-001-M2-C](active/SEARCH-001-M2-C-offline-observation.md) / [I417](../iterations/I417-search-offline-observation.md) is Cancelled / Closed by scope reduction under [#1392](https://github.com/wjhuang88/talos/issues/1392). Independent observation remains inconclusive. Live delegation remains NO-GO. [Required reads](active/SEARCH-001-M2-C-offline-observation.md#required-reads).

[SEARCH-001-M2-H](active/SEARCH-001-M2-H-wasm-bridge.md) / [I446](../iterations/I446-search-wasm-bridge.md) is Complete / Closed for the offline WASM bridge in [#1642](https://github.com/wjhuang88/talos/pull/1642). M2 remains open. Live delegation stays NO-GO.

[SEARCH-001-M2-I](active/SEARCH-001-M2-I-offline-matrix.md) / [I451](../iterations/I451-search-matrix.md) is Active / Claimed on merge of [#1662](https://github.com/wjhuang88/talos/pull/1662) for offline conformance only. Live delegation stays NO-GO.

[SEARCH-001-M2-G](active/SEARCH-001-M2-G-parser-adapter.md) / [I441](../iterations/I441-search-parser-adapter.md) is Complete / Closed for offline parser conformance in [#1625](https://github.com/wjhuang88/talos/pull/1625). M2 remains open. Live delegation stays NO-GO.

[SEARCH-001-M2-F](active/SEARCH-001-M2-F-host-parity.md) / [I435](../iterations/I435-search-host-parity.md) is Complete / Closed for offline host checks in [#1588](https://github.com/wjhuang88/talos/pull/1588). M2 remains open. Live delegation stays NO-GO.

[SEARCH-001-M2-E](active/SEARCH-001-M2-E-proxy-budget.md) / [I428](../iterations/I428-search-proxy-budget.md) is Complete / Closed for offline proxy budget parity in [#1573](https://github.com/wjhuang88/talos/pull/1573). M2 remains open. Live delegation stays NO-GO.

[SEARCH-001-M2-D](active/SEARCH-001-M2-D-offline-dispatch.md) / [I423](../iterations/I423-search-offline-dispatch.md) is Complete / Closed for offline dispatch in [#1545](https://github.com/wjhuang88/talos/pull/1545). M2 and #1392 stay open. Live delegation stays NO-GO.

[SEARCH-001-M1](active/SEARCH-001-M1-search-plugin-design.md) / [I405](../iterations/I405-search-plugin-design.md) completed the [offline proposal](https://github.com/wjhuang88/talos/pull/1475) at [a1ddb0e4](https://github.com/wjhuang88/talos/commit/a1ddb0e4b35adb9b92edf5702cf2ab325ae88d9d). [#1392](https://github.com/wjhuang88/talos/issues/1392) remains open. No live delegation. [Required reads](active/SEARCH-001-M1-search-plugin-design.md#required-reads).

[TOOL-031](active/TOOL-031-redirect-confirmation.md) / [#1389](https://github.com/wjhuang88/talos/issues/1389) is **Complete** in [#1404](https://github.com/wjhuang88/talos/pull/1404) at [`79dbe4e6`](https://github.com/wjhuang88/talos/commit/79dbe4e6ebc1bdd1d5d2f9dde4a73a7f5934f31e). Each ordinary tool HTTP 302 requires a fresh user decision. Official package downloads keep their own policy. [I391](../iterations/I391-confirm-http-redirect.md) and [required reads](active/TOOL-031-redirect-confirmation.md#required-reads).

[AGENT-006](active/AGENT-006-repeated-tool-calls.md) / [I386](../iterations/I386-repeated-tool-calls.md) / #1375 completed in #1377 (`50d8a79c`). Allow twenty consecutive identical calls. A different request restarts the count. [Required reads](active/AGENT-006-repeated-tool-calls.md#required-reads).

[TOOL-030](active/TOOL-030-windows-console-visibility.md) / [#1363](https://github.com/wjhuang88/talos/issues/1363) uses [I384](../iterations/I384-windows-console-visibility.md) to verify Windows command focus in GUI hosts. Complete via #1368. Local Windows verification passed. [Required reads](active/TOOL-030-windows-console-visibility.md#required-reads).

[PLUGIN-002-R](active/PLUGIN-002-R-github-releases.md) / [I389](../iterations/I389-github-releases.md) completed in [#1396](https://github.com/wjhuang88/talos/pull/1396) at `807396b4` under claim #1391 for automatic GitHub asset retrieval for #1189 under [ADR-138](../decisions/138-github-bundle-delivery.md). [Required reads](active/PLUGIN-002-R-github-releases.md#required-reads).

[PLUGIN-002-N](active/PLUGIN-002-N-language-mirror.md) / [I380](../iterations/I380-language-mirror.md) / #1189 covers one operator-approved alternate for a language download. Completed with [implementation #1350](https://github.com/wjhuang88/talos/pull/1350) at `3f654982` under claim [#1345](https://github.com/wjhuang88/talos/pull/1345). [Required reads](active/PLUGIN-002-N-language-mirror.md#required-reads).

[PLUGIN-002-AE](active/PLUGIN-002-AE-direct-releases.md) / [I406](../iterations/I406-direct-releases.md) under #1189 is **Complete** in [#1451](https://github.com/wjhuang88/talos/pull/1451) at [`56b45f39`](https://github.com/wjhuang88/talos/commit/56b45f39cbb36f14336d3860eb6c740c4685838a). Direct GitHub Release language installation and producer transfer closed claim [#1448](https://github.com/wjhuang88/talos/pull/1448). [Required reads](active/PLUGIN-002-AE-direct-releases.md#required-reads).

[PLUGIN-003](active/PLUGIN-003-publisher-trust.md) / [#1447](https://github.com/wjhuang88/talos/issues/1447) is Deferred / Unclaimed. [PLUGIN-002-AD](active/PLUGIN-002-AD-signed-store-locks.md) / [I404](../iterations/I404-signed-store-locks.md) is paused. Claim #1444 is released with [#1445](https://github.com/wjhuang88/talos/pull/1445) retained as a draft. [Additional channels](https://github.com/wjhuang88/talos-plugins/issues/81) remain deferred.

[PLUGIN-002-AC](active/PLUGIN-002-AC-released-language-check.md) / [I403](../iterations/I403-released-language-check.md) is **Complete** under #1189 in [#1443](https://github.com/wjhuang88/talos/pull/1443) at [321c7f78](https://github.com/wjhuang88/talos/commit/321c7f78d88a162d47eea3e2b06039ec830afc2b). The offline host check verified both public previews without guest sources. I406 subsequently verified replacement and restoration using the ordinary builds and retired the duplicate producer. [Required reads](active/PLUGIN-002-AC-released-language-check.md#required-reads).

[PLUGIN-002-AB](../backlog/active/PLUGIN-002-AB-preview-publisher-review.md) / [I401](../iterations/I401-preview-publisher-review.md) is **Complete** under #1189 in [#1437](https://github.com/wjhuang88/talos/pull/1437) at [a4846cde](https://github.com/wjhuang88/talos/commit/a4846cdefc5c868303d6ef8d26e0b049cd864cd7). The two offline preview grants leave installed trust empty. The grants remain separate from I406 direct installation. [Required reads](../backlog/active/PLUGIN-002-AB-preview-publisher-review.md#required-reads).

[PLUGIN-002-AA](active/PLUGIN-002-AA-portable-history.md) / [I400](../iterations/I400-portable-history.md) is **Complete** under #1189 in [#1433](https://github.com/wjhuang88/talos/pull/1433) at [`cee0b435`](https://github.com/wjhuang88/talos/commit/cee0b435ea7a59019a6cf891eca54f8017e19bd3). Talos refuses a new portable version beyond the 64-directory uninstall limit. [Required reads](active/PLUGIN-002-AA-portable-history.md#required-reads).

[PLUGIN-002-Z](active/PLUGIN-002-Z-wasm-cancellation.md) / [I399](../iterations/I399-wasm-cancellation.md) is **Complete** under #1189 in [#1431](https://github.com/wjhuang88/talos/pull/1431) at [`336ff24c`](https://github.com/wjhuang88/talos/commit/336ff24ce0bef5598b92e6215f4032054a12f2ca). The Kit can cancel one WASM language probe. [Required reads](active/PLUGIN-002-Z-wasm-cancellation.md#required-reads).

[PLUGIN-002-Y](active/PLUGIN-002-Y-tui-snapshots.md) / [I398](../iterations/I398-tui-snapshots.md) is **Complete** under #1189 in [#1425](https://github.com/wjhuang88/talos/pull/1425) at [`413149d4`](https://github.com/wjhuang88/talos/commit/413149d4f4c2dbaf3c3372256131c9ddf0b0473f). The TUI verifies the reviewed GitHub tag separately from the language package version. Publisher enrollment is deferred to #1447.

[PLUGIN-002-X](active/PLUGIN-002-X-helper-protocol.md) / [I397](../iterations/I397-helper-protocol.md) is **Complete** under #1189 in [#1422](https://github.com/wjhuang88/talos/pull/1422) at [`4b02f1c3`](https://github.com/wjhuang88/talos/commit/4b02f1c30ac539d966f4655cb0101b28300cb747). Talos and the Kit check recorded helper exchanges offline. Live transport and recovery remain open.

[PLUGIN-002-W](active/PLUGIN-002-W-snapshot-download.md) / [I396](../iterations/I396-snapshot-download.md) is **Complete** under #1189 in [#1420](https://github.com/wjhuang88/talos/pull/1420) at [`4862e234`](https://github.com/wjhuang88/talos/commit/4862e234e67c4d01938b4e3e43d5fabf6cf12089). A CLI download can select an exact GitHub snapshot and language version separately.

[PLUGIN-002-V](active/PLUGIN-002-V-refresh.md) / [I395](../iterations/I395-bundle-refresh.md) is **Complete** under #1189 in [#1418](https://github.com/wjhuang88/talos/pull/1418) at [`46ee39e0`](https://github.com/wjhuang88/talos/commit/46ee39e05bfc83667637bc5384504c5f4148a9ca). The CLI can apply a signed renewal or withdrawal for one installed language.

[PLUGIN-002-U](active/PLUGIN-002-U-desktop-languages.md) / [I394](../iterations/I394-desktop-languages.md) is **Complete** under #1189 in [#1409](https://github.com/wjhuang88/talos/pull/1409) at [`98a4322b`](https://github.com/wjhuang88/talos/commit/98a4322b9f1365ab241d16b24b508369a9e83abd). [Required reads](active/PLUGIN-002-U-desktop-languages.md#required-reads).

[PLUGIN-002-T](active/PLUGIN-002-T-sdk-languages.md) / [I393](../iterations/I393-sdk-languages.md) is **Complete** under #1189 in [#1406](https://github.com/wjhuang88/talos/pull/1406) at [`ebd0f6bb`](https://github.com/wjhuang88/talos/commit/ebd0f6bbdb9b8871ab26652dbafaf5e02cba7bcc) for one explicitly approved runtime. [Required reads](active/PLUGIN-002-T-sdk-languages.md#required-reads).

[PLUGIN-002-S](active/PLUGIN-002-S-saved-languages.md) / [I392](../iterations/I392-saved-languages.md) completed in [#1402](https://github.com/wjhuang88/talos/pull/1402) at `08d64ff0` for #1189 under claim #1400 for offline startup selection and lazy language use in CLI and TUI. [Required reads](active/PLUGIN-002-S-saved-languages.md#required-reads).

[TOOL-029](active/TOOL-029-windows-child-environment.md) / [I379](../iterations/I379-windows-child-environment.md) / #1341 completed in [#1347](https://github.com/wjhuang88/talos/pull/1347) at `c74e4094`. Windows launches skip private inherited entries and preserve drive directories. [Required reads](active/TOOL-029-windows-child-environment.md#required-reads).

[AGENT-004](active/AGENT-004-turn-tool-count.md) / [I378](../iterations/I378-turn-tool-count.md) / #1336 is Complete in #1342 (`3e0e06f5`). A turn can complete more than 50 distinct calls.

[TOOL-028](active/TOOL-028-tool-output-continuation.md) / [#1338](https://github.com/wjhuang88/talos/issues/1338) and [I383](../iterations/I383-tool-output-continuation.md) completed in #1373 (`93b45517`). Large file reads and authorized command pages passed native checks. [Required reads](active/TOOL-028-tool-output-continuation.md#required-reads).

[PLUGIN-002-O](active/PLUGIN-002-O-installed-publisher.md) / [I382](../iterations/I382-installed-publisher.md) / #1189 covers an offline publisher check for one installed language. [Required reads](active/PLUGIN-002-O-installed-publisher.md#required-reads). Completed in [#1362](https://github.com/wjhuang88/talos/pull/1362) at `093d2a07` under claim #1360. The host table is empty.

[AGENT-005](active/AGENT-005-deterministic-tool-failures.md) / [I381](../iterations/I381-tool-failure-feedback.md) / #1346 completed in [#1352](https://github.com/wjhuang88/talos/pull/1352) at `121567a2`. The threshold result explains the failure and the model can recover in the same turn. [Required reads](active/AGENT-005-deterministic-tool-failures.md#required-reads).

[WORKSPACE-001](active/WORKSPACE-001.md) / #1487 — Intake / Unclaimed.

[DESKTOP-EXTRACT-001](active/DESKTOP-EXTRACT-001.md) / #1479 — Intake / Unclaimed.

[TUI-063 inline attachment markers](active/TUI-063-inline-attachment-markers.md) / [#1277](https://github.com/wjhuang88/talos/issues/1277) is **Complete** in [I410](../iterations/I410-inline-attachment-markers.md). [#1482](https://github.com/wjhuang88/talos/pull/1482) merged at [`2a11183f`](https://github.com/wjhuang88/talos/commit/2a11183fa318713ff6ca6fc4070b706466d29750). Dropped local images can be edited and sent in place.

[I357 managed desktop host](active/COMPUTER-001-C-host-admission.md) — COMPUTER-001-C complete; implementation merged in #1218.

[I356 desktop executor contract](active/COMPUTER-001-B-domain-contract.md) — COMPUTER-001-B complete; implementation merged in #1214.

## COMPUTER-001 / #1192 — managed computer use

[PLUGIN-002-C](active/PLUGIN-002-C-language-archive.md) / I365 completed #1291 (257f805c8) for offline portable language ZIP validation under #1189.

[PLUGIN-002-D](active/PLUGIN-002-D-signed-offline-installation.md) / I366 completed [#1295](https://github.com/wjhuang88/talos/pull/1295) (ea5d19343) for signed offline candidate installation and rollback under #1189.

[PLUGIN-002-E](active/PLUGIN-002-E-tbnd.md) / I367 completed [#1299](https://github.com/wjhuang88/talos/pull/1299) (21ef9304e) for the single `.tbnd` distribution format under #1189.

[PLUGIN-002-F](active/PLUGIN-002-F-language-download.md) / I368 completed [#1302](https://github.com/wjhuang88/talos/pull/1302) (1bc2de430) for operator-approved retrieval and inactive installation of one language under #1189. [First-run installation and language demand](active/PLUGIN-002-official-bundle-delivery.md#official-installation-and-language-demand) remain separate from activation and #616 routing.

[PLUGIN-002-Q](active/PLUGIN-002-Q-native-offline.md) / [I388](../iterations/I388-native-offline.md) completed in [#1388](https://github.com/wjhuang88/talos/pull/1388) at `7b5bf2e8` for signed offline installation and rollback of inactive native archives under [ADR-137](../decisions/137-native-offline.md) and [#1387](https://github.com/wjhuang88/talos/pull/1387). The claim reached main at `95ebd8f5`. This offline storage check did not authorize native execution.

[PLUGIN-002-P](active/PLUGIN-002-P-native-tbnd-inspection.md) / [I387](../iterations/I387-native-tbnd-inspection.md) completed in [#1384](https://github.com/wjhuang88/talos/pull/1384) at `8a523ac3` under claim #1382 for #1189. Compare one native TBND with Talos and the standalone Kit. [Required reads](active/PLUGIN-002-P-native-tbnd-inspection.md#required-reads).

[PLUGIN-002-G](active/PLUGIN-002-G-local-discovery.md) / I369 completed [#1308](https://github.com/wjhuang88/talos/pull/1308) (bd79e39e) for read-only discovery in CLI, TUI, live Desktop and the opt-in SDK under #1189. Installation and activation remain separate.

[PLUGIN-002-H](active/PLUGIN-002-H-interactive-language-demand.md) / [I385](../iterations/I385-language-request.md) under #1189 completed in [#1372](https://github.com/wjhuang88/talos/pull/1372) at `aeed7cd5` under claim #1369. The TUI checks one language locally. Isolated publishers exercise consent and inactive installation. [PLUGIN-002-I](active/PLUGIN-002-I-official-starter-installation.md) remains Intake / Unclaimed. Reserve first setup for a separately approved non-language set, currently empty. See [H required reads](active/PLUGIN-002-H-interactive-language-demand.md#required-reads) and [I required reads](active/PLUGIN-002-I-official-starter-installation.md#required-reads).

[PLUGIN-002-J](active/PLUGIN-002-J-bundle-policy.md) completed [I373](../iterations/I373-bundle-policy.md) in [#1317](https://github.com/wjhuang88/talos/pull/1317) (1ae574ee) under #1189. Preview and approve a change to one local exclusion. See [ADR-124](../decisions/124-bundle-policy.md) and [Required Reads](active/PLUGIN-002-J-bundle-policy.md#required-reads).

[PLUGIN-002-K](active/PLUGIN-002-K-managed-language-session.md#acceptance-on-2026-12-14) completed [I374](../iterations/I374-managed-language-session.md#acceptance-on-2026-12-14) in [#1320](https://github.com/wjhuang88/talos/pull/1320) at `a7e65467` under claim #1318 for explicit use of installed languages.

[PLUGIN-002-L](active/PLUGIN-002-L-managed-bundle-uninstall.md#acceptance-on-2026-12-15) completed [I375](../iterations/I375-managed-bundle-uninstall.md#acceptance-on-2026-12-15) in [#1323](https://github.com/wjhuang88/talos/pull/1323) at `28013c37` under #1189 for confirmed removal after the final version lease. See [ADR-126](../decisions/126-managed-bundle-uninstall.md) and [claim #1321](https://github.com/wjhuang88/talos/pull/1321).

[PLUGIN-002-M](active/PLUGIN-002-M-managed-language-revocation.md) / [I376](../iterations/I376-managed-language-revocation.md) completed in [#1340](https://github.com/wjhuang88/talos/pull/1340) at `e805d3f5` under #1189 and claim #1333. Clearing an exclusion leaves the old language approval invalid.

[PLUGIN-002-A standalone WASM Test Kit](active/PLUGIN-002-A-wasm-testkit.md) completed stage 1 directory and WASM developer validation in #1282 (42e179c5).

[PLUGIN-002-B Test Kit binary distribution](active/PLUGIN-002-B-testkit-distribution.md) is Complete at `bd9248f79`. [v0.12.0-preview.2](https://github.com/wjhuang88/talos/releases/tag/v0.12.0-preview.2) includes five verified Kit binaries. [Plugin CI](https://github.com/wjhuang88/talos-plugins/actions/runs/50249060028) passed with the pinned Linux Kit. See I406 for the later migration.

[Owner](active/COMPUTER-001-managed-computer-use.md) / [#1192](https://github.com/wjhuang88/talos/issues/1192) is **Complete** for the agreed Linux host scope. [H](active/COMPUTER-001-H-managed-session.md) / [I411](../iterations/I411-computer-session.md) completed in [#1483](https://github.com/wjhuang88/talos/pull/1483) at `0d67b7ae`. The installed CLI passed isolated Linux interaction and recovery checks. A Rust application exercised the backend in process. [First child A](active/COMPUTER-001-A-upstream-feasibility.md) Complete in I355 (#1211). B–D delivered v1, admission and the fixture. E–G retain their platform and injection records. Talos owns the domain contract and host. [PLUGIN-002 / #1189](active/PLUGIN-002-official-bundle-delivery.md#current-migration-scope) transferred the helper and its CI to [plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10). That issue retains formal release, rollback and new Windows and macOS interactive acceptance. [Windows logoff evidence](active/COMPUTER-001-E-cua-backend.md#windows-logoff-on-2026-12-25) for #1267 covers the standalone helper.

## HOST-TRUST-001 / #1154 — external native-program trust research

[Owner](active/HOST-TRUST-001-external-native-program-trust.md) / [#1154](https://github.com/wjhuang88/talos/issues/1154): Complete / Closed upon owner-first closeout publication; #1157 effective, [I350 proposal](../proposals/i350-external-native-program-trust-boundary.md). Source-grounded security architecture Spike, Git 2.36 ordinary Scoop as first falsifiable case; compare shell/direct exec and stdio MCP without changing their owners. I350 documentary research only; no policy acceptance or implementation. #919 remains Open, A retained, B1/runtime NOT APPROVED. #1162 merged; Completion Commit `aeb65a55d338649edb2e851e61c55ea94a03ffba`; CI #5187 and independent documentary APPROVE; #919 Open, A retained, B1/runtime NOT APPROVED.

## Remote MCP session recovery / #1611

[MCP-004](active/MCP-004-remote-transport-recovery.md) / [#1611](https://github.com/wjhuang88/talos/issues/1611) · Complete / Closed through [#1619](https://github.com/wjhuang88/talos/pull/1619) at [`987282f7f`](https://github.com/wjhuang88/talos/commit/987282f7f7c9d329b293294f90fe9e6001d4c200). [I443](../iterations/I443-mcp-remote-recovery.md) verified recovery without replay after possible delivery. [Required reads](active/MCP-004-remote-transport-recovery.md#required-reads).

## MCP client transport migration / #1079

[Owner](../tasks/rmcp-client-session-migration.md). Complete. Implementation #1080 merged as `63f8712da8a6cf6cae6b4fc868fc3960395114a5`; rmcp sessions and legacy SSE compatibility delivered.

## PROVIDER-TEMPERATURE-001 / #1046 — Active upon merge

[Owner](../tasks/openai-chat-sampling-temperature.md) / [#1046](https://github.com/wjhuang88/talos/issues/1046): OpenAI Chat Completions sampling temperature; claim #1047 merged. Implementation #1085 is in review.


## SEARCH-001-D2 / #848 — default admission NO-GO

[Owner](active/SEARCH-001-D2-keyless-mcp-admission.md): documentary closeout only. Exa and Parallel are not admitted; close #848 after owner-first publication. Accepted offline evidence remains intact. No runtime, Auto, or Network change; #624 stays open.

## SEARCH-001-D2-T5 / I364 / #1287

[Offline hosted MCP contracts](active/SEARCH-001-D2-T5-mcp-contracts.md) under #848. Complete / Closed upon closeout merge (#1293). No live traffic or supplier admission.

## SEARCH-001-D2-T4 / I339 / #1039 — bounded MCP execution

[Owner](active/SEARCH-001-D2-T4-mcp-bounded-execution.md) / [I339](../iterations/I339-search-mcp-bounded-execution.md) / [#1039](https://github.com/wjhuang88/talos/issues/1039): **Complete / Closed**. #1040 activated the claim. #1059 and #1275 delivered bounded execution at `58c26fd9024629b9fc8f4e750be638ab9c57b588`. No supplier admission or default routing change.

## GIT-FEATURE-001 / #1041 — standalone Git feature regression

[Owner](active/GIT-FEATURE-001-standalone-ignore-dependency.md): Complete. Implementation `d0168b12` passed native CI and independent retrospective review. #1034 integrated the fix.

## MCP-002 / #1033 — supervised stdio MCP cleanup

[Owner](active/MCP-002-stdio-process-supervision.md): Complete / Closed upon publication. [I352](../iterations/I352-supervised-stdio-mcp.md) records the delivered API and native macOS acceptance. Completion Commit `fe9bd8871038b20b01ac7af4b48441559c1c7aca`.

## GIT-002 — Fetch、Rebase 与 Pull 策略

Refinement / Unclaimed。[任务、验收与 Required Reads](active/GIT-002-fetch-rebase-pull-strategy.md)。新增独立原生 Fetch/Rebase 工具及可选 Pull 策略；待有效认领与权限安全审查，不代表已实现。

## 会话恢复分支后续任务

[归并记录与验收表](../tasks/2026-11-11-session-recovery-handoff.md)列出五项后续工作。[内部治理检查权限](active/VALIDATION-004-internal-governance-read-admission.md)由 #1050 提议激活；Windows 验收沿用 #923。

## SEARCH-001-D2-T3 / I337 / #1015 — Complete / Closed

[Owner](active/SEARCH-001-D2-T3-mcp-offline-observation.md) / [I337](../iterations/I337-search-mcp-offline-observation.md): Complete / Closed upon owner-first publication. [Source #1018](https://github.com/wjhuang88/talos/pull/1018) merged as `9eddf0c5703d77f89bd754c5bf22c5b26bc84a6f`, exact-head CI 8/8 and independent review recommends approval. Offline synthetic fixtures and bounded replay only; #848/#624 Open, no vendor access, default activation or rights claim.

## GIT-ENV-001 / #1004 — Scoop Git environment admission

Complete / Closed via #1007, f4eb947c. [Story, acceptance and required reads](active/GIT-ENV-001-scoop-install-root.md).

## SEARCH-001-D3-T5 / I335 / #1001 — Complete / Closed (bounded opt-in)

[Owner](active/SEARCH-001-D3-T5-bing-dual-runtime.md) / [I335](../iterations/I335-search-bing-dual-runtime.md): claim #1002 merged before [implementation #1003](https://github.com/wjhuang88/talos/pull/1003); source **Completion Commit `bab2bdf31fc8200758397d38077dab57b9dd1aa4`**. [Exact-head CI 8/8](https://github.com/wjhuang88/talos/actions/runs/45160764389) and independent [Copilot APPROVE](https://github.com/wjhuang88/talos/pull/1003#issuecomment-7103434725) with clean merge CAS. Real preapproved dual-host WWW→CN transport, source-local typed-failure fallback and explicit `[search] backend = "bing-dual"` only; default DDG-first/CN-only Auto and Tool schema preserved. [#1011](https://github.com/wjhuang88/talos/pull/1011) merged `87404cc5dfd91369ab40110714ef2f20a8acaf23`; #1001 Closed. Supplier/output rights #1000, #957 default/live, #937 and Epic #624 remain unresolved/open; not production admission.

## SEARCH-001-D3-T4 / I333 / #991 — Complete / Closed (offline-only technical integration)

[Canonical owner](active/SEARCH-001-D3-T4-bing-prepared-dual-host-integration.md) / [I333](../iterations/I333-search-bing-prepared-dual-host-integration.md) / [#991](https://github.com/wjhuang88/talos/issues/991): claim #992 effective before source; [implementation #994](https://github.com/wjhuang88/talos/pull/994) source **Completion Commit `c3b75e1e118dff37f29d7f028c99ac2336ba7b59`**, [CI #4483](https://github.com/wjhuang88/talos/actions/runs/44868769900) attempt 4 8/8 SUCCESS, [independent Agent APPROVE](https://github.com/wjhuang88/talos/pull/994#issuecomment-7075229507) and merge-time CAS. Inactive private WWW-first/CN typed-fallback prepared plan and 9 offline synthetic Rust tests are Complete/Closed upon owner-first closeout publication. No product default activation, new provider, vendor automated-use rights or China regional evidence. #957 T3b BLOCKED/Unclaimed, #937/#624 Open, #644 historical ZERO-ADMISSION unaffected.

## SEARCH-001-D3-T3 / #957 — proposed offline Bing dual-endpoint policy

[Owner](active/SEARCH-001-D3-T3-bing-dual-host-zero-key-route.md) / [I329](../iterations/I329-search-bing-dual-host-offline.md) / [#957](https://github.com/wjhuang88/talos/issues/957): maintainer selects Bing zero-key HTML approach **non-CN `www.bing.com` first, existing CN `cn.bing.com` fallback on allowed unavailability** within one Bing family, not two independent providers. A governance-only claim is proposed for offline failover logic/tests, **ineffective until merge**. No live automated `www` query or default activation before rights/service+output, ADR-090 Network/redirect/permission, real China/comparator evidence and a separately governed production scope; D3/#937 and Epic #624 remain Open.

# Product Backlog

## SEARCH-001-D3-T2 / #947 — Complete / Closed upon owner-first closeout merge

[Owner](active/SEARCH-001-D3-T2-bing-sponsored-ancestor-rejection.md) / [I327](../iterations/I327-search-bing-sponsored-ancestor-rejection.md) / [#947](https://github.com/wjhuang88/talos/issues/947): **Complete / Closed upon owner-first closeout merge**. Effective claim #948 merged `5704bb66aca22919347705a5bff40a84d641c3c9`; [implementation #949](https://github.com/wjhuang88/talos/pull/949) Completion Commit `5b2fa4358b83698ca4c0e517ce24a6dbba021d99` accepted at exact head `ee1265c35685481d8eb9e753cd962975bd153bc0` after [CI43465355386](https://github.com/wjhuang88/talos/actions/runs/43465355386) attempt 2 all 8/8 SUCCESS, independent read-only source review, and CAS. Corrected exact `b_ad` ancestor synthetic misclassification only, no general ad detection. No new Bing hosts, permissions, live traffic, licensing, region coverage or provider admission; D3/#937 and Epic/#624 remain Open. Close source #947 only after owner-first documentation merge.

## SEARCH-001-D3-T1 / #941 — Bing synthetic negative conformance (owner-first closeout)

[Owner](active/SEARCH-001-D3-T1-bing-synthetic-negative-conformance.md) / [I326](../iterations/I326-search-bing-synthetic-negative-conformance.md) / [#941](https://github.com/wjhuang88/talos/issues/941): **Complete / Closed upon owner-first closeout merge**, claim #943 merged `2f43e7d7`, and five synthetic-only negative fixtures/evidence implemented in [#944](https://github.com/wjhuang88/talos/pull/944) Completion Commit `9cbc615cebb119ead9706a4d00159d7151639606`. Exact-head [CI43428872719](https://github.com/wjhuang88/talos/actions/runs/43428872719) 8/8 SUCCESS, independent no-blocker review, CAS merge. Known parser sponsored-row misclassification remains **unfixed**; new Bing hosts, live automated Bing usage, regional/provider admission and E/F/G/I remain blocked; parent #624 Open. Close #941 after owner-first docs merge.

## SEARCH-001-D3 / #937 — Bing direct HTML, multi-endpoint feasibility (intake only)

[Owner](active/SEARCH-001-D3-bing-direct-html-feasibility.md) / [source and offline test matrix](../reference/SEARCH-001-D3-BING-DIRECT-HTML-2026-11-13.md): **Intake / Proposed / Unclaimed**. Reuse the existing Bing CN parser and protected request boundary for a *documentary-only* comparison with unverified `www.bing.com` and `bing.cn` candidates. Microsoft 2026-09-30 usage/result rights block new automated distributed-default access; no live SERP acquisition, code/test edits, new endpoint, claim, Auto reorder or independent-provider admission. D/#644 remains BLOCKED/ZERO-ADMISSION, D2/#848 separate, E/F/G/I gated; #624 stays Open.

## GIT-COMPAT-001 / #919 — Windows Git 2.36 prepared preflight

[GIT-COMPAT-001](active/GIT-COMPAT-001-gix-preflight-host-git-compatibility.md) / [I324](../iterations/I324-git-236-preflight-compatibility.md): **In Progress / Claimed; production decision-blocked**, #920 effective. Six unsupported forms have test-only candidates; #1153 decision evidence merged, I350 closed. A retained, B1/runtime NOT APPROVED. Targeted replacement only, retain supported CLI and selected writer; no accepted amendment or native product acceptance. #919 Open.

## STORE-002 / I322 C — Complete / Closed; D/E/F pending

[STORE-002](active/STORE-002-storage-capability-contracts.md) / [I322](../iterations/I322-store-002-domain-contract-extraction.md) / #670: A/B completed in #909; C [implementation #912](https://github.com/wjhuang88/talos/pull/912) merged `3df409ef9ed707756350f2c7d4b2c8819f157222`, exact-head [CI #4127](https://github.com/wjhuang88/talos/actions/runs/43249945758) applicable checks and both validators passed, independent API/doc review and CAS no blockers. Existing Session Pending/Todo, Memory, Evolution, Exploration implementations now expose minimal domain-owned contracts by direct forwarding, without provider readiness or consumer/SQL/schema/format changes. C claim released; I325 D claim #932 merged/effective at `e49ccde70556403a9d7b66551565e2b6c81ad32d`, with implementation #935 accepted/merged `027b8a59194f5ba496b0048c7183ad236e2e2dd2` (D Complete / Closed); E/F and #897 Host remain gated. Global closed #901 reconciliation is an ADR-071 residual. Parent #670 remains Open.

## STORE-002 / I325 D — Complete / Closed; E/F pending

[STORE-002](active/STORE-002-storage-capability-contracts.md) / [I325](../iterations/I325-store-002-local-delegation.md) / #670: governance #932 effective; D [#935](https://github.com/wjhuang88/talos/pull/935) merged **Completion Commit `027b8a59194f5ba496b0048c7183ad236e2e2dd2`** after exact-head [CI #4223](https://github.com/wjhuang88/talos/actions/runs/43552408748) applicable jobs success, independent technical approval and CAS. Existing Session/Pending/Todo, Memory, Evolution, Exploration SQLite/FTS5/TLOG/JSONL delegation and explicit [residuals](../reference/STORE-002-I325-D-LOCAL-DELEGATION-INVENTORY-2026-11-13.md) validated; no new provider or production/schema/format/Host change. Remote Issue matrix #941/#947 job failed separately under ADR-071, corrected in this governance batch. D Complete / Closed; #670 Open for E/F, #897 Host blocked.

## STORE-002 / I328 E — Complete / Closed (#956)

[STORE-002](active/STORE-002-storage-capability-contracts.md) / [I328](../iterations/I328-store-002-default-local-composition.md) / #670: E governance #955 effective; implementation [#956](https://github.com/wjhuang88/talos/pull/956) accepted with **Completion Commit `a28c1cccebad71eb5785d149129a640ceec3d098`**, [exact-head CI #4339](https://github.com/wjhuang88/talos/actions/runs/44040504951) **8/8 Success**, independent technical/protected review and CAS. `talos-runtime/local-storage` remains opt-in and selects unchanged Session/Pending/Todo, Memory, Evolution and Exploration stores; preserves lazy/no-create, typed errors, recovery, formats and default product callers. **I328 E Complete / Closed; parent #670 OPEN for F** broad fault/recovery parity; #897 E2/E3 Host integration still unclaimed, requires its own governance activation. No new backend or generic provider.

## I409 / ARCH-035 E4 — Complete / Closed

[I409](../iterations/I409-arch-035-e4-cross-host-acceptance.md) / [#897](https://github.com/wjhuang88/talos/issues/897). I409 E4 and ARCH-035 Complete / Closed at `dd681309` (#1474). No dependent activation or Desktop extraction.

## I407 / ARCH-035 E3b — Complete / Closed

[I407](../iterations/I407-arch-035-e3b-desktop-host-parity.md) / [#897](https://github.com/wjhuang88/talos/issues/897). I407 E3b Complete / Closed under #1456 at `4de38c6a`. At E3b handoff #897 was released for a separate E4 claim. No Desktop extraction.

## ARCH-035 / I334 E3a — Complete / Closed

[I377](../iterations/I377-session-lease-release.md) / ARCH-035-A / #1305 is Complete / Closed under #1335. [#1349](https://github.com/wjhuang88/talos/pull/1349) merged as `7a2f79fd`. The [native results](https://github.com/wjhuang88/talos/issues/1305#issuecomment-7729966787) cover both SDK interrupt paths and both bindings. I377 covered lease release only.


[ARCH-035](active/ARCH-035-behavior-preserving-host-composition.md) / [I334](../iterations/I334-arch-035-e3a-cli-sdk-host-parity.md) / [#897](https://github.com/wjhuang88/talos/issues/897): I334 E3a Complete / Closed under #995. CLI/TUI and embedded SDK acceptance ends at `41b8d25f` (#1452). At I334 closeout #897 was released for separate E3b and E4 claims. STORE-002 F and ServerHost remain separately gated.
## ARCH-035 / I330 E2 — Complete / Closed; parent #897 Open

[ARCH-035](active/ARCH-035-behavior-preserving-host-composition.md) / [I330](../iterations/I330-arch-035-e2-host-storage-selection.md) / #897: effective I330 E2 claim #975 `799e3c35` and [implementation #979](https://github.com/wjhuang88/talos/pull/979) accepted, **Completion Commit `21589346d99263c5675ad0b648df684801d2e861`**. Final exact-head [native CI #4412](https://github.com/wjhuang88/talos/actions/runs/44457476055) **SUCCESS 8/8**; independent read-only [APPROVE](https://github.com/wjhuang88/talos/pull/979#issuecomment-6999596024); [single-maintainer CAS](https://github.com/wjhuang88/talos/pull/979#issuecomment-7002828221). E2 feature-gated builder uses existing local Session delegates with typed invalid-ID/no-create, stable Session paths and no eager optional DB; default CLI/TUI/Desktop/SDK flows stay unchanged. I330 **Complete / Closed**, parent ARCH-035 owner **Blocked / Released**, #897 **OPEN** for separately claimed E3/E4; STORE-002 #670 remains OPEN for F, ServerHost gated. First CI #4383 test-oracle failure retained; final CI and governance checks passed (claims validator's 1 unrelated SEARCH warning retained).
## ARCH-035 / I320 — E0/E1 Complete; E2/E3 Blocked

[ARCH-035](active/ARCH-035-behavior-preserving-host-composition.md) / [I320](../iterations/I320-arch-035-host-composition-baseline.md) / #897: **I320 E0/E1 documentation Complete / Closed**, #905 claim, #906 source inventory, #934 contract reconciliation and [ADR-104](../decisions/104-host-composition-ownership-boundary.md) **Accepted ownership/placement only** via #936 merge `07c99a8c2aeff615caeb62d38318cc2ca3c7bb3b` (I320 documentary Completion Commit). Parent #897 **Open / Blocked / Released** until #670 D/E provides accepted operational composition and a separate ARCH-035 E2/E3 claim; no runtime implementation, ServerHost or equivalence acceptance.

## SEARCH-001-L / I319 — Complete / Closed (owner-first closeout)

[SEARCH-001-L](active/SEARCH-001-L-legacy-dependency-retirement.md) / [I319](../iterations/I319-search-legacy-dependency-retirement.md) / #901: independent oracle #904 and accepted ADR-085 A1/#902 preceded owned legacy `WebSearchTool` implementation [#907](https://github.com/wjhuang88/talos/pull/907) merged as **`3cfe8927ac7c71976e8cb3aa02a44ad21c3ca970`**, removing `rust-websearch` and reqwest 0.12 from three active locks. [CI4121](https://github.com/wjhuang88/talos/actions/runs/43195189353) succeeded 8/8 on exact head, independent source/security review and merge CAS passed. Close #901 only after this governance closeout merges. Protected production SearchRouter, E/F/G/I admission, parent #624 and unrelated storage/provider owners are unaffected.


## TUI-ELLIPSIS-001 — proposed activation

[Owner / Required Reads](../tasks/2026-11-08-tui-result-ellipsis.md): tool-result
line clipping and muted Nord background. Active / Claimed proposed in #876;
ineffective until target merge. TUI-034 completion remains historical.

## SEARCH-001-K / I317 post-merge closeout — 2026-11-07

[SEARCH-001-K](active/SEARCH-001-K-compat-fallback-ownership.md) /
[I317](../iterations/I317-search-compat-fallback-ownership.md) / #850
is **Complete / Closed** on publication of the owner-first governance closeout.
Existing implementation Completion Commit `e32ea0a6220889e8346676d368110310171e2cce` (#860),
[CI3862](https://github.com/wjhuang88/talos/actions/runs/42340480867) passed 8/8, [independent security/API review](https://github.com/wjhuang88/talos/pull/860#issuecomment-6702564750)
no blockers, merge CAS passed. Original `rust-websearch` remains for legacy rollback and
upstream tests. Parent #624 stays Open, D/#644 BLOCKED / ZERO-ADMISSION;
D2/#848 research and E/F/G/I gates unchanged. I310, #768 and QUALITY-001
retain separate ownership.

## Completed session handoff

I309 → I308/T8 → MODEL-014 → T4 → T5 → T1 → T6, including C0/T7 carryover,
are complete in their owners. See [implementation, validation and audit evidence](../tasks/2026-10-10-session-todo-final-audit.md).
Final status publication merged in PR #857 (`748557edc`); platform and API limits
remain in the linked audit and owners.

## SEARCH-001-H / I314 post-merge closeout — 2026-11-04

[SEARCH-001-H](active/SEARCH-001-H-explicit-search-overrides.md) / #832 and
[I314](../iterations/I314-search-explicit-overrides.md) are **Complete / Closed**.
Completion Commit: `9ba327728bfc87775ed31740d58636ba73a5c68e` (implementation #842).
CI3800/run `41787775314` passed all 8 exact-head jobs, independent security
review `6624584293` reported no blockers, and merge CAS passed.
Only explicit premium/self-hosted overrides close; parent #624 stays open,
E/F/G stay blocked, SEARCH-001-I remains separately gated, and `rust-websearch`
remains. Previous T1/I314 Active snapshots below are historical and do not
override these owner-derived terminal states.


This file is the compact current-state backlog entrypoint. Story scope, acceptance criteria,
implementation evidence, and residual ownership live in the linked owner documents.

The complete pre-closeout index is preserved unchanged at
[`PRODUCT-BACKLOG-pre-I170-closeout-2026-08-01.md`](PRODUCT-BACKLOG-pre-I170-closeout-2026-08-01.md).
That snapshot is historical evidence, not current activation authority.

## Current Priorities

[SANDBOX-001](active/SANDBOX-001-bubblewrap-workspace-visibility.md) / #757 is
Complete in I307 at #762 (`f643d8775`), including protected-root/alias isolation.
Exact-head platform CI and independent security review passed. T7 is Complete / Closed
at #735 (`ee84889fd`); its final platform CI and review passed.

2026-10-11 session-handoff addition: [PERM-007-H](active/PERM-007-H-all-builtin-auto-review.md)
will extend Auto review to all built-in tools after I300 Git repair. Refinement /
Unclaimed; reconcile higher-risk PERM-007-G/#563 policy before implementation.
ADR-089 and its API amendment are accepted; #704 merged as `55fef9f9` and
I300 is Complete / Closed; implementation #735 merged as `ee84889fd`, with completion
evidence in its owner.
PERM-007-H remains Unclaimed and requires a separate iteration.

Current cycle selected 2026-09-21: [I281](../iterations/I281-auto-shell-review-and-windows-timing.md)
is Complete/Closed: shell Ask model review under ADR-081, Windows I226 timing repair and
UX follow-up merged in #588/#591 as `a1cb869b`/`bfdf8b67`, with exact-head code CI,
independent Agent security/API approval and composed UI/test/execution-boundary acceptance
recorded in the owner.
The maintainer selected the four-week Desktop plan on 2026-09-22. I282-I285 and I286/I287
implementations are merged; H1-H6 observations are recorded. I282/I284/I285/I287 owners record
Complete after #634 closed the ADR-045 projection residual at merge `8f795d65` with CI/review.
The authoritative Evaluation source exists; Mission-level Delivery success is not an H6 requirement.
The live host's Mission-workflow and visual-design mismatch is separately recorded as
DESKTOP-001-MISSION-UX Refinement / Unclaimed; it is not part of I285 or activated. MODEL-007 remains
deferred behind this cycle, not cancelled.

| Priority | Focus | Current State / Gate | Required Reads |
|---|---|---|---|
| 0 | Context budget recovery | I298 Complete / Closed; #691 merged as `8d4ad50e`, full preflight/CI/review/CAS passed; next-minor only, no full parent completion | [I298](../iterations/I298-context-budget-recovery.md); [ADR-087](../decisions/087-authoritative-context-budget-recovery.md) |
| 1 | Frame-aware browser contract / #618 | WEB-007-F Complete / Closed; PR #683 merged as `06a5f6e6`; native browser/CDP/process-carrier remains downstream residual. | [WEB-007-F](active/WEB-007-F-frame-aware-contract.md); [I295](../iterations/I295-web007f-frame-aware-browser-contract.md); [ADR-086](../decisions/086-frame-aware-browser-invocation-boundary.md); WEB-007 / #452 |
| 1 | Locked BrowserHost example / #452 | Complete / Closed. #1331 restored the external example at `e9b6d7cf` with the host contract unchanged. | [WEB-007-F1](active/WEB-007-F1-browser-host-lock.md) |
| 1 | Desktop week 1: live Runtime host | DESKTOP-001-D4 / I282 Complete; implementation `aaa4c015`, H1/H5 recorded | [D4](active/DESKTOP-001-D4-live-runtime-host.md); [I282](../iterations/I282-live-runtime-host.md); [task](../tasks/2026-09-22-desktop-four-week-delivery.md); ADR-059 |
| 1 | Desktop week 2: tools and approval | DESKTOP-001-D5 / I283 Complete; H2/H3 observed | [D5](active/DESKTOP-001-D5-live-tools-and-approval.md); [I283](../iterations/I283-live-tools-and-approval.md); task and existing permission contracts |
| 1 | Desktop week 3: resume and evidence | DESKTOP-001-D6 / I284 Complete; `2845ebdf`, I287 source/privacy follow-ups and H4/H6 recorded | [D6](active/DESKTOP-001-D6-durable-task-and-evidence.md); [I284](../iterations/I284-durable-task-and-evidence.md); ADR-042/061; WORK-001 |
| 1 | Desktop week 4: integrated acceptance | DESKTOP-001-D7 / I285 Complete; `422729ca`, H1-H6 and #634 exact-head CI/review recorded | [D7](active/DESKTOP-001-D7-desktop-integrated-acceptance.md); [I285](../iterations/I285-desktop-integrated-acceptance.md); [task](../tasks/2026-09-22-desktop-four-week-delivery.md) |
| 2 | Mission-first Desktop workflow and design fidelity | DESKTOP-001-MISSION-UX Refinement / Unclaimed; behavior and visual mismatch confirmed in live host; candidate successor only after I285 disposition and shared API mapping | [MISSION-UX](active/DESKTOP-001-mission-first-desktop-workflow.md); [DESKTOP-001](active/DESKTOP-001-desktop-product-direction.md); [DESIGN](../design/talos-desktop/DESIGN.md); [references](../design/talos-desktop/REFERENCES.md); [Mission baseline](../proposals/talos-desktop-goal-oriented-workspace.md); Issue #29 |
| 2 | Conversation-language Auto explanations / #590 | I290 / I291 Complete / Closed; PR #682 merged as `a3a4753d6e42123e33ead1d7e6f769a96f85f37e`; full exact-head CI3109, independent review and final product acceptance recorded in I291. | [AUTO-UX-001](active/AUTO-UX-001-review-language.md) |
| 0 | Auto review invalid-output recurrence (2026-09-18) | Open corrective intake / Unclaimed. MiniMax-M3 `ls -la` review fails parsing and falls back to human approval; precise response unavailable. Add redacted diagnostics and evidence-backed repair; preserve permission gates. | [PERM-007-F corrective intake](active/PERM-007-F-generic-shell-effect-classification.md#2026-09-18-invalid-model-review-corrective-intake); ADR-070; source #462 |
| 0 | Completed cycle: omitted root Plugin source layout | CAP-001-D and I278 Complete/Closed; #576 merged as 1e5a8592 with exact-head CI/review/CAS and full acceptance ledger. I277 manual acceptance remains Deferred. | [CAP-001-D](active/CAP-001-D-root-plugin-source-layout.md); [I278](../iterations/I278-root-plugin-source-delivery.md); CAP-001/#466; ADR-027/072/073/079 |
| 1 | Dependency baseline and upgrade governance / #474 | DEPENDENCY-001 / I248 Complete/Closed; #498 merged as `a7d168ee` (head `5d2e4443`, CI `34074942674`, review `5564114577`). Full upgrade is DEPENDENCY-002 / I250 Review/Claimed after #500 merge `ea9a4c37`; I249 remains an unselected one-package pilot. | `docs/backlog/active/DEPENDENCY-001-dependency-upgrade-governance.md`; `docs/iterations/I248-dependency-governance-closed-loop.md`; `docs/backlog/active/DEPENDENCY-002-full-workspace-dependency-upgrade.md`; `docs/iterations/I250-full-workspace-dependency-upgrade.md`; Issue #474 |
| 1 | Pre-Provider rejection terminalization / #499 | RUNTIME-007 / I251 Complete / Closed. Runtime implementation is strictly limited to deterministic pre-Provider rejection lifecycle and model-switch unblocking; #408 remains related residual review. | `docs/backlog/active/RUNTIME-007-preprovider-rejection-terminalization.md`; `docs/iterations/I251-runtime007-preprovider-terminalization.md`; Issue #499 |
| 2 | Dependency risk evidence residuals / #502 | DEPENDENCY-003 remains Refinement/Unclaimed for the parent/advisory residual. The maintainer selected stable `0.2` for Talos-direct `libc`; DEPENDENCY-003-A is the separately protected Active/Claimed migration slice under #604. No Rust hardening behavior or advisory/deprecation implementation is authorized by that child. | `docs/backlog/active/DEPENDENCY-003-dependency-risk-evidence-residuals.md`; `docs/backlog/active/DEPENDENCY-003-A-libc-stable-baseline-migration.md`; ARCH-034-R04; DEPENDENCY-001; Issue #502 |
| 2 | Rust 1.99 pinned toolchain maintenance | TOOLCHAIN-001 / I296 Complete / Closed through #695 merge `435b6cf5`; six exact-head CI jobs, independent Agent review and CAS passed. No MSRV, dependency graph, lockfile or release change. | `docs/backlog/active/TOOLCHAIN-001-rust-199-pinned-toolchain.md`; `docs/iterations/I296-rust-199-toolchain-maintenance.md` |
| 0 | v0.9.0 GitHub-first crates publication | REL-005 / I245 Complete/Closed at Completion Commit `fad6e24e`; GitHub Release workflow `33825995467`, 20 crates.io packages and external CLI/runtime acceptance passed. `talos-models` remains unpublished. | `docs/tasks/2026-09-03-v090-github-first-crates-publication.md`; `docs/backlog/active/REL-005-v090-github-and-crates-publication.md`; `docs/iterations/I245-v090-github-and-crates-publication.md`; release SOPs; ARCH-031 publication matrix |
| 0 | v0.8.0 GitHub-first crates publication | Complete / Closed | I203 Completion Commits `b0354ae6`/`d8e1aa26`/`d5de4a65`; PR #264 merged as `f425e7bc`. Tag/Release workflow `31953951828` completed with five archives plus checksum before all 20 crates published. External install returned `talos 0.8.0`; registry-only runtime fixture passed. | `docs/tasks/2026-08-14-v080-github-first-crates-publication.md`; `docs/backlog/active/ARCH-031-crate-publication-boundary.md`; `docs/backlog/active/ARCH-031-E-v080-release-candidate-readiness.md`; `docs/iterations/I204-v080-release-candidate-readiness.md`; `docs/backlog/active/REL-003-v080-github-and-crates-publication.md`; `docs/iterations/I203-v080-github-and-crates-publication.md` |
| 0 | v0.8.0 release-candidate registry readiness | ARCH-031-E / I204 Complete/Closed | Completion Commit `f46094e3`; PR #260 merged as `7c10afe3`; reviewed conditional GO for preparing I203 claim only. The candidate-only boundary remains historical; I203 subsequently completed the authorized release and publication. | `docs/backlog/active/ARCH-031-E-v080-release-candidate-readiness.md`; `docs/iterations/I204-v080-release-candidate-readiness.md`; `docs/reference/I204-V080-READINESS-2026-08-16.md`; `docs/reference/I162-PUBLICATION-READINESS-2026-08-15.md`; `docs/iterations/I203-v080-github-and-crates-publication.md` |
| 0 | Goal-oriented work and evaluation foundation | Complete / Closed — P0/I196 through P4/I240. P4 Completion Commit `29fb900e`; PR #451 merged as `2d667085`; final exact-head CI `33412796197` and independent Agent-role review `5481320406` passed. | `docs/backlog/active/WORK-001-goal-oriented-work-evaluation-foundation.md`; `docs/backlog/active/WORK-001-E-mission-gate-ui-neutral-projection.md`; `docs/backlog/active/WORK-001-B-work-domain-and-todo-compatibility.md`; `docs/backlog/active/WORK-001-C-completion-claim-evaluation-state.md`; `docs/backlog/active/WORK-001-D-independent-evaluator-runtime.md`; `docs/iterations/I237-work-domain-and-todo-compatibility.md`; `docs/iterations/I238-completion-claim-evaluation-state.md`; `docs/iterations/I239-independent-evaluator-runtime.md`; `docs/iterations/I240-work001-e-mission-gate-projection.md`; `docs/decisions/061-canonical-work-domain-and-todo-migration.md`; DESKTOP-001; RUNTIME-001; SESSION-009; VALIDATION-001 |
| 0 | Ordered mainline priority requirements | Complete/Closed with owned residuals. T1-T10 have terminal dispositions and T11 is Complete; #59 remains Blocked only on separate TOOL-024 authority. I197/I198/I201/I210 are closed after corrective implementations and human validation. | `docs/tasks/2026-08-14-mainline-priority-requirements-sequence.md`; I205; I196; I188; I199; I200; I197; I201; I212; I210; I198; I211; I214; I216; I217 |
| 0 | Deferred human review and acceptance batch | VALIDATION-002 / I211 is Complete/Closed at evidence commits `b7d55a0d`/`7c333d98`; every Issue #302 row passed or has a separate corrective owner. | `docs/backlog/active/VALIDATION-002-deferred-human-validation-batch.md`; `docs/iterations/I211-deferred-human-validation-batch.md`; Issues #302/#329/#330/#332/#333/#334 |
| 0 | PR workflow throughput simplification | GOV-007 / I205 is Complete / Closed through Completion Commit `2e2cf04b`, PR #287 merge `0394e264`, exact-head CI `32094384772` and independent technical audit `5323234878`. The evidence packet selects atomic claim activation as a separately claimable follow-up; no executable governance change is included. | `docs/backlog/active/GOV-007-pr-workflow-throughput-simplification.md`; `docs/iterations/I205-pr-workflow-throughput-simplification.md`; `docs/reference/I205-PR-WORKFLOW-THROUGHPUT-AUDIT.md`; collaboration/Git/DOC-CHECK/CI SOPs |
| 0 | Local convergence and stable-stage validation | GOV-008 / I215 is Complete/Closed at Completion Commit `06e61e3c`; PR #341 merged as `81a603b4` after exact-head CI, independent Agent-role review and CAS. No product/runtime scope. | `docs/backlog/active/GOV-008-local-convergence-stage-validation.md`; `docs/iterations/I215-local-convergence-stage-validation.md`; Issue #339 |
| 1 | Prompt authority architecture | PROMPT-001 / Issue #285 is Refinement / Unclaimed. Define authority/precedence and behavioral-evaluation contracts, then decompose bounded children before implementation. | `docs/backlog/active/PROMPT-001-prompt-authority-architecture.md`; ADR-033; Runtime SDK contract; prompt/context/evolution/memory/plugin owners |
| 1 | Automatic protocol and bounded model decisions | Complete / Closed: automatic selection, model-assisted recovery and shared bounded invocation merged and audited. | `docs/backlog/active/PROMPT-001-prompt-authority-architecture.md`; Issue #285; I273; ADR-075 |
| 1 | I273 bounded model decisions | Complete / Closed; implementations #559/#562 merged and owner closeout recorded. | `docs/iterations/I273-bounded-model-decisions.md`; ADR-075; Issue #285 |
| 1 | Evolution learned-pattern authority | PROMPT-001 child I269 Complete / Closed at `90970607`; cross-module behavior harness remains separate. | `docs/iterations/I269-evolution-prompt-authority.md`; Issue #285 |
| 1 | Windows known-resource cleanup acceptance | TEST-004 / I305 / #729 Complete / Closed; Completion Commit `b5b8241e` (#716), all6CI3221/review/CAS passed. TEST-003 residual stays open. | `docs/backlog/active/TEST-004-windows-known-resource-acceptance.md`; `docs/iterations/I305-windows-known-resource-acceptance.md`; ADR-091 |
| 1 | Deterministic testing and CI reliability | TEST-005 / #1069 Complete on closeout publication (Epic); TEST-005-A / #1070 Complete / Closed in I342 after #1094 closeout; TEST-005-B / #1092 Complete / Closed on closeout publication in I343, evidence #1096; TEST-005-C / #1097 Complete / Closed on closeout publication, I344 selected for Codex. D / #1103 Complete / Closed on closeout publication in I345, evidence #1105. E / #1106 Complete on closeout publication in I346, evidence #1171. F / #1111 Complete / Closed on closeout publication in I347, evidence #1116. G / #1113 Complete / Closed on closeout publication in I348, evidence #1119. | [TEST-005](active/TEST-005-deterministic-testing-ci-reliability.md); [TEST-005-A](active/TEST-005-A-ci-failure-census.md); [TEST-005-B](active/TEST-005-B-repository-wide-oracle-audit.md); [TEST-005-C](active/TEST-005-C-deterministic-test-contracts.md); docs/sop/TESTING.md; existing TEST-001/002/003/004 owners |
| 1 | Parallel-test HOME isolation | TEST-001 / Issue #316 is Ready / Unclaimed. Isolate process-wide home-directory mutation in configuration and CLI tests without changing product paths or weakening sandbox coverage. | `docs/backlog/active/TEST-001-process-home-test-isolation.md`; `docs/sop/TESTING.md`; config and CLI test owners |
| 1 | Embedded Skill progressive disclosure | SKILL-006 / I303 / #719 Complete / Closed; Completion Commit `6d72975e` (#721). | `docs/backlog/active/SKILL-006-embedded-skill-progressive-disclosure.md`; `docs/iterations/I303-embedded-skill-progressive-disclosure.md`; ADR-092; ADR-074; SKILL-002 |
| 1 | Complete wire-protocol family coverage (Responses, Gemini, Azure, Bedrock) | PROVIDER-008 Complete / Closed; child A/#748/I306 Complete / Closed with implementation through #803 dd6c5f8, 52 reviewed HTTP pairs, CI3570 8/8 and technical acceptance review. B/#810/I310 Complete / Closed via #838/#913; C/#914/I323 Complete / Closed via #978; D/#985/I332 Complete / Closed via #1009; all parent acceptance slices delivered. | `docs/backlog/active/PROVIDER-008-openai-responses-api-support.md`; `docs/decisions/093-openai-responses-protocol-boundary.md`; ADR-013/021/034/062; #724 |
| 1 | Windows current-process handle evidence | TEST-003 / I302 / #717 Review / Claimed; #718 merged f4313237 / ADR-091 effective. #716 mergedb5b8241e, fullCI3221 passed; known-resource criterion closes only TEST004. Prior cold73→76 and unknown/native lifetime residual retained. | `docs/backlog/active/TEST-003-windows-owned-handle-evidence.md`; `docs/iterations/I302-windows-owned-handle-evidence.md`; ADR-091 |
| 1 | Tombstone-pruning fixture performance | TEST-002 / I227 Complete / Closed at Completion Commit `7b64a08b`; PR #399 merged as `d02915e0` after exact-head CI `32839820741` and independent approval `5409698923`. Production retention and behavior unchanged. | `docs/backlog/active/TEST-002-tombstone-pruning-fixture-performance.md`; `docs/iterations/I227-test002-tombstone-pruning-fixture-performance.md`; `docs/sop/TESTING.md`; pending-submission storage/tests; Windows CI |
| 1 | Progressive workspace code intelligence | CODE-003 / Issue #317 is Refinement / Unclaimed; CODE-003-A is the only Ready/Unclaimed child. Characterize current symbol-tool claims before query packs, indexing, resolution or storage work. | `docs/backlog/active/CODE-003-tree-sitter-usage-pattern-analysis.md`; `docs/backlog/active/CODE-003-A-code-intelligence-contract-characterization.md`; ADR-020; CODE-001/002; ARCH-034-R04-AG5 |
| 1 | Shared text semantics | TEXT-001 / I256 / #511 is Complete/Closed; Completion Commit `a1a215e0`, PR #531, CI `34476929013`, independent approval `5618698607`. | `docs/backlog/active/TEXT-001-ui-neutral-text-semantics.md`; `docs/iterations/I256-ui-neutral-text-semantics.md`; ADR-072 |
| 1 | Progressive capability provider architecture | CAP-001 / #466 Complete / Closed: architecture governance and child decomposition complete; LANG-003, DIST-001-B and BROWSER-001 are closed by #565/#567/#569. | `docs/backlog/active/CAP-001-progressive-capability-provider-architecture.md`; ADR-072; child owners |
| 2 | OBeiBuddy upstream contract clarification | INTEGRATION-001 / I262 Complete / Closed. Completion Commit `86a7ef76`; Request B Deferred, no implementation authority. | `docs/backlog/active/INTEGRATION-001-obeibuddy-upstream-contract-clarification.md`; ADR-063; WEB-007; BROWSER-001; WEB-005; TOOL-014; Issue #520 |
| 2 | Embedded Runtime Auto review API / #623 | INTEGRATION-002 / I349 Complete / Closed; implementation #1142, Completion Commit `4096be765c85bf535af95d72e76b4fbc6f661932`, published SDK 0.11.5 verified. | [INTEGRATION-002](active/INTEGRATION-002-embedded-runtime-auto-review-api.md); ADR-064; Issue #623 |
| 0 | Resumed Session interactivity under provider delay | TUI-051 / I209 is Complete/Closed at Completion Commit `2eff6285`, with source implementation `7b82fea6`/`7d90def8`, exact-head CI `32025371877`, real-terminal acceptance and independent agent audit `5316533941`. The separate PROVIDER-006/I210 owner remains Review/Claimed after PR #323; TUI-060/#332 owns its unresolved sequencing defects. | `docs/backlog/active/TUI-051-resumed-session-interactivity.md`; `docs/iterations/I209-resumed-session-interactivity.md`; Issue #272; PR #279 |
| 1 | Bounded provider retry progress contract | PROVIDER-006 / I210 is Complete/Closed at `9d5c8a71` with live retry-status validation. I231/TUI-060/#332 is Complete/Closed at `e4cbb714`, correcting fleeting initial connection status and false idle-first-turn queue messaging. | `docs/backlog/active/PROVIDER-006-bounded-retry-progress-contract.md`; `docs/iterations/I210-provider-retry-progress-contract.md`; `docs/backlog/active/TUI-060-initial-connection-and-queue-status-sequencing.md`; `docs/iterations/I231-tui060-connection-queue-sequencing.md`; Issues #278/#332 |
| 0 | Internal validation service | Validation must become an internal callable, language-neutral service; governance must not depend on shell scripts and project adapters must be detected before guidance is injected. | `docs/backlog/active/VALIDATION-001-internal-validation-service.md`; `docs/backlog/active/GOV-003-builtin-project-governance.md`; `docs/backlog/active/REL-002-v1-self-bootstrap-release-gate.md` |
| 0 | Change-aware CI routing | I190/GOV-005 is Complete at implementation merge `a69ffa30` plus reduced-probe merge `01721f68`. Case-variant SOP exclusion matching remains separately unclaimed as GOV-006. | `docs/backlog/active/GOV-005-change-aware-ci-routing.md`; `docs/iterations/I190-change-aware-ci-routing.md`; `docs/backlog/active/GOV-006-ci-doc-path-case-normalization.md` |
| 0 | Emergency terminal containment | I191/TOOL-026 is Complete at `512ff32f`; final head `6b2dbdb5` passed CI `31587076213`, independent natural-person review `5274917099` and merge-time CAS. | `docs/backlog/active/TOOL-026-noninteractive-terminal-containment.md`; `docs/iterations/I191-noninteractive-terminal-containment.md`; ADR-007 |
| 0 | Emergency Session recovery closure | I192/SESSION-010 is Complete at `512ff32f`; matching-target resume, filtered picker and strict zero-byte cleanup passed CI `31587076213` and independent review `5274917099`. Historical/forced-kill cleanup remains excluded. | `docs/backlog/active/SESSION-010-runtime-resume-empty-artifact-closure.md`; `docs/iterations/I192-session-runtime-recovery-closure.md` |
| 0 | Permission pipeline convergence | A/I189, B/I219, I220 and C/I221 are Complete/Closed. I221 Completion Commit `49d1546c` reached main through PR #376 merge `f9e6706d`; D is Ready/Unclaimed and E remains Blocked/Unclaimed on D. `/auto` behavior and TOOL-024 remain separately governed. | `docs/backlog/active/PERM-006-permission-pipeline-convergence.md`; `docs/backlog/active/PERM-006-C-agent-owned-permission-pipeline.md`; `docs/iterations/I221-perm006c-agent-owned-pipeline.md`; `docs/iterations/I220-perm006c-agent-owned-pipeline-decision.md`; `docs/decisions/067-agent-owned-permission-pipeline.md` |
| 1 | Model-assisted auto permission decisions | PERM-007-A/I218, B/I233, C/I234 and D/I236 are Complete/Closed. I234 Completion Commit `7ddba098`; I236 Completion Commit `5cb6ddc`; Issue #188 is closed. | `docs/backlog/active/PERM-007-model-assisted-goal-permission-decisions.md`; `docs/backlog/active/PERM-007-B-auto-config-session-command.md`; `docs/backlog/active/PERM-007-C-model-assisted-resolver.md`; `docs/iterations/I218-perm007a-auto-permission-security-decision.md`; `docs/iterations/I233-perm007b-auto-config-session-command.md`; `docs/iterations/I234-perm007c-model-assisted-resolver.md`; `docs/iterations/I236-perm007d-cross-surface-conformance.md`; ADR-064; Issue #188 |
| 0 | Model-first permission triage follow-up | PERM-007-E / I241 Complete / Closed through PR #460 merge `b7735ef8`; exact-head CI `33475638936` and independent review `5489739524` passed. | `docs/backlog/active/PERM-007-E-model-first-permission-triage.md`; `docs/iterations/I241-perm007e-model-first-permission-triage.md`; `docs/decisions/069-model-first-permission-triage.md`; Issue #456 |
| 0 | Generic shell auto classifier | PERM-007-F0 / I243 and PERM-007-F / I244 Complete/Closed; ADR-070 Accepted. I244 completion commits `4342caa6`, `63358c8a`, and `6bcc8eca`; corrective PR #473 merged as `11c6dc28` after CI, independent security review, real-TUI acceptance, and CAS. | `docs/backlog/active/PERM-007-F0-shell-auto-classifier-decision.md`; `docs/backlog/active/PERM-007-F-generic-shell-effect-classification.md`; `docs/iterations/I243-perm007f-shell-auto-classifier-decision.md`; `docs/iterations/I244-perm007f-shell-auto-classifier-implementation.md`; `docs/decisions/070-shell-auto-classifier-context.md`; Issue #462 |
| 0 | PERM-007-E security decision | I242 Complete / Closed; ADR-069 accepted with decision-only evidence. | `docs/iterations/I242-perm007e-security-decision.md`; `docs/decisions/069-model-first-permission-triage.md`; Issue #456 |
| 1 | PERM-007-C capability decision | I235 Complete / Closed; decision-only Completion Commit `71acbe0c`. I234 and I236 later completed the implementation/conformance chain. | `docs/backlog/active/PERM-007-C0-atomic-create-capability-decision.md`; `docs/iterations/I235-perm007c-atomic-create-capability-decision.md`; ADR-064; Issue #188 |
| 0 | Memory admission safety | I421 / MEM-010 Complete / Closed at `6310b9a3c`. User-only admission verified before retirement. | `docs/backlog/active/MEM-010-user-origin-memory-admission.md`; Issue #114 |
| 0 | TUI Native Selection And Copy | TUI-046/Issue #134 is Complete through I184 policy merge `f9848827` and I186 implementation merge `a5115f5c`; exact code head `70b51e28` passed both terminal rows. | `docs/backlog/active/TUI-046-native-text-selection-copy.md`; `docs/iterations/I186-tui-visible-cell-selection.md`; ADR-054; `docs/reference/TUI-NATIVE-SELECTION-MATRIX.md` |
| 1 | Dashboard read-only visual shell | WEB-001-A / I195 is Complete / Closed through Completion Commit `490503db` and PR #233 merge. Exact-head CI `32087223234`, accepted independent AI review, human browser acceptance and merge-time CAS passed; excluded live/write/control/remote capabilities remain separate. | `docs/backlog/active/WEB-001-A-dashboard-read-only-visual-shell.md`; `docs/iterations/I195-dashboard-read-only-visual-shell.md`; `docs/backlog/active/WEB-001-embedded-web-control-surface.md`; ADR-031; three-track baseline |
| 1 | Dashboard live activity and log viewer | WEB-001-B / I213 is Complete / Closed at implementation merge `9f963d0ca662f334fe007d0fcfc857640a2a5bd6`; exact-head CI `32680547034` and independent security review `5390029881` passed. | `docs/backlog/active/WEB-001-B-dashboard-live-activity-log-viewer.md`; `docs/iterations/I213-dashboard-live-activity-log-viewer.md`; `docs/backlog/active/WEB-001-embedded-web-control-surface.md`; ADR-006; ADR-031; OBS-001/ADR-014 |
| 1 | Dashboard availability in Logo prefix | TUI-037 / I202 is Complete at Completion Commit `6d3f85ea`; PR #230 merged as `e0cc782a` after exact-head CI `31775126382`, independent security approval `5290402214`, real-terminal acceptance and CAS `5290414997`. One display-only token-free Logo entry replaces the success Tip and token log; failures remain Tips. | `docs/backlog/active/TUI-037-dashboard-logo-link.md`; `docs/iterations/I202-tui037-dashboard-logo-link.md`; ADR-031; ADR-054; Issue #104; PR #230 |
| 1 | TUI regression intake | TUI-041/I199, TUI-042/I200, TUI-043/I201, TUI-045/I197, I229/TUI-058/#329 and I230/TUI-059/#330 are Complete/Closed. TUI-061/#334 separately owns continuation padding. TUI-062/I289 owns the anchored-history return-to-bottom hint and Ctrl+Down affordance; Complete / Closed at #628 merge 1226f313 after full preflight, six CI checks, Agent review and native acceptance. The premature historical claim remains disclosed. | `docs/backlog/active/TUI-041-thinking-preview-wrap-and-height.md`; `docs/backlog/active/TUI-042-noop-history-scroll-stability.md`; `docs/backlog/active/TUI-043-tool-placeholder-suppression.md`; `docs/backlog/active/TUI-045-permission-prompt-layout-anchor.md`; `docs/backlog/active/TUI-058-permission-mediated-tool-activity-correlation.md`; `docs/iterations/I229-tui058-permission-tool-correlation.md`; `docs/backlog/active/TUI-059-permission-prompt-composer-docking.md`; `docs/iterations/I230-tui059-permission-prompt-docking.md`; `docs/backlog/active/TUI-061-history-continuation-padding-regression.md`; `docs/backlog/active/TUI-062-history-return-to-bottom.md`; `docs/backlog/active/VALIDATION-002-deferred-human-validation-batch.md` |
| 1 | Steering and capability seam serial plan | I207/TUI-049 Complete / Closed; I208/TUI-050 Complete / Closed; I246/CAP-001-P0 Complete / Closed at Completion Commit `9a3c1d86` via PR #492. | `docs/tasks/2026-09-04-steering-and-capability-seam-serial-plan.md`; `docs/backlog/active/TUI-049-steering-wrap-padding.md`; `docs/iterations/I207-tui049-steering-wrap-padding.md`; `docs/backlog/active/TUI-050-steering-insertion-boundary.md`; `docs/iterations/I208-tui050-steering-insertion-boundary.md`; `docs/backlog/active/CAP-001-P0-progressive-capability-compatibility-preparation.md`; `docs/iterations/I246-cap001-p0-compatibility-preparation.md`; Issues #267/#467 |
| 1 | Remaining TUI interaction intake | TUI-053/#268 is Complete: implementation 1647f9d8, numeric isolation tests and maintainer-confirmed Chinese IME acceptance; historical claim gap remains disclosed in its owner. TUI-054/#269 is Review in I318 after claim #869 merge, with locally validated implementation PR #872 and physical terminal/IME acceptance deferred; TUI-052/#266 remains Intake / Unclaimed. TUI-055/#280 completed in I341 via #1073 (09a5d0437); TUI-056/#298 and TUI-057/#310 join TUI-061/#334 in I279: Complete/Closed through #580 merge 52276f55; native acceptance, CI and independent review passed. Remaining intake is unselected. TUI-051/#272 is Complete through I209. | `docs/backlog/active/TUI-052-todo-rendering-muted-readability.md`; `docs/backlog/active/TUI-053-numeric-permission-shortcuts.md`; `docs/backlog/active/TUI-054-native-key-repeat-routing.md`; `docs/backlog/active/TUI-055-narrow-markdown-table-layout.md`; `docs/backlog/active/TUI-056-collapsible-reasoning-history.md`; `docs/backlog/active/TUI-057-live-activity-status-headers.md`; `docs/backlog/active/TUI-051-resumed-session-interactivity.md` |
| 1 | Desktop Preset Session templates | DESKTOP-002/#308 is Blocked / Unclaimed. It defines Presets as one-time Session Environment templates and must wait for MODEL-012/#146, SESSION-009 and DESKTOP-001 shared prerequisites before child decomposition or implementation. | `docs/backlog/active/DESKTOP-002-preset-session-environment-templates.md`; `docs/backlog/active/MODEL-012-utility-model-role-and-bounded-routing.md`; `docs/backlog/active/SESSION-009-multi-client-session-architecture.md`; `docs/backlog/active/DESKTOP-001-desktop-product-direction.md` |
| 1 | Custom-model context-window catalog inference | MODEL-013/I212 is Complete/Closed at Completion Commit `5a1709cb`; PR #318 merge gates and the integrated exact/prefix/override/unknown no-request walkthrough passed. | `docs/backlog/active/MODEL-013-catalog-context-window-inference.md`; `docs/iterations/I212-model013-catalog-context-window-inference.md`; `docs/backlog/active/MODEL-011-custom-model-capability-probe.md`; ADR-022 |
| 1 | Desktop D0 renderer/host boundary | `DESKTOP-001-D0` / I194 Complete at `0a47208c` after PR #215 merge `1beaca68`; GPUI/Iced source snapshots and crates.io metadata are recorded, while the transitive graph probe remains negative evidence. The parent DESKTOP-001 remains Deferred / Unclaimed / Selected Iteration None; D0 does not authorize GPUI, i18n, native dependencies or Desktop implementation. | `docs/backlog/active/DESKTOP-001-D0-renderer-host-boundary.md`; `docs/iterations/I194-desktop-renderer-host-boundary.md`; `docs/backlog/active/DESKTOP-001-desktop-product-direction.md`; ADR-042; ADR-052; ADR-059; `docs/reference/DESKTOP-I194-DEPENDENCY-SECURITY-MATRIX.md` |
| 1 | Runtime session and protocol foundations | SESSION-008 and RUNTIME-005 A/B/C are Complete/Closed; ADR-063 is Accepted. Issue #49 closed after evidence-bearing closeout merge `1503ca21`; Issue #45 remains separately open. | `docs/backlog/active/SESSION-008-interrupted-turn-partial-persistence.md`; `docs/iterations/I193-session008b-durable-partial-finalization.md`; `docs/decisions/058-partial-turn-durable-finalization.md`; `docs/reference/I187-SESSION-008-PARTIAL-TURN-CHARACTERIZATION.md`; `docs/backlog/active/RUNTIME-005-bounded-graceful-shutdown.md`; `docs/backlog/active/RUNTIME-005-A-shutdown-contract-decision.md`; `docs/backlog/active/RUNTIME-005-B-shutdown-coordinator-admission.md`; `docs/backlog/active/RUNTIME-005-C-ordered-finalizer-durable-closure.md`; `docs/iterations/I217-runtime005c-ordered-finalizer-durable-closure.md` |
| 1 | Runtime single-direct-dependency SDK facade | RUNTIME-006 / I280 / #234 Complete / Closed at implementation merge 007ca29d; owner closeout ade0b68c; no release. | `docs/backlog/active/RUNTIME-006-single-dependency-sdk-facade.md`; `docs/iterations/I280-runtime006-single-dependency-sdk.md`; `docs/reference/RUNTIME-SDK-CONTRACT.md`; ARCH-031; ADR-024; ADR-052; Issue #234 |
| 1 | Session semantic rebaseline / #612 | SESSION-011 Complete / Closed (I353). Reconcile durable truth, model context, runtime identity, operation/control and settlement ownership while preserving TLOG/session invariants; implementation must be split into separately claimed children. | `docs/backlog/active/SESSION-011-session-semantic-rebaseline.md`; ADR-037/039/042/056/058; SESSION-004/009 |
| 1 | Missing pending-sidecar startup recovery | RUNTIME-010 Complete / Closed; implementation98fa04cb / #711 merged9cad344b after CI3161/review/CAS and post-merge startup comparison. Existing custody/durability preserved; broader timeout residuals remain#705. | `docs/backlog/active/RUNTIME-010-missing-pending-sidecar-startup.md`; `docs/iterations/I301-missing-pending-sidecar-startup.md`; ADR-008/056/058 |
| 1 | Absent-journal pause without initialization | RUNTIME-011 Complete / Closed, I304; implementation `aa1c477f` / #726 merged `c869a9af` after CI3203/review/CAS. CI3206 post-repair2220/2220 passed; preserved failures and broader timeout residuals remain #705. | `docs/backlog/active/RUNTIME-011-absent-journal-pause.md`; `docs/iterations/I304-absent-journal-pause.md`; ADR-008/056/058/063 |
| 2 | Runtime event compatibility closeout / #613 | RUNTIME-008 Refinement / Unclaimed. Own deprecation/removal planning for legacy SessionEvent/UI compatibility only; canonical TurnEvent semantics remain authoritative. | `docs/backlog/active/RUNTIME-008-runtime-event-compatibility-closeout.md`; ADR-039; ARCH-033; I115/I172 |
| 1 | Structured submission SDK migration / #614 | Complete / Closed in #1197. | [RUNTIME-009](active/RUNTIME-009-structured-submission-sdk-migration.md), ADR-056/058. |
| 3 | Parser selection | [TOOL-008](active/TOOL-008-tree-sitter-on-demand.md#acceptance-criteria-phase-2) Planned / Released. Five criteria remain, including the default languages and symbol tool test coverage. | [I439 results](../iterations/I439-language-distribution-footprint.md#c-hosts-and-tool-008) and [withdrawal of the size limit](../decisions/172-language-distribution-footprint.md#cli-size-amendment) |
| 1 | Language provider composition closure / #616 | [LANG-004](active/LANG-004-language-provider-composition-migration-closure.md#migration-decision) Complete / Closed under [#1535](https://github.com/wjhuang88/talos/pull/1535). All 12 children verified through [#1617](https://github.com/wjhuang88/talos/pull/1617) at `5a628f34d`. The standalone CLI offers 23 optional packages and no native grammars by default. | [LANG-004-G](https://github.com/wjhuang88/talos/blob/56713a937dfd974f097e84dac9a6b74f9269dc8c/docs/backlog/active/LANG-004-G-native-language-highlights.md#migration-acceptance-for-616) acceptance, [I442](https://github.com/wjhuang88/talos/blob/56713a937dfd974f097e84dac9a6b74f9269dc8c/docs/iterations/I442-native-language-highlights.md#verified-merge) checks, [size measurements](../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#compare-installed-sizes), TOOL-008 and #317 |
| 1 | Supervised background command jobs | TOOL-024-B through D2 and I223 are Complete/Closed. All V59-B1/C1/D1/D2/FINAL rows passed, including Windows device run `32958236636`; evidence merge `00bf2d5d` and I223 Completion Commit `a5fbc22e` are recorded. | `docs/backlog/active/TOOL-024-background-command-jobs.md`; `docs/iterations/I223-issue59-deferred-human-validation-cleanup.md`; `docs/tasks/2026-08-23-issue59-supervised-background-jobs.md`; Issue #378 |
| 1 | Memory scope architecture | I421 / MEM-011 Complete / Closed at `6310b9a3c`. Verified v1–v3 review and erasure under ADR-161. | `docs/backlog/active/MEM-011-extensible-memory-scopes.md`; Issue #116 |
| 1 | Provider/runtime reliability follow-ups | Preserve explicit terminal outcomes, usage accounting and bounded request/stream behavior before dependent status/cost UX. | `docs/backlog/active/PROVIDER-001-openai-streaming-usage.md`; `docs/backlog/active/PROVIDER-002-response-reliability-timeout-retry.md`; `docs/backlog/active/PROVIDER-004-text-tool-call-id-collision.md` |
| 0 | Provider default retry and dispatch window | PROVIDER-007 / I297 Complete / Closed; #694 merged as `97b29bd8`, CI `38016189313` six jobs green, independent Agent review and CAS passed. Defaults 300/5; explicit overrides preserved. | `docs/backlog/active/PROVIDER-007-default-retry-and-dispatch-window.md`; `docs/iterations/I297-provider-default-retry-and-dispatch-window.md`; PROVIDER-002; NET-001 |
| 0 | Provider streaming UTF-8 containment | PROVIDER-005 is Complete/Closed at Completion Commit `1d31847a`; PR #271 merged as `89523dbc` after exact-head CI `32002811484`, independent approval `5313112992` and CAS. Valid multibyte characters survive transport splits; invalid bytes remain fail-closed. | `docs/backlog/active/PROVIDER-005-streaming-utf8-chunk-boundary.md`; Issue #270; PR #271 |
| 1 | Network resilience policy | NET-001 / Issue #199 is Intake and Unclaimed. Inventory all Talos-owned outbound paths and accept replay-safety, retry, cancellation, streaming-commit and per-target breaker decisions before selecting implementation children. | `docs/backlog/active/NET-001-network-resilience-policy.md`; Issue #199 |
| 1 | Structured diagnostics and error fidelity intake | OBS-002 / Issue #395 is Intake / Unclaimed. Characterize current logging, correlation and source-preserving error boundaries before selecting an ADR-backed implementation child; no implementation authority exists. | `docs/backlog/active/OBS-002-structured-diagnostics-contract.md`; Issue #395; OBS-001; ADR-014 |
| 1 | `/delete` cleanup-failure actionability | Issue #136 is Open and independently owns executable recovery-command wording. It must preserve the accepted transcript-last, retryable, no-false-success behavior from I169. | `docs/backlog/active/TUI-044-transactional-batched-steering-turn.md`; ADR-056; Issue #136 |
| 2 | Dashboard opt-in token delivery boundary | SEC-002 is Refinement / Unclaimed / Selected Iteration None. Decide a threat-modeled ephemeral delivery, authentication redesign or mode deprecation before any production change; do not reuse I202 or WEB-001-A authorization. | `docs/backlog/active/SEC-002-dashboard-token-delivery-boundary.md`; ADR-031; ADR-023; WEB-001 |
| 2 | Dynamic provider authentication program | PROVIDER-003 / Issue #132 is a Refinement Epic only. PROVIDER-003-A accepted ADR-108 and its threat model in #1020; B/C own shared lifecycle/request contracts and D-G own bounded provider/acquisition slices. | `docs/backlog/active/PROVIDER-003-dynamic-provider-credentials.md`; ADR-013; ADR-023; ADR-057; Issue #132 |
| 2 | TOOL-023 residual configuration work | TOOL-023-A/C are Complete through I170. TOOL-023-B alone owns the 300-second default/configuration proposal and is not implemented by I170. | `docs/backlog/active/TOOL-023-cross-platform-shell-and-timeout.md`; `docs/backlog/active/TOOL-023-B-configurable-timeout-default.md` |
| 3 | Deferred product architecture | DESKTOP-001 remains a Deferred/Unclaimed parent while its separately governed D0 child is proposed above; multi-agent, health monitoring and A2A remain Deferred/Refinement. TASK-001/#38 is superseded; persistent recovery differences remain deferred in its owner until explicitly selected and ADR-gated. | DESKTOP-001; DESKTOP-001-D0; AGENT-003; RUNTIME-004; TASK-001; A2A-001 |

## I169 Closeout

| ID | Title | Final State | Evidence / Residual |
|---|---|---|---|
| I169 | Transactional Batched Steering Turn | **Complete (2026-08-06)** | PR #131 merged at `685d3b4f4088a172551f8c844a89f5dee9469430`; exact accepted Head `90165cace4625c0f27616b3e1b9871bcb6a10186`; CI `31010166558`; rebuilt real-terminal acceptance passed. |
| TUI-044 | Transactional Batched Steering Turn | **Complete** | A/B/C remain distinct FIFO messages in one later Turn; durable receipt, restart, replay, fork isolation, complete delete and retryable failure behavior accepted. |
| ADR-056 | Transactional Steering Submission And Turn Ownership Boundary | **Accepted** | Durable custody, lost-Ack reconciliation, generation-safe lifecycle, Actor arbitration, transcript-before-journal finalization and exact request-plan boundaries are authoritative. |
| Issue #119 | Recovered transactional steering feature | **Completed** | Acceptance matrix satisfied; implementation and governance reconciliation complete. |
| Issue #136 | Direct `/delete` recovery-command wording | Open, non-blocking | Separately owns only diagnostic/actionability wording; does not reopen TUI-044/I169 or ADR-056 semantics. |

Required reads:

- `docs/backlog/active/TUI-044-transactional-batched-steering-turn.md`
- `docs/iterations/I169-batched-steering-turn.md`
- `docs/decisions/056-transactional-steering-submission-boundary.md`
- PR #131 and Issues #119/#136

## I170 Closeout

| ID | Title | Final State | Evidence / Residual |
|---|---|---|---|
| I170 | Windows Workspace Validation Unblocker | Complete (2026-08-01) | PR #126 merged at `592254d73a98166df48da0139a02df67e9cd2cd6`; exact implementation Head `8cfe8edb2dbda581244f583fb809591391a54298`; CI `30705366763`; walkthrough artifact `8820174164`. |
| TOOL-023-A | Absolute shell timeout | Complete | One pinned operation deadline, partial-output preservation and direct-child cleanup are verified on Windows and Unix/macOS. Full descendant process-tree supervision remains separate. |
| TOOL-023-C | Windows-native PowerShell shell | Complete | One authoritative platform shell contribution, child-local environment scrub, portable output and fail-closed Windows reusable-template allowlist are verified. |
| ADR-057 | Windows PowerShell Process Boundary | Accepted | Accepted direct-child process/timeout and conservative permission boundary. No Job Object, parser, PowerShell 7 or full process-tree claim. |
| TOOL-023 | Cross-platform shell and timeout Epic | Partial | A/C Complete; B remains Ready and separately unimplemented. |

Required reads:

- `docs/iterations/I170-windows-workspace-validation-unblocker.md`
- `docs/backlog/active/TOOL-023-A-bash-timeout-fix.md`
- `docs/backlog/active/TOOL-023-C-windows-powershell.md`
- `docs/decisions/057-windows-powershell-process-boundary.md`
- `docs/reference/I170-WINDOWS-SHELL-SECURITY-REVIEW-2026-08-01.md`

## Active / Selectable Items

| ID | State | Selection / Exit Gate |
|---|---|---|
| I219 / PERM-006-B | Complete / Closed | Completion Commits `56436027`/`d0c96048`; exact-head CI `32579790496`, review `5381051760`, CAS and PR #368 merge `de79ad46`. C-E remain separately blocked. |
| I213 / WEB-001-B | Complete / Closed | Completion Commit `9f963d0ca662f334fe007d0fcfc857640a2a5bd6`; PR #372 merged after CI `32680547034` and independent review `5390029881`. |
| I220 / PERM-006-C decision prerequisite | Complete / Closed | Completion Commits `c21bb7f3`/`820586ea`; PR #373 merged as `5d2d2dcf`, ADR-067 Accepted. I221 separately completed C implementation through commit `49d1546c` and PR #376 merge `f9e6706d`. |
| I221 / PERM-006-C implementation | Complete / Closed | Completion Commit `49d1546c`; PR #376 merged as `f9e6706d` after exact-head CI `32640691772`, independent permission/security/API approval `5386153429` and CAS. |
| I222 / TOOL-024-B managed background core | Complete / Closed | Completion Commit `8671edf45c168612bfa4a4bbb65a9847026e1b96`; PR #382 merged after exact-head CI `32690533253`, independent protected-scope review and final governance review. |
| I223 / Issue #59 deferred validation cleanup | Complete / Closed | Completion Commit `a5fbc22e`; all V59-B1/C1/D1/D2/FINAL evidence passed, including Windows device run `32958236636`. No product behavior authority. |
| I225 / TOOL-024-D1-A Windows Job Object decision | Active / Claimed | Decision-only ADR-068/current-path prerequisite activated by #388 merge `2afcdc3e`; no Windows implementation authority until a later D1-B claim. |
| ARCH-031-A / I159 | Complete / Closed | Completion Commit `d886917e` plus cfg follow-up `34c09b14`; PR #236 merged as `f79c1ead` after CI `31801484313`, approval `5293622712` and CAS. |
| ARCH-031-B / I160 | Complete / Closed | Completion Commit `0524e82f`; PR #240 merged as `97556149`, closeout PR #241 merged as `2d48bd2c`; I161 and I162 are Complete/Closed, with I162 readiness Completion Commit `077b347d` and PR #255 merge `16564ba0`. |
| WORK-001-A / I196 | Complete / Closed | Completion Commit `779a4c71`; PR #291 merged as `1467a561` after exact-head CI `32101943484` and independent architecture review. P0 was documentation-only; P1-P4 remain separately governed. |
| ARCH-034-D / I171 | Complete | Completion Commit `56f419f7`; source current v0.7.0 audit/register evidence `c88c1d1a`; bounded owner creation validated; no production refactor. |
| MEM-010 | Complete / Closed | I421 preserved TLOG and restricted model global writes to verified current-user text in #1531. |
| TUI-043 / I201 | Complete / Closed | Implementation merged as `7f5a6df2`; I229/TUI-058 correction and 2026-08-28 natural-person approval, denial and cancel validation are complete. |
| TOOL-023-B | Ready | Separate timeout-default/configuration change; do not reopen completed A/C behavior. |
| PROVIDER-004 | Ready | Force unique text-path tool-call IDs and prove cross-turn pairing; keep separate from shell/runtime timeouts. |
| Issue #136 | Open follow-up | Implement and validate exact `/delete <uuid>` and `talos storage maintenance --reconcile` guidance without changing accepted cleanup ownership. |

## Review / Partial Items

| ID | State | Required Disposition |
|---|---|---|
| I158 / ARCH-034-R01 | Complete | Completion Commit `c88c1d1a`; scheduler/status exceptions and final architecture/extension/finding documentation accepted. |
| ARCH-034-R02 / I172 | Complete | Completion Commit `4084138dc0652d3200045847d42518d9ecb66231`; PR #144 merged at `c1dc67ae`; exact-head CI `31137882248` passed. |
| ARCH-034-R05 / I174 | Complete | Completion Commit `e4248bfedd17c91aebb24c80c60580fcbcebec62`; PR #152 merged at `62b09c277713bea8404ed7ef9c7f50354e5a2e17`; exact-head CI `31148908291` passed. |
| ARCH-034-R06 / I175 | Complete | Completion Commit `5c45322245788e12316dffbe1f9cfacef390eff8`; PR #156 merged at `73898bdba0d072886c79023c048250190a3b5e04`; exact-head CI `31152972959` passed. R04 is tracked by its own current row. |
| ARCH-034-R07 / I176 | Complete | Completion Commit `1de3243d`; PR #159 merged at `37c557271b906664022476bd2775c5cd77f2b8ea`; exact-head CI `31160309818` passed. R04 is tracked by its own current row. |
| ARCH-034-R08 / I177 | Complete | Completion Commit `f505eea8` (squash merge of implementation `786aa571`); PR #162; exact-head CI `31166594367` passed. |
| ARCH-034-R09 / I178 | Complete | Completion Commit `f92634803560dc50e0b15ca8d7d511e9928c983f` (squash merge of source implementation `c662a7e6`); PR #165; exact-head CI `31180591881` passed. |
| ARCH-034-R10 / I179 | Complete | Completion Commit `dafc9be08736aee91e0f9cdd92e5226930808061` (squash merge of source implementation `63d494c5`); PR #168; exact-head CI `31189425069` passed. |
| ARCH-034-R11 / I180 | Complete | Completion Commit `10cceec6aeb9089fe9c830355992c8fc60430d63` (squash merge of source implementation `fd8ac75d`); PR #171; exact-head CI `31238721507` passed. R04 is tracked by its own current row. |
| ARCH-034-R03 / I173 | Complete | Completion Commit `e4818e34c1e047c41d41abc1f7859c7984008e83`; PR #149 merged as `506311dc`; exact-head CI `31143057387` passed. |
| ARCH-034-R04 / I181 / I182 / I183 / I185 | Partial / I185 Complete | Review-only matrix completed at `aea26ad0`; AG-4 at `ae31242b`; AG-7/I183 at `edf903aa`; [AG-12](active/ARCH-034-R04-AG12-sqlite-validator-integrity.md) / [I185](../iterations/I185-sqlite-validator-policy-integrity.md) at `af978322`. AG-1/2/3/5/6/8/9/10/11 remain separate. |
| DATA-002 | Intake — Issue #141 | Storage topology and runtime ownership require ADR-backed filesystem policy, cross-runtime ownership, and fail-safe reconciliation refinement before implementation. [Owner](active/DATA-002-storage-topology-and-runtime-ownership.md) |
| ARCH-035 | Complete / Closed I409 E4 — Issue #897 | Behavior-preserving domain persistence and cross-host Runtime composition decoupling; consumes STORE-002 / #670, ServerHost activation remains separate. [Owner](active/ARCH-035-behavior-preserving-host-composition.md) |
| SERVER-001 | Intake — Issue #142 | Serve/connect protocol adapter architecture requires one authoritative runtime/session/permission path and dependency refinement before implementation. [Owner](active/SERVER-001-serve-connect-protocol-adapters.md) |
| TOOL-025 | Intake — Issue #143 | RTK-derived shell filtering requires bounded source selection, provenance review, and preservation of Talos execution authorities before implementation. [Owner](active/TOOL-025-rtk-derived-semantic-output-filters.md) |
| MODEL-007 follow-up | Deferred behind Desktop / Refinement / Unclaimed | 2026-09-22 Desktop scheduling supersedes the prior next-item order. Preserve verified provider/model reasoning-effort choices, catalog updates and picker-to-request requirements; not activated or cancelled. [Owner](active/MODEL-007-hierarchical-model-variant-selection.md#2026-09-22-scheduling-update) |
| MODEL-012 | Intake — Issue #146 | Optional Utility Model role requires additive configuration, explicit task routing, canonical provider ownership, and evaluation refinement before implementation. [Owner](active/MODEL-012-utility-model-role-and-bounded-routing.md) |
| SKILL-004 / I198 | Complete / Closed | Completion Commits `f719ed91`/`fedd6fac`; omitted/empty/list compatibility and explicit malformed-input diagnostics are complete, with invalid discovery remaining fail-closed. [Owner](active/SKILL-004-optional-skill-triggers-compatibility.md) |
| SKILL-005 / I232 | Complete / Closed | Issue #333 closed through implementation merge `fedd6fac` (source `fb47b0c2`), exact-head CI `33141878176`, and independent review `5448628671`; invalid local Skill `triggers` diagnostics are visible only on explicit activation while discovery remains fail-closed. [Owner](active/SKILL-005-invalid-skill-diagnostic-visibility.md) / [Iteration](../iterations/I232-skill005-invalid-diagnostic-visibility.md) |
| TUI-061 | I279 Complete / Closed | Issue #334 owns ordinary wrapped-history continuation padding; delivered through #580 merge 52276f55; native acceptance and all gates passed. [Owner](active/TUI-061-history-continuation-padding-regression.md) |
| ARCH-034-R04 AG-8/9/10 | Refinement — unclaimed review residuals | Independent review `5230395611` approved #177 head `4b968823`; [AG-8](active/ARCH-034-R04-AG8-symbol-workspace-path-containment.md), [AG-9](active/ARCH-034-R04-AG9-symbol-decoding-consistency.md) and [AG-10](active/ARCH-034-R04-AG10-symbol-notice-admissibility.md) own the non-blocking path/decoding/notice findings without expanding I182. |
| ARCH-034-R04-AG11 | Refinement — unclaimed SQLite containment residual | [AG-11](active/ARCH-034-R04-AG11-sqlite-containment-evidence.md) owns five-consumer corrupt/busy/locked/panic/deadline evidence classification discovered by I183; no runtime remediation is authorized. |
| ARCH-034-R04-AG12 / I185 | Complete | Completion Commit `af9783229bfc8ee592813440ecfcdb6efc90a3c2`; exact head `45f70802`, CI `31556720252`, independent review `5261491057`. No consumer or runtime change. |
| GOV-004 | Refinement — shared-account reviewer attestation | Preserve independent natural-person review while defining explicit shared-account disclosure and mechanically honest validation. [Owner](active/GOV-004-shared-account-review-attestation.md) |
| GOV-005 / I190 | Complete | Trusted-base fail-closed routing merged at `a69ffa30`; real reduced probe merged at `01721f68` after run `31564461023` proved stable retained/skipped checks. [Story](active/GOV-005-change-aware-ci-routing.md) / [Iteration](../iterations/I190-change-aware-ci-routing.md) |
| GOV-006 | Refinement — unclaimed CI path-case residual | Normalize the `docs/sop/` full-route exclusion across path-letter case and add adversarial fixtures without broadening the completed GOV-005 allowlist. [Owner](active/GOV-006-ci-doc-path-case-normalization.md) |
| GOV-008 / I215 | Complete / Closed | Completion Commit `06e61e3c`; PR #341 merge `81a603b4`, CI `32442052401`, review `5365129718` and CAS. [Story](active/GOV-008-local-convergence-stage-validation.md) / [Iteration](../iterations/I215-local-convergence-stage-validation.md) / Issue #339 |
| TOOL-026 / I191 | Closed / Delivered | Owner evidence `512ff32f389167364c02e7058151879b9ce6859a`; final head `6b2dbdb5`, CI `31587076213` and independent review `5274917099`. TOOL-024-A/I188 later completed independently at `245eddeb`; production children remain separately blocked. [Story](active/TOOL-026-noninteractive-terminal-containment.md) / [Iteration](../iterations/I191-noninteractive-terminal-containment.md) |
| SESSION-010 / I192 | Complete | Completion Commit `512ff32f389167364c02e7058151879b9ce6859a`; final head `6b2dbdb5`, CI `31587076213` and independent review `5274917099`. Its SESSION-008-B residual was completed later by I193; RUNTIME-005 remains independently governed. [Story](active/SESSION-010-runtime-resume-empty-artifact-closure.md) / [Iteration](../iterations/I192-session-runtime-recovery-closure.md) |
| TOOL-023 | Partial | A/C Complete; decide TOOL-023-B independently. |
| TASK-001 | Cancelled / Superseded | #38 separate-engine proposal retired; reuse shared Work/Goal/Mission. Unimplemented durable recovery differences retained in [owner](active/TASK-001-persistent-task-runtime-spike.md). |
| PERM-004 | Cancelled / Superseded | Original #22 umbrella retired after delivered-slice reconciliation; retained unimplemented design options stay in [owner](active/PERM-004-workspace-trust-sandbox.md). PERM-006-D/E remain independent. |
| PROVIDER-001 | Review | Complete accurate OpenAI-compatible streaming usage evidence. |
| TUI-017 / TUI-018 / TOOL-015 / TUI-019 | Review | Reconcile with their owner docs and dependent provider/tool evidence before closure. |

## Refinement / Blocked Items

- **Bing prepared dual-host technical integration / [SEARCH-001-D3-T4](active/SEARCH-001-D3-T4-bing-prepared-dual-host-integration.md) / [#991](https://github.com/wjhuang88/talos/issues/991)**: technical GO selected for **offline/mock prepared WWW-first/CN-fallback integration** under proposed [I333](../iterations/I333-search-bing-prepared-dual-host-integration.md) claim [#992](https://github.com/wjhuang88/talos/pull/992) (ineffective until main merge). I329/T3a already Complete/Closed; #957 T3b live/default remains blocked/unclaimed, Microsoft rights and China/comparator observations not verified. No production route, provider-count, Network permission or Epic #624 closure implied.
- **Zero-config global web search / [SEARCH-001](active/SEARCH-001-zero-config-global-search.md) / [#624](https://github.com/wjhuang88/talos/issues/624)**: **Epic Open**; A/[#625](https://github.com/wjhuang88/talos/issues/625) **Complete / Closed** for I288 architecture via actual source Completion Commit `4567bf85ef1fb151fbb07a30e1f5f26a81feeed7` (#629; exact-head CI #2965), and B/[#642](https://github.com/wjhuang88/talos/issues/642) **Complete / Closed** for I292 private compatibility seam/fixtures via `7728f7681df11a9d715a0e479590c1002c53a26f` (#660; exact-head CI #3009, earlier #653/#656 and #663 documentation). Owner-first historical-claim reconciliation is the publication gate before Issue closeout. B's canonical owner is [SEARCH-001-B-compatible-search-backends.md](active/SEARCH-001-B-compatible-search-backends.md); the former similarly named file is only a pointer. C/I293 is independently **Complete / Closed** via #808 `eb870cdf0a63f45f20d89f1a50eba276f9198643`. Original D/[#644](https://github.com/wjhuang88/talos/issues/644) is **Complete / Closed with BLOCKED / ZERO-ADMISSION**, not Open; #848 Exa/Parallel and #957 Bing production rights/real-region gates remain Open/Blocked. **No** native provider, E/F/G/I, default search, Network/permission, model-facing Tool, release, or regional coverage authorized by A/B closure; reuse ADR-072/CAP-001 and NET-001/#199.

The authoritative open-Issue mapping and dispositions are maintained in
[`docs/reference/ISSUE-DOC-CODE-STATUS-2026-08-01.md`](../reference/ISSUE-DOC-CODE-STATUS-2026-08-01.md).
Key chains include:

- PERM-006-A → B → C → D → E;
- SESSION-009 → ACP-001;
- I158 disposition → TUI-037 disposition → I159 → I160 → I161 → I162;
- SESSION-008-A → SESSION-008-B → RUNTIME-005-A → B → C;
- PERM-006-A → B → C and RUNTIME-005 Complete before TOOL-024-B may spawn a background process;
- TOOL-024-A decision → B supervisor → C `process` tool → D1-A Windows decision → D1-B Windows ownership → D2 projection/acceptance → I223 validation cleanup;
- I421 completed ADR-161 and MEM-011 migration verification in #1531.
- PROVIDER-003-A before B/C, then one bounded D-G provider/acquisition child at a time;
- TUI-046-A and TUI-046-B are Complete; future terminal interaction changes require separate owners;
- DESKTOP-001-D0 / I194 decision acceptance before any Desktop renderer/i18n implementation dependency; P0-P4 remain required before real Mission/runtime/work/evaluation binding;
- architecture decisions before DESKTOP-001, AGENT-003, RUNTIME-004, TASK-001 or A2A-001 implementation.

## Completed Programs And History

Completed programs, release closeouts, prior active-item detail and the full historical inventory remain available in:

- [`PRODUCT-BACKLOG-pre-I170-closeout-2026-08-01.md`](PRODUCT-BACKLOG-pre-I170-closeout-2026-08-01.md)
- `docs/iterations/`
- `docs/tasks/`
- `docs/releases/`
- `docs/reference/`

Historical entries are evidence only. They do not override current owner documents or authorize new work.

## Reading Rules

1. Read this file to identify current state and priority.
2. Read every linked owner document before planning, implementation or status change.
3. Re-read current GitHub Issues, PRs, branches and `main` before activation.
4. Never infer implementation authorization from a Ready/Planned entry alone.
5. Do not continue work on archival recovery branches or PRs.

## Issue Sync Rule

When an Issue-backed owner transitions to Active, Review, Complete, Blocked or Cancelled, synchronize
the remote Issue with the causing PR/commit and one-line disposition. Close an Issue only when its
owner is Complete/Cancelled and no separately owned residual remains.

Issue #119 is completed and closed by the I169 post-merge governance closeout. Issue #136 remains
open under its own diagnostic scope and does not block or reopen I169.
Issue #132 remains open under the PROVIDER-003 Refinement Epic; no child implementation is authorized
until PROVIDER-003-A and a separately claimed child owner establish the required boundary.
Issue #49 closed after the RUNTIME-005 evidence-bearing closeout merged as `1503ca21`; SESSION-008 durable
partial persistence and RUNTIME-005-A/B/C form the completed non-circular closure chain. Issue #59 remains open under TOOL-024;
TOOL-024 consumes completed RUNTIME-005 finalization and PERM-006-C instead of blocking either;
production spawn now waits for a separate TOOL-024-B owner, iteration and effective claim. Issue #134 closes only after the reviewed governance closeout reaches
`main`; TUI-046-A and I186/TUI-046-B are Complete with two-terminal acceptance and existing merge
evidence.

### TUI-062 / I289 Closeout — 2026-10-03

Complete / Closed; owner Completion Commit `1226f313e7136f4b2a3d8db6f9179c4ed52072e1` (#628 merge). Full preflight, CI `37115859644`, exact-head Agent review and maintainer native acceptance passed. No remaining slice residuals.

## Gemini child selection — 2026-10-30

[PROVIDER-008-B](active/PROVIDER-008-B-google-gemini.md) / #810 / I310 is Complete / Closed.
Completion Commit `dbcf6163f34d73def923484ad409814fd4a98039` (#838). Exact-head CI4046, independent
technical/document review and merge CAS passed. All four child implementations are merged, ending with Bedrock #1009.

[PROVIDER-008-C](active/PROVIDER-008-C-azure-openai.md) / #914 / I323: Complete / Closed via #978 (d1e07b59), CI4411 8/8.

## Prior intake registration

#915 registered this same owner before #918; no competing implementation claim.

## PROVIDER-008-D / I332

Bedrock #985 / I332 Complete / Closed via #1009. Completion Commit: 1745cd3c4d29dd375e680822ffc86f9cc6a3379e. All four #724 protocol families are complete.

## PROVIDER-003-A / I336

Complete / Closed. ADR-108 and its threat model merged in #1020 (2dcbfb6090aaae3f2f94e5930d28bb56698eea3d) after independent Agent security review and exact-head CI4606 (four applicable jobs passed, four scope skips). #1021 records the sole maintainer’s authorization. Parent #132 remains open for separately claimed implementation slices B–G.

## PROVIDER-003-B / I338

[Owner](active/PROVIDER-003-B-shared-credential-lifecycle.md) / [I338](../iterations/I338-provider003b-shared-credential-lifecycle.md) / [#1024](https://github.com/wjhuang88/talos/issues/1024): Complete / Closed. Shared credential lifecycle implemented in #1034; Completion Commit: 566a6cf121df1f432c3b48c705f495af9858640e. Exact implementation head afc4a5b1db419b290adec19bb15f1f630e75bbdc, CI4749 attempt 1: 11/11 successful. C owns final-request authorization and bounded HTTP replay; D–G own provider acquisition/signing. Parent #132 remains open.

## PROVIDER-003-C / I340 / #1063

[Owner](active/PROVIDER-003-C-final-request-authorization.md) / [I340](../iterations/I340-provider003c-final-request-authorization.md) / [#1063](https://github.com/wjhuang88/talos/issues/1063) **Complete / Closed**. Final request authorization and bounded replay shipped in #1089. Completion Commit: 7f7e123afe7287866a775318cbda1f04de6e7c68. Parent #132 remains open for D–G.

[SESSION-011-A](active/SESSION-011-A-context-snapshot.md) owns I353-A context implementation under #612. Parent SESSION-011 coordinates architectural acceptance.

## STORE-002 / I354 completion

A–F complete for #670. Implementation #1205 (`e3e2b32b9`) and tests #1206 (`dd7177125`) reached main.

[I358 standalone desktop helper](active/COMPUTER-001-D-standalone-helper.md) — COMPUTER-001-D / #1192, complete via #1219 (mock helper).
[I359 Linux desktop backend](active/COMPUTER-001-F-linux-backend.md) — COMPUTER-001-F / #1192. Complete. Linux AT-SPI inventory and focus-race checks in #1239 and #1263.

[I360 Windows and macOS desktop backend](active/COMPUTER-001-E-cua-backend.md) — COMPUTER-001-E / #1192. Complete. Standalone Windows and macOS results in #1264 and #1266. The standalone helper exited during real Windows logoff in #1267.

[I361 operator-selected native Git trust study](../iterations/I361-operator-selected-native-git.md) — HOST-TRUST-002 / #1241, activation via #1245. Complete / Closed upon owner-first closeout publication; #1248 merged; Completion Commit `0feec6746e0bd9d252e550bf1b0fe653958d3102`; CI #5537; maintainer accepted documentary research only, A retained, B production NOT APPROVED; #919 Open.

[I362 Explicit computer executor composition](active/COMPUTER-001-G-product-composition.md) — COMPUTER-001-G / #1192. Complete. Explicit entry points in #1260 and installed Linux interaction in #1483.

## Vertex ADC integration (I424)

[PROVIDER-003-F](active/PROVIDER-003-F-vertex-adc.md) / [I424](../iterations/I424-vertex-adc.md) / [#1539](https://github.com/wjhuang88/talos/issues/1539) — Complete / Closed. #1541 merged at `ee5a8194` after CI #6536. File ADC uses shared leases and final admission. Metadata remains opt-in. Parent #132 stays open.

## Bedrock credential integration (I447)

[PROVIDER-003-E](active/PROVIDER-003-E-bedrock-credentials.md) / [I447](../iterations/I447-bedrock-credentials.md) / [#1638](https://github.com/wjhuang88/talos/issues/1638) — In Progress / Claimed and Active only on merge of #1639. Bedrock credential resolution and final SigV4 admission. Parent #132 stays open.
