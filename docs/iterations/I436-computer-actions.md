# I436 Computer task actions in chat

> Document status: Active
> Published plan date: 2026-12-29
> Planned objective: Act on current controls and window observations in an approved application.
> MVP deliverable: Use ordinary TUI chat and an external Rust application to choose To-do, scroll to Sample B, open its details and verify its status.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I436 COMPUTER-008 A through D, Windows task actions and observation in ordinary TUI and SDK chat |
| Claimed At | 2026-12-29 |
| Source Issue | #1583 |
| Governance Claim PR | #1590 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | On 2026-12-29 the sole maintainer authorized parallel work on #1583 and delegated merges only after independent Agent technical, security, permission and API reviews, CI and separate merge decisions. |
| Implementation PR | Not started |
| Last Updated | 2026-12-29 |
| Handoff / Release Condition | Keep open through the installed Windows checks and verified merge. Plugin work remains with talos-plugins#210. |

## Selection and dependencies

Select [COMPUTER-008-A through D](../backlog/active/COMPUTER-008-task-observation.md#child-stories-for-i436)
under [#1583](https://github.com/wjhuang88/talos/issues/1583). Preserve
I427 and I430. [ADR-169](../decisions/169-computer-actions.md) requires
independent permission, security, API and technical review before
activation. Both the claim and activation become effective only on main
after that review. The host can use a strict protocol fixture during
development. Installed acceptance requires matching producer evidence
from [plugin #210](https://github.com/wjhuang88/talos-plugins/issues/210).

At `91ca8cba4`, checked 427 numbered iterations and the historical
index. Keep I164 and I404 paused. Defer Planned I249. Retain I277,
I302 and I318 in Review. Preserve active I324 with its blocked decision,
I363, I424, I433, I434 and I435 under their owners. No other Blocked header.
No overlap with #1445, #1541, #1586, #1588 or the native work claimed
in [plugin #211](https://github.com/wjhuang88/talos-plugins/pull/211).
The maintainer authorized parallel execution, independent Agent reviews
and separate delegated merge decisions on 2026-12-29.

## Execution contract

Work mode: Standard. Deferred validation tracker: None.

Use an isolated worktree, pinned Rust 1.99.0, a local test model and an
isolated Windows x64 test app. Limit commits, pushes, CI, reviews and
merges to this host work. Synchronize both Issues. No release, deployment,
paid service, destructive operation, plugin edits or new native dependency.
Use local resources within the session budget. Retry transient failures
with unchanged inputs. Stop the affected route if identity, consent or
cleanup cannot be verified. Keep failed gates in this owner. Resume at
the first unverified step from the recorded branch and commit.

1. A introduces explicit selection and capability negotiation in
   talos-plugin and talos-tools, scoped semantic operations and private
   review in the shared task API and CLI. Check the legacy route,
   multi-control selection and status readback without capture.
2. B adds bounded image intake and separate grants. Check agent tool
   presentation, model support, expiry and one-use provider delivery
   with no image in saved history or diagnostics.
3. C adds observation-bound gestures and input with per-effect review.
   Prove invalidation and recovery before treating an action as
   successful. Exercise all [child acceptance cases](../backlog/active/COMPUTER-008-task-observation.md#child-stories-for-i436).
4. D runs both installed clients with the same verified helper. Check
   the app and a guard window independently, record counts, refusals
   and cleanup. Block native acceptance on missing or incompatible
   producer evidence. Keep the action path opt-in and retain manual
   recovery. No drag, chords, global input or cross-app navigation.
5. Update [English](../../README.md) and [Chinese](../../README.zh-CN.md)
   READMEs, [Computer](../reference/COMPUTER.md),
   [SDK](../reference/RUNTIME-SDK-CONTRACT.md) and
   [architecture](../reference/ARCHITECTURE.md). Run focused locked
   tests, native Windows checks, both governance validators and
   `./scripts/release_preflight.sh` including locked workspace check,
   Clippy and tests. Require independent technical, security, permission
   and API review, exact-head CI, current ownership and a separate
   decision before merge. Append phase evidence and resume instructions
   here. Update the Story first, then indexes, Board, matrix and Issue.
   Verify main before closing against a pre-existing implementation SHA.
