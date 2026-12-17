# SEARCH-001-D2-T5 Hosted MCP offline conformance

**Status**: Complete (offline scope only)

[Issue #1287](https://github.com/wjhuang88/talos/issues/1287) under [D2 / #848](SEARCH-001-D2-keyless-mcp-admission.md). The [I364 iteration](../../iterations/I364-search-mcp-contracts.md) owns the sole Collaboration Claim, ordered acceptance and rollback.

## Outcome

An offline regression suite demonstrates exactly which supplier-specific arguments the inactive executor emits and where it rejects unsupported contracts. Capture the following evidence per profile.

| Case | Required observation |
|---|---|
| Parallel | Exact documented objective and search_queries fixture. No query-only substitution. |
| Exa | Independently sourced request keys. Record unsupported fields as unknown. |
| Descriptor drift | Zero tools/call for unexpected schema, pagination, mixed tools or mismatched profile. |
| Terminal result | Bounded typed projection for pinned fixtures and deterministic rejection for malformed or unverified envelopes. |
| Isolation | Zero external sends and no activation, retry, endpoint rewrite or fallback. |

Document provenance and remaining gaps before closeout. Rights, live observation and default routing remain separate gates.

## Completion evidence

Completion Commit: `937fb17aa8b9ee4d4044fc68f833469adf23d519`

#1293 merged at `937fb17aa8b9ee4d4044fc68f833469adf23d519`; CI #5749 and independent re-review ACCEPT. See I364 for exact head and limitations. No production admission; #848 and #624 remain open.
