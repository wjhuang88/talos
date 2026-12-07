# I352: Supervised stdio MCP cleanup on macOS

Status: Complete

Completion Commit: fe9bd8871038b20b01ac7af4b48441559c1c7aca

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | OpenAI Codex |
| Work Slice | I352 / #1033: additive host-supervised stdio MCP connection API, native macOS cleanup and isolation acceptance, and embedder documentation |
| Claimed At | 2026-12-07 |
| Source Issue | #1033 |
| Governance Claim PR | #1195 |
| Authorization Mode | Independent review |
| Authorization Evidence | Claim #1195 merged as `0dc1d820526b20f2a0e0d62ac815c6dfa386ab58` after [independent API and process-security approval](https://github.com/wjhuang88/talos/pull/1195#issuecomment-7472722234) and [CI 47755840927](https://github.com/wjhuang88/talos/actions/runs/47755840927). Implementation [independent API and process-security approval](https://github.com/wjhuang88/talos/pull/1198#issuecomment-7474418232) and [CI 47767611109](https://github.com/wjhuang88/talos/actions/runs/47767611109) passed. |
| Implementation PR | [#1198](https://github.com/wjhuang88/talos/pull/1198), merged |
| Last Updated | 2026-12-07 |
| Handoff / Release Condition | Implementation and acceptance complete. Close the source Issue after publication of this record. |

## Goal and runnable deliverable

An embedding host can open a supervised stdio MCP connection through the public `talos-mcp`
client API. The host supplies its stdio and a connection-lifetime guard. The service-exit observer
belongs to the host supervisor. The acceptance deliverable is the native macOS test
`cargo test --locked -p talos-mcp --test supervised_stdio_macos`, using the public initialized
constructor, a service-spawned helper, and real initialize/list/call over stdio. Follow
[ADR-110](../decisions/110-host-supervised-stdio-mcp.md) and the canonical
[MCP-002 owner and claim](../backlog/active/MCP-002-stdio-process-supervision.md).

## Scope and validation

1. Prove the new connection path uses one owned guard through startup and final release.
   Exercise error, dropped startup before first poll, cancellation during init, success, and
   final clone release. Preserve existing legacy initialize MethodNotFound behavior.
2. Run native macOS tests with a private host supervision channel per connection. Have the service
   start the helper in a separate process group. Prove distinct groups and that both loopback
   ports accept connections before triggering each case. Test successful handshake/list/call and
   connection release, explicit initialization rejection (a terminal JSON-RPC error), stalled
   initialization cancellation and timeout, and successful service exit while the caller still
   holds the connection. Use deterministic readiness signals and a bounded watchdog. Both ports
   must stop accepting within two seconds of each trigger. With two live connections require
   the sibling service and helper remain reachable and usable after release of the first pair.
   In the normal-exit case, keep the MCP connection retained and have the helper inherit the
   service's stdout write end. Establish that the helper holds it before exit and keeps it open
   until host cleanup. Verify the supervisor observes the direct child's successful exit and
   initiates bounded cleanup while stdio EOF is still prevented. Verify that concurrent exit
   and guard release converge on one cleanup and that the host exposes cleanup failures
   without affecting sibling connections.
3. Add MCP Tools documentation in README.md and README.zh-CN.md for the public API, ownership, prerequisites, confirmation
   and failure handling, compatibility, and the limits for uncooperative descendants.
4. Run focused locked tests and the standard preflight, including workspace checks and tests.
   Require exact-head native macOS CI, both governance validators, independent process/security
   and API review, and merge-time CAS. Record command results and evidence before owner-first
   closeout. If the native fixture cannot validate the bound or isolation, leave MCP-002 open.

## Selection inventory

I324 retains its production-decision block. I339/#1059 hosted search and I340/#1089 provider
authorization retain their scopes. I277, I302 and I318 retain their outstanding reviews.
I249 remains deferred Planned, I329 T3b remains Blocked on genuine-region validation, and I164
remains Paused. I334/#1186 durable shutdown, #1194 session mapping, and #1074 TUI acceptance
remain with their current owners. The completed rmcp migration deliberately excluded #1033.
No open #1033 overlap was found on 2026-12-07. Repeat the inventory and ownership check at merge.

## Implementation candidate

Claim and activation #1195 merged as `0dc1d820526b20f2a0e0d62ac815c6dfa386ab58`.
The candidate adds `McpTransport::connect_supervised_stdio`, the native macOS fixture,
and English and Chinese embedder guidance. The fixture includes legacy initialize
compatibility, never-polled and cancelled startup, a dropped clone and retained final
reference, primary/sibling isolation, overlapping exit and release, cleanup confirmation
failure, and normal exit while the detached helper retains stdout and the caller retains
the connection. Exact-head implementation CI and independent review are required for
merge. Keep the Issue open until owner-first completion is published.

Local arm64 macOS 26.5.2 validation passed the native fixture, 21 existing focused MCP
tests and the full `scripts/release_preflight.sh` using the pinned Rust 1.99 toolchain.
The preflight used the CI settings for debug information and disabled incremental
compilation after the default build exhausted local disk space. It passed workspace
formatting, locked check, Clippy and tests and both external API fixtures. Both
governance validators passed with two existing unrelated claim warnings.

Implementation review of the first candidate identified a race-test gap. The revised
fixture waits for observed direct exit while the helper remains reachable, releases
the guard, verifies both outcomes are ready before the cleanup selection, then asserts
one cleanup attempt and both ports refused within the bound. An in-flight loopback reset
during listener exit is retried until a fresh connection is explicitly refused.

## Completion evidence

Implementation [#1198](https://github.com/wjhuang88/talos/pull/1198) merged at `fe9bd8871038b20b01ac7af4b48441559c1c7aca`.
The [independent review](https://github.com/wjhuang88/talos/pull/1198#issuecomment-7474418232) approved
`8ee4ce83ebfec705559b971d4f944905f81b4bf2`. The reviewer inspected the API and fixture
and reported the native execution as author evidence. [CI 47767611109](https://github.com/wjhuang88/talos/actions/runs/47767611109)
passed all 12 jobs on that head, including native macOS release preflight and both
governance validators. The post-review local preflight and native fixture also passed.

Merge preflight verified the claim, lack of overlapping changes or open review threads,
and mergeability against main `1f7cf730c713373933dd60114ce31be17b1a6696`.
The merge matched the approved head. The fixture injects a host confirmation error and
verifies sibling isolation. Hosts own the detection and reporting of surviving descendants.
