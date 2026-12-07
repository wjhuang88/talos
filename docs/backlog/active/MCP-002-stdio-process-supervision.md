# MCP-002: Supervised stdio MCP process cleanup on macOS

**Status**: Refinement / Unclaimed
**Type**: Architecture / API / Process lifecycle Story
**Parent Epic**: None
**Source Issue**: #1033
**Proposed Iteration**: [I352](../../iterations/I352-supervised-stdio-mcp.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Not assigned |
| Claimed At | Not applicable |
| Source Issue | #1033 |
| Governance Claim PR | Pending |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-11-27 |
| Handoff / Release Condition | Refine process ownership, API and security boundary; select native macOS acceptance and obtain effective claim before implementation. |

## Identity / Goal / Value

An embedding desktop host needs supported connection-lifetime cleanup for local stdio MCP subprocesses, including helpers that enter a separate process group. Release resources without terminating another connection's processes.

## Scope and exclusions

The existing configured stdio path retains the direct `Child` and sets `kill_on_drop(true)`.
The proposed opt-in `talos-mcp` API accepts host-owned stdio and keeps one cleanup guard through
connection startup, terminal initialization failure, cancellation, and final release. The host
observes normal service exit and cleans up the connection's enrolled processes even when the
caller retains the connection. [ADR-110](../../decisions/110-host-supervised-stdio-mcp.md)
defines ownership, failure reporting and process-group limits.

## Dependencies and decisions

Follow the current rmcp client and the host process-supervision preconditions in ADR-110.
Independent process/security/API review and an effective claim are required before protected
implementation. Default configured launches, dependencies, permissions, MCP-001/I034,
I339 hosted MCP search, and ADR-060 background jobs are outside this slice.

## Acceptance for behavior (requested, not verified)

Given a stdio fixture whose service and detached helper listen on separate loopback ports, verify both ports reachable before each trigger on native macOS:
- Successful handshake and tool call, followed by connection release.
- Rejected initialization handshake.
- Initialization timeout or cancellation.
- Normal service exit while caller retains the connection.

Both ports must stop accepting connections within a defined bounded time. With two connections, closing one leaves the other service/helper reachable. Confirm owned process identity and isolation; document prerequisites, guarantees and failure limits. The reporter's Linux host-side experience is not macOS evidence. Native macOS acceptance remains pending.

## State/status and documentation

I352 defines the native fixture command and acceptance. Document the selected host integration
and cleanup guarantees under MCP Tools in the README. The native host-only probe in ADR-110
provides feasibility evidence. The Talos acceptance cases remain pending. Keep #1033 open until
owner-first completion.

## Required Reads

- [Issue #1033](https://github.com/wjhuang88/talos/issues/1033)
- docs/sop/REQUIREMENT-INTAKE.md
- docs/sop/AGENT-COLLABORATION.md
- docs/backlog/active/MCP-001-session-mcp-integration.md
- docs/decisions/060-supervised-background-command-jobs.md
- crates/talos-mcp/src/client/transport.rs
- Relevant host composition and platform process safety contracts (identify during refinement).
