# I392 Use a saved language on the first matching request

Status: Active on merge of #1400

[PLUGIN-002-S](../backlog/active/PLUGIN-002-S-saved-languages.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) proposes a new selection lifetime under [ADR-140](../decisions/140-saved-languages.md). Preserve I374's invocation-only contract. Start implementation from the effective governance merge or a later main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-S local startup choices and lazy use of installed Rust and Python in CLI and TUI |
| Claimed At | 2026-12-17 |
| Source Issue | #1189 |
| Governance Claim PR | #1400 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1400](https://github.com/wjhuang88/talos/pull/1400) requires independent security and API review, applicable checks and a separate maintainer decision. Implementation requires its own review and decision. |
| Implementation PR | Not started |
| Last Updated | 2026-12-17 |
| Handoff / Release Condition | Verify restart, first use, revocation, version changes and recovery with both signed languages. |

## Inventory and dependencies

Reviewed 382 iteration files at `4b76b328`. Keep I164 paused and I249 deferred. Retain I277, I302 and I318 in Review for visual, Windows and physical keyboard acceptance. Keep I324 active with its production Git decision blocked. No separate Blocked header surfaced. Preserve I334 CLI and SDK parity (#1381), I340 provider work (#1089), I359, I360 and I362 Computer work and I363 Git approval. I389 (#1396) and I390 (#1397) await review decisions for transport and MCP. Pending I391 (#1398) owns tool redirects. #1399 covers Kit checks. None owns saved language selection. Reconcile shared CLI and document paths against main before implementation.

This new stage 3 deliverable uses the completed discovery, policy, installed session, uninstall and revocation work in I369 and I373–I376. Use existing local signed candidates. Distribution, official enrollment and a released Kit remain separate evidence. The bounded host work requires no new runtime tool or library.

## Deliverable and checks

Implement the [operator cases](../backlog/active/PLUGIN-002-S-saved-languages.md#acceptance) in `talos-plugin` and `talos-cli`. Keep the signed feature optional outside the CLI. Exercise fresh processes, actual TUI transitions, CLI protocols, per-language permission and lifecycle checks, a failed first probe and shutdown. Instrument compilation, ABI checks, input dispatch and drop separately in tests. Compare a cold start without a choice, two prepared routes, first use and warm calls. Keep verification and compilation off the render path.

## Validation and recovery

1. Use temporary user profiles, an empty executable search path and isolated networking. Verify both signed TBND versions against the producer record. Reproduce the rollback digest recurrence in [ADR-140](../decisions/140-saved-languages.md#why-a-separate-choice) and prove that saved use cannot recur. With no saved choice, confirm preparation alone is inert. Obtain a first remember preview and leave it unapplied. Upgrade, roll back and prove the original digest fails for each language, including after uninstall, reinstall and fresh preparation. Test races with editors, installation and uninstall, old and new readers, expiry and authority changes during initialization. Check output, model requests and session logs for private material.
2. Update both READMEs, [local discovery](../reference/LOCAL-BUNDLES.md), [operator recovery](../reference/OFFLINE-BUNDLES.md) and [architecture](../reference/ARCHITECTURE.md#plugin-system). Run pinned formatting, locked affected tests and Clippy, both governance validators, [Windows MSVC checks](../sop/LOCAL-DEV.md), `./scripts/release_preflight.sh` and applicable native CI. Require independent security and API review and a separate maintainer decision on the implementation.
3. On regression bypass saved use, disable affected packages and follow [the recovery procedure](../decisions/140-saved-languages.md#compatibility-and-recovery). Record implementation evidence before closure. Retain the [parent's remaining stages](../backlog/active/PLUGIN-002-official-bundle-delivery.md#remaining-stage-3-ownership).
