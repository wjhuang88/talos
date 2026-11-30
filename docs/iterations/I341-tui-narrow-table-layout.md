# Iteration I341: Narrow terminal Markdown table layout

> Document status: Active (effective on #1072 merge)
> MVP deliverable: readable streamed tables in the Talos CLI across terminal resize.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | TUI-055 / #280 width-aware Markdown table projection and terminal resize acceptance |
| Claimed At | 2026-11-30 |
| Source Issue | #280 |
| Governance Claim PR | #1072 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested ownership and repair. Governance merge decision pending exact-head validation. |
| Implementation PR | Not started |
| Last Updated | 2026-11-30 |
| Handoff / Release Condition | Effective on #1072 merge. Close after implementation, regression tests and terminal acceptance. |

## Selection inventory and disposition

Retain I324 Git, I334 host composition, I339 hosted MCP and I340 authorization. Retain I302, I318 and I277 review gates, I249 planned dependency work, I164 paused and I329 T3b blocked. I318 covers physical key/IME behavior. The #280 claim targets table layout only. Open PRs #1047, #1059, #1061, #1062 and #1068 have separate scopes.

## Deliverable and acceptance

Render the reported Git command table with styled cells, CJK, emoji, combining marks, empty cells and long tokens. Each continuation stays within its column. Use labelled fields when a grid cannot fit. Exercise streamed and restored history, wide–narrow–wide resize, selection and scroll anchors. Validate via locked TUI tests, a real terminal running the CLI and workspace preflight. Update README.md and README.zh-CN.md with the narrow layout behavior.
