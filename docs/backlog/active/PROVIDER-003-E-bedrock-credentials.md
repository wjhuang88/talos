# PROVIDER-003-E Bedrock credentials and final signing

**Status**: In Progress / Claimed (effective on #1639 merge)
**Source Issue**: #1638
**Parent Epic**: PROVIDER-003 / #132
**Selected Iteration**: [I447](../../iterations/I447-bedrock-credentials.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PROVIDER-003-E / #1638, Bedrock credential sources, expiry and final SigV4 admission |
| Claimed At | 2026-12-31 |
| Source Issue | #1638 |
| Governance Claim PR | #1639 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer authorized issue intake and preparation of this proposal on 2026-12-31. The maintainer separately authorized parallel activation, governance merge and offline development. #1639 merged at 90e09f9c after CI #6551 and independent review. |
| Implementation PR | #1643 (design and tests), #1657 (environment signing admission) |
| Last Updated | 2027-01-02 |
| Handoff / Release Condition | Activate only on #1639 merge. Close after verified delivery and reconciliation or record an explicit blocker and handoff. |

The #1639 merge activated I447. Runtime changes require design review. No implementation merge or live AWS calls authorized.

## Outcome and scope

A Bedrock caller can rotate an approved temporary identity without restarting Talos. A request for a different destination cannot use that identity. Preserve explicit environment selection, session tokens, ConverseStream and tool continuation from #1009. Retain the maintained SigV4 implementation and existing signing vectors.

Read [the parent](PROVIDER-003-dynamic-provider-credentials.md), [ADR-107](../../decisions/107-bedrock-converse-boundary.md), [ADR-108](../../decisions/108-provider-authentication-capabilities.md), [B](PROVIDER-003-B-shared-credential-lifecycle.md) and [C](PROVIDER-003-C-final-request-authorization.md). Inspect bedrock_transport.rs, bedrock_endpoint.rs and bedrock_agent_tests.rs before changing behavior.

## Decision gate

Before changing runtime behavior, document and obtain review of source selection, expiry margins, signing time, permissible skew and error classification. Evaluate an explicitly selected local shared credentials profile first. Define trusted selection, path ownership, replacement detection and precedence. Invalid explicit selection must stop without fallback. Do not let repository settings enable a source. Record unresolved sources under #132 rather than claiming the default AWS chain.

No implicit profile, credential_process, metadata discovery, STS calls, SSO, persistent secret storage, real AWS traffic, new signing framework, CI changes or D/G activation. Additional sources require separate policy approval. If B cannot carry a signing identity without exposing it as a bearer or weakening C, stop for design review.

## Acceptance matrix

| ID | Controlled exercise | Expected evidence |
|---|---|---|
| E01 | Existing environment pair, temporary session token, missing or partial pair, approved profile and invalid explicit selection | Legacy success unchanged. Invalid selection makes zero inference calls and reads no fallback source. |
| E02 | Concurrent demand, expiry, replacement during refresh, revocation and shutdown | B coalesces per identity and generation. Separate source, account, service and region. No stale publication or use. |
| E03 | Fixed clock signing vectors and captured synthetic request | Sign the final method, encoded model path, query, headers and serialized body for the selected region and bedrock service. No mutation after signing. |
| E04 | Substitute origin, port, region, model or path. Attempt redirect and withdraw image permission. | C rejects mismatches before credential use. No forwarded authorization or unauthorized dispatch. |
| E05 | Clock jumps, expired identity, access denial, throttling and partial stream | Use bounded monotonic validity and a fresh signature per admitted attempt. No automatic clock adjustment, generic 403 retry, replay of single-use input or replay after delivery. |
| E06 | Cancel a waiter, expire during admission and close the host | Detach the waiter, preserve unrelated callers and prevent new sends. Verify bounded cleanup without promising recall of sent bytes. |
| E07 | Factory and Agent stream with tool continuation and synthetic secrets | Verify redacted errors, traces and exports. Other provider routes never read AWS credentials. |

Use isolated fixtures with synthetic data and controlled clocks. Record test names, request counts, exact commits and residuals. Require independent technical and security review before implementation acceptance.

## Offline design proposal (2026-12-31)

[CI #6551](https://github.com/wjhuang88/talos/actions/runs/52887448626) and independent
review covered the claim. The design remains a proposal. No new source is enabled.

### Source and lifetime

Read the complete environment pair and optional session token on each dispatch.
Keep the compatibility route uncached. An absent expiry is not a renewable
lease. Never invent one. Preserve errors for partial pairs and blank tokens.

Require a trusted host to select one named profile and an owned file outside
the project. Accept only an unambiguous static pair or a session tuple with
explicit expiry. No config expansion, includes, executable helpers, ambient
discovery or fallback. Reject duplicate keys or sections, oversized input,
links, nonregular files and unverifiable ownership or write access. Validate
an opened handle and trusted ancestors. Unsupported platforms stay disabled
pending native permission tests. Treat extended expiry metadata as a distinct
Talos contract. Do not claim general AWS profile compatibility.

Read a bounded snapshot before acquisition and recheck file identity and
contents before admission. Use opaque generations. Never log paths or secrets.
Static pairs stay per-attempt. Isolate expiring tuples by host selection,
source generation, principal, region and service. Retire at the earlier wall
or monotonic bound with a single 60-second margin. Do not extend validity or
mint a token. Refresh requires a new snapshot.

Check the starting generation under the publication gate. A verified change
advances it before another identity is published. Reject stale readers even
if the file later reverts. The last successful handle and path check defines
the observed snapshot. Reject any observed generation change at admission.
An unobserved write may take effect on the next request. Filesystem checks
and network handoff cannot be atomic.

### Final request boundary

C requires issuer and exchange URLs and inserts Bearer. Preserve that path.
Use a closed Bedrock-specific admission path without synthetic OAuth URLs
or caller-supplied signing callbacks. Reject preexisting authorization, signing
headers, host overrides and destination changes before acquisition. Seal POST,
encoded model path, region, service, query, headers and immutable serialized
bytes. Use aws-sigv4 with current wall time for each admitted attempt.

Under B's current-lease check copy only bounded identity fields. Keep the
private signing copy synchronous, clear owned buffers on drop, redact Debug
and errors and mark authorization and session headers sensitive. Review any
upstream library copies separately. Never hold the resolver lock while hashing
the payload, reading files or doing I/O. Recheck generation, image permission,
lease revision, cancellation and deadline before handoff. No recall guarantee.

### Time and failure policy

The test-only signing_window model proposes a maximum five seconds between
sampling signing time and admission, with at most one second of divergence
between the two elapsed clocks. Both limits are inclusive. Reject rollback,
deadline equality and remaining lifetime at or below 60 seconds. Never adjust
the clock from response headers. These are local policy proposals. The model
takes raw expiry to isolate the boundary. In production B must retain the
original monotonic deadline from acquisition and apply the margin only once.

The existing provider loop retries RateLimited, ServerError and NetworkError.
Local clock, age, expiry and destination failures must be terminal, never
NetworkError. Keep cancellation and deadline distinct. A managed session must
not inherit automatic replay for transport failure, skew, denial, throttling
or partial delivery. Preserve the environment route's existing retry policy
for unrelated failures and re-sign every eligible attempt. No redirects.

Review the trusted selector, private tuple representation, time policy and
platform checks before wiring any runtime behavior.

### Review clarification

B currently subtracts 10% of the lifetime, clamped to 1–60 seconds.
For managed Bedrock sessions, propose a private source-specific margin
selected when B constructs the lease. Apply 60 seconds to the original
expiry once, in place of the proportional calculation. Do not pre-adjust
the source expiry or subtract another margin at dispatch. Keep all other
sources unchanged. Test a short lifetime where the policies differ before
enabling managed credentials. This requires review of B and remains unimplemented.

## Environment signing admission (2027-01-01)

#1643 merged at `495629bde373990063716d296a55d2cd65dc9846` after CI #6571
attempt 2 and maintainer authorization. It delivered the design and tests.
The follow-up candidate passes the original absolute deadline through retries
and checks the signing window after image validation. Independent read-only
review found no blocker for this environment-only slice. The 60-second
credential margin remains a test model. Managed B leases, closed C admission,
trusted profile selection and file rotation remain open under #1638.

## Managed profile boundary under review (2027-01-02)

[PR #1657](https://github.com/wjhuang88/talos/pull/1657) merged at
`e981c5a05fd19982a68d05e33505518f28097c3f` after [CI #6622](https://github.com/wjhuang88/talos/actions/runs/53129306029).
That delivery covers environment signing admission only.

The offline prototype selects a lifetime policy once per resolver. Only tests
can select a fixed minute. The production constructors retain proportional
expiry. Keep the managed resolver separate from environment and OAuth contexts.
For a 100-second lifetime, renewal becomes necessary at 40 seconds in the
prototype and 90 seconds in the existing resolver. Reject lifetimes at or
below the fixed margin. Measure from acquisition start even if a read is slow.

Proposed host contract for E01/E02, pending security review:

- Only a trusted host may enroll a source. It supplies one opaque profile,
  account, source and audience tuple. Map the audience to a validated service,
  region and destination outside the resolver. Do not accept these IDs from
  project files. The fixtures verify tuple matching, not the URL mapping.
- A file identity or content change must retire the entire old generation.
  If a read or permission check fails, revoke before returning an error.
  Reject old results even when switching back to the same profile. Never
  fall back to environment credentials after explicit profile selection.
- Serialize generation changes and publication checks. Keep filesystem I/O
  outside the resolver lock. A host must revalidate the observed snapshot
  before signing and recheck its lease after signing. The final handoff cannot
  claim atomicity with filesystem changes.

No file opener, host selector, automatic discovery or AWS endpoint is enabled
by the prototype. Native path and ACL validation, intermediate secret cleanup
and integration with the signed transport remain required before activation.
