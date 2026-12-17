# TOOL-028 可续读的工具输出与截断提示

**Status**: Complete

Completion Commit: 93b45517d00a74b5879aadddaf763f2ab2a082dd

Source: [#1338](https://github.com/wjhuang88/talos/issues/1338)

Type: Product Story

Parent Epic: None

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | TOOL-028 bounded tool previews, revision-checked file pages and authorized diagnostic retrieval in one turn |
| Claimed At | 2026-12-16 |
| Source Issue | #1338 |
| Governance Claim PR | #1366 |
| Authorization Mode | Independent review |
| Authorization Evidence | [Independent review](https://github.com/wjhuang88/talos/pull/1366#issuecomment-7759875056) and [maintainer decision](https://github.com/wjhuang88/talos/pull/1366#issuecomment-7759906010) for #1366 at `ac3fbdd7`. [Implementation #1373](https://github.com/wjhuang88/talos/pull/1373) passed [independent review](https://github.com/wjhuang88/talos/pull/1373#issuecomment-7767162435) and [12 CI checks](https://github.com/wjhuang88/talos/actions/runs/49773565000). The [maintainer decision](https://github.com/wjhuang88/talos/pull/1373#issuecomment-7771922633) covers `64c66e09`. |
| Implementation PR | #1373 |
| Last Updated | 2026-12-16 |
| Handoff / Release Condition | Completed file continuation, command retrieval and native validation on main. |

## 用户目标与边界

用户让 Talos 阅读长文件或分析命令失败时，模型应知道自己实际看到了哪些内容、如何取得下一段、哪些内容已无法恢复。避免因预览不完整而重复执行有副作用的命令。[I383](../../iterations/I383-tool-output-continuation.md) 按[变更流程](../../sop/CHANGE-CONTROL.md)单独提议认领。认领、激活和 [ADR-132](../../decisions/132-tool-output-continuation.md) 在最终版本合入主线后同时生效。

主仓 `talos-tools` 负责有界采集和分页，`talos-agent` 负责传给模型的文本、工具调用与结果配对、请求准入。涉及留存时需核对 `talos-session` 的会话隔离及保留策略。CLI 和 TUI 验证显示、恢复及导出。保持插件仓、[调用次数 #1336](AGENT-004-turn-tool-count.md)、[Shell 语义过滤 #143](TOOL-025-rtk-derived-semantic-output-filters.md)、[上下文压缩研究](MEM-007-active-context-compression.md)和 [#1189](PLUGIN-002-official-bundle-delivery.md) 的边界。Unix 命令还涉及 `talos-sandbox` 的管道采集。命令输出只在当前轮次按配额保留，维持既有权限、历史压缩和会话格式。

## 可复现的现状

2026-12-15 用 [25dc0907](https://github.com/wjhuang88/talos/commit/25dc0907705b7d95a06dc37c98e1063d97386c21) 的 Linux x86_64 CLI、隔离 HOME 和回环模型运行 `talos --no-context --print probe`。模型依次请求 `read`，检查下一次请求中的工具结果。当前主线 [e3b612b0](https://github.com/wjhuang88/talos/commit/e3b612b094c8d0699b1175fced6f77965fef9a68) 仍有相同的预览逻辑。

- 分别生成 2,500 行 UTF-8 文本，行首为 `ROW0000 ` 至 `ROW2499 `，接四次 `example` 或四次“示例文本”，每行以 LF 结束。省略范围或传 `offset=0, limit=2000`，英文结果停在 `ROW0092` 中间，中文停在 `ROW0063` 中间。两者都只剩总字节提示，续读位置丢失。
- 用 `limit=30` 依次读取偏移 0 和 30，两个样本分别给出 30、60 的下一偏移。单行由 5,000 个 ASCII 字母 A、`FINAL_MARKER` 和 LF 组成，即使 `limit=1` 也看不到末尾标记。
- 普通成功结果按 UTF-8 边界保留至多 4,000 **字节**再追加提示。工具端按行计算的下一偏移可能在提示之前就被截掉。历史压缩另有 4,000 **字符**的策略。错误结果、内建 `history_search`、受保护调用和可选 Shell 压缩有单独路径，不能假定所有返回都走同一分支。

## 实施与验收

- [x] **区分采集与预览。** 盘点普通与流式执行、成功与失败、模型与界面投影、历史压缩。给出可测量的预览预算和最小提示空间。单次请求接近上下文上限时缩短预览或明确拒绝，保持调用和结果配对。避免已经分页的结果再次丢失续读提示。
- [x] **先验证文件续读。** 给定上述中英文样本，模型仅根据返回的续读信息逐页读到末行，内容无遗漏、无重复、无损坏的 UTF-8。短页偏移从实际返回处推进。超长单行能取到末尾标记。验证边界前后各一字节、空文件、CRLF、末行无换行、跨页内容改变和旧参数。不得将局部行伪装成完整编辑锚点。
- [x] **保留命令诊断。** 对 `bash`、`powershell`、`exec` 的长 stdout 和 stderr 分别放置首尾标记和末尾错误。检查首尾、退出状态、超时及省略说明。已保留内容可按权限取回，采集时已丢弃、无法保存、过期或无权读取均应如实说明。不得为补取结果自动重跑命令。
- [x] **覆盖其他受限结果。** 对搜索、HTTP 和文档读取检查工具自身的上限及提示。能续读时给出有效范围，不能续读时说明限制和可行的缩小范围方式。保留搜索工作量、下载、进程管道、后台缓存、超时、并发、权限和上下文上限。
- [x] **验证隔离与兼容。** 用隔离会话检查越权、撤销、清理、磁盘错误、重启和导出。若引入留存，先确定配额、寿命、授权、清理和恢复方式。严禁将私有路径、敏感输出或内部标识从显示面带入模型。保留原有权限检查、脱敏与重复调用保护。
- [x] **交付证据。** 用固定工具链运行 `cargo test --locked -p talos-agent -p talos-tools`、变更所涉及的会话与客户端测试、两项治理校验及 `./scripts/release_preflight.sh`。在回环模型中检查真实下一次请求，记录实际字节、续读跨度、峰值内存和上下文开销。对平台相关命令做原生验收。更新 [README](../../../README.md) 和[中文说明](../../../README.zh-CN.md)。本文件记录实现提交、独立复审与未完成项，随后同步索引、Board 和 Issue。

## 2026-12-16 复现与约束

在 `093d2a077` 的运行时代码上用隔离工作区和本地 OpenAI Chat 回环端点检查下一次请求中的实际工具结果。指定 2,000 行时，英文和中文预览均为 4,035 字节，末行分别停在 `ROW0092`、`ROW0063` 中间，均无下一偏移。单行结果为 4,034 字节，缺少 `FINAL_MARKER`。两种文本各读两页 30 行，下一偏移均为 30 和 60。默认范围同样在行中截断。对应的 Linux CLI 在 #1336 对照中正常完成了 65 次不同调用。

在工作树外的临时实验中，回环模型仅按实际返回的参数翻页。英文 30 页、中文 43 页均逐行匹配 2,500 行，每页最大 3,972 和 3,989 字节。单行分两段完整取得末尾。三个样本的最大请求体分别为 190,459、247,181 和 67,264 字节，子进程峰值 RSS 的最大值为 166,076 KiB。命令对照在每路 5,500 字节时保留了首尾和退出码 17，超过 `exec` 的 32 KiB 或 `bash` 的 1 MiB 采集限制时，两路均失去末尾。此处仅记录可行性和基线，不计入交付验收。

按 [ADR-132](../../decisions/132-tool-output-continuation.md) 验证受限分页和取回。命令采集、权限和原生进程路径须经独立安全复审。任务归本文件，验证结果和待验收项记入 [I383](../../iterations/I383-tool-output-continuation.md)。

## 2026-12-16 候选实现

#1366 在 `ac3fbdd7` 生效。维护者授权与 I384 同时推进，两项实施从 `5819eb0d` 开始。文件按完整行或 UTF-8 片段续读。命令采集和预览各自报告损失，当前轮读取留存文本时重新检查读取工具与原命令的权限。先前的调用次数保护、后台进程读取和整次请求准入继续独立生效。

[验证结果](../../iterations/I383-tool-output-continuation.md#candidate-evidence)记录实际模型请求及复审整改。两种会话写入方式均通过重开和导出检查。已在组合工作树中核对 #1368 共用的 Windows 前台适配器和原生清单。保留 Review，待正式候选的 Windows 原生验收、独立复审、完整检查及主线交付证据。

## 2026-12-16 主线核验

[实现提交](https://github.com/wjhuang88/talos/commit/93b45517d00a74b5879aadddaf763f2ab2a082dd) 的两个父提交为 `59027528` 和 `64c66e09`，合并树与预演一致。检查了 [Windows 原生结果](https://github.com/wjhuang88/talos/actions/runs/49773565000/job/153339839411)，PowerShell 和 exec 均保留两路首尾诊断、丢失字节数和退出码 17。超时、控制台宿主、两项治理检查及完整工作区预检均通过。文件改名、路径变为目录、无效 UTF-8 和内容变更均返回错误，未续传旧数据。

两种会话写入方式只保留预览。命令留存使用当前轮次的内存，受 8 项和 4 MiB 两道限制。采集时已丢失的内容无法取回。完整证据见 [I383](../../iterations/I383-tool-output-continuation.md#mainline-verification)。Windows 桌面焦点查验继续由 #1363 跟踪。

## Required Reads

- [默认配置](../../../crates/talos-agent/src/configuration.rs)、[串行与批量结果](../../../crates/talos-agent/src/lib.rs)、[工具观察](../../../crates/talos-agent/src/tool_execution.rs)、[预览截断](../../../crates/talos-agent/src/tool_output.rs)、[历史压缩](../../../crates/talos-agent/src/compaction/constants.rs)和[文件读取](../../../crates/talos-tools/src/file_tools/read_tool.rs)。
- [ADR-037](../../decisions/037-compact-text-session-log-format.md) 区分工具投影与会话归档。[编辑快照](TOOL-022-model-private-snapshot-anchored-edits.md)和[后台输出](TOOL-024-C-model-readable-process-job-control.md)保留各自的授权边界。按[协作流程](../../sop/AGENT-COLLABORATION.md)及[测试规范](../../sop/TESTING.md)验证。
- [Pi 预览参数](https://github.com/badlogic/pi-mono/blob/5b64100ad9036e633a1f74c9e843482ce9007723/packages/coding-agent/src/core/tools/truncate.ts#L11)及[文件分页](https://github.com/badlogic/pi-mono/blob/5b64100ad9036e633a1f74c9e843482ce9007723/packages/coding-agent/src/core/tools/read.ts#L242)和 [OpenCode](https://github.com/anomalyco/opencode/blob/43985927da5b3dd39fc1a18f4bd1b87e2938f99e/packages/core/src/tool-output.ts#L83) 采用行数及字节双重限制，默认 2,000 行或 50 KiB。OpenCode 提示全文位置或保存失败。[Codex](https://github.com/openai/codex/blob/6b5312b8cd19a173a6f71934ff5086ce015c3f94/codex-rs/core/src/unified_exec/output.rs#L25) 分开处理首尾采集和返回预算。这些数值与落盘方式仅供对照，Talos 的默认预算、续读协议与留存方案待实测决定。
