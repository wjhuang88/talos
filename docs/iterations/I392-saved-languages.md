# I392 Use a saved language on the first matching request

Status: Complete

Completion Commit: 08d64ff0bf2eccaf629e10ed114affa4a3266038

[PLUGIN-002-S](../backlog/active/PLUGIN-002-S-saved-languages.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) defines a new selection lifetime under [ADR-140](../decisions/140-saved-languages.md). Preserve I374's invocation-only contract. Start implementation from the effective governance merge or a later main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-S local startup choices and lazy use of installed Rust and Python in CLI and TUI |
| Claimed At | 2026-12-17 |
| Source Issue | #1189 |
| Governance Claim PR | #1400 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1400 review](https://github.com/wjhuang88/talos/pull/1400#issuecomment-7811006272) and [maintainer decision](https://github.com/wjhuang88/talos/pull/1400#issuecomment-7812191622) cover the claim at `1b382c1a`. [#1402](https://github.com/wjhuang88/talos/pull/1402) passed [independent security and API review](https://github.com/wjhuang88/talos/pull/1402#issuecomment-7815400226), [native checks](https://github.com/wjhuang88/talos/actions/runs/50118384042) and [five Kit builds](https://github.com/wjhuang88/talos/actions/runs/50118384022). The [maintainer decision](https://github.com/wjhuang88/talos/commit/08d64ff0bf2eccaf629e10ed114affa4a3266038) covers `57619837`. |
| Implementation PR | #1402 |
| Last Updated | 2026-12-18 |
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

## Local rehearsal on 2026-12-18

The candidate uses the effective [claim](https://github.com/wjhuang88/talos/commit/1b382c1ac6e147da4f343eab9adac5cadaf2f718). A Linux test profile used both languages from [plugin PR #88](https://github.com/wjhuang88/talos-plugins/pull/88) after matching all 20 files to the producer record. The isolated host had an empty executable search path. With networking disabled, both 0.3.0 selections required inert preparation before the first decision. The prior reader at `a205cd56` rejected them. An unused remember digest failed after 0.3.1 and rollback and again after uninstall, reinstall, policy clear and fresh preparation. Identical approvals preserved the bytes.

A local model fixture in a separate network namespace requested five symbol operations per process. Print, pipe, inline and RPC each dispatched twice to each signed guest and kept Go on the built-in route. A bypass run recorded zero guest calls. No private hashes or store paths appeared in model requests, logs or protocol output. A real TUI terminal showed both selected versions before initialization. Two matching fences initialized their respective guests in the background. A new session reported uninitialized bindings. Separate runs verified explicit override, opt-out and forgetting Rust alone.

On this Linux debug build, startup to the first local request took 1.69–2.02 s with two choices and 0.86 s with bypass. The first request per guest took 2.48–2.87 s and repeated calls 24–38 ms. These are local observations including tool and model fixture overhead. In separate tests a failed Rust ABI probe left Python usable, and expiry or a disable and clear during compilation allowed zero ABI probes and zero source calls. Older readers, remote withdrawals, and the production distribution gates retain the limitations in [ADR-140](../decisions/140-saved-languages.md).

## Acceptance on 2026-12-18

[Implementation #1402](https://github.com/wjhuang88/talos/pull/1402) merged as [`08d64ff0`](https://github.com/wjhuang88/talos/commit/08d64ff0bf2eccaf629e10ed114affa4a3266038) with the reviewed tree `0d6d0fdbf9a5311c98defb336ba4f7e1bfa24c80`. All 17 checks passed. The pinned local `./scripts/release_preflight.sh` passed 6,218 tests with one existing ignore. Strict Clippy, MSVC test compilation, both governance validators and eight concurrent change scenarios passed. The initial preflight failed `durable_discovery_searches_beyond_compaction_source_limit`. Three isolated reruns each on main and on the candidate passed. The cause is unknown.

All five downloaded Test Kit archives matched the candidate and contained the ten expected files. The Linux x86_64 musl Kit (`a5cd2b7804a7fcc6bd855c39d869b2a08a32510008e6222736ad3c7f49bed182`) accepted nine inputs and rejected nine controls in a network namespace with an empty executable search path. The producer used disposable keys. See the [local rehearsal](#local-rehearsal-on-2026-12-18) for the separate restart and routing checks. Keep production distribution and further host integration with [#1189](https://github.com/wjhuang88/talos/issues/1189).
