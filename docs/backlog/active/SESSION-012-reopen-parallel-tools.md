# SESSION-012 重开会话时恢复并行工具调用和结果

Status: Complete

Completion Commit: 2b3e37245361d02818120a70f8d81fbd94fe1cd3

Source: [#1463](https://github.com/wjhuang88/talos/issues/1463)

Type: Technical Story

Parent Epic: None

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SESSION-012 restore parallel calls and their recorded results when reopening a session |
| Claimed At | 2026-12-22 |
| Source Issue | #1463 |
| Governance Claim PR | #1464 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer authorized verified merges under #1464. No second maintainer was available. See the [technical review and maintainer decision](https://github.com/wjhuang88/talos/pull/1468#issuecomment-7950900559), [CI](https://github.com/wjhuang88/talos/actions/runs/51057693756) and [Test Kit](https://github.com/wjhuang88/talos/actions/runs/51057693648) for #1468. |
| Implementation PR | #1468 |
| Last Updated | 2026-12-22 |
| Handoff / Release Condition | Merged #1468 and verified both readers, result filtering and CLI resume on the merged commit. No release included. |

## 用户影响与范围

续聊时，模型需要知道哪些工具已经执行完毕。在 Linux 上用 Rust 1.99.0 运行 Issue 原例，`0.12.0-preview.2`、`0.12.0-preview.3` 和主线 `414fdebd` 都能从原始记录读到 a、b 两份结果。参数长度为 1、160 时两组都能恢复，交换长度后整读与分页都只剩 a。

[I408](../../iterations/I408-reopen-parallel-tools.md) 限于 `talos-core` 的历史工具块解析和 `talos-session` 的恢复验证。读取每个完整 JSON 值后再判断围栏和剩余文本。保留已有的缺省 ID 规则、可见文本清理和结果配对约束。沿用现有依赖、存储格式与公开接口。排除写入迁移、模型流协议、工具执行、权限和发版。

## 验收条件

| 给定 | 当 | 预期结果 |
|---|---|---|
| 同一条助手消息包含先长后短、先短后长或至少三个调用 | 关闭再打开会话，分别整读和分页 | 逐项对照写入的消息。每个合法 ID、名称、输入和配对结果各出现一次，顺序、正文和错误标记与记录一致。 |
| 输入含中文、转义字符和 Markdown 围栏 | 解析保存的调用及助手正文 | 参数完整，内部围栏不产生新调用，正文不泄露参数。 |
| 调用与结果跨页，另有孤立或重复结果 | 读完所有页 | 跨页配对成功，孤立和重复结果仍被过滤。 |
| 旧版已写入完整记录 | 用修复版重开并续聊 | 原记录可直接读取，模型收到已完成的调用和结果，无需重放工具。 |

## Required Reads

- [工具块解析](../../../crates/talos-core/src/message.rs)、[历史消息配对与编码](../../../crates/talos-session/src/jsonl.rs)和[持久会话](../../../crates/talos-session/src/durable.rs)。
- [ADR-037](../../decisions/037-compact-text-session-log-format.md) 要求兼容旧会话。[ADR-042](../../decisions/042-embedded-durable-runtime-session-boundary.md) 规定持久会话边界。[ADR-058](../../decisions/058-partial-turn-durable-finalization.md) 规定中断时可保存的内容。恢复仅使用实际保存的数据。

按 [I408 验证计划](../../iterations/I408-reopen-parallel-tools.md#acceptance-and-validation)执行，同步 [SDK 说明](../../reference/RUNTIME-SDK-CONTRACT.md)。实际证据和未通过项先记入本文件与 I408，再更新索引、Board 和 Issue。

## 实现与验证（2026-12-22）

认领 [#1464](https://github.com/wjhuang88/talos/pull/1464) 合入 `c3997276` 后，[解析器](../../../crates/talos-core/src/message.rs) 改用 JSON 解析器返回的位置定位结束围栏，直接处理其余文本。原先使用前一个块的长度与剩余文本长度比较，导致后续调用的 ID 缺失，已有配对逻辑随之过滤了对应结果。写入格式、脱敏行为与配对规则保持不变。

[持久会话回归](../../../crates/talos-session/tests/reopen_parallel_tools.rs) 覆盖两种长度顺序、损坏的正文示例和三次跨页调用。两版旧文件各有 6 条可恢复消息，原来都只读出 4 条。修复后整读和分页逐项匹配全部 6 条，文件摘要不变。重建的 CLI 续聊时，模拟服务各收到一次请求，包含全部三组调用和结果。见 [I408 验证记录](../../iterations/I408-reopen-parallel-tools.md#local-verification)。

[#1468](https://github.com/wjhuang88/talos/pull/1468) 已合入主线 [`2b3e3724`](https://github.com/wjhuang88/talos/commit/2b3e37245361d02818120a70f8d81fbd94fe1cd3)。[合并后验收](../../iterations/I408-reopen-parallel-tools.md#acceptance-on-2026-12-22)确认两种参数顺序都能还原 a、b 及各自的结果。旧会话无需转换或重新执行工具。已发布的两个预览版仍含旧读取器，本次未发版。
