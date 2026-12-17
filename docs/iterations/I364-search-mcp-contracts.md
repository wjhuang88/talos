# I364 Hosted MCP supplier contracts

Status: Complete

SEARCH-001-D2-T5 / #1287 under #848 and #624. Claim and activation take effect together only upon governance merge to main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | ChatGPT / Codex |
| Source Issue | #1287 |
| Work Slice | Offline supplier-specific request, descriptor and terminal result conformance for inactive hosted search |
| Claimed At | 2026-12-12 |
| Governance Claim PR | #1288 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Effective via #1288, merge `a7ec788deae60bb856cc2baf78c6629cf846ece9`; CI #5649. Protected implementation review remains required. |
| Implementation PR | #1293 (Merged) |
| Completion Commit | `937fb17aa8b9ee4d4044fc68f833469adf23d519` |
| Last Updated | 2026-12-15 |
| Handoff / Release Condition | Accepted offline suite with protected review and completion commit, or explicit release with unresolved wire evidence recorded on #848. |

## Selection

At main 1c5c086, I337 and I339 are complete. Their fixtures and bounded executor are prerequisites. The [contract comparison](https://github.com/wjhuang88/talos/issues/848#issuecomment-7645474618) identifies a request mismatch independent of supplier rights. Select this Ready slice for one offline implementation PR before any live qualification. Keep I249 deferred, I302 and I318 in review, I324 native evidence outstanding, I329 Bing gates unchanged, I334 and I340 with their owners, and I359/I360/I362 computer qualification and I363 Git approval separate. No open PR owns this scope.

## Ordered acceptance

1. Pin dated official source references per supplier and field. Separate documented arguments, synthetic descriptors and unknown wire envelopes. Retain the I337/I339 synthetic baseline. No synthetic fixture establishes supplier admission.
2. Exercise the existing prepared execution path with loopback capture. Compare the exact Parallel web_search arguments (objective and search_queries) against a reviewed fixture. Verify Exa independently. Reject crossed profiles, ambiguous tools, pagination, schema drift and unsupported outputSchema before tools/call. Unknown real contracts stay disabled.
3. Assert typed URL/title/snippet bounds and malformed, oversized and unknown terminal rejection. Preserve protocol/version/session checks, immutable endpoint including query, proxy and authority checks, deadlines, finite budgets, no retry, no remote instruction execution and no result fetching. Count zero external sends.
4. Run pinned cargo fmt --all -- --check, cargo test --locked -p talos-tools and cargo clippy --locked -p talos-tools --all-targets -- -D warnings. Require exact-head CI, independent Network/API/security review and separate acceptance. Record source gaps and results in the story and #848.

## Limits and rollback

Keep ADR-085 A3, dependencies, public schema, configuration, Network/Auto and README defaults unchanged. No live observation, outreach, billing, provider registration or geographic qualification. Document fixture limits in the search reference. If fixture drift risks false admission, revert the isolated implementation and retain strict I339 rejection. Escalate any authority expansion through change control. #848 and #624 remain open.

## Execution evidence (historical development record)

Documentary negative fixtures in hosted_mcp.rs distinguish published argument shapes from pinned synthetic descriptors. Parallel: https://parallel.ai/learn/web-search-mcp (2026-11-23); Exa: https://github.com/exa-labs/exa-mcp-server/blob/54b04a646d08d8b4d9ec7a480ff5333621ff9958/src/tools/webSearch.ts. These are not captured wire schemas. No production contract change, external requests, or admission. Positive supplier-specific loopback execution is implemented with synthetic descriptors and terminal envelopes; CI verification and real terminal qualification remain pending.

The test-only documentary fixture path reuses prepared execution, bounded encoding, exact descriptor comparison and local TCP receipts. It uses a synthetic terminal envelope; actual supplier terminal mapping remains unqualified. Production builds retain the original fixed schema and query-only request.

The documentary Parallel path also exercises crossed tool identity, baseline schema substitution, schema drift, unpinned outputSchema, extra tools and pagination; each must stop at three local POSTs without sending the query. No supplier endpoint is used.

### Terminal source delta

Exa source at the same pinned commit: https://github.com/exa-labs/exa-mcp-server/blob/54b04a646d08d8b4d9ec7a480ff5333621ff9958/src/tools/searchNotes.ts. `structuredNotices.enabled` defaults to false; `withSearchNotices` returns the original text result when notices are absent and only adds structuredContent when notices are present and the flag is enabled. The default source path is therefore incompatible with the existing typed projection. This is source evidence, not proof of deployed configuration. Parallel's documented JSON payload does not establish the outer MCP envelope. The loopback text-result refusal tests use documentary synthetic envelopes, assert four POSTs and no follow-up. Do not infer typed rows from arbitrary text or enable either supplier on this evidence.

Typed synthetic terminal regression coverage includes exact URL/title/snippet byte limits, one-byte overflow, 20 versus 21 rows, empty results, malformed fields and invalid rows beyond the requested count. Existing cumulative 32 KiB, protocol, session, authority and deadline tests remain in scope. These are offline assertions pending exact-head CI, not evidence of deployed supplier compatibility.

## Independent review remediation

Review 6328270743 BLOCK on `c2924b8fe9c260e04e805580abc06c1c0e8f1f67`: terminal refusal previously exercised the baseline descriptor. Both documentary text refusal cases now pair their synthetic descriptor with documentary arguments, use the prepared executor and assert the exact fourth request and terminal Result error with four local POSTs. See `docs/reference/SEARCH-001-D2-T3-OFFLINE-MCP-FIXTURES.md` for the fixture limits. Fresh CI and independent review of the shared authority/proxy/DNS chain and primary sources remain required; no acceptance inferred.

## Completion

Completion Commit: `937fb17aa8b9ee4d4044fc68f833469adf23d519`

Implementation merged via #1293 at `937fb17aa8b9ee4d4044fc68f833469adf23d519`; accepted head `2a4458dfa8316685c86e75ed680df55e29667439`. CI #5749 attempt 2: 12/12 successful, including both governance validators. First-attempt Windows Desktop failures passed on retry; root cause undetermined. [Independent re-review ACCEPT](https://github.com/wjhuang88/talos/pull/1293#issuecomment-7719215076) and separate maintainer authorization recorded on PR. Offline acceptance only; deployed wire, rights and regional evidence remain unqualified. #848/#624 stay open. Claim closes upon this governance merge.
