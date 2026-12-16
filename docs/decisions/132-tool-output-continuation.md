# 132 Bounded tool results and continuation

Status: Proposed with [I383](../iterations/I383-tool-output-continuation.md). Effective only on merge of [#1366](https://github.com/wjhuang88/talos/pull/1366).

## Context

In [#1338](https://github.com/wjhuang88/talos/issues/1338), the CLI asks for 2,000 lines. A second cut after 4,000 bytes hides the next offset and part of a line. Asking for fewer lines still loses the end of a single long line. A command can lose the diagnostic twice, first while reading each pipe and again while preparing the model text. Running the command again can repeat a write.

## Decision

- Keep the default preview within 4,000 UTF-8 bytes including the omission notice. Reserve space for the actual cursor and status before taking text. Return complete units where possible. Preserve call IDs, deterministic error advice, protected invocations, checkpoint evidence and [whole-request admission](096-whole-request-checkpoint-boundary.md). If a complete batch cannot fit, reject it explicitly before dispatch. Keep UI, persistence and [history compaction](037-compact-text-session-log-format.md) independent.
- Extend the model's `read` schema with optional continuation data. Keep the public Rust `ReadInput` shape and existing line parameters. Resolve and authorize the same path on each page, check the revision and require a valid UTF-8 boundary. Count lines from the actual returned end. When a line alone is too large, identify its byte range and omit edit anchors on every fragment. Keep snapshot capabilities private under [TOOL-022](../backlog/active/TOOL-022-model-private-snapshot-anchored-edits.md).
- Keep the current per-stream capture budgets. Preserve diagnostic head, tail, status and explicit byte loss independently for stdout and stderr. Maintain byte-for-byte pipe input, timeouts, process ownership and the existing [background read protocol](../backlog/active/TOOL-024-C-model-readable-process-job-control.md). Preserve source-limit notices and actionable narrowing hints for search, HTTP and documents.
- Allow an explicit read of retained command text only in the originating turn with a fresh permission decision. Bind to the original authorized command and the permitted model projection. Never execute to recover output. Bound memory to 4 MiB and eight entries per turn, evict oldest first, and release on completion, failure or cancellation. Report unavailable, evicted, denied and incomplete output without leaking another turn's data. Keep raw output and internal references out of durable storage, logs and exports. Reopening a session cannot restore the cache.

## Constraints and alternatives

Permission checks, isolation, request admission, capture quotas and process cleanup are hard limits. The preview size and retention quota are tunable design choices to validate against the [reproduction](../backlog/active/TOOL-028-tool-output-continuation.md#可复现的现状). The [Pi, OpenCode and Codex sources](../backlog/active/TOOL-028-tool-output-continuation.md#required-reads) illustrate line and byte limits, explicit save failure and split capture. A larger fixed prefix alone still loses long lines. Disk spooling adds a sensitive data store and retention policy. Turn-local memory avoids a storage migration at the cost of expiry.

Existing callers may continue using line ranges. Clients can follow the returned continuation when present. Preserve existing public constructors, session formats and permission defaults. Require independent security and API review. On regression, withdraw the additional schema and restore previous rendering and capture, dropping transient entries.
