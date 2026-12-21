# PROVIDER-009 OpenAI Chat Completions 流中工具调用的身份与续片

Status: Complete

Completion Commit: 4bb0c800e15eac5643222c4503324d734ee3b929

Source: [#1427](https://github.com/wjhuang88/talos/issues/1427)

Type: Technical Story

Parent Epic: None

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PROVIDER-009 preserve native Chat Completions tool identity and reject ambiguous continuations |
| Claimed At | 2026-12-21 |
| Source Issue | #1427 |
| Governance Claim PR | #1439 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer authorized [#1439](https://github.com/wjhuang88/talos/pull/1439) and [the implementation merge](https://github.com/wjhuang88/talos/pull/1440#issuecomment-7901848586) after checking [CI](https://github.com/wjhuang88/talos/actions/runs/50719216216/attempts/3), both governance validators, ownership and feedback. No second maintainer was available. |
| Implementation PR | #1440 |
| Last Updated | 2026-12-21 |
| Handoff / Release Condition | #1440 merged. Both stream endings passed CLI checks. Saved tool results survived conflicts and early EOF. |

## 用户影响与证据

使用 OpenAI 兼容 Chat Completions 的客户端需要在参数分片期间保留已知的工具调用 ID 和名称。错误中断后重跑整轮，可能重复已成功的写操作。下游 Windows x64 客户端在两天内记录了 12 次同类错误，其中一次发生在两个工具均成功返回之后。现场未保留原始 SSE 帧，无法判断这些事件中有多少由空占位引起。

[Issue 的 Linux 复现](https://github.com/wjhuang88/talos/issues/1427)使用 `talos-provider 0.12.0-preview.2` 和本地模拟端点。首帧在索引 0 给出 `call_a`、`read` 和参数前半段 `{"p":`。续片补上 `1}`，并把 `function.name` 或 `id` 设为 `""`。报告观察到 `conflicting tool call identity`，完整的 `ToolCall` 和 `TurnEnd` 均为零。省略空字段时两者各一次。

登记时核对了[预览版](https://github.com/wjhuang88/talos/blob/bd9248f79a5dab4fd004543553781aefd23b33de/crates/talos-provider/src/openai_sse.rs)与[主线](https://github.com/wjhuang88/talos/blob/b357fe7bc211a0ad3c2deae449ae71da3859b1d6/crates/talos-provider/src/openai_sse.rs#L471-L518)，文件内容一致。当前比较逻辑会把传入的空字符串与已保存的非空身份判为冲突。仅放宽比较仍可能在写回时清空原值。[缺失的工具索引](https://github.com/wjhuang88/talos/blob/b357fe7bc211a0ad3c2deae449ae71da3859b1d6/crates/talos-provider/src/openai_sse.rs#L174-L185)默认取 0，需另测并行归属。

## 范围与依赖

主仓 `talos-provider` 负责原生 Chat Completions 流的分片归属、身份比较与写回、参数拼接和终止事件。实施前先核对只有一个调用且缺失索引时的兼容行为，并用夹具明确何时能唯一归属。保留从未提供 ID 时的既有合成规则。核对 [#1089](https://github.com/wjhuang88/talos/pull/1089) 对同一文件的变动，[PROVIDER-003-C](PROVIDER-003-C-final-request-authorization.md) 继续负责请求授权和认证重试。

登记后由维护者选定 [I402](../../iterations/I402-chat-tool-identity.md)。认领与启动在 [#1439](https://github.com/wjhuang88/talos/pull/1439) 合入主线时同时生效。按[变更流程](../../sop/CHANGE-CONTROL.md)和[协作流程](../../sop/AGENT-COLLABORATION.md)执行。排除其他协议适配、工具执行权限和整轮重放。若确需协议恢复，先确认未执行边界和重试预算，保留已完成的结果，只允许对尚未执行的模型响应做有界恢复。

## 验收条件

| 给定 | 当 | 预期结果 |
|---|---|---|
| 同一索引已有 ID 和名称 | 续片分别使用空字符串、缺省、`null`，或重发相同非空身份 | 比较和写回都保留已知值，参数依次拼接。示例只发出一次 `read`，ID 为 `call_a`，参数为 `{"p":1}`，随后一次 `TurnEnd`，原因为 `ToolUse`。结束帧与 `[DONE]` 不重复下发。 |
| 两个索引的调用交错到达 | 身份和参数分开传输，部分字段重复或为空 | 每个调用只启动、完成一次，参数互不串用，不产生空名称的启动事件。 |
| 同一索引出现不同非空 ID 或工具名，或缺失索引导致多个调用归属不明 | 解析器收到该帧 | 拒绝下发有歧义的调用。脱敏诊断区分 ID 冲突、名称冲突和索引缺失，避免输出原始帧、参数或敏感值。 |
| 两个已批准的模拟工具已返回成功 | 后续模型响应发生冲突或中断 | 已完成的结果仍可追溯。执行计数保持每个工具一次，不自动重跑整轮。 |

## 验证与交付

用本地 `POST /chat/completions` 模拟端点和 `LanguageModel::stream` 重放 Issue 中的 SSE，记录完整事件顺序和计数。对照缺失、空值、并行交错和真实冲突，分开检查 `finish_reason=tool_calls` 与仅有 `[DONE]` 的路径。使用计数夹具检查后续失败，不执行真实工具。用固定工具链运行 `cargo test --locked -p talos-provider`、涉及的 Agent 测试、两项治理校验和 `./scripts/release_preflight.sh`，核对原生 Windows 检查。

实施时同步[协议说明](../../reference/PROVIDER-PROTOCOLS.md)和[响应终止说明](../../reference/PROVIDER-TERMINAL-OUTCOMES.md)。本文件记录实现提交、验证结果和残留问题，再同步积压清单、Board、Issue 矩阵和 #1427。

## 实现与本地验证（2026-12-21）

[#1439](https://github.com/wjhuang88/talos/pull/1439) 合入 `a4fe9760` 后，独立工作树中的[解析器](../../../crates/talos-provider/src/openai_sse.rs)按索引保留首个非空 ID 和名称，逐片追加参数。单调用缺失索引时沿用唯一已知索引，首次缺省按 0 处理。此后若出现第二个索引，或并行分片缺少索引，则终止该响应。每帧通过身份校验后才通知工具启动。沿用原有的合成 ID 和权限、重试策略。

- [公开流接口回归](../../../crates/talos-provider/tests/openai_chat_tool_calls.rs)重放 #1427，两个终止路径都只得到一次 `read`、`call_a`、`{"p":1}` 和一次 `ToolUse` 结束。交错调用按索引完成，真实冲突与索引歧义只返回固定错误，未下发待处理调用。
- 真实会话通过两次单次审批运行两个计数工具。后续响应遇到 ID 冲突或提前断流时，两个工具各执行一次，后续请求和持久化会话中的两个结果都与原 ID 配对。
- [I402 验证记录](../../iterations/I402-chat-tool-identity.md#implementation-and-local-validation)包含重建的 CLI、锁定依赖的测试和 Windows 交叉检查。

## 主线验收（2026-12-21）

[#1440](https://github.com/wjhuang88/talos/pull/1440) 已合入 `main`，提交 [`4bb0c800`](https://github.com/wjhuang88/talos/commit/4bb0c800e15eac5643222c4503324d734ee3b929) 与通过检查的 `fbc326e1` 文件树一致。四项验收条件均已满足。[Windows 与 macOS 的原生日志](../../iterations/I402-chat-tool-identity.md#acceptance-on-2026-12-21)均确认 6 项流与会话集成测试及 1 项属性测试通过。现场 12 次故障缺少原始帧，仍无法逐次归因。

## Required Reads

- [流解析与既有测试](../../../crates/talos-provider/src/openai_sse.rs)、[兼容流夹具](../../../crates/talos-provider/tests/i273_compat_frames.rs)和[响应终止说明](../../reference/PROVIDER-TERMINAL-OUTCOMES.md)。
- [ADR-021](../../decisions/021-tool-call-protocol-architecture.md) 约束原生与文本工具协议。[PROVIDER-004](PROVIDER-004-text-tool-call-id-collision.md) 保留文本调用 ID 防冲突行为。[ADR-062](../../decisions/062-typed-provider-retry-progress.md) 保留既有重试策略与可见进度。
