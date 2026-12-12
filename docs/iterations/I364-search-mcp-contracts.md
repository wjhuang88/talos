# I364 Hosted MCP supplier contracts

Status: Active

SEARCH-001-D2-T5 / #1287 under #848 and #624. Claim and activation take effect together only upon governance merge to main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | ChatGPT / Codex |
| Source Issue | #1287 |
| Work Slice | Offline supplier-specific request, descriptor and terminal result conformance for inactive hosted search |
| Claimed At | 2026-12-12 |
| Governance Claim PR | #1288 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Effective via #1288, merge `a7ec788deae60bb856cc2baf78c6629cf846ece9`; CI #5649. Protected implementation review remains required. |
| Implementation PR | Not started |
| Last Updated | 2026-12-12 |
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

## Execution evidence (partial)

Documentary negative fixtures in hosted_mcp.rs distinguish published argument shapes from pinned synthetic descriptors. Parallel: https://parallel.ai/learn/web-search-mcp (2026-11-23); Exa: https://github.com/exa-labs/exa-mcp-server/blob/54b04a646d08d8b4d9ec7a480ff5333621ff9958/src/tools/webSearch.ts. These are not captured wire schemas. No production contract change, external requests, or admission. Positive supplier-specific loopback execution and complete terminal qualification remain pending.
