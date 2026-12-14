# I371 Explicit language routing outside the TUI

Status: Complete

Completion Commit: faa9a16dabd3bf76466dcf1bd426a297ef806369

[LANG-004-B](../backlog/active/LANG-004-B-cli-language-routing.md) owns this assignment under #616. [Claim #1312](https://github.com/wjhuang88/talos/pull/1312) established the assignment, activation and [ADR-122](../decisions/122-cli-language-routing.md) on main at `077f43b0`.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | LANG-004-B explicit language routing for CLI symbol tools in print, piped input, inline and RPC |
| Claimed At | 2026-12-14 |
| Source Issue | #616 |
| Governance Claim PR | #1312 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Claim #1312](https://github.com/wjhuang88/talos/pull/1312) took effect at 077f43b0. [Implementation #1313](https://github.com/wjhuang88/talos/pull/1313) passed independent technical review and [CI](https://github.com/wjhuang88/talos/actions/runs/49220555646). The [maintainer decision](https://github.com/wjhuang88/talos/pull/1313#issuecomment-7689075178) authorized only the reviewed head. |
| Implementation PR | #1313 |
| Last Updated | 2026-12-14 |
| Handoff / Release Condition | Demonstrate both language orders, script compatibility, unchanged permissions and revocation in the existing CLI consumers. Leave managed execution with #1189. |

## Selection and dependencies

Inventory on main `d48d7c44132285d8b56117e7c8a03ef9f29f8bf9`, 2026-12-14. [I370](I370-explicit-language-routing.md#acceptance-on-2026-12-14) met its explicit TUI acceptance in #1310. Record that completion before selecting B. Retain I164 paused and I249 Planned and deferred. Keep I277, I302 and I318 in Review for visual, Windows and physical evidence. I324 remains decision-blocked. No other Blocked iteration header was found.

Keep I334's CLI and SDK receipts and leases with #1306, I340's provider authorization with #1089, I359, I360 and I362 with Computer, I363 with Git approvals and I364's hosted search work with #1293. The open PRs have separate scopes. Preserve their behavior and recheck shared files before merge. Keep PLUGIN-002-B in Review for the deferred Test Kit publication. The [independent producer](https://github.com/wjhuang88/talos-plugins/issues/4) has its own assignment. No other effective claim covers this CLI routing.

## Ordered delivery

1. Use the [recorded baseline and acceptance matrix](../backlog/active/LANG-004-B-cli-language-routing.md#observed-baseline) to reproduce the missing dispatch. Read [ADR-121](../decisions/121-explicit-language-routing.md) and the current CLI registries, permission and WASM lifecycle code. Test that admitted instances survive for their runtime and stop on retirement.
2. Apply the same selection to the existing print, piped, inline and RPC symbol tools. A user can run `talos --print --plugin <rust-dir> --plugin <python-dir> "List symbols in this project"` against a mixed project. Verify the actual providers and both argument orders, including real terminal and protocol controls. Preserve REPL and MCP capabilities.
3. Check denial, cancellation, duplicate or invalid inputs, tool collisions, recovery and no-plugin behavior. Synchronize the [owner](../backlog/active/LANG-004-B-cli-language-routing.md#validation-and-documentation), user documentation, inventories, Board and Issue.

## Validation and recovery

Use the pinned toolchain and tracked lockfile. Run `cargo fmt --all -- --check`, locked affected CLI, plugin, text, runtime, tools and TUI tests, strict Clippy, reduced-feature checks, the real language fixtures and `bash scripts/validate_language_plugins.sh`. Follow [LOCAL-DEV](../sop/LOCAL-DEV.md) for Windows MSVC test compilation. Run both governance validators and `./scripts/release_preflight.sh`. Require independent security and API review, native CI and applicable Kit checks at the submitted commit, and a separate maintainer merge decision.

Stop on a dispatch to the wrong guest, permission drift, a stale provider after retirement or a changed script protocol. Revert the CLI integration together, retaining I370 and the previous built-in behavior outside the TUI. Preserve user data and explicit packages. No download, activation of managed files, new tool, parser retirement, production key or release.

## Review on 2026-12-14

The [owner record](../backlog/active/LANG-004-B-cli-language-routing.md#candidate-validation-on-2026-12-14) covers real print, pipe, inline and RPC calls, source changes, denied reads, cancellation, retained handles, compatibility and TUI regression. Both language orders worked. The original REPL still has no symbol tools. Await remote checks, independent review and a separate maintainer merge decision. Keep #616 and #1189 open.

## Acceptance on 2026-12-14

[Implementation #1313](https://github.com/wjhuang88/talos/pull/1313) merged at `faa9a16d`. The [owner acceptance](../backlog/active/LANG-004-B-cli-language-routing.md#acceptance-on-2026-12-14) records the matching merge tree, independent security and API review, separate maintainer decision, 6,033 preflight tests, twelve successful PR checks and the Linux Kit comparison. The 680 CLI results included 384 observed guest calls. All 56 denied requests made zero guest calls. Managed installations remain inactive. Keep #616 and #1189 open.
