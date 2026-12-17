# I393 Use installed Rust and Python from the runtime SDK

Status: Active on merge of #1403

[PLUGIN-002-T](../backlog/active/PLUGIN-002-T-sdk-languages.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) covers one embedded session under [ADR-141](../decisions/141-sdk-languages.md). The governance record and activation take effect only together on main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-T explicit one-session admission and lazy routing of installed Rust and Python in the embedded SDK |
| Claimed At | 2026-12-18 |
| Source Issue | #1189 |
| Governance Claim PR | #1403 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | #1403 requires independent security and API review, all applicable checks and a separate maintainer decision. Implementation requires its own review and decision. |
| Implementation PR | Not started |
| Last Updated | 2026-12-18 |
| Handoff / Release Condition | Verify the external SDK with both languages, actual permission handling, revocation, shutdown and lease release. |

## Inventory and dependencies

The inventory of 384 iteration files at `dfcb3b93` found I164 paused, I249 Planned and deferred, and I277, I302 and I318 in Review awaiting visual, Windows and physical keyboard acceptance. Keep those dispositions. I324 retains its blocked production Git decision and no separate Blocked header surfaced. Retain I334 and #1381 for the existing CLI and SDK parity checks, I340 and #1089 for providers, I359, I360 and I362 for Computer, I363 for Git and I391 for tool redirects. Reconcile the shared runtime and documentation against main before coding. Both I391 and I392 had separate effective claims. I392 merged as `08d64ff0` in #1402. Its CLI and TUI choices exclude embedded applications. Keep #1189 open for the remaining stages.

Reuse [I369](I369-local-discovery.md), [I374](I374-managed-language-session.md), [I376](I376-managed-language-revocation.md) and [I392](I392-saved-languages.md) for discovery, pinned evidence, revocation and deferred initialization. [I370](I370-explicit-language-routing.md) and [I371](I371-cli-language-routing.md) own CLI routing. Keep a single implementation of the language map. Preserve existing CLI decisions, release and publication gates. No additional runtime tools or dependencies on a sibling checkout.

## Deliverable

Build a Rust embedder that reviews a signed package in a private store, opts into the approved languages for one runtime, and exercises the [owner scenarios](../backlog/active/PLUGIN-002-T-sdk-languages.md#acceptance) through normal tool calls. Bound work on workers, keep diagnostics local, and check the actual permission route. Keep the SDK defaults intact and retain the regular startup path for hosts that decline. Scope covers the runtime, shared host routing, signed bindings and their tests and documentation. The plugin project owns the signed inputs and producer CI.

## Validation and recovery

1. Use isolated profiles and both real producer guests with their verified file records. Exercise both orders, default and disabled behavior, stale selections, tool replacement, consent failures, concurrent changes and hidden evidence. Observe per-language first use and compare with an unassigned built-in. Check shutdown through each supported path, version pinning and later removal. Never execute downloaded native helpers.
2. Update both READMEs, [SDK contract](../reference/RUNTIME-SDK-CONTRACT.md), [local guidance](../reference/LOCAL-BUNDLES.md) and [architecture](../reference/ARCHITECTURE.md). Check an external SDK consumer and default, inspection-only and managed feature builds. Use the pinned formatter, affected locked tests, strict Clippy, MSVC test compilation following [local development](../sop/LOCAL-DEV.md), `./scripts/release_preflight.sh`, both governance validators, applicable native CI and candidate Test Kit checks. Require independent security and API review and a separate maintainer decision.
3. On failure stop the affected session and withhold new bindings. Use [ADR-141 recovery](../decisions/141-sdk-languages.md#compatibility-and-recovery). Keep permanent SDK authorization, Desktop, first setup, publisher trust, public releases and source removal with the [parent](../backlog/active/PLUGIN-002-official-bundle-delivery.md).
