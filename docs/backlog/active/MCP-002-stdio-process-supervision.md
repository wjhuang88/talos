# MCP-002: Supervised stdio MCP process cleanup on macOS

**Status**: Complete / Closed
**Type**: Architecture / API / Process lifecycle Story
**Parent Epic**: None
**Source Issue**: #1033
**Selected Iteration**: [I352](../../iterations/I352-supervised-stdio-mcp.md)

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

## Identity / Goal / Value

An embedding desktop host needs supported connection-lifetime cleanup for local stdio MCP subprocesses, including helpers that enter a separate process group. Release resources without terminating another connection's processes.

## Scope and exclusions

The existing configured stdio path retains the direct `Child` and sets `kill_on_drop(true)`.
The opt-in `McpTransport::connect_supervised_stdio` API accepts host-owned stdio and keeps one cleanup guard through
connection startup, terminal initialization failure, cancellation, and final release. The host
observes normal service exit and cleans up the connection's enrolled processes even when the
caller retains the connection. [ADR-110](../../decisions/110-host-supervised-stdio-mcp.md)
defines ownership, failure reporting and process-group limits.

## Dependencies and decisions

Follow the current rmcp client and the host process-supervision preconditions in ADR-110.
Independent process/security/API review and an effective claim are required before protected
implementation. Default configured launches, dependencies, permissions, MCP-001/I034,
I339 hosted MCP search, and ADR-060 background jobs are outside this slice.

## Acceptance for behavior

Given a stdio fixture whose service and detached helper listen on separate loopback ports, verify both ports reachable before each trigger on native macOS:
- Successful handshake and tool call, followed by connection release.
- Rejected initialization handshake.
- Initialization timeout or cancellation.
- Normal service exit while caller retains the connection.

Both ports must stop accepting connections within a defined bounded time. With two connections, closing one leaves the other service/helper reachable. Confirm owned process identity and isolation; document prerequisites, guarantees and failure limits. The reporter's Linux host-side experience is not macOS evidence. Native macOS acceptance remains pending.

## State/status and documentation

Native macOS acceptance passed locally and in implementation CI. I352 records the validation,
review, and merge evidence. The MCP Tools sections in both READMEs document the API and the
supervision contract for embedders.

## Required Reads

- [Issue #1033](https://github.com/wjhuang88/talos/issues/1033)
- docs/sop/REQUIREMENT-INTAKE.md
- docs/sop/AGENT-COLLABORATION.md
- docs/backlog/active/MCP-001-session-mcp-integration.md
- docs/decisions/060-supervised-background-command-jobs.md
- crates/talos-mcp/src/client/transport.rs
- Relevant host composition and platform process safety contracts (identify during refinement).
