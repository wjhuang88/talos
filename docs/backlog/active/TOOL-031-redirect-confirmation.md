# TOOL-031 Confirm a tool's HTTP 302 before the next request

Status: Complete

Completion Commit: 79dbe4e6ebc1bdd1d5d2f9dde4a73a7f5934f31e

Source: [#1389](https://github.com/wjhuang88/talos/issues/1389)

Type: Product and permission Story

Parent Epic: None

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

## Requirement

An operator who allows a model to call `fetch_url`, `http_request` or `save_url` must see a fresh decision before the tool follows an HTTP 302. The original clients followed a 302 under the first invocation. The [implementation rehearsal](../../iterations/I391-confirm-http-redirect.md#local-rehearsal) checks both dispatch and refusal.

The host owns the decision. A URL, model response, initial tool approval or permissive automatic mode cannot answer it. Show the original and proposed destination, any change of origin or method, and relevant data or file effects. Redact credentials and sensitive query values. Bind approval to the full resolved destination, effective method, payload, tool invocation and current policy. Expire it on use, cancellation, change or timeout. Keep destination checks, request limits and write permissions in force.

## Acceptance

| Situation | Expected behavior |
|---|---|
| Same-origin, relative or cross-origin 302 | Pause before contacting the next destination. Show the resolved change. A fresh user confirmation allows only that hop. |
| Another redirect, stale answer or different operation | Repeat the decision for each 302. Reject replay or a changed request. Preserve the configured hop limit. |
| Denied destination, sensitive headers, unsafe replay or a disallowed scheme | Stop without sending the redirected request. User consent cannot waive mandatory checks. Never forward credentials to another origin. |
| Rejection, cancellation, timeout, missing prompt or noninteractive request | Stop before the next request and before writing the destination. Preserve any existing file. |
| A direct success or a system-owned official download | No tool redirect prompt. [Official Bundle delivery](PLUGIN-002-official-bundle-delivery.md) owns its GitHub route independently. |

## Decisions and verification

[I391](../../iterations/I391-confirm-http-redirect.md) and [ADR-139](../../decisions/139-tool-redirect-confirmation.md) define the permission contract and validation. [Claim #1398](https://github.com/wjhuang88/talos/pull/1398) took effect at `cbfc0796`.

Before activation, define how each interactive client obtains and correlates the decision, how automation reports a required decision, how method changes and other redirect codes interact, and how to preserve the public tool API. Keep provider authentication, search transports, browser navigation, third-party integrations and system requests with their own owners. Require independent permission, security and API review.

Use controlled HTTP fixtures and count requests at both destinations, including two successive redirects. Test rejection and approval through actual host permission handling. Check logs, previews, transcript and final errors for sensitive values. Verify the file identity before and after a declined save. Run locked affected-crate tests, workspace preflight, applicable native CI and both governance validators. Update both READMEs and client permission documentation when behavior ships.

## Required Reads

Read [collaboration](../../sop/AGENT-COLLABORATION.md), [permission triage](../../decisions/069-model-first-permission-triage.md), [ordinary HTTP tests](../../../crates/talos-agent/src/tests/ordinary_http_auto.rs), [save tests](../../../crates/talos-agent/src/tests/save_url_auto.rs) and the [fetch](../../../crates/talos-tools/src/fetch_url.rs), [request](../../../crates/talos-tools/src/http_request.rs) and [save](../../../crates/talos-tools/src/save_url.rs) implementations. Use a separate effective implementation claim.

## Acceptance on 2026-12-18

[I391 verification](../../iterations/I391-confirm-http-redirect.md#acceptance-on-2026-12-18) at [`79dbe4e6`](https://github.com/wjhuang88/talos/commit/79dbe4e6ebc1bdd1d5d2f9dde4a73a7f5934f31e) covers fresh approval or refusal on each HTTP 302, denial without an interactive route, both save paths, private input handling and the separate system download policy. The user can decline an unexpected origin before the next request.
