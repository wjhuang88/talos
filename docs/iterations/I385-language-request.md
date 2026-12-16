# I385 Request one language from the TUI

Status: Active on merge of #1369

[PLUGIN-002-H](../backlog/active/PLUGIN-002-H-interactive-language-demand.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) lets a user inspect the current Rust or Python route, then review and install one eligible package. [ADR-133](../decisions/133-language-request.md), assignment and activation take effect together only on the reviewed merge of [#1369](https://github.com/wjhuang88/talos/pull/1369) into main. Start implementation from that merge or later.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-H interactive TUI request, review and confirmed inactive installation of one portable language |
| Claimed At | 2026-12-16 |
| Source Issue | #1189 |
| Governance Claim PR | #1369 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1369](https://github.com/wjhuang88/talos/pull/1369) requires independent security and API review, applicable checks and a separate maintainer decision for the reviewed commit. Implementation requires its own review and decision. |
| Implementation PR | Not started |
| Last Updated | 2026-12-16 |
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
