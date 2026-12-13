# I369 Local Bundle discovery and diagnostics

Status: Active upon reviewed #1304 merge

The [PLUGIN-002-G owner](../backlog/active/PLUGIN-002-G-local-discovery.md) holds this assignment. This table mirrors the proposed claim under #1189. Implementation may begin only from its effective merge or a later target commit.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | PLUGIN-002-G shared read-only local discovery and diagnostics for managed inactive Bundles |
| Claimed At | 2026-12-13 |
| Source Issue | #1189 |
| Governance Claim PR | #1304 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested independent language downloads and first-run delivery under #1189. Require independent security and API review, exact-head checks and a separate maintainer decision. No activation or release. |
| Implementation PR | Not started |
| Last Updated | 2026-12-13 |
| Handoff / Release Condition | Record the independent language inputs, verified local diagnostics across applications, SDK opt-in, and no-execution evidence. Leave first-use prompts, bootstrap and routing with their respective owners. |

## Selection and disposition

At main `1bc2de4309d5f2ab6fa6b70bade4847ed37c637f`, I368 met its acceptance in #1302. Record its implementation before this activation. Retain PLUGIN-002-B in Review for deferred publication. Keep I249 deferred. Retain I277, I302 and I318 in Review for outstanding visual, Windows and physical acceptance. I324 remains blocked on the production decision. I334 and I340 retain session parity and provider authorization. I359, I360 and I362 retain Computer platform and composition work. I363 retains Git approvals and I364 retains hosted search contracts. No separate Blocked iteration header or conflicting claim was found. Retain [#616](../backlog/active/LANG-004-language-provider-composition-migration-closure.md) for composition and [plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) for the producer. No change to these owners.

## Ordered delivery

1. Apply [ADR-120](../decisions/120-local-bundle-discovery.md). Define the typed diagnostic report, opt-in SDK feature and bounded exclusion policy. Reuse the signed store and static archive checks. Prove read-only behavior, source identity rules, error isolation and compatibility before integration.
2. Provide `talos bundle list` before model setup, TUI `/plugins`, live Desktop Settings and an opt-in runtime SDK entry. Keep mock mode independent of user files. Demonstrate consistent reports from one installed root after restart without an explicit path. Make UI work nonblocking. Preserve current explicit loading, session routing and print behavior.
3. Verify the [owner scenarios](../backlog/active/PLUGIN-002-G-local-discovery.md#acceptance) with signed fixtures and independently built Rust and Python packages. Record the versions and digests, actual application evidence and any unresolved device acceptance. Update both READMEs, installation pages, architecture, operator, SDK and Desktop documentation, owner records and derived views.

## Verification

Exercise each [scan limit](../decisions/120-local-bundle-discovery.md#bounded-inspection) at the boundary and one step beyond. Use small injected limits for focused tests. Verify the production limits separately. Include partial results and cancellation during validation. Use the pinned toolchain and tracked lockfile. Run formatting, affected unit, integration, property and CLI process tests, Desktop explicit feature checks and SDK default and opt-in external consumer checks. Use locked workspace validation and strict Clippy. Check standalone Kit isolation. Follow [LOCAL-DEV](../sop/LOCAL-DEV.md) for Windows MSVC test compilation. Run both governance validators after commit and `./scripts/release_preflight.sh`. Require native CI for the submitted commit, independent API and security review and a separate maintainer decision before merge.

## Exclusions and recovery

Disable inspection on regression. Preserve the private store and opt-out choices. No network requests, remote catalogs, install prompts, automatic updates, activation, deletion, new provider selection, production keys or releases. Return bootstrap and first use to the parent. Record evidence for this iteration only.
