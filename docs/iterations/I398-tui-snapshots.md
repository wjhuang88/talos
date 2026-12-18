# I398 Use a reviewed GitHub snapshot in the TUI

Status: Active on merge of #1424

[PLUGIN-002-Y](../backlog/active/PLUGIN-002-Y-tui-snapshots.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) covers [ADR-147](../decisions/147-tui-snapshots.md). Claim, activation and decision take effect together on merge.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-Y use the reviewed GitHub index tag independently of the approved package version in the TUI |
| Claimed At | 2026-12-19 |
| Source Issue | #1189 |
| Governance Claim PR | #1424 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1424](https://github.com/wjhuang88/talos/pull/1424) proposes the claim and activation together. Require independent technical, security and API review, both validators, applicable CI and a separate maintainer decision before merge. |
| Implementation PR | Not started |
| Last Updated | 2026-12-19 |
| Handoff / Release Condition | Check both languages with renewed metadata and preserve explicit consent, exact package identity and offline defaults. Leave production trust with #1189. |

## Inventory and dependencies

At `55c8626e` the inventory covered 389 numbered iterations. Keep I164 paused and defer Planned I249. Keep I277, I302 and I318 in Review pending visual, Windows and keyboard evidence. I324 stays active with its Git decision blocked. No other Blocked header was present. Retain the SDK and provider assignments I334 (#1381) and I340 (#1089), Computer platform and composition work in I359, I360 and I362, and Git approval in I363. I397 closed in #1423. No existing assignment covers TUI use of a renewed GitHub index.

Follow the [roadmap](../roadmap/IMPLEMENTATION-ROADMAP.md) and [required reads](../backlog/active/PLUGIN-002-Y-tui-snapshots.md#required-reads). Build on I385, I389 and I396. Verify #1424 and both target-branch owners before creating an implementation branch.

## Delivery and verification

1. Reproduce the mismatch in a focused test. Validate the reviewed GitHub location independently for review and installation. Preserve the exact package identity, exclusions, session checks and separate approvals. Explain the choice and empty publisher table in [the guide](../reference/LANGUAGE-DOWNLOAD.md) and both READMEs.
2. Exercise the interactive transport and verifier with signed Rust and Python fixtures, temporary stores and controlled endpoints. Check metadata requests, consent, installed bytes, receipts and the Story's rejection cases. Verify ordinary offline behavior and manual CLI checks.
3. Run pinned formatting, locked targeted tests, strict Clippy, the [MSVC cross-check](../sop/LOCAL-DEV.md), both governance validators and `./scripts/release_preflight.sh`. Require independent technical, security and API review, native CI and final merge verification.

On regression restore the matching-tag restriction for interactive requests. The manual snapshot command remains available. Keep production trust, first setup and release separate.
