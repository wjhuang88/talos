# I408 Restore parallel tool calls when reopening a session

Status: Review

[SESSION-012](../backlog/active/SESSION-012-reopen-parallel-tools.md) / [#1463](https://github.com/wjhuang88/talos/issues/1463) has no parent Epic. A resumed Talos conversation must include every recorded call and matching result in the batch. The claim and activation take effect together on merge to `main`.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SESSION-012 restore parallel calls and their recorded results when reopening a session |
| Claimed At | 2026-12-22 |
| Source Issue | #1463 |
| Governance Claim PR | #1464 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer selected #1463 and authorized merges after technical review, CI, both governance checks and final verification. No second maintainer is available. |
| Implementation PR | Not started |
| Last Updated | 2026-12-22 |
| Handoff / Release Condition | Verify old sessions, both readers, result filtering and CLI resume before closing #1463. |

## Inventory and dependencies

Of 398 numbered iterations at `414fdebd`, keep I164 and I404 paused and I249 Planned and deferred. Retain I277, I302 and I318 in Review for visual, Windows and keyboard evidence. I324 stays active with its Git decision blocked. Leave I340 with provider authorization, I359, I360 and I362 with Computer, I363 with Git and I407 with Desktop. No separate Blocked header. The pending I405 Search proposal and the open implementation PRs do not own this fix. I402 handled streamed identity before storage. The maintainer selected #1463 independently for history recovery.

## Acceptance and validation

1. Reproduce the [reported length reversal](https://github.com/wjhuang88/talos/issues/1463) before changing Core. Cover the [story cases](../backlog/active/SESSION-012-reopen-parallel-tools.md#验收条件) in parser and durable session tests. Compare each reader to the original messages, including IDs and error results across a real page boundary.
2. Reopen records written by a released preview. Exercise a rebuilt `talos` with an isolated session and a local provider fixture. Check the next request for completed calls and results without rerunning tools. Update the [SDK contract](../reference/RUNTIME-SDK-CONTRACT.md).
3. Run locked Core and Session tests, both governance validators, `./scripts/release_preflight.sh` and native CI. Record evidence and outstanding work in the owners before updating the derived views and Issue.
4. Keep storage, public signatures, provider dispatch and permissions unchanged. If attribution or payload hiding regresses, withhold the candidate or revert the reader change. Preserve the original history.

## Local verification

After [#1464](https://github.com/wjhuang88/talos/pull/1464) merged at `c3997276`, the original two-length test, the cross-page test and the fenced argument test failed on the old reader. The [Core parser](../../crates/talos-core/src/message.rs) now advances from the end of a decoded JSON value. If a malformed example precedes saved calls, extraction can resume past an unambiguous closing fence. Tests cover trailing spaces, tabs, CRLF and unfinished strings. The visible text projection still hides malformed content through EOF. The [durable tests](../../crates/talos-session/tests/reopen_parallel_tools.rs) check both readers against saved messages and verify that the assistant record ends the first page.

- On Linux x86_64 with Rust 1.99.0, `cargo test --locked -p talos-core -p talos-session` passed 636 tests. Strict Clippy with tests and `cargo xwin check --locked -p talos-core -p talos-session --tests --target x86_64-pc-windows-msvc` passed. A separate offline proptest consumer ran 4,096 generated batches of 1–10 calls with seed 1463, nested values, Unicode and fenced arguments.
- The unmodified Issue test returned a and b for both size orders. Two isolated sessions created by crates.io previews 2 and 3 each restored six messages with identical TLOG hashes before and after reading.
- Built with `cargo build --locked -p talos-cli --bin talos`. Ran `talos --inline --session <uuid> --no-context --provider fixture --model fixture` against an isolated copy of each old session and a loopback Chat Completions fixture. Each run made one POST with a, b and c, all names and inputs and the three results in order, including `Error: done b`. Both printed `verified-session-1463`. No tool execution was requested.
