# I403 Run host acceptance from two signed language releases

Status: Active

[PLUGIN-002-AC](../backlog/active/PLUGIN-002-AC-released-language-check.md), this claim and [ADR-151](../decisions/151-released-language-check.md) take effect only on merge of #1441. This infrastructure iteration delivers an offline maintainer command. It makes no change to the installed product.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-AC check the two published language previews against host consumers without the source producer |
| Claimed At | 2026-12-21 |
| Source Issue | #1189 |
| Governance Claim PR | #1441 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer authorized merging validated PRs. Record independent technical, security and API review separately from that decision in [#1441](https://github.com/wjhuang88/talos/pull/1441) and the implementation PR. |
| Implementation PR | Not started |
| Last Updated | 2026-12-21 |
| Handoff / Release Condition | Reproduce the checks from the ten reviewed public files without plugin sources. Retain the producer and its CI until replacement and a real rollback pass. |

## Inventory and scope

At [7d0d89e8](https://github.com/wjhuang88/talos/commit/7d0d89e83c765afe62403779b4faf64fb7d596bc) the 394 numbered iteration documents retain I164 paused, I249 planned and deferred and I277, I302 and I318 in Review for visual, Windows and keyboard evidence. I324 remains active with its Git decision blocked. Retain I334 (#1381) with SDK, I340 (#1089) and I402 (#1440) with Provider, I359, I360 and I362 with Computer, and I363 with Git. No separate Blocked header. I401 is complete. No overlapping effective claim or open PR covers testing published TBND files in the host without the guest workspace.

Use the [roadmap](../roadmap/IMPLEMENTATION-ROADMAP.md) and [story requirements](../backlog/active/PLUGIN-002-AC-released-language-check.md#required-reads). Work mode is Standard. No deferred validation tracker. Start a separate implementation worktree at the effective merge or later. Retain the two [release records](https://github.com/wjhuang88/talos-plugins/blob/ef1a2b454adc4f75ae1180ba837c9941e0781192/docs/releases/language-0.3.0.md) and [prior operator evidence](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7901711691). The two existing public announcements and grant decisions must be rechecked before live use. Use disposable test stores only. No signing, public writes beyond reviewed PRs and issue records, or changes to repository settings.

## Verification

1. Cover exact pairing, missing and changed bytes, foreign or duplicate inputs, unsafe file types, deadline and cleanup with focused tests. Run the opt-in Rust check and the six host assertions against both published modules. Verify it cannot silently skip tests or execute one member before admission of the other.
2. Repeat on an isolated Linux export without `plugins/`, using a clean temporary home, a trusted clock, cached dependencies, read-only downloads and no network. Check valid installs, actual guest results, revocation, control failures and unchanged inputs. Compare the release and host receipts. Do not substitute a synthetic rollback for a real predecessor.
3. Run locked tests and strict Clippy, [Windows checks](../sop/LOCAL-DEV.md) where applicable, both governance validators, workspace preflight and native CI with the five Kit builds. Require independent technical, security and API review and final merge checks. Update the owner and iteration, derived indexes, guides and #1189. On failure stop the affected check, preserve sanitized evidence and keep the current producer and tests. Resume from the last verified files and the reviewed host revision.
