# ADR-174 Remote MCP session recovery and delivery evidence

Accepted on merge of [#1615](https://github.com/wjhuang88/talos/pull/1615) for [MCP-004](../backlog/active/MCP-004-remote-transport-recovery.md)
and [I443](../iterations/I443-mcp-remote-recovery.md).

## Context

In loopback tests at `f3a87dd`, legacy SSE closure produced the same error
before enqueue and after a received POST lost its reply. In the latter case
the caller cannot infer whether the tool ran. A single HTTP invocation
produced two POSTs across a 404 and one simulated effect. A listener 404
also changed sessions without a fresh listing. An old read-only adapter
could then call a tool whose replacement definition no longer declared it read-only.
At `8400a58db`, polling a call once on a single-threaded runtime and
dropping the future before yielding still allowed the queued POST to
reach the peer.

[MCP session management](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports#session-management)
requires a fresh handshake for an expired session. The
[rmcp 3.15.0 worker](https://github.com/modelcontextprotocol/rust-sdk/blob/64dcfe7ca0ced60b010613888101f01bbfc8cf04/crates/rmcp/src/transport/streamable_http_client.rs#L2250-L2274)
can retry ordinary POSTs after that handshake, including tool calls.
[Peer enqueue and response handling](https://github.com/modelcontextprotocol/rust-sdk/blob/64dcfe7ca0ced60b010613888101f01bbfc8cf04/crates/rmcp/src/service.rs#L1245-L1345)
give us a conservative boundary for dispatch.

## Decision

One configured remote connection owns its current session. Share a bounded
recovery among its callers and keep healthy calls concurrent. Keep the
original URL, headers and explicit SSE endpoint selection. Rediscover a
server-announced endpoint on each connection and keep it on the configured
origin. Disable automatic POST redirects and retries for tool calls.
Recognize listener and POST expiry before losing typed SDK errors. Preserve
the existing handshake version, response limits and diagnostic redaction.

Reinitialize and list on a replacement before forwarding a disclosed call.
Check server identity and the unique original tool definition, including
the input schema and read-only classification. Refuse changed bindings and
require fresh host discovery. Keep unrelated tools available and preserve
the [startup catalogue](../iterations/I034-mcp-session-integration.md).
Use the existing authorization and hook path once per invocation. Leave
[stdio ownership](110-host-supervised-stdio-mcp.md) with the launching host.

Expose additive, invocation-local typed evidence from `talos-mcp` for hosts
using discovered `AgentTool` objects. Preserve existing result types, method
signatures and exhaustive error matches. Keep SDK types private. Distinguish
a received reply, a definitely unsent call and an unknown outcome. Identify
closure or expiry separately from delivery. A closed queue before handoff
allows bounded recovery. Check invocation lifetime at the last local POST
boundary so a cancelled caller cannot leave a queued dispatch. Once a
request may have reached the network, a timeout, lost response or session
error must never cause automatic replay. A later, separately authorized call
can recover. No guarantee of exactly-once server execution.

## Consequences

A stale binding can require a restart. Explicit cross-origin SSE POST
configuration remains an operator decision. Point configurations directly
at the final endpoint. Do not retry based on error strings, a read-only
hint or a global last-call flag. A shared last-call flag would mix concurrent
outcomes and a per-tool reconnect loop would duplicate initialization.
No new dependency, approval grant or protocol revision.
