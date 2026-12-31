# PROVIDER-003-E Bedrock credentials and final signing

**Status**: In Progress / Claimed (effective on PR_REF merge)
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
| Governance Claim PR | PR_REF |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer authorized issue intake and preparation of this proposal on 2026-12-31. Parallel activation and merge require a separate decision on PR_REF. |
| Implementation PR | Not started |
| Last Updated | 2026-12-31 |
| Handoff / Release Condition | Activate only on PR_REF merge. Close after verified delivery and reconciliation or record an explicit blocker and handoff. |

This proposal takes effect only when PR_REF merges into main. No implementation branch before activation.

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
