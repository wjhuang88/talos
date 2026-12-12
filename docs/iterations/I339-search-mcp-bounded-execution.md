# Iteration I339: Bounded Hosted MCP Search Execution (SEARCH-001-D2-T4)

> Document status: Complete / Closed
> Published plan date: 2026-11-27
> Planned objective: implement a bounded, inactive-by-default search-scoped MCP execution path; no admission or external traffic.
> MVP deliverable: runnable local-only Rust execution and negative fixtures, with approved dependency and authority boundary.
> Baseline rule: preserve published objective; changed objectives require a new iteration ID.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | ChatGPT / GPT-6.2 |
| Work Slice | D2-T4 / #1039: bounded inactive search-only MCP execution, reviewed dependency seam and local fixtures; no provider registration, live/default traffic or rights grant |
| Claimed At | 2026-11-27 |
| Source Issue | #1039 |
| Governance Claim PR | #1040 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | #1040 activated the claim at `cd0d098f`. #1083 accepted ADR-085 A3. Independent technical review and separate maintainer authorization for #1275 at `5f556a0aab2fd2607ad736c7708c6dea57d0b3ab` are recorded below. |
| Implementation PR | #1059, #1275 |
| Last Updated | 2026-12-12 |
| Handoff / Release Condition | Execution only. No supplier admission, billing or routing change. |

## Published baseline

| Story | Parent | Status At Selection | Depends On | Outcome |
|---|---|---|---|---|
| SEARCH-001-D2-T4 / #1039 | #848 / #624 | Ready | I337 Complete / Closed; ADR-085/090 | Bounded search-only execution capability, not registered |

### Scope and acceptance

- Establish an acyclic dependency and API design before coding. Main talos-mcp has a normal dependency on talos-agent; talos-agent references talos-tools only as a dev-dependency. Verify the complete graph and feature combinations with cargo metadata; do not presume a production cycle. Do not directly introduce a reverse dependency without proving acyclicity. Prefer existing protocol primitives or a narrow reviewed injection boundary; no speculative crate or second protocol stack. An ADR amendment is required if public API/dependency ownership changes exceed the accepted boundary.
- Reuse Streamable HTTP framing/dispatcher as applicable, ADR-090 immutable endpoint/method/path, per-send authority and proxy snapshot. Explicitly disable redirects; no ambient credentials, startup traffic, retry, or public requests. One invocation deadline and explicit finite limits for request count, outbound serialized request bytes, inbound response bytes (per response and cumulative), decoded bytes, SSE events and parser depth. Reject an over-limit request before send; reject advertised oversize early and enforce cumulative streamed-byte limits before appending/allocating the corresponding body buffer, including error responses, absent or false Content-Length, fragmented and encoded bodies. Never collect an unbounded response before checking limits; check decoded expansion before extending decoded buffers. Cancellation and stale authorization stop further logical sends.
- Pinned Exa web_search_exa and Parallel web_search profiles; execute and strictly validate the full initialize → notifications/initialized → tools/list → tools/call lifecycle, including negotiated protocol version, unique request correlation and schema/tool identity. Fail closed on missing or invalid initialization, wrong/duplicate IDs or unexpected state; no compatibility fallback to an uninitialized call. Reject missing/malformed/duplicate/drifted selected descriptors and unauthorized tool selection. Extra advertised tools have no authority; never invoke fetch, research, paid or arbitrary discovered tools. Search-only typed projection with HTTP(S) URL validation and bounded text/results; no arbitrary content or remote tool registration, no result fetch.
- Content-free diagnostic errors, including HTTP/RPC/parse failures; never expose query, raw response, headers, tokens or credentials. Define explicit typed terminal outcomes for invalid input/protocol/version/schema/ID/result, access denial or stale authority, redirects, DNS/connect/TLS/proxy failure, 401/403, 429, other HTTP status including 5xx, request/response/decode/event budget exhaustion, deadline, cancellation and no results; no automatic retry, fallback or billing. Record exact numeric limits and mappings in the implementation design before review. Retain generic MCP compatibility, including stdio; #1033 stdio supervision and #199 generic resilience remain separate.
- Deterministic local-only Rust fixtures for actual execution, full lifecycle ordering and failure, request/response/decode budget boundaries, oversize before buffering (including error bodies and false/missing lengths), fragmented JSON/SSE, malformed/mismatched/duplicate IDs, stale authority, cancellation/deadline, proxy/redirect, forbidden tools/schema, 401/403/429/5xx, typed terminal outcomes and redaction. Reuse I337 fixtures and retain its Completion Commit. No real supplier wire claims.

- Mandatory ADR-090 §5 connection-level enforcement fixtures before protected implementation acceptance: use deterministic injected DNS/resolver and controlled local connection/proxy endpoints to prove the actual resolved and connected address is within approved policy, reject disallowed/private or mixed permitted/disallowed DNS answers and resolution/connection drift, and verify that the immutable approved proxy snapshot governs actual connections, including proxy bypass, unsupported proxy and post-approval environment/configuration changes. Verify no connection to a denied or unapproved target or proxy and no credential leakage, using observed logical sends and connection receipts rather than URL/origin checks alone. No vendor or public network requests; preserve ADR-090's existing permitted proxy semantics and generic MCP behavior. Record actual results and limitations; failure or absent evidence blocks implementation closeout.

### Non-goals

No live vendor requests, default/Auto integration, provider admission, new config/tool schema, payment, permission widening, retry framework, supplier rights conclusion or geography claims. No changes to I331/I337/I335 terminal records. #848/#624 stay Open, E/F/G/I remain gated. #1039 authorizes only this bounded technical outcome after effective claim.

### Planned validation

Before implementation closeout, use the repository-pinned Rust toolchain and run focused fmt/check/clippy/test for all affected crates and feature combinations, followed by the mandatory full-workspace commands `cargo fmt --all -- --check`, `cargo check --workspace --locked`, `cargo clippy --workspace --locked -- -D warnings`, and `cargo test --workspace --locked`. Run additional required native/feature-specific gates, not instead of these commands. Explicitly execute generic MCP compatibility regression tests, including real local stdio initialize/list/call and existing lifecycle/cleanup behavior, and existing HTTP/SSE paths; preserve generic behavior without taking over MCP-002/#1033. Record named tests, commands, exit results, skips and unavailable checks; missing mandatory evidence blocks completion. Both governance validators, applicable native exact-head CI, independent protected Network/API/security review and merge-time CAS are required. Document numeric limits, rollback and outstanding release gates. Zero vendor/public requests in CI for this slice.

### Documentation and rollback

Update owner, operator-facing test/limits reference, derived views; remove isolated execution path to restore unchanged generic MCP and search behavior.

## Iteration inventory and non-overlap

I337 and I335 are terminal; I331 remains terminal source-only. D3-T3b/#957 and #1000 remain externally blocked, Browser/#891 separate. Parallel I324 Git, I334 ARCH-035 and I338 Provider work retain their owners; I324 research PRs #1037 and #1043 merged; I334/#1035 and I338/#1034 remain separately owned. #1041 intake is included unchanged from #1042 in this governance batch to satisfy global reconciliation, without claiming Git implementation. No competing search claim found; repeat live inventory before merge. MCP-002/#1033 intake owns stdio supervision; #199 owns generic resilience. No parent claim or new authorization by draft creation. The claim subsequently became effective at #1040 merge.

## Verification evidence

[CI #5213](https://github.com/wjhuang88/talos/actions/runs/47519231548) passed all 12 jobs on `205cd0f94f06eb7304f4085aaff3472ba62fd946`. Both [Windows](https://github.com/wjhuang88/talos/actions/runs/47519231548/job/145672287218) and [macOS](https://github.com/wjhuang88/talos/actions/runs/47519231548/job/145672287225) passed the fixed-invocation proxy membership test and the real Talos stdio initialize/list/status/exit regression. The proxy fixture replaces selected configuration in memory.

Locked graph inspection on the source tree of `9766061a` against `7d5e2087` covered five target triples. The isolated network feature activated model-only rmcp. SDK coding activated it while default and local-storage omitted it. Windows Desktop already enabled coding/network and gained model-only rmcp. The Windows shell observer alone did not activate it. Native execution evidence is recorded separately above.

### Operator limits and failure handling

Preparation accepts a nonblank query of at most 4096 UTF-8 bytes and a requested result count of 1–20. The 30-second transport deadline starts when execution constructs the transport. Initialize, initialized notification, tools/list and tools/call share a ceiling of four sequential POSTs, 16 KiB per POST and 64 KiB outbound in total. The shared transport allows eight request units for compound hops. A proxy hop consumes the same invocation budget. Redirect allowance is zero. Response limits are 64 KiB per response and 256 KiB per invocation. The decoder bounds SSE events at 32, JSON nesting at 32 and tokens at 8192. Joined SSE data is bounded at 16 KiB per event. Projection admits at most 20 rows and 32 KiB of text, with URL, title and snippet capped at 2048, 512 and 2048 bytes respectively.

A 401 or 403 ends the invocation with an authentication error, 429 with a rate-limit error, and 5xx with an HTTP error. Protocol, schema, tool, result and budget failures terminate the sequence. Cancellation, deadline expiry and loss of authority stop further sends. Authorization is checked at logical send boundaries. An already-started CONNECT/TLS/POST compound hop can finish after revocation. Cancellation after transmission cannot undo remote processing. For rollback, revert the isolated hosted execution change and its model dependency edge in the manifests and locks together, then rerun generic stdio and HTTP/SSE compatibility checks.

Both hosted profiles pin the absence of `outputSchema`. Any declaration, including explicit `null`, fails with `hosted_mcp_schema` during `tools/list`, before the query is sent. The local result projection remains mandatory.

Terminal errors use the following codes. Hosted suffixes below use the `hosted_mcp_` prefix.

| Condition | Suffix |
|---|---|
| Invalid query or requested count, outbound budget exceeded | `invalid_query`, `outbound_limit` |
| HTTP 401/403, 429, other unexpected non-2xx status reaching the status check | `auth`, `rate_limit`, `http_status_<status>` |
| Unexpected success status or malformed protocol, response metadata, version or correlation ID | `invalid_protocol`, `invalid_response_metadata`, `invalid_version`, `invalid_id` |
| JSON depth, token or SSE event budget exceeded | `json_depth`, `json_tokens`, `sse_limit` |
| Tool schema mismatch, RPC failure, tool-reported failure | `schema`, `rpc_error`, `tool_error` |
| Invalid result projection, empty results | `invalid_result`, `no_results` |

Transport errors retain the `search_transport_` prefix. Scope, authority, proxy, address and redirect failures use `invalid_request`, `unauthorized`, `unsupported_proxy`, `address_denied` and `redirect_denied`. Connection failures use `dns_failed`, `connection_refused`, `network_failed` or `request_failed`. Budget, encoding and timeout failures use `request_limit`, `response_limit`, `response_encoding` or `deadline`.

### Source validation and graph provenance

[CI #5244](https://github.com/wjhuang88/talos/actions/runs/47669394398) passed all 12 jobs on `a315f8cd7e1ad35075a4b91a7ad17c19743ce934` against `36923e7584bdeb086480ed340f2afe59c521dbe6`, including native workspace validation and issue/owner reconciliation. The [advisory source review](https://github.com/wjhuang88/talos/pull/1059#issuecomment-7460232446) found no blocking source issue. Authorization and merge-time CAS were still open at that checkpoint.

The historical [macOS graph receipt](https://github.com/wjhuang88/talos/actions/runs/47315352932/job/144982678612) executed the [locked graph assertions](https://github.com/wjhuang88/talos/blob/680edbb278d4e12f3ccf4d5bcdb4878b8e0384e6/scripts/i339_final_graph_receipt.py) at `680edbb2` against `73667070`. The job passed the graph assertions even though the overall workflow failed. This receipt covers five target-specific normal trees, isolated network activation, SDK feature selection and workspace rmcp rows. The later inspection at `9766061a` has no linked execution receipt here. At `3e162eaf` the five-target receipt and two musl target trees passed against `36923e75`. Windows Desktop normal/build/dev trees added only feature-empty rmcp for both architectures. See [PR #1059](https://github.com/wjhuang88/talos/pull/1059) for the commands and [CI #5246](https://github.com/wjhuang88/talos/actions/runs/47735241923) for the 12 native and governance job results. This historical run alone did not establish expanded build or MSRV coverage. Native CI success alone does not establish these results.

## Historical checkpoint after #1059 and before #1275

Implementation #1059 merged at `9673530b93dadc4836155de13c5e4326d04ceba6`; reviewed candidate `00c72f99b18ffd840a6eb1daf9b4dc1cb2a4d2c7`, integrated baseline `7014ea6f371d57bce5a36053e31861955aa51430`. [Native CI](https://github.com/wjhuang88/talos/actions/runs/48476362675) 12/12 and [expanded validation](https://github.com/wjhuang88/talos/actions/runs/48476390748) 5/5 passed, including strict Clippy. Maintainer limited platform acceptance to configured compilation targets; additional graph targets are not build claims. MSRV evidence is limited to tools/network. Maintainer authorized single-maintainer merge conditional on current-head review. [Copilot review](https://github.com/wjhuang88/talos/pull/1059#pullrequestreview-6274114182) was COMMENTED, not formal APPROVE. The merge occurred before a separately formatted independent verdict was recorded. [Retrospective request](https://github.com/wjhuang88/talos/pull/1059#issuecomment-7628197336) is a comment, not a formal review. Administrative review must reconcile this evidence without backdating approval. Keep #1039 non-terminal until the review and owner-first closeout are complete. No supplier admission or default routing change.

## Completion evidence

Completion Commit: 58c26fd9024629b9fc8f4e750be638ab9c57b588

The independent Agent review of #1059 found one blocking descriptor validation gap. [#1275](https://github.com/wjhuang88/talos/pull/1275) rejects any declared `outputSchema` before sending the query. Reviewer `review1059` approved the correction at `5f556a0aab2fd2607ad736c7708c6dea57d0b3ab` after checking the parent and full tree. The maintainer separately accepted that technical review and authorized the single-maintainer merge with the expected head. The review is recorded in the PR description. No GitHub approval or retroactive approval of #1059 is claimed.

[CI #5587](https://github.com/wjhuang88/talos/actions/runs/48925641828) passed 12/12 jobs. Close #1039 only after this record lands on main. #848 and #624 remain open for separate admission decisions. Neither provider is enabled by default or approved for live traffic.

### Final verification

Rust 1.99.0 local commands exited 0 on the tree published in #1275.

- `cargo test --locked -p talos-tools --no-default-features --features network --lib` passed 533 tests with none ignored. The 14 hosted search tests include `hosted_search_rejects_unpinned_output_schema_before_call` (two profiles × three declarations, exactly three POSTs) and `hosted_search_both_profiles_exact_four_posts_and_projection` (four POSTs when absent).
- `cargo clippy --locked -p talos-tools --no-default-features --features network --lib --tests -- -D warnings` passed.

The [macOS preflight](https://github.com/wjhuang88/talos/blob/5f556a0aab2fd2607ad736c7708c6dea57d0b3ab/scripts/release_preflight.sh#L45-L48) in CI #5587 passed workspace fmt, locked check, strict Clippy and locked tests. Generic MCP coverage includes `mock_stdio_roundtrip_tools_list_and_call` and `legacy_sse_discovered_and_explicit_endpoints_support_tools`. Workspace results are from CI. The earlier expanded graph and MSRV checks apply to #1059 only. No additional platform or live vendor compatibility is inferred.
