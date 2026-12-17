# I391 Confirm each HTTP 302 before a tool follows it

Status: Active on merge of #1398

[TOOL-031](../backlog/active/TOOL-031-redirect-confirmation.md) under [#1389](https://github.com/wjhuang88/talos/issues/1389) covers ordinary tool calls. Claim and activation take effect only upon the reviewed merge of #1398.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | TOOL-031 require fresh user confirmation for each HTTP 302 in ordinary network tools |
| Claimed At | 2026-12-17 |
| Source Issue | #1389 |
| Governance Claim PR | #1398 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1398](https://github.com/wjhuang88/talos/pull/1398) requires independent technical, permission, security and API review, applicable checks and a separate maintainer decision. The implementation needs its own review and decision. |
| Implementation PR | Not started |
| Last Updated | 2026-12-17 |
| Handoff / Release Condition | Demonstrate zero requests to the next destination until the user confirms that hop. |

## Inventory and dependencies

At [4b76b328](https://github.com/wjhuang88/talos/commit/4b76b3281fa60db8ab00acfcee4f665ac9cc891e) the inventory covers 382 iteration files. Keep I164 paused and I249 Planned and deferred. I277, I302 and I318 remain in Review for visual, Windows and physical keyboard evidence. Keep I324 active with its Git production decision blocked. Retain I334 with the SDK owner (#1381), I340 with the provider owner (#1089), I359, I360 and I362 with Computer and I363 with Git. I389 retains system downloads (#1396) and I390 owns the rmcp upgrade (#1397). Neither owns the three ordinary HTTP clients. No separate Blocked header. The I329 rights follow-up remains blocked. No other open PR owns the tool redirect decision.

## Deliverable and verification

After activation, implement [the decision](../decisions/139-tool-redirect-confirmation.md) for the existing [three tools](../backlog/active/TOOL-031-redirect-confirmation.md#acceptance). The operator can approve one HTTP 302 in Talos, observe exactly one request at the next origin and reject another redirect. A surface without a fresh human decision returns a bounded error with no follow-up request or write.

1. Reproduce the existing automatic redirect in the ordinary HTTP and recoverable save tests. Cover the three built-ins, timeout overrides, plain and recoverable saves, credential handling, redirects in sequence, stale decisions, cancellation, changed files and a direct success. Count requests and inspect file contents. Exercise the production permission pipeline with Auto on, off and a broad allow. Denial and untrusted responses must never send the next request.
2. Exercise actual interactive routes and headless denial. Preserve tool schemas, existing defaults for unrelated tools, final hooks, policy revisions, workspace boundaries, recovery safeguards, time and byte limits. Verify that protected wire values are absent from the redirect prompt, diagnostics, logs, transcripts and tool output. Recheck that [GitHub downloads](../decisions/138-github-bundle-delivery.md) have no tool prompt.
3. Update both READMEs, [architecture](../reference/ARCHITECTURE.md) and applicable permission and client guides. Run pinned format, locked affected tests, strict Clippy, MSVC cross-checks with tests, full workspace preflight, both governance validators and native CI. Require independent permission, security and API review of the implementation and a separate maintainer decision.
4. On failure retain or restore a stop before the redirect. Never reinstate automatic 302 following as a fallback. No provider, search, Browser, MCP transport or Bundle policy changes, new system dependency, release or tag.
