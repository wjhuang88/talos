# TUI-063 Inline attachment markers in the composer and transcript

Status: Ready / Unclaimed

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
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Inline dropped attachment markers in the TUI composer and transcript |
| Claimed At | Not applicable |
| Source Issue | #1277 |
| Governance Claim PR | Pending |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-23 |
| Handoff / Release Condition | Select an implementation slice through normal iteration intake. |

## 实施范围

维护者于 2026-12-23 确认，正常聊天输入框收到一整次独立图片路径粘贴时按拖入处理。终端的括号粘贴事件只提供文本，无法判断来源。直接校验，无需再按 Tab。手打路径、混合正文、命令参数、凭据、向导和审批输入不触发此操作。保留模型能力、目录外授权和内容校验。

现有附件协议支持 PNG、JPEG、GIF、WebP。上面的 File 示例说明类型区分，不扩大模型或文件读取能力。对明确拖入的非图片文件给出提示。排除通用文件上传、原生剪贴板采集改造、桌面端、插件仓和发版。
