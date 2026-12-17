# I390 Upgrade rmcp for MCP and hosted search

Status: Active on merge of #1395

The maintainer requested the latest stable rmcp. This standalone dependency iteration follows the [upgrade procedure](../sop/DEPENDENCY-UPGRADE.md) and the [I309 precedent](I309-gix-090-upgrade.md). The deliverable is a Talos CLI that runs its existing MCP server, supervised client and hosted search fixtures with one locked rmcp 3.15.0.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I390 upgrade rmcp from 3.2.0 to 3.15.0 for CLI, MCP, hosted search and external fixtures |
| Claimed At | 2026-12-17 |
| Source Issue | None, direct maintainer request |
| Governance Claim PR | #1395 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1395](https://github.com/wjhuang88/talos/pull/1395) requires independent security and API review, applicable checks and a separate maintainer decision. The implementation requires its own review and decision. |
| Implementation PR | Not started |
| Last Updated | 2026-12-17 |
| Handoff / Release Condition | Verify one resolution, protocol and feature boundaries, independent review and the post-merge baseline. |

## Inventory and dependencies

At [422d7533](https://github.com/wjhuang88/talos/commit/422d75339583b436af76e3565fd6698350b1acd1) the 381 iteration files include paused I164, deferred Planned I249, and I277, I302 and I318 in Review for visual, Windows and physical keyboard evidence. Keep their dispositions. Retain active I324 with its Git production decision blocked. Keep I334 with the CLI and SDK owner (#1381), I340 with the provider owner (#1089), I359, I360 and I362 with Computer, I363 with Git and I389 with Bundle delivery. No separate Blocked header. I329's follow-up rights decision remains blocked. No current assignment or open PR owns this upgrade. I339 and I364 stay closed with their historical receipts. Leave #1392 Search plugin migration unclaimed.

## Dependency evidence

On clean main at 2026-12-17 09:53 UTC the pinned compiler was Rust 1.99.0 and the workspace minimum was 1.96. Run `bash scripts/dependency_audit.sh --format json --registry FILE --baseline docs/reference/dependency-baseline.json` with the [crates.io response](https://crates.io/api/v1/crates/rmcp) under the rmcp key. This targeted audit selects only rmcp. Its latest stable non-yanked [3.15.0](https://crates.io/crates/rmcp/3.15.0) was published on December 15 with Rust 1.88 and Apache-2.0. The downloaded crate matched SHA-256 `1bc956cc52c2f4e749a22e0f8f88749ced0622a9743ea897dedc1ecf182c5036`. The audit reports advisory and deprecation coverage as unknown.

The CLI normal and dev declarations and talos-mcp use `^3.2.0`. The optional talos-tools network edge pins `=3.2.0`. The main, BrowserHost and runtime SDK locks each resolve only 3.2.0. The accepted snapshot predates the tools edge. Preserve the original requirement styles and feature choices while advancing all four declarations to 3.15.0. Expect the corresponding macros where enabled and inspect all transitive changes. Preserve [ADR-085](../decisions/085-talos-owned-search-routing-boundary.md) isolation by replacing just the exact model dependency version for hosted search. Keep default features disabled there. Keep the bounded parser, HTTP authority and independent [stdio supervision](../decisions/110-host-supervised-stdio-mcp.md).

## Acceptance and verification

1. Start after the reviewed claim reaches main. Check the [upstream changes](https://github.com/modelcontextprotocol/rust-sdk/blob/64dcfe7ca0ced60b010613888101f01bbfc8cf04/crates/rmcp/CHANGELOG.md). Update tracked locks in place. Check duplicate versions, feature graphs, licenses, advisory evidence, native boundaries and MSRV. Keep the no-network tools build free of rmcp. Do not upgrade unrelated direct dependencies, centralize declarations, enable search providers or change permissions, release settings or production trust.
2. Run locked CLI, MCP, hosted search, minimal, default and optional feature checks plus both standalone fixtures. Exercise initialization, unsupported versions, serialization, cancellation, timeouts, stdio shutdown and streamable HTTP through local fixtures. Preserve tool schema and strict validation. Assess public API compatibility before migration. Breaking Talos changes need a separate ADR and migration plan.
3. Require pinned format, locked workspace all-target all-feature check and Clippy, all-feature workspace tests, `./scripts/release_preflight.sh`, both governance validators and `bash scripts/test_dependency_audit.sh`. Use [MSVC cross-checks](../sop/LOCAL-DEV.md), native CI, independent security and API review and a separate maintainer decision.
4. Record evidence here and in [the dependency reference](../reference/DEPENDENCY-BASELINE.md). Update operator documentation for any visible change. Regenerate the accepted snapshot and derived table only from the verified merged dependency tree. Explain existing drift separately. If incompatible, retain the complete 3.2.0 graph or revert manifests, locks and necessary migrations together. Record a concrete blocker and revisit condition. No release or tag.
