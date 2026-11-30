# MCP-003: MCP client transport migration to rmcp

**Status**: Complete (MCP-003, 2026-11-30)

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

## Validation evidence

Implementation commit `f91673ae` (merged as `63f8712da8a6cf6cae6b4fc868fc3960395114a5`) routes the client manager through rmcp and
preserves the stdio and legacy SSE method-not-found compatibility path.
The manager loopback fixture reproduced the missing session ID before migration.
Both client sessions now complete discovery and tool calls through the public
manager. The legacy fixture exercised explicit and discovered endpoints, malformed
endpoint rejection and disconnect during discovery. All 96 talos-mcp tests passed.
The isolated CLI regression rerun and full release preflight passed. PR #1080 exact head `06a6dfe0873bb71fc2bfb5966074802a91cd2a16` passed all 12 remote checks. Independent technical review passed with no blocking findings.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | MCP client SDK transport migration, excluding process supervision tracked in #1033 |
| Claimed At | 2026-11-30 |
| Source Issue | #1079 |
| Governance Claim PR | #1078 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer approved conditional merge. Exact-head CI, independent review, governance checks and merge completed. |
| Implementation PR | #1080 |
| Last Updated | 2026-11-30 |
| Completion Commit | 63f8712da8a6cf6cae6b4fc868fc3960395114a5 |
| Handoff / Release Condition | Native transport compatibility tests, workspace preflight and reviewed implementation on main |
