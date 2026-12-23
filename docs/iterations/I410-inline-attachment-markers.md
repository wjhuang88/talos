# I410 Inline image drops in the terminal

Status: Active

[TUI-063](../backlog/active/TUI-063-inline-attachment-markers.md) / [#1277](https://github.com/wjhuang88/talos/issues/1277) is a standalone product story. Claim and activation take effect together when [#1480](https://github.com/wjhuang88/talos/pull/1480) merges to main.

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

## Inventory and selection

Of 401 numbered iterations at `338c6915`, leave I164 and I404 paused, I249 Planned and deferred, and I277, I302, I318 and I405 in Review. I324 keeps its blocked Git decision. Retain I340 for provider authorization, I359, I360 and I362 for Computer and I363 for Git. No other Blocked header. Open PRs #1089, #1445, #1473 and #1476 do not claim this scope. I318 keeps physical key-repeat review. The separate clipboard owner retains native acquisition. The maintainer selected #1277 independently.

[MODEL-009](../backlog/active/MODEL-009-multimodal-image-input.md) provides the typed image parts, capability gate and exact-path checks. At selection the TUI pastes every path as text. The CLI enqueues attachments after the text, projects only the submitted text on start and the session writer formats image filenames. [ADR-154](../decisions/154-inline-image-drops.md) binds the updated behavior.

## Acceptance and validation

1. Given an ordinary composer with text on both sides of its cursor, drop a supported path or paste it alone. Show a distinct inline `[Image #1]` after validation. Continue typing at that position, including during a pending read. Never insert the path into the prompt.
2. Insert distinct or repeated images at different positions, navigate and delete with Backspace and Delete. Keep each surviving image bound to its content and renumber by visible order. Test Unicode, narrow rendering, cancellation, a literal marker, ordinary pastes and credential, command and approval isolation.
3. Submit mixed and image-only drafts. Verify ordered provider parts, aggregate budgets, queue custody and identical inline summaries in live and reopened history. Never infer an attachment from saved text. Keep legacy text, command, clipboard and print routes usable.
4. Under unsupported capabilities, bad or missing files, excessive limits and denied or stale permissions, report the failure visibly. Do not acquire a rejected image or let a late reply attach to another draft.
5. Run focused locked tests for TUI, CLI, Conversation, Core, Agent and Session, both governance validators, `./scripts/release_preflight.sh`, native CI and independent review. Drive a rebuilt `talos --tui` through a disposable PTY and inspect a loopback provider request and saved transcript. No paid provider or real profile is required.

Update both READMEs and the owners, then the iteration index, backlog, Board, Issue matrix and #1277. Leave generic files, Desktop, plugin delivery and releases outside this slice. Record any missing acceptance here. Withhold or revert the change if identity, permission checks or custody regress. Drain pending mixed drafts before a downgrade.
