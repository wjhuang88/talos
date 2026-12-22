# SESSION-012 重开会话时恢复并行工具调用和结果

Status: In Progress

Source: [#1463](https://github.com/wjhuang88/talos/issues/1463)

Type: Technical Story

Parent Epic: None

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SESSION-012 restore parallel calls and their recorded results when reopening a session |
| Claimed At | 2026-12-22 |
| Source Issue | #1463 |
| Governance Claim PR | #1464 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer selected #1463 and authorized merges after technical review, CI, both governance checks and final verification. No second maintainer is available. |
| Implementation PR | Not started |
| Last Updated | 2026-12-22 |
| Handoff / Release Condition | Verify old sessions, both readers, result filtering and CLI resume before closing #1463. |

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
