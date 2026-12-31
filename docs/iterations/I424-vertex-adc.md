# I424 Vertex ADC integration

> Document status: Complete
> Published plan date: 2026-12-27
> Baseline: 9a07286bf428ae7b7090ad9e9af1dca54171d4b6
> Planned objective: Integrate existing Vertex ADC acquisition with B and C under ADR-108.
> MVP deliverable: A synthetic Vertex stream survives credential rotation while an unauthorized destination receives zero requests.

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
| Authorization Evidence | Maintainer authorized F intake and preparation on 2026-12-27. Parallel activation and governance merge authorized. #1540 merged at 7b39d5ea24283287d72c2aebdb837ed9d587f8b2. The sole maintainer separately authorized #1541 and I424 closeout on 2026-12-31 after independent review and CI #6536. |
| Implementation PR | #1541 |
| Last Updated | 2026-12-31 |
| Handoff / Release Condition | Close #1539 when the verified closeout reaches main. Parent #132 remains open. No release. |

The proposed claim and activation take effect only when [#1540](https://github.com/wjhuang88/talos/pull/1540) merges. No implementation branch before then.

## Selection and dependencies

Select only [PROVIDER-003-F](../backlog/active/PROVIDER-003-F-vertex-adc.md) under #132. Its F01–F08 matrix and required reads govern acceptance. A/B/C are complete. Existing #810 fixtures make this a bounded integration. Preserve I164 and I404 paused, I249 deferred, I277/I302/I318 in Review and I324 decision-blocked. I422 owns prompt work. Preserve I363 and #1534, #1445 and the proposed I423 in #1538. No overlapping Vertex claim found. Shared index edits require merge-time reconciliation. Parallel execution requires explicit approval.

## Ordered delivery

1. After activation, reproduce the existing Vertex stream and both grant exchanges with controlled fixtures. Establish failing controls for source substitution and request encoding. Stop on unresolved policy.
2. Adapt validated ADC acquisition to B with bounded lifetime and isolated identities. Verify F01–F04 before transport integration.
3. Route only the authorized Vertex path through C. Verify F05–F07 including late rejection after replacement and partial streams. Preserve other transports.
4. Verify F08 at public entry points, update user and configuration documentation, collect independent technical/security review and native CI. Record residuals before closeout.

## Planned validation

Run cargo fmt --all -- --check, cargo test --locked -p talos-provider, cargo clippy --locked -p talos-provider --tests -- -D warnings, targeted host tests and repository workspace CI. Run both governance validators and remote Issue reconciliation. Use synthetic material throughout. Keep the iteration in Review if evidence is incomplete. Roll back the integration as a unit if host compatibility fails. Do not silently fall back to weaker credentials.

## Execution record

2026-12-27 — Governance proposal only. Source inspection and existing fixture inventory recorded in the owner. No implementation or runtime acceptance claimed.

### First checkpoint (2026-12-27)

The maintainer authorized parallel activation and development. #1540 merged at 7b39d5ea24283287d72c2aebdb837ed9d587f8b2 after independent governance review and CI #6317. This decision supersedes the pending proposal above. I424 remains active. See the [F02 exchange evidence](../backlog/active/PROVIDER-003-F-vertex-adc.md#f02-exchange-checkpoint-2026-12-27) for the isolated request encoding change and the outstanding metadata policy decision. No completion claimed.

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
