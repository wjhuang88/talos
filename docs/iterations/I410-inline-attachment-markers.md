# I410 Inline image drops in the terminal

Status: Review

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

## Local review

Claim [#1480](https://github.com/wjhuang88/talos/pull/1480) reached main at `b803fc26`. The implementation starts there. The CLI alone authorizes and validates files. The TUI tracks positions separately from literal text. A single submission binds ordered parts and all text continuations count toward the limits. Submitted and reopened transcripts omit image names. The two READMEs describe the terminal gesture and fallback.

Run `cargo test --locked -p talos-cli -p talos-tui -p talos-conversation -p talos-agent -p talos-session -p talos-core inline_images`. The 17 focused tests passed, including exact permissions, stale requests, an unconfirmed model, count and byte limits, durable queue recovery, history styling and both persisted formats. Strict workspace Clippy including tests and a locked MSVC xwin check of CLI and TUI tests passed on Rust 1.99.0.

With a temporary HOME and workspace, drive `talos --tui --no-init --no-context` through a Linux PTY using the loopback fixture from `scripts/accept_auto_locale_tui.py`. The baseline put the pasted path into the request. Drop three distinct PNGs into an existing line, type between them, then remove the middle label. The rebuilt CLI delivered `before`, the first PNG, `ZQ`, the third PNG and `tailafter` in order. Decoded bytes matched the source files. The live display and TLOG showed `before[Image #1]ZQ[Image #2]tailafter`. Delete both files and reopen. The same summary survived as plain text without reading the files.

Further PTY checks covered Chinese text, Delete, Ctrl+C, image-only submission, repeated and reordered files, multi-path paste, a literal label, an ordinary path typed key by key, prose, legacy `/attach`, denied and granted external access, missing and corrupt images, unsupported PDF, a fifth image and file replacement or removal before Enter. A changed file stopped the send. A second Enter sent only surviving content. Native file-manager behavior depends on terminal paste reporting. No paid model or graphical drag source was used.

The PTY fixture also sent PNG, JPEG, GIF and WebP in one request. Each media type and decoded file matched. Unknown capability produced no approval prompt or provider request. Redirecting the approved path during the prompt did not attach a file.

Local review reproduced two defects before submission. Replacing a busy route let the next text carry a previous image. The bridge now reserves the original sender before enqueue and separates a definite refusal from a missing receipt. The replacement received only the new text in the full-channel and three refusal tests. A same-generation replacement and a model change both returned the original text. Quoted paths containing dollar signs and backticks previously entered the prompt. Literal handling passed the PTY byte comparison and transcript checks.

Keep Review until full local preflight, applicable CI, independent technical, security and API review, maintainer authorization and the merged implementation are verified. The PR number is first known after submission and belongs in the closeout record.
