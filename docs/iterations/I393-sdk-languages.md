# I393 Use installed Rust and Python from the runtime SDK

Status: Complete

Completion Commit: ebd0f6bbdb9b8871ab26652dbafaf5e02cba7bcc

[PLUGIN-002-T](../backlog/active/PLUGIN-002-T-sdk-languages.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) covers one embedded session under [ADR-141](../decisions/141-sdk-languages.md). The governance record and activation take effect only together on main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-T explicit one-session admission and lazy routing of installed Rust and Python in the embedded SDK |
| Claimed At | 2026-12-18 |
| Source Issue | #1189 |
| Governance Claim PR | #1403 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1403](https://github.com/wjhuang88/talos/pull/1403) took effect at [91600147](https://github.com/wjhuang88/talos/commit/91600147010e5b5fcff2e5c3bfb490c99c088a5b). [#1406](https://github.com/wjhuang88/talos/pull/1406) passed [independent security and API review](https://github.com/wjhuang88/talos/pull/1406#issuecomment-7819085759), [native CI](https://github.com/wjhuang88/talos/actions/runs/50144399973) and [five Kit builds](https://github.com/wjhuang88/talos/actions/runs/50144399868). The [maintainer decision](https://github.com/wjhuang88/talos/commit/ebd0f6bbdb9b8871ab26652dbafaf5e02cba7bcc) covers the verified merge. |
| Implementation PR | #1406 |
| Last Updated | 2026-12-18 |
| Handoff / Release Condition | Both signed guests verified through the external SDK. Desktop obtains separate approval for each new task or resume. |

## Inventory and dependencies

The inventory of 384 iteration files at `dfcb3b93` found I164 paused, I249 Planned and deferred, and I277, I302 and I318 in Review awaiting visual, Windows and physical keyboard acceptance. Keep those dispositions. I324 retains its blocked production Git decision and no separate Blocked header surfaced. Retain I334 and #1381 for the existing CLI and SDK parity checks, I340 and #1089 for providers, I359, I360 and I362 for Computer, I363 for Git and I391 for tool redirects. Reconcile the shared runtime and documentation against main before coding. Both I391 and I392 had separate effective claims. I392 merged as `08d64ff0` in #1402. Its CLI and TUI choices exclude embedded applications. Keep #1189 open for the remaining stages.

Reuse [I369](I369-local-discovery.md), [I374](I374-managed-language-session.md), [I376](I376-managed-language-revocation.md) and [I392](I392-saved-languages.md) for discovery, pinned evidence, revocation and deferred initialization. [I370](I370-explicit-language-routing.md) and [I371](I371-cli-language-routing.md) own CLI routing. Keep a single implementation of the language map. Preserve existing CLI decisions, release and publication gates. No additional runtime tools or dependencies on a sibling checkout.

## Deliverable

Build a Rust embedder that reviews a signed package in a private store, opts into the approved languages for one runtime, and exercises the [owner scenarios](../backlog/active/PLUGIN-002-T-sdk-languages.md#acceptance) through normal tool calls. Bound work on workers, keep diagnostics local, and check the actual permission route. Keep the SDK defaults intact and retain the regular startup path for hosts that decline. Scope covers the runtime, shared host routing, signed bindings and their tests and documentation. The plugin project owns the signed inputs and producer CI.

## Validation and recovery

1. Use isolated profiles and both real producer guests with their verified file records. Exercise both orders, default and disabled behavior, stale selections, tool replacement, consent failures, concurrent changes and hidden evidence. Observe per-language first use and compare with an unassigned built-in. Check shutdown through each supported path, version pinning and later removal. Never execute downloaded native helpers.
2. Update both READMEs, [SDK contract](../reference/RUNTIME-SDK-CONTRACT.md), [local guidance](../reference/LOCAL-BUNDLES.md) and [architecture](../reference/ARCHITECTURE.md). Check an external SDK consumer and default, inspection-only and managed feature builds. Use the pinned formatter, affected locked tests, strict Clippy, MSVC test compilation following [local development](../sop/LOCAL-DEV.md), `./scripts/release_preflight.sh`, both governance validators, applicable native CI and candidate Test Kit checks. Require independent security and API review and a separate maintainer decision.
3. On failure stop the affected session and withhold new bindings. Use [ADR-141 recovery](../decisions/141-sdk-languages.md#compatibility-and-recovery). Keep permanent SDK authorization, Desktop, first setup, publisher trust, public releases and source removal with the [parent](../backlog/active/PLUGIN-002-official-bundle-delivery.md).

## Local verification on 2026-12-18

The SDK now uses the signed session preview and a consumed approval per language. The operator must independently verify the publisher. The host owns the consent UI. Only the existing built-in symbol tools can use the selected routes. Default construction, explicit discovery and the CLI saved-choice boundary remain separate.

A Rust consumer depending directly on only one Talos crate ran on Linux without network, an interpreter or a utility path. It checked both signed guests against the [plugin #88](https://github.com/wjhuang88/talos-plugins/pull/88) inventory of 20 files in an isolated profile. Both CLI choices were saved. Ordinary construction stayed empty. Decline, duplicate, stale and denied requests did not initialize a guest. Normal tool calls returned real Python and Rust function names in both orders, with Go on its built-in route. During upgrade one session retained 0.3.0 while another pinned 0.3.1. The occupied version blocked uninstall. A disable followed by clear retired Rust alone. Shutdown allowed removal and a new Python session. No store mutations came from the embedder. The model requests and session events omitted private approval and store evidence.

On a single-thread Tokio debug build, a 100 ms timer fired after 1,725 ms during the first Python query. Moving provider-backed symbol calls to a blocking worker reduced that delay to 101 ms in the same exercise. Initial queries still took about 1.6–1.8 s. These figures describe this local run. Immediate and graceful shutdown during initialization both withheld late results and released the lease. Primary handle drop and controller shutdown also released their versions. A worker that outlives the shutdown deadline can defer removal. The shutdown report then cannot confirm completion.

The external fixture and the documented consumer compiled with the optional feature. The pinned MSVC cross-check included tests. Retain independent review, native validation and Test Kit checks as merge gates.

## Acceptance on 2026-12-18

[Candidate `0fdaa358`](https://github.com/wjhuang88/talos/pull/1406) merged at [`ebd0f6bb`](https://github.com/wjhuang88/talos/commit/ebd0f6bbdb9b8871ab26652dbafaf5e02cba7bcc) with the reviewed tree and both expected parents. All 17 checks passed. Local integration preflight passed 6,224 tests with one existing ignore, five external SDK configurations, strict Clippy, both governance checks and MSVC test compilation. The final base added only the six [I391 archive documents](https://github.com/wjhuang88/talos/pull/1405) to the tested integration. All five downloaded Kit archives and ten members matched. The isolated Linux executable ran validate, test and verify on three examples. All nine checks passed on the originals and all nine rejected the three modified copies.

The [plugin build](https://github.com/wjhuang88/talos-plugins/actions/runs/50141232770) supplied 20 verified files. In a separate offline consumer with an empty utility path, interrupting a turn during Rust initialization returned cancellation in 1 ms on this run. No late result reached the next turn. The same runtime then completed Python and Rust queries and released both versions on shutdown. The worker finished initializing Rust after cancellation. Cancelling the turn does not forcibly stop a running blocking worker.

Keep #1189 open for the other host, distribution and cutover checks. Desktop will obtain its own session decisions.
