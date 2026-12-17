# I391 Confirm each HTTP 302 before a tool follows it

Status: Complete

Completion Commit: 79dbe4e6ebc1bdd1d5d2f9dde4a73a7f5934f31e

[TOOL-031](../backlog/active/TOOL-031-redirect-confirmation.md) under [#1389](https://github.com/wjhuang88/talos/issues/1389) covers ordinary tool calls. The [claim](https://github.com/wjhuang88/talos/pull/1398) took effect at [cbfc0796](https://github.com/wjhuang88/talos/commit/cbfc0796e829e2d7e05732bce288313d7ec1845e).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | TOOL-031 require fresh user confirmation for each HTTP 302 in ordinary network tools |
| Claimed At | 2026-12-17 |
| Source Issue | #1389 |
| Governance Claim PR | #1398 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Claim review](https://github.com/wjhuang88/talos/pull/1398#issuecomment-7804222488) and [maintainer decision](https://github.com/wjhuang88/talos/pull/1398#issuecomment-7812135286) cover #1398 at `cbfc0796`. [#1404](https://github.com/wjhuang88/talos/pull/1404) passed [independent permission, security and API review](https://github.com/wjhuang88/talos/pull/1404#issuecomment-7817112592), [native CI](https://github.com/wjhuang88/talos/actions/runs/50130779884) and [five Kit builds](https://github.com/wjhuang88/talos/actions/runs/50130779857). The [maintainer decision](https://github.com/wjhuang88/talos/commit/79dbe4e6ebc1bdd1d5d2f9dde4a73a7f5934f31e) covers the verified merge. |
| Implementation PR | #1404 |
| Last Updated | 2026-12-18 |
| Handoff / Release Condition | Merged and verified under #1404. Continue to require a separate human decision at every HTTP 302. |

## Inventory and dependencies

At [4b76b328](https://github.com/wjhuang88/talos/commit/4b76b3281fa60db8ab00acfcee4f665ac9cc891e) the inventory covers 382 iteration files. Keep I164 paused and I249 Planned and deferred. I277, I302 and I318 remain in Review for visual, Windows and physical keyboard evidence. Keep I324 active with its Git production decision blocked. Retain I334 with the SDK owner (#1381), I340 with the provider owner (#1089), I359, I360 and I362 with Computer and I363 with Git. I389 retains system downloads (#1396) and I390 owns the rmcp upgrade (#1397). Neither owns the three ordinary HTTP clients. No separate Blocked header. The I329 rights follow-up remains blocked. No other open PR owns the tool redirect decision.

## Deliverable and verification

After activation, implement [the decision](../decisions/139-tool-redirect-confirmation.md) for the existing [three tools](../backlog/active/TOOL-031-redirect-confirmation.md#acceptance). The operator can approve one HTTP 302 in Talos, observe exactly one request at the next origin and reject another redirect. A surface without a fresh human decision returns a bounded error with no follow-up request or write.

1. Reproduce the existing automatic redirect in the ordinary HTTP and recoverable save tests. Cover the three built-ins, timeout overrides, plain and recoverable saves, credential handling, redirects in sequence, stale decisions, cancellation, changed files and a direct success. Count requests and inspect file contents. Exercise the production permission pipeline with Auto on, off and a broad allow. Denial and untrusted responses must never send the next request.
2. Exercise actual interactive routes and headless denial. Preserve tool schemas, existing defaults for unrelated tools, final hooks, policy revisions, workspace boundaries, recovery safeguards, time and byte limits. Verify that protected wire values are absent from the redirect prompt, diagnostics, logs, transcripts and tool output. Recheck that [GitHub downloads](../decisions/138-github-bundle-delivery.md) have no tool prompt.
3. Update both READMEs, [architecture](../reference/ARCHITECTURE.md) and applicable permission and client guides. Run pinned format, locked affected tests, strict Clippy, MSVC cross-checks with tests, full workspace preflight, both governance validators and native CI. Require independent permission, security and API review of the implementation and a separate maintainer decision.
4. On failure retain or restore a stop before the redirect. Never reinstate automatic 302 following as a fallback. No provider, search, Browser, MCP transport or Bundle policy changes, new system dependency, release or tag.

## Local rehearsal

On 2026-12-18, a Linux TUI in an isolated network namespace used a local model and HTTP proxy. The proxy received the initial request after its own permission check. It returned a cross-origin 302 and then a relative 302. The proxy saw three requests with two approvals and two requests when the second redirect was denied. The private query marker and redirect body were absent from the terminal, local profile and model traffic. The headless print control stopped at initial permission. An agent fixture with initial Allow and no interaction reached the first server only.

The interactive Runtime SDK exercised the same destination twice. An observed approval followed by denial stopped at the second prompt. An unattributed legacy reply stopped at the first. The terminal adapter rejected a late answer after cancellation. The readline REPL's standard inventory has no HTTP tools. A real REPL request returned tool unavailable with zero requests. Keep that inventory intact.

The agent proxy tests cover timeouts, Auto enabled and disabled, broad Allow, policy and session changes, the final hook, plain saves and recoverable overwrites. Replacing the file during a prompt stopped both save paths before a second request. The original and replacement bytes remained intact. The transport tests check header removal, unsafe replay, destination parsing and limits. These tests use development fixtures. The runtime requires no external network tool or interpreter.

Existing proxy inheritance and independent DNS resolution remain limitations. The operator may see only the origins of a sensitive URL and should decline an unexpected destination.

## Acceptance on 2026-12-18

Candidate `80f6da26` merged at [`79dbe4e6`](https://github.com/wjhuang88/talos/commit/79dbe4e6ebc1bdd1d5d2f9dde4a73a7f5934f31e). The merge tree matched the local rehearsal. The initial reconciliation check lacked [the Review record](https://github.com/wjhuang88/talos/issues/1389#issuecomment-7817111000). After synchronization the same commit passed all applicable checks. Independent review and the maintainer decision are recorded in the claim.

Local preflight passed 6,223 tests with one existing ignore. Strict Clippy, MSVC cross-compilation including tests and both governance checks passed. In the interactive test two approvals produced three requests. Rejecting the second hop produced two. Headless denial produced zero. The six GitHub Releases transport tests passed. All five downloaded Test Kit archives and ten members matched the build records. The isolated Linux Kit passed nine positive and nine negative inputs.

Retain the existing proxy and DNS limitations above. This closes the ordinary HTTP 302 scope in #1389. [Official package downloads](../decisions/138-github-bundle-delivery.md) keep their independent host rules.
