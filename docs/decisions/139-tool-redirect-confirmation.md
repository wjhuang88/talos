# ADR-139 Confirm a tool's next HTTP 302 destination

Status: Proposed in [#1398](https://github.com/wjhuang88/talos/pull/1398) for [TOOL-031](../backlog/active/TOOL-031-redirect-confirmation.md) / [I391](../iterations/I391-confirm-http-redirect.md) under [#1389](https://github.com/wjhuang88/talos/issues/1389). Effective only on the reviewed governance merge.

## Decision

An initial approval of `fetch_url`, `http_request` or `save_url` cannot identify a target supplied later by a server. After an HTTP 302, stop the tool before the next request. The user can authorize one exact hop. This applies to relative URLs and same-origin redirects too. Repeat for each subsequent 302. Keep [system-managed downloads](138-github-bundle-delivery.md), provider requests, Browser, search transports, MCP connections and third-party implementations with their existing owners.

## Transport

Disable library redirect following in all three clients, including the fetch timeout override and both save paths. Resolve one unambiguous Location against the current URL. Reject malformed locations, credentials in the authority, non-HTTP schemes, HTTPS downgrades and destinations blocked by policy or the existing address checks. Keep the configured redirect cap and a shared request budget. An override must never reset the hop limit. A client construction failure, including a missing system CA store as reproduced in [I390](../iterations/I390-rmcp-upgrade.md), must leave network access unavailable with a safe tool error. Never disable TLS validation.

Use the existing [reqwest 0.13.4](https://docs.rs/reqwest/0.13.4/reqwest/redirect/index.html) and [tower-http 0.6.11](https://docs.rs/tower-http/0.6.11/src/tower_http/follow_redirect/mod.rs.html) method behavior within safe replay limits. A 302 converts POST to GET and drops the body and entity headers. Keep GET and HEAD without a payload. Reject unsafe replay. Strip caller headers on origin change and never synthesize a Referer. Other supported redirects (301, 303, 307 and 308) keep the existing method semantics and limits subject to destination checks and safe replay. They cannot bypass a pending 302 decision or silently send credentials to a new origin. Direct success keeps the original flow. The configured proxy and independent DNS resolution remain existing limitations. Make no claim of full destination isolation.

## Human decision

- Keep the pending operation in trusted host memory. Correlate a fresh, single-use request with the precise invocation, current session and policy revision, resolved target, method, headers, body and any file effect. The tool owns the actual bytes. A presentation string, model argument or reusable session grant cannot substitute for this binding.
- Before user interaction, check deterministic policy and the invocation's permission context. Recheck them and the final permission hooks before dispatch. Neither broad allow, a model assessment nor a previous human answer can authorize the next destination. Keep the ordinary first-request decision intact. Never grant future requests from this prompt.
- Display the current and proposed destinations, origin change, method change, body disposition and file effect. Use a bounded, escaped projection with sensitive URL components and header values removed. Keep private Location values out of logs, controller events, model input, responses, error text and history. Never turn a rejected redirect body into a normal tool result.
- The CLI terminal, TUI and interactive Runtime hosts use the existing permission prompt and its correlated response channel. Require a fresh human action on that request. Auto must delegate this decision to the interactive handler without consulting the model. Explicit cancellation, denial, absent interaction, stale responses, timeout, lost channels and legacy unattributed choices stop the operation. A response labelled as persistent on an invocation-only surface can authorize at most this one hop. Never install a grant. Noninteractive clients receive a short confirmation-required error.
- Preserve the public tool schema and existing entry points. Use an additive, default-deny path for hosts lacking the capability. The permission pipeline supplies authority only to an admitted registered instance. Handle prepared recoverable saves as well as ordinary execution. Keep all file effects after successful download and existing write authorization. Check destination identity again and preserve prior bytes on refusal. A redirect decision grants no filesystem authority.

## Verification and rollback

Use the [iteration checks](../iterations/I391-confirm-http-redirect.md#deliverable-and-verification) and [ADR-069](069-model-first-permission-triage.md) denial rules. Explicitly prove that two consecutive redirects need two distinct answers, even with Auto enabled. Keep any unverified path closed before sending a redirected request.
