# MCP-004 Recover a closed remote transport before dispatch

Status: Intake / Unclaimed

Source: [GitHub Issue #1611](https://github.com/wjhuang88/talos/issues/1611)

A caller using a discovered MCP tool should be able to make a new call
after a remote session ends without repeating a call that may already
have reached the server.

The reporter describes a loopback legacy SSE server at Talos revision
`f3a87dd` with rmcp 3.15.0. After a successful echo and stream closure,
the same dispatcher reported a closed transport for two further calls.
The fixture received neither. A fresh dispatcher worked. This record
preserves the report for investigation.

## Scope to refine

- Use counted loopback fixtures for SSE EOF, Streamable HTTP session
  expiry and disconnect after delivery. Distinguish definitely unsent
  calls from calls whose delivery is unknown. Never automatically
  replay a potentially delivered `tools/call`.
- Exercise concurrent callers sharing one server. Verify one recovery
  attempt at a time, independent servers and fresh initialization
  before dispatch. Check the advertised tool binding for drift.
- Preserve permission checks, hooks and cancellation. Determine what
  typed outcomes callers need and document the observable behavior
  before implementation.

Registration only. Leave [MCP-003](../../tasks/rmcp-client-session-migration.md)
complete. No transport or permission change, API decision, assignment
or iteration activation here.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Intake for recovery of a closed remote MCP session before dispatch |
| Claimed At | Not applicable |
| Source Issue | #1611 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Refine delivery evidence and compatibility before selection. |

## Required reads

Read the [report](https://github.com/wjhuang88/talos/issues/1611),
[transport and SSE fixture](../../../crates/talos-mcp/src/client/transport.rs),
[dispatcher](../../../crates/talos-mcp/src/client/dispatcher.rs) and
[manager](../../../crates/talos-mcp/src/client/manager.rs).
