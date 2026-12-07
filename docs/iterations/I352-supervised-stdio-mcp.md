# I352: Supervised stdio MCP cleanup on macOS

Status: Active (proposed, effective only on #1195 merge)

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
