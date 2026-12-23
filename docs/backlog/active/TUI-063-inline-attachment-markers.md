# TUI-063 Inline attachment markers in the composer and transcript

Status: Review

Type: Product Story

Parent Epic: None

Source: [GitHub Issue #1277](https://github.com/wjhuang88/talos/issues/1277)

Related: [MODEL-009 image input](MODEL-009-multimodal-image-input.md) owns multimodal delivery. TUI-063 tracks inline placement, atomic editing and transcript ordering for supported dropped attachments.

## 问题

将图片或其他附件拖入聊天输入框时，有时输入框没有任何可见变化，有时只插入本地文件路径。用户难以判断附件是否已添加，长路径也会打断正文阅读。

## 期望交互

拖入成功后，在当前光标位置立即插入一个颜色有别于正文的行内标记，用户可以紧接着输入文字。发送后，聊天记录中保留相同的标记和图文顺序。

示例

> `[Image #1]`The URL问题怎么又回归了

> 对比 `[Image #1]` 和 `[Image #2]`，结合 `[File #1]` 分析原因。

## 验收条件

- [ ] 拖入支持的附件后立即显示标记，不覆盖已有文字，不将本地路径作为正文插入。
- [ ] 同一条消息内的多个附件可通过类型和编号区分，标记与实际附件一一对应。
- [ ] 发送前可以整体删除单个标记，同时移除对应附件，其他附件和正文保持正确。
- [ ] 发送时实际提交关联附件，聊天记录按原顺序显示标记与正文。
- [ ] 无法读取或不支持的附件给出明确提示，避免静默失败或显示无效标记。

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | TUI-063 insert and edit dropped local images in the TUI and retain their order through submission and transcript display |
| Claimed At | 2026-12-23 |
| Source Issue | #1277 |
| Governance Claim PR | #1480 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer selected #1277 and authorized verified merges. No second account is available. Record independent technical, security and API review separately from the maintainer decision, check CI and verify the head again before merge. |
| Implementation PR | Not started |
| Last Updated | 2026-12-23 |
| Handoff / Release Condition | Verify the five Issue criteria with a real TUI, provider fixture and reopened history. Keep in Review until evidence and a merged implementation commit exist. |

## 实施范围

维护者于 2026-12-23 确认，正常聊天输入框收到一整次独立图片路径粘贴时按拖入处理。终端的括号粘贴事件只提供文本，无法判断来源。直接校验，无需再按 Tab。手打路径、混合正文、命令参数、凭据、向导和审批输入不触发此操作。保留模型能力、目录外授权和内容校验。

现有附件协议支持 PNG、JPEG、GIF、WebP。上面的 File 示例说明类型区分，不扩大模型或文件读取能力。对明确拖入的非图片文件给出提示。排除通用文件上传、原生剪贴板采集改造、桌面端、插件仓和发版。

## 本地验收

认领已于 [#1480](https://github.com/wjhuang88/talos/pull/1480) 合入。Linux 伪终端运行真实 TUI，以本地 OpenAI 兼容服务核对请求。先在旧版复现路径进入正文，再验证下列行为。完整记录见 [I410](../../iterations/I410-inline-attachment-markers.md#local-review)。

- 光标处立即出现校验提示，可以继续输入。成功后显示有颜色的编号。引用路径、转义空格、工作区相对路径和本机文件 URI 均已验证。
- 三张图片中删除第二张后，保留的两个编号对应第一和第三张的原始图片字节。相同图片重复插入仍可独立编辑。方向键、Backspace、Delete 和清空均按整体处理。
- 已核对图文交错、纯图、与 `/attach` 混用和重开会话。历史保留编号和顺序。手打相同编号不会读文件。
- 缺失、格式错误、超过上限、模型未确认支持以及用户拒绝授权均有提示。发送前原图被替换或删除时，停止提交并保留其余内容。
- 四种格式混合提交时逐个核对了媒体类型和字节。队列满时退回草稿，切换会话或明确拒收时保留正文并要求重新附图。新会话没有收到旧图片。

本次按终端括号粘贴事件验收。物理拖动取决于终端转发方式，仅发按键的终端可用 `/attach`。未使用真实付费提供商。等待候选检查、独立复审和合并证据。

## Required Reads

- [I410](../../iterations/I410-inline-attachment-markers.md) 记录依赖、验收与回退。认领和激活在 [#1480](https://github.com/wjhuang88/talos/pull/1480) 合入主线后同时生效。
- [ADR-154](../../decisions/154-inline-image-drops.md) 规定拖放识别、授权与输入事件兼容性。[MODEL-009](MODEL-009-multimodal-image-input.md) 的图片校验和模型能力检查仍是前提。
- [终端输入](../../../crates/talos-tui/src/app/input.rs)、[主机桥接](../../../crates/talos-cli/src/tui_bridge.rs)、[提交校验](../../../crates/talos-core/src/submission.rs)及[历史摘要](../../../crates/talos-session/src/jsonl.rs)。标记只用于显示。真实附件必须来自获准且校验通过的文件。
