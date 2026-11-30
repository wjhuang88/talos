# Iteration I341: Narrow terminal Markdown table layout

> Document status: Complete / Closed
> MVP deliverable: readable streamed tables in the Talos CLI across terminal resize.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | TUI-055 / #280 width-aware Markdown table projection and terminal resize acceptance |
| Claimed At | 2026-11-30 |
| Source Issue | #280 |
| Governance Claim PR | #1072 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested ownership and repair. Maintainer approved #1072 and #1073. |
| Implementation PR | #1073 |
| Last Updated | 2026-11-30 |
| Handoff / Release Condition | Released in v0.11.0 following #1073 merge. |

## Selection inventory and disposition

Retain I324 Git, I334 host composition, I339 hosted MCP and I340 authorization. Retain I302, I318 and I277 review gates, I249 planned dependency work, I164 paused and I329 T3b blocked. I318 covers physical key/IME behavior. The #280 claim targets table layout only. Open PRs #1047, #1059, #1061, #1062 and #1068 have separate scopes.

## Deliverable and acceptance

Render the reported Git command table with styled cells, CJK, emoji, combining marks, empty cells and long tokens. Each continuation stays within its column. Use labelled fields when a grid cannot fit. Exercise streamed and restored history, wide–narrow–wide resize, selection and scroll anchors. Validate via locked TUI tests, a real terminal running the CLI and workspace preflight. Update README.md and README.zh-CN.md with the narrow layout behavior.

## Completion evidence

Completion Commit: 09a5d0437e55976d2b3d571273db85aa52f5f5e4

PR #1073 passed all 12 CI checks and merged at 54be0bb28. The 725 TUI tests passed. A 56-column CLI terminal check verified that Chinese continuation text stayed in its column, with distinct header and record rules and open sides. Both README translations describe the layout.
