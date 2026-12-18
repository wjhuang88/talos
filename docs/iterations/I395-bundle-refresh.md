# I395 Refresh an installed language's signed metadata

Status: Active on merge of #1417

[PLUGIN-002-V](../backlog/active/PLUGIN-002-V-refresh.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) gives an operator an explicit way to receive renewals and withdrawals. [ADR-144](../decisions/144-bundle-refresh.md), the assignment and activation take effect together only on the reviewed governance merge.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-V explicit metadata refresh for one installed language from GitHub Releases |
| Claimed At | 2026-12-18 |
| Source Issue | #1189 |
| Governance Claim PR | #1417 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Require independent technical, security and API review of the final commit, both validators, applicable CI and a separate maintainer decision for each PR. |
| Implementation PR | Not started |
| Last Updated | 2026-12-18 |
| Handoff / Release Condition | Verify renewal and withdrawal using the CLI with isolated stores. Retain production trust and publication under #1189. |

## Inventory and dependencies

At `82e7a44c`, 386 numbered iteration files were inspected. Keep I164 paused and defer Planned I249. Keep I277, I302 and I318 in Review for visual, Windows and physical keyboard evidence. Keep I324 active with its Git production decision blocked. No further Blocked header surfaced. Retain I334 with #1381 for CLI and SDK parity, I340 with #1089 for providers, I359, I360 and I362 with Computer, and I363 with Git. Their scopes and the two open PRs do not cover metadata refresh. Recheck the main branch and open PRs before implementation.

Follow the [roadmap](../roadmap/IMPLEMENTATION-ROADMAP.md) and the [delivery contract](../proposals/PLUGIN-002-official-delivery-contract.md#installation-and-startup). Depend on signed storage, [I389](I389-github-releases.md) and the [release layout](https://github.com/wjhuang88/talos-plugins/blob/ab214889eda7de3065533a7f1cbad5ba9b281835/docs/decisions/008-github-releases.md). Use isolated candidates for host validation. Producer publication stays with [plugin #80](https://github.com/wjhuang88/talos-plugins/issues/80).

## Deliverable and validation

1. Add a bounded trust refresh in `talos-plugin` and an explicit CLI command. Preview one installed Rust or Python package against an operator-selected GitHub release. After exact approval update only trusted metadata. Use the [Story acceptance cases](../backlog/active/PLUGIN-002-V-refresh.md#acceptance). Preserve the published install, rollback and download APIs, consent formats and store schema.
2. Run the locked plugin and CLI tests. Verify both languages, an expired local index, renewal, rotation, withdrawal, stale history, invalid input, changed consent, concurrent writers, transport failure and cancellation. Prove no payload request, guest launch or change to a different ID. Compare offline status after restart. Check that a withdrawn package loses access on the next use.
3. Run the real CLI in an isolated store against signed fixtures. Use controlled HTTPS and the existing redirect harness to check request paths, count, host policy and absence of archive fetches. Run pinned format, strict Clippy and `./scripts/release_preflight.sh`, applicable CI, independent technical, security and API review, then compare the final merge tree. Record both revisions, commands and results before closure.

Update both READMEs, CLI help and [operator guidance](../reference/OFFLINE-BUNDLES.md). On regression suspend the refresh command. Keep authenticated history and prior selections. Never restore stale metadata. Leave production trust, scheduled updates, catalog discovery, actual publication and source removal under #1189.
