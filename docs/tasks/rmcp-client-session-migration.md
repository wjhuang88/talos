# MCP client transport migration to rmcp

**Status**: Planned

The session integration delivered by MCP-001 discovers tools through the existing
permission and provenance pipeline. This follow-up addresses the wire protocol
inside talos-mcp. The July remote HTTP/SSE delivery deferred stateful HTTP
sessions. A server that requires the session ID it returned during initialization
can currently reject subsequent requests.

## Delivery and acceptance

1. Exercise the public client manager against a local Streamable HTTP server.
   Return Mcp-Session-Id on initialize, require it for initialized, tools/list and
   tools/call, and verify that two connections keep their IDs isolated.
2. Route initialization, negotiated protocol version, request correlation and
   client operations through the pinned rmcp client service. Use its Streamable
   HTTP client and stdio transport where they preserve existing process shutdown,
   headers, timeouts and cancellation semantics.
3. Preserve legacy SSE through a transport adapter for rmcp. Exercise both endpoint
   discovery and explicit sse_post_url through initialize, tools/list and tools/call.
   Exercise malformed endpoint and disconnect handling. Keep SDK types inside
   talos-mcp and preserve Talos tool diagnostics and permission routing.
4. Update the MCP configuration documentation with supported transports and session
   behavior. Run cargo test --locked -p talos-mcp and workspace preflight.
   Record implementation commits and native test evidence before closure.

## Collaboration Claim

Claim State: Unclaimed

Governance Claim PR: Pending
