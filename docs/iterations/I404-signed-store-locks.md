# I404 Release signed store locks at the end of local ownership

Status: Paused

[PLUGIN-002-AD](../backlog/active/PLUGIN-002-AD-signed-store-locks.md) / [#1189](https://github.com/wjhuang88/talos/issues/1189). Under [ADR-152](../decisions/152-signed-store-locks.md), an installer or uninstaller on Unix should be able to acquire a completed operation's lock while a passive child still holds a duplicate. This claim and activation only take effect together on main.

## Pause on 2026-12-21

The maintainer moved trust work to [PLUGIN-003](../backlog/active/PLUGIN-003-publisher-trust.md) / [#1447](https://github.com/wjhuang88/talos/issues/1447). Release the #1444 assignment without completion. [Draft #1445](https://github.com/wjhuang88/talos/pull/1445) at `226419601fd67db66558eed594630425a8761488` retains the proposed fix, tests and Windows test scheduling change. The local preflight passed 6,275 tests. No implementation merged. Leave the original scope and validation below as history. Resume only under a fresh claim after independent review of the remaining work.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Released |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-AD release signed store locks after the final local owner finishes |
| Claimed At | 2026-12-21 |
| Source Issue | #1189 |
| Governance Claim PR | #1444 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer authorized reviewed merges after verification. Require independent security, API and technical review for [#1444](https://github.com/wjhuang88/talos/pull/1444) and its implementation. Record the maintainer decision separately. |
| Implementation PR | #1445 |
| Last Updated | 2026-12-21 |
| Handoff / Release Condition | Prove immediate lock reuse with a passive duplicate, continued exclusion with a real owner and safe failure recovery. Keep user storage, releases and policy unchanged. |

## Inventory and scope

At [321c7f78](https://github.com/wjhuang88/talos/commit/321c7f78d88a162d47eea3e2b06039ec830afc2b) the 395 numbered iterations retain I164 paused and I249 planned and deferred. Keep I277, I302 and I318 in Review for visual, Windows and keyboard evidence. I324 remains active with its Git decision blocked. Retain I334 for SDK parity (#1381), I340 for provider authorization (#1089), I359, I360 and I362 for Computer and I363 for Git. No separate Blocked header. I403 closes here using [#1443](https://github.com/wjhuang88/talos/pull/1443) as pre-existing evidence. I402 is complete. We checked the [roadmap](../roadmap/IMPLEMENTATION-ROADMAP.md), the [handoff](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7903842027), current owners, branches and open PRs. The existing installer, lease, policy, review and removal contracts are in place. No overlapping claim covers the lifetime of these locks. Keep [LANG-004](../backlog/active/LANG-004-language-provider-composition-migration-closure.md) responsible for capture normalization.

Use Standard mode and the normal local and hosted CI limits. No deferred validation tracker. Start the implementation on a fresh branch from this claim merge or later only after checking both owners. Use disposable local stores and synthetic fixtures. For end-to-end CLI checks allow only the two read-only [I403 inputs](I403-released-language-check.md#candidate-checks-on-2026-12-21) after the documented review, while both remain eligible. Do not touch the operator's actual stores, signing material or journal. The only external writes are reviewed PR work and progress records for #1189.

## Evidence before activation

The [macOS baseline](https://github.com/wjhuang88/talos/actions/runs/50733011445/job/156552406669) failed at [the stale confirmation assertion](https://github.com/wjhuang88/talos/blob/a9d09cd4d975e80adcf2142ff4cf6fe16f97d8bc/crates/talos-plugin/src/signed/tests/uninstall_tests.rs#L189). That assertion did not report the actual result. The [same-commit retry](https://github.com/wjhuang88/talos/actions/runs/50733011445/job/156565438566) passed that same test and the full preflight. Three isolated Linux runs and three four-thread runs of all 14 uninstall tests passed. Do not attribute the historical failure to a particular process or error.

A separate Linux x86_64 test with Rust 1.99.0 and a retained child descriptor kept an independent writer out after the parent closed its file in 20/20 shared and 20/20 exclusive cases. Unlocking explicitly in the owning process admitted the next writer in all 40 controls. A temporary test of the original signed store at `a9d09cd4` passed a duplicate as a child stream and checked file identity. Both shared and exclusive installation guards still produced Busy on a stale uninstall immediately after parent drop. Both receipt modes blocked current removal. After the child exited, stale approval returned Consent and current approval succeeded. These controlled observations establish a reproducible availability problem. They do not show a permission bypass.

## Verification and recovery

1. Use the [story matrix](../backlog/active/PLUGIN-002-AD-signed-store-locks.md#acceptance). First reproduce the retained descriptor failure, then check immediate reuse without sleeps, retries or relaxed assertions. Use bounded synchronization and clean up the child on all paths. Separate a passive duplicate, independent readers, a live writer, retained provider contexts, a foreign process dropping a guard, cancellation and unlock failure. Keep permanent file identity and stale consent checks. When the cancellation test gets a result other than Consent for a stale approval, report the result category without logging sensitive values.
2. Verify a real CLI uninstall and independent SDK or host lifetime behavior in a disposable store. Check optional publisher review against private test fixtures. Run locked focused tests, strict Clippy, the [MSVC test check](../sop/LOCAL-DEV.md), both governance validators, `./scripts/release_preflight.sh`, native CI and the five Test Kit builds and downloads. Require independent technical, security and API review and final base, claim, feedback and merge-tree checks.
3. Update [uninstall recovery](../reference/LOCAL-BUNDLES.md#recover-an-interrupted-uninstall), the story, this iteration, indexes, Board and #1189 with exact commits, commands, results and residuals. Preserve failure evidence. If exclusion or recovery changes, stop and revert through review. Never remove anchors to restore availability. Resume with a fresh inspection after competing processes exit.
