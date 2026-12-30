# MCP-004 Recover a closed remote transport before dispatch

Status: Review / Claimed

Source: [GitHub Issue #1611](https://github.com/wjhuang88/talos/issues/1611)

A caller using a discovered MCP tool should be able to make a new call
after a remote session ends without repeating a call that may already
have reached the server.

The reporter describes a loopback legacy SSE server at Talos revision
`f3a87dd` with rmcp 3.15.0. After a successful echo and stream closure,
the same dispatcher reported a closed transport for two further calls.
The fixture received neither. A fresh dispatcher worked. This record
preserves the report for investigation.

## Scope and dependencies

Product and API Story for remote MCP users and embedding hosts.
[I443](../../iterations/I443-mcp-remote-recovery.md) uses the completed
[MCP-003](../../tasks/rmcp-client-session-migration.md) and the existing
[session registry](../../iterations/I034-mcp-session-integration.md).
Keep startup definitions and provenance stable. A replacement session must
match the disclosed tool before it receives arguments. Preserve the registered
permission path, hooks and cancellation.

[ADR-174](../../decisions/174-mcp-remote-recovery.md) defines delivery evidence
for calls through the same dispatcher and `McpClientManager::discover_tools()`.
Keep existing public signatures. Exclude stdio restarts, dynamic registry
updates, server changes, permission policy, hosted Search, dependency
upgrades and releases.

## Acceptance

- Given a successful legacy SSE call followed by observed EOF, the same
  dispatcher and retained adapters can make new calls. Check announced
  and explicit endpoints. Reconnect, initialize and list before sending.
- Given concurrent requests for one failed session, share recovery and
  validate each selected tool. Another server can make progress independently,
  including on a shared URL. Old work cannot invalidate a newer connection.
- Given a session-bearing HTTP 404 on the listener or a POST, discard the
  expired session. Reinitialize without its ID. A listing can recover once.
  A call that could have arrived must never be sent again automatically.
- Given changed server identity, missing or ambiguous tools, or changed
  descriptions, input schemas or read-only hints, refuse affected calls
  before sending arguments. Retain the startup permission classification.
- Given a failed reconnect or a proven enqueue failure, report an unsent
  invocation. Given disconnect or timeout after possible delivery, report
  uncertainty. A host observing one discovered tool must be able to tell
  these apart without parsing text. Check received requests separately
  from effects and adapter hooks.
- Given cancellation while reconnecting or queued locally, never start the
  cancelled POST. After handoff, never replay it. Verify denial,
  permitted recovery and result visibility with the real CLI.

Use counted local peers, locked MCP tests and the [iteration validation
plan](../../iterations/I443-mcp-remote-recovery.md#execution-plan).
Update both root READMEs and the Rust client documentation. Keep unmet
acceptance here with the Issue open.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | MCP-004 recover remote MCP sessions before dispatch and preserve per-call delivery evidence without replay |
| Claimed At | 2026-12-30 |
| Source Issue | #1611 |
| Governance Claim PR | #1615 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer authorized #1611. Require independent Agent technical, API and security review, passing CI and a separate delegated decision for each merge. |
| Implementation PR | Not started |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Verify the merged client, counted fixtures, CLI permission path and host outcomes before closing #1611. |

Claim and activation take effect only on the reviewed [#1615](https://github.com/wjhuang88/talos/pull/1615) merge into main.

## Required reads

Read the [report](https://github.com/wjhuang88/talos/issues/1611),
[transport and SSE fixture](../../../crates/talos-mcp/src/client/transport.rs),
[HTTP adapter](../../../crates/talos-mcp/src/client/transport/http.rs),
[tool adapter](../../../crates/talos-mcp/src/client/adapter.rs),
[dispatcher](../../../crates/talos-mcp/src/client/dispatcher.rs) and
[manager](../../../crates/talos-mcp/src/client/manager.rs).
Preserve [I390 handshake checks](../../iterations/I390-rmcp-upgrade.md),
[tool provenance](../../decisions/009-tool-provenance.md) and
[stdio supervision](../../decisions/110-host-supervised-stdio-mcp.md).

## Implementation under review

The [claim merge](https://github.com/wjhuang88/talos/commit/3cea3600999b1ad75dd95e666f62f2d7610b7d1e)
activated I443 on main. The client now shares one bounded recovery per
connection. A fresh handshake and complete tool listing must match the
original identity and the selected definition. Refresh invalidates the
old snapshot before the first page. A cancelled or stale queued call
cannot start a POST. Talos never resends a call that might have reached
the peer, even if the peer reports an expired session.

The [delivery API](../../../crates/talos-mcp/src/client/delivery.rs)
observes one authorized invocation. It leaves the existing result,
permission, provenance and hook interfaces intact. A legacy peer that
rejects initialization can still serve its original session. Its identity
cannot be verified on a replacement. Operators should check the server
before another invocation with an unknown outcome. Both root READMEs
describe the operator steps.

The [I443 evidence](../../iterations/I443-mcp-remote-recovery.md#local-verification)
covers the [counted peer](../../../crates/talos-mcp/src/client/transport/recovery_tests.rs)
and the [CLI](../../../crates/talos-cli/tests/mcp_remote_recovery.rs).
Review remains open through the implementation PR, CI and merged-tree
verification. Record the implementation PR and existing merge SHA in
the closeout.
