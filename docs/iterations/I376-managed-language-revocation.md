# I376 Remember local language revocation

Status: Active upon merge of #1333

[PLUGIN-002-M](../backlog/active/PLUGIN-002-M-managed-language-revocation.md) under #1189 and [ADR-127](../decisions/127-managed-language-revocation.md) take effect only with the reviewed assignment on main. An operator must be able to revoke one managed language between calls and later clear the exclusion without reviving previously approved work.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-M retain per-language revocation across local policy changes and session admission |
| Claimed At | 2026-12-15 |
| Source Issue | #1189 |
| Governance Claim PR | #1333 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1333](https://github.com/wjhuang88/talos/pull/1333) requires independent security and API review, applicable CI and a separate maintainer decision for this exact governance change. Implementation requires its own decision. |
| Implementation PR | Not started |
| Last Updated | 2026-12-15 |
| Handoff / Release Condition | Verify cross-process revocation, rejection of old approvals, independent language use and explicit readmission. |

## Selection and dependencies

Inventory on `505e3f824cf66c5fe766f1235f7dffec95c63720` on 2026-12-15 found I164 paused, I249 Planned and deferred, I277, I302 and I318 in Review pending visual, Windows or physical evidence. Keep I324 blocked on its production decision. No separate Blocked header was present. Retain I334 for CLI and SDK parity and I340 for provider authorization under #1089. Leave I359, I360 and I362 with Computer, I363 with Git and I364 with hosted MCP under #1330. No new owner for their cases.

[I373](I373-bundle-policy.md), [I374](I374-managed-language-session.md) and [I375](I375-managed-bundle-uninstall.md) supply the policy, session checks and removal path. The [reproduction](../backlog/active/PLUGIN-002-M-managed-language-revocation.md#baseline-and-ownership) can run with local candidates. Retain B in Review for the published Kit and H and I at intake for production policy. Open PRs #1324, #1327 and #1328 concern Kit and language validation. #1331 concerns the BrowserHost example. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) and [#50](https://github.com/wjhuang88/talos-plugins/issues/50) own producer and author work. None claims local revocation.

## Delivery and verification

1. Confirm the merged claim and read the [owner and required context](../backlog/active/PLUGIN-002-M-managed-language-revocation.md#required-reads). Keep an earlier executable for compatibility. Add failing tests for the two timings, queued calls, cloned contexts and approval reuse before implementing the policy change.
2. Extend the checked policy reader, approved editor, uninstall plan and guarded language binding in `talos-plugin`. Exercise `talos bundle policy`, `bundle session`, `--use-language` and `bundle uninstall` in private stores. Test [every acceptance row](../backlog/active/PLUGIN-002-M-managed-language-revocation.md#acceptance) from both the library and the applicable clients. Check the independent language, new approval, actual dispatch and absence of file changes after denial.
3. Update [README](../../README.md), [Chinese README](../../README.zh-CN.md), [local management](../reference/LOCAL-BUNDLES.md), [language selection](../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md), [architecture](../reference/ARCHITECTURE.md), both owners and derived indexes. Document old-reader refusal, manual maintenance, the limits of local revocation and [recovery](../decisions/127-managed-language-revocation.md#compatibility-and-recovery).

Use the pinned toolchain, locked plugin, CLI and TUI tests, reduced features, strict Clippy, formatting, [MSVC test checks](../sop/LOCAL-DEV.md), both governance validators and `./scripts/release_preflight.sh`. Require independent security and API review, applicable native CI, five platform Kit checks and file verification, plus a separate maintainer decision for the implementation. Record both repository inputs, actual hashes, validation and recovery evidence before closure. No changes to the production root, release, startup selection, routing or permission rules.
