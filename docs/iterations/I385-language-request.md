# I385 Request one language from the TUI

Status: Complete

Completion Commit: aeed7cd5e660f54ca284aa9c9976ba58224d0af9

[PLUGIN-002-H](../backlog/active/PLUGIN-002-H-interactive-language-demand.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) lets a user inspect the current Rust or Python route, then review and install one eligible package. [ADR-133](../decisions/133-language-request.md), assignment and activation took effect together on the reviewed merge of [#1369](https://github.com/wjhuang88/talos/pull/1369) into main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-H interactive TUI request, review and confirmed inactive installation of one portable language |
| Claimed At | 2026-12-16 |
| Source Issue | #1189 |
| Governance Claim PR | #1369 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1369](https://github.com/wjhuang88/talos/pull/1369) merged at [d69235b5](https://github.com/wjhuang88/talos/commit/d69235b56f81fd04c1abcc73e91a2d27860c3cc1) after [technical review](https://github.com/wjhuang88/talos/pull/1369#issuecomment-7761145212) and the [maintainer decision](https://github.com/wjhuang88/talos/pull/1369#issuecomment-7761889824). [Implementation #1372](https://github.com/wjhuang88/talos/pull/1372) passed [independent security and API review](https://github.com/wjhuang88/talos/pull/1372#issuecomment-7778171718), [native CI](https://github.com/wjhuang88/talos/actions/runs/49843254505) and [five Kit jobs](https://github.com/wjhuang88/talos/actions/runs/49843254742). The [maintainer decision](https://github.com/wjhuang88/talos/pull/1372#issuecomment-7790669008) covered `df3f06d9`. |
| Implementation PR | #1372 |
| Last Updated | 2026-12-17 |
| Handoff / Release Condition | Verify the local decision, private choices, request limits, revocation, cancellation and inactive installation. Leave production entries, first setup and session use with their respective owners. |

## Selection and dependencies

Inventory on 2026-12-16 at `1e47bb8dff8b181e9fc13c0ad60722e94ca309dc` keeps I164 paused, defers Planned I249 and retains I277, I302 and I318 in Review for visual, Windows and physical keyboard evidence. I324 remains blocked on the Git production decision. No separate Blocked header was found. Keep I334 in its CLI and SDK review (#1354), I340 on provider authorization (#1089), I359, I360 and I362 on Computer, I363 on Git, I364 on hosted MCP (#1330), I383 on tool output and I384 on Windows focus (#1368). These are separately owned. No open PR owns H.

Select H as a [new outcome](../sop/CHANGE-CONTROL.md) after [#1358](https://github.com/wjhuang88/talos/pull/1358). The host has manual download, discovery, policy, session selection, per-language revocation, mirror and publisher checks on main. The [current producer](https://github.com/wjhuang88/talos-plugins/issues/4#issuecomment-7760683911) can supply disposable inputs. B retains the released Kit. I retains first setup. #616 retains routing and grammar changes. Keep automatic loading, production trust, distribution and source retirement with #1189.

## Execution and acceptance

1. Recheck the effective claim, [required reads](../backlog/active/PLUGIN-002-H-interactive-language-demand.md#required-reads) and [acceptance table](../backlog/active/PLUGIN-002-H-interactive-language-demand.md#acceptance). Exercise `/language rust` and `/language python` in the real TUI. Prove the empty shipping table and working built-ins, an alternate ID, an installed but unselected package, an excluded or removed package, a stopped provider, missing context and ambiguous local state. Preserve startup, print, pipe, RPC, inline, Desktop and SDK defaults.
2. Use the same UI and installer with internal test records, private stores and two controlled TLS sites. Check both languages separately and in both orders, one choice for simultaneous requests, skip, retry, confirmed disable, regional site first, warm offline use, changed offers, wrong language, expiry, withdrawal, rollback and interruption. Assert request paths, bytes, bounded failure, responsive cancellation, no user data on the wire and no private preview in transcripts. No payload before approval. Confirm installation leaves the guest inactive.
3. Force both orderings of final publication versus session replacement and policy editing. Cover reused generations, disable then clear, independent edits to the other language, an occupied writer, concurrent first install and abandoned staging. Compare the previous selection, trust progress and unrelated packages. Test the [runtime dependency requirement](../backlog/active/PLUGIN-002-H-interactive-language-demand.md#verification-and-handoff) against the [Linux baseline](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7760896331). A local diagnostic alone cannot complete H.

Use pinned formatting, strict Clippy, locked plugin, TUI and CLI tests, reduced features, [MSVC test checks](../sop/LOCAL-DEV.md), both governance validators and `./scripts/release_preflight.sh`. Require applicable native CI, Kit downloads, independent security and API review and a separate maintainer decision. Record commits, real inputs, commands, results and residuals before closure.

Update the [English](../../README.md) and [Chinese](../../README.zh-CN.md) guides, [download instructions](../reference/LANGUAGE-DOWNLOAD.md), [local choices](../reference/LOCAL-BUNDLES.md), [language guide](../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md), architecture, owners and indexes. On regression withdraw the interactive path, keep existing manual commands and preserve installed files, policy and trust history.

## Candidate verification on 2026-12-16

The implementation began at `d69235b56f81fd04c1abcc73e91a2d27860c3cc1`, the merge of #1369. The branch incorporated `1a709d50` for [#1370](https://github.com/wjhuang88/talos/pull/1370) and `41755820` for [#1368](https://github.com/wjhuang88/talos/pull/1368) before submission. [The private panel](../../crates/talos-tui/src/language.rs) and [CLI host](../../crates/talos-cli/src/bundle/interactive.rs) use [signed demand](../../crates/talos-plugin/src/signed/demand.rs). The normal build has no approved publisher. [The task log](../backlog/active/PLUGIN-002-H-interactive-language-demand.md#candidate-verification) records the two builds and fixture boundaries.

The signed-only library ran 139 tests. With `signed-bundles,wasm,code-intelligence`, the ten demand tests also passed. They check ordered retrieval, language and module identity, new or withdrawn offers, expiry, rollback, first-writer contention, a missing explicit directory, interrupted state, revocation after clear, independent edits and the final publication order. CLI tests cover the same generation on a different sender, retirement before replacement, cancellation on either side of the final guard, shutdown, missing context and a provider under another name. A failed WASM call can leave that provider bound. Stopping the owner withdraws service and retains the assignment. Neither case offers a substitute.

Review of `8c7eba1f` reproduced a tool approval consuming a trailing digit after the language prompt closed. The [event loop test](../../crates/talos-tui/src/app/app_tests.rs) now delivers each digit and Enter on separate frames during approval and session changes. The request is cancelled immediately. The interruption consumes input until Esc and leaves the pending approval, chat and history untouched.

The three affected packages passed 1,553 tests with `cargo test --locked -p talos-plugin -p talos-tui -p talos-cli`. Strict Clippy with `--all-targets` and `cargo xwin check --locked -p talos-plugin -p talos-tui -p talos-cli --tests --target x86_64-pc-windows-msvc` passed. Both governance validators passed with two existing warnings about unrelated Search claims.

## Acceptance on 2026-12-17

[PR #1372](https://github.com/wjhuang88/talos/pull/1372) merged `df3f06d9` into `0a2af349` at [aeed7cd5](https://github.com/wjhuang88/talos/commit/aeed7cd5e660f54ca284aa9c9976ba58224d0af9). The merge matched both independent patch applications. Only the six #1379 documentation files differed from the candidate. Both governance validators passed on that combined tree.

With Rust 1.99.0, `./scripts/release_preflight.sh` passed 6,166 workspace tests. The one ignored child fixture ran through its passing parent. The three affected packages passed 1,553 tests. All 17 PR checks passed. The five downloaded Kit archives and their ten files matched the qualification records. The x86_64 Linux musl Kit SHA-256 was `5cf465d7c71ef9b6b7e4724610aacc5607dc9b00e29ff9b3209695eb9e350c23`.

The standard Linux CLI SHA-256 was `4d8a48edece3c515d2ec10f879ba74d9770c8bfd7db1b59ef4077caa83c7a726`. With an empty PATH and no network it distinguished built-ins, inactive and session-selected packages, exclusions, removal and uncertain inventory. Print, pipe, inline and RPC stayed outside the panel. The [plugin build](https://github.com/wjhuang88/talos-plugins/actions/runs/49849515129) at `ca68be18` supplied 20 files in three archives. The Kit verified both directories and four portable TBNDs. Using the temporary pins from the signing step, the host verified both languages, installed 0.3.0 and upgraded to 0.3.1 in isolated storage. Previewing each session left both inactive.

A separate test executable with the two private HTTPS origins had SHA-256 `bda80eb04d0e647dee5e2e63f912a43a784a0992178c9cdfc0f4d604be33df6f`. In both language orders the review fetched five metadata paths before installation consent. The [candidate scenarios](../backlog/active/PLUGIN-002-H-interactive-language-demand.md#candidate-verification) passed again, including one switch on HTTP 503, interrupted transfer and private history. The shipping table remains empty. Keep #1189 open for approved publishers, first setup, production distribution, activation, migration and release.
