# PROVIDER-003-F Vertex ADC integration

**Status**: Complete / Closed
**Source Issue**: #1539
**Parent Epic**: PROVIDER-003 / #132
**Selected Iteration**: [I424](../../iterations/I424-vertex-adc.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PROVIDER-003-F / #1539, existing Vertex ADC sources through shared leases and final admission |
| Claimed At | 2026-12-27 |
| Source Issue | #1539 |
| Governance Claim PR | #1540 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer authorized F intake and preparation on 2026-12-27. Independent Agent governance review and CI #6317 passed on 019b87b20cb99ebaed18a058d9c256d7d93be388. The sole maintainer authorized parallel activation, governance merge and development. #1540 merged at 7b39d5ea24283287d72c2aebdb837ed9d587f8b2. The sole maintainer separately authorized #1541 and I424 closeout on 2026-12-31 after independent review and CI #6536. |
| Implementation PR | #1541 |
| Last Updated | 2026-12-31 |
| Handoff / Release Condition | Close #1539 when the verified closeout reaches main. Parent #132 remains open. No release. |

The proposed claim and activation take effect only when [#1540](https://github.com/wjhuang88/talos/pull/1540) merges. No implementation branch before then.

## Outcome and authority

A user selecting Vertex with an approved ADC source can stream a response across token expiry without restarting Talos. Concurrent requests share a refresh. A project cannot redirect the credential, select another account or enable metadata. Keep AI Studio keys and existing static provider behavior unchanged.

Read [ADR-108](../../decisions/108-provider-authentication-capabilities.md), [B](PROVIDER-003-B-shared-credential-lifecycle.md), [C](PROVIDER-003-C-final-request-authorization.md) and the [parent](PROVIDER-003-dynamic-provider-credentials.md). A is accepted, B shipped in #1034 and C in #1089. Preserve #810 Gemini behavior. No new auth selector, secret persistence, external accounts, executable helpers, interactive login, signing framework or D/E/G work.

## Protocol baseline and limits

At `9a07286bf428ae7b7090ad9e9af1dca54171d4b6`, gemini_auth.rs resolves explicit files, then the well-known file, with metadata opt-in. VertexTokenSource holds a private cache lock across refresh. gemini_transport.rs attaches a bearer before shared HTTP dispatch and treats 401 and 403 as terminal. C's Sender is private. Introduce only the narrow internal bridge required for Vertex. B owns cache, cancellation coordination and revisions. C owns final destination checks and attempt accounting. F supplies bounded exchanges, source identity and Gemini response adaptation. Do not stack retry loops or retain a second bearer cache.

Compare [ADC discovery](https://cloud.google.com/docs/authentication/application-default-credentials), [service account exchange](https://developers.google.com/identity/protocols/oauth2/service-account) and [refresh grants](https://developers.google.com/identity/protocols/oauth2/web-server#offline). Google documents form encoding. The existing JSON mock proves local behavior only. Capture both grant types using a strict form parser and synthetic keys before changing serialization. Do not retry with another encoding or claim live interoperability.

## Acceptance matrix

| ID | Controlled fixture | Required observation |
|---|---|---|
| F01 | Explicit, well-known, missing and malformed files, project override | Preserve source precedence. Invalid explicit selection terminates with zero fallback. A rejected route performs zero acquisition and zero inference. |
| F02 | Authorized user and service account against synthetic exchange | Verify form content type, decoded fields including escaped values, JWT audience, scope and lifetime. Pin the exchange. Reject redirect, invalid token, oversized body and expired response without caching. |
| F03 | Metadata disabled, opted in, spoofed flavor and redirect | Zero metadata traffic by default. Require fixed destination, no proxy or host override and Google flavor on request and response. Never forward bearer to metadata. |
| F04 | Parallel callers, fake clock, replacement, revocation and shutdown | One acquisition per concurrent miss. Separate account, source, resource and generation. Cancel one waiter without cancelling others. No stale publication or cache use after invalidation. |
| F05 | Actual Vertex stream with controlled origin and substituted project, location, model, port or redirect | Observe one authorized POST to the enrolled resource. Reject substitutions before sending credentials. Strip no required Gemini fields. Capture zero redirected requests. |
| F06 | Delayed L1 401 after L2, repeated 401, 403 and mixed transport failures | L2 survives. At most one eligible recovery within C's budget. No retry for 403, single-use body or after response delivery. |
| F07 | Cancel or expire during acquisition, admission, backoff and stream | Stop local work within deadline and prevent another send. Do not promise recall of admitted bytes. No synthetic secrets in errors, logs, history or exports. |
| F08 | Factory and host route with Vertex, AI Studio and unrelated static provider | Verify end-to-end stream, missing credentials, legacy precedence, tool continuation and cancellation. No ADC access on static routes. |

## Evidence and residuals

Use loopback fixtures, a fake clock and isolated environment. Never read a developer's ADC or contact Google in CI. Preserve bounded file and response sizes. Exercise the existing metadata, assertion, refresh cancellation and redirect fixtures. Record failing controls and restored passes with counts and exact commits. Block on any authority ambiguity or need to widen B/C, and obtain a separate decision before expansion. Keep #132 open.

## F02 exchange checkpoint (2026-12-27)

The existing 15 Gemini authentication tests passed before modification. Both updated exchange tests rejected the original JSON POST against form-only fixtures. Switching only the file-source POST to reqwest form encoding passed 87 Gemini-related tests, including the factory and actual Agent rounds. The service-account test decodes the assertion from the captured request. The user fixture verifies that reserved characters survive decoding. The locked offline Provider suite passed 387 unit tests, 57 integration tests and 2 doctests. No live Google endpoint was tested.

This review covers exchange encoding only. B/C integration, all remaining acceptance and final independent security review remain open. The opt-in metadata source uses a fixed link-local HTTP endpoint. C validates HTTPS issuer, exchange and inference URLs. Preserve both constraints and the current metadata path pending a separate policy decision. Do not substitute an invented HTTPS identity or weaken global URL checks. No configuration migration, cache replacement or 401 replay is included in this checkpoint.

## Destination binding checkpoint (2026-12-29)

Draft #1541 binds the generated Vertex URL to the credential profile before token
acquisition. A loopback test changes the path and expects zero POSTs. The file OAuth
client disables automatic retries and proxies. Vertex inference also bypasses proxies.
Shared resolver integration, final admission, recovery and metadata policy remain open.

## File-backed integration (2026-12-29)

Draft #1541 connects file ADC to B's shared resolver and C's final admission checks.
Each transport owns one context. Clones share a lease and independent transports use distinct bindings.
The Gemini retry loop spends one existing credit for a buffered 401 recovery under
[RFC 6750 §3.1](https://www.rfc-editor.org/rfc/rfc6750.html#section-3.1).
A stale response cannot invalidate a replacement lease. Loopback tests cover cancellation,
late 401 ordering, repeated rejection, exhausted budgets and successful SSE continuation.

At 03fdfd08 with only the new response tests, 88 Gemini tests passed and two failed.
Duplicate metadata flavor headers and duplicate token fields were accepted.
Require one Google flavor and deserialize named fields before publishing a token.
The opt-in link-local metadata path remains separate pending a policy decision.
No live Google validation, independent security acceptance or completion claimed.

## Independent review and remediation (2026-12-30)

The maintainer authorized independent read-only review of #1541 and retained the
opt-in fixed HTTP metadata path. Unified metadata admission is deferred. The HTTPS
policy for the shared sender remains unchanged.

Review of e2ee216e identified three blockers. F06 violated ADR-051 for ephemeral
images. With only the new controls applied, Vertex 401 sent two POSTs and transient
failures sent three on Vertex and AI Studio. The shared Gemini loop now gives these
requests zero retry credits. Ordinary calls retain their configured budget.
F07 now checks cancellation and deadline after encoding and before OAuth handoff.

F04 introduces an optional factory owner handle. Closing stops lazy initialization,
signals active dispatch and awaits file refresh termination or reports incomplete
shutdown. A timed-out close can be retried without reopening admission. The metadata
path checks closure before inference and clears its token cache on shutdown.
Existing CLI and Desktop callers still use the original factory. Factory coverage
does not establish that either host awaits shutdown. Keep #1539 in review.

## Host integration checkpoint (2026-12-30)

The CLI now retains the Vertex owner across print, inline, RPC, interactive,
Computer and TUI execution. Computer cancellation leaves the owner outside the
cancelled future. TUI initialization errors retire the session. Replacement waits
for retirement and retains an incomplete credential shutdown for retry. Desktop
closes the configured profile before executor teardown and the terminal receipt.
Injected model ownership is unchanged.

The merge with main at 5a628f34 preserves the shared image disclosure check.
File ADC evaluates disclosure outside the resolver lock after bearer attachment
and before the final lease check. Direct dispatch rechecks deadline and metadata
closure after the disclosure callback. Ephemeral images use zero retry credits.

Local pre-sync CLI provider and transition checks passed (18 tests). Desktop
feature validation and final cross-platform acceptance require exact-head CI.
Keep the PR in review. No live Google calls or implementation merge authorized.

## Verified merge (2026-12-31)

Completion Commit: ee5a8194adac529f0a7bfec73f0aadbd33a9317a

[Implementation #1541](https://github.com/wjhuang88/talos/pull/1541) merged the reviewed
head `7bc3183ceb829eb4fc536b4b9037c46d1c42eec9`. The resulting tree matched
the local trial merge against `658ca8c8`. This decision supersedes earlier draft
and pending authorization notes. Independent read-only Agent review found no
blockers. Additional per-field destination substitution tests remain a suggestion.

[CI #6536](https://github.com/wjhuang88/talos/actions/runs/52873487722) passed
17 jobs with testkit skipped. Desktop ran the owner shutdown test on Linux
(137 passed), macOS (137) and Windows (131). macOS preflight passed the CLI
shutdown test and the plugin assertion that failed in #6520. The cause of
that earlier plugin failure remains unknown.

File-backed Vertex ADC uses shared leases and final request admission.
Image revocation during exchange or after bearer attachment produced zero
inference requests in synthetic tests. CLI and Desktop await configured owner
shutdown. Metadata remains separately opt-in at its fixed link-local endpoint.
No live Google calls, new credential sources or D/E/G activation. The parent
#132 remains open.
