# I448 Recover an undispatched streamed tool call

> Document status: Complete
> Published plan date: 2026-12-31
> Baseline: c01b1603e4a6b1481374a7e271572d5e358aee3c
> Planned objective: Preserve earlier results when a model emits malformed tool arguments.
> MVP deliverable: A local Chat Completions stream corrects the failed call in one turn with one counted side effect and a redacted SDK event.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PROVIDER-010 / I448, bounded correction of undispatched native Chat Completions calls and safe SDK evidence |
| Claimed At | 2026-12-31 |
| Source Issue | #1641 |
| Governance Claim PR | #1644 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer delegated unattended delivery. [Independent technical, API and security reviews](https://github.com/wjhuang88/talos/pull/1646#issuecomment-8248048468), [CI](https://github.com/wjhuang88/talos/actions/runs/52926398966) and [separate merge decision](https://github.com/wjhuang88/talos/pull/1646#issuecomment-8250075602) for #1646. |
| Implementation PR | #1646 |
| Last Updated | 2026-12-31 |
| Handoff / Release Condition | Verify the offline SDK, CLI, history, permission and failure cases on main before closure. |

## Selection and dependencies

Select only [PROVIDER-010](../backlog/active/PROVIDER-010-streamed-tool-recovery.md)
and its [acceptance cases](../backlog/active/PROVIDER-010-streamed-tool-recovery.md#acceptance).
The claim and activation take effect together on main after merge.
I402 supplies identity handling. Keep its unambiguous continuation rule.
No dependency on Bedrock, Search or standalone automation tracing.

Checked 439 numbered iterations and the index at `c01b1603e`. Leave
I164 and I404 paused, I249 deferred in Planned, I277, I302 and I318 in
Review, and I324 active with the Git decision blocked. No separate
Blocked header. Keep I363 with its owner after #1636, I446 on offline
Search and I447 on Bedrock. Preserve those independent scopes.
Handle #1632 separately after this slice.

## Unattended execution

Work mode: Standard. Deferred validation tracker: None.

The maintainer requested completion of both issues. Use the standing
unattended workflow for this isolated worktree, local commits, pushes,
issue sync, CI and separately reviewed merges. Work within the session
and shared workstation limits with Rust 1.99.0 and synthetic local
endpoints. No paid requests, release, migration of user data, deployment,
destructive actions or changes to the root guides.

1. A. After the claim merge, branch from that commit or newer main.
   Review API compatibility and reproduce the failure with an offline
   stream. Require evidence per index and tests for partial endings,
   explicit length, parse errors, split Chinese and transport failure.
2. B. Use A to enforce a finite same-turn correction budget. Prove the
   execution counts, admission and refusal, cancellation, redaction,
   uncertain delivery stop and session reopening with the SDK and a
   real CLI run. Preserve completed results even if recovery fails.
3. C. Update the [required guides](../backlog/active/PROVIDER-010-streamed-tool-recovery.md#required-reads).
   Run focused locked tests, Windows cross-checks, both governance
   validators and `./scripts/release_preflight.sh` with locked workspace
   tests. Require independent technical/API and security review,
   exact candidate CI, separate authorization, current ownership and
   verified main before recording the implementation SHA and closure.

Append evidence and the next gate here. Sync the Story, inventories,
Board, matrix and Issue in order. Retry transient infrastructure faults
on unchanged inputs. On ambiguous identity, delivery or authority stop
the affected path. Keep failed gates open in PROVIDER-010. Resume from
the recorded revision and first unmet check. Roll back the change as
one unit without reissuing operations.

## Local verification

The claim in [#1644](https://github.com/wjhuang88/talos/pull/1644)
merged as `5b871edd09e965c86c3898205034d19a4668a38a`. Started the implementation there.
The original checkout and the root guides stayed untouched.

### A · Classify the stream

At the claim merge the counted regression failed with
`unexpected event: invalid tool arguments JSON`. The earlier workspace
baseline at `c01b1603e` passed. Discarded one comparison that reused a
different worktree's test binary. All positive runs used a separate
target and checked the names of the actual tests. See the
[worktree lesson](../../EVOLUTION.md#2026-12-31---isolate-cargo-targets-for-worktree-comparisons).

`c49e2dd1afa2d96823c63bf733a217af43e2ded1` introduced the ingress and bounded agent path.
A first preflight exposed an extra event on a conflicting protected
route. Preserved the original fixed error sequence when identity fails.
Independent preliminary technical and security reviews requested
changes for mixed Computer batches, normalized hook edits, IDs with
refusal receipts, unknown writes and cancelled sibling approvals.
`0bddea74ccfa86ac6ea99262760d21f0090842e9` addresses these cases.

### B · Exercise a turn and reopen the session

On Linux with pinned Rust 1.99.0, synthetic loopback services and
locked dependencies, ran the following in an isolated network.

```bash
cargo test --locked -p talos-agent tool_recovery --lib
cargo test --locked -p talos-agent execution_ledger --lib
cargo test --locked -p talos-agent tests::session_computer --lib
cargo test --locked -p talos-provider --lib
cargo test --locked -p talos-provider --test openai_chat_tool_calls
cargo clippy --locked -p talos-agent -p talos-provider -p talos-runtime -p talos-core -- -D warnings
cargo xwin check --locked -p talos-provider -p talos-agent -p talos-runtime -p talos-core --tests --target x86_64-pc-windows-msvc
cargo run --locked --manifest-path tests/fixtures/runtime-sdk-external/Cargo.toml --target-dir "${CARGO_TARGET_DIR:-target}"
cargo build --locked -p talos-cli
python3 -B scripts/verify_i448_tool_recovery.py "${CARGO_TARGET_DIR:-target}/debug/talos"
RUST_LOG=error scripts/verify_i168_provider_terminal.sh "${CARGO_TARGET_DIR:-target}/debug/talos"
```

- Provider library passed 407 tests including protected routes, real
  HTTP body truncation, fragment counts and random split boundaries.
  The integration binary passed 19 tests. The corrected turn issued
  four requests, executed the first write once, dispatched no invalid
  call and approved the replacement separately. Interleaved Chinese
  and valid siblings preserved their call and result IDs on reopen.
- The agent filters passed 4 recovery, 4 ledger and 7 session Computer
  tests with one shared test. Both mixed Computer orders produced zero
  proposals. Changing either hook to a whitespace variant could not
  replay a completed operation. After a lost response the second write
  did not reach approval. Cancelling the second approval preserved the
  first closed pair on disk. Denial and invalid input executed nothing.
- The standalone SDK consumer observed the correction on its public
  event stream. Eight real CLI scenarios passed with debug logging.
  Both terminal styles kept one receipt per read. Repeated invalid
  input and changed-ID replay stopped at three requests. Length, EOF,
  transport and unknown finishes stopped at two. No sensitive marker
  in the inspected requests, event stream, reopened history or logs.
  The I168 terminal suite passed for OpenAI and Anthropic.
- Clippy passed. Windows MSVC test cross-check passed with two existing
  unused method warnings. This is compile evidence. Native execution
  remains a CI gate. The original Windows failure has no captured
  stream and its underlying cause is still unknown.

### C · Integration gate

Keep the one-request and 16-call affected batch limits, normal
permission checks and [documented limitations](../decisions/177-streamed-tool-recovery.md#cost-and-uncertainty).
An admitted error does not prove the absence of an effect. Different
inputs may refer to the same external operation. No change to global
retry rules or ordinary call count. Resume from the implementation
head above. Check the candidate, both governance validators, full
workspace preflight, independent reviews, CI and merged tree. Keep
#1641 open through owner-first closeout. Handle #1632 separately.

### Second independent review

At `98be97ab2`, the existing full preflight passed. Both reviewers
requested changes. Running only the three new regressions on that
code failed all three. The ordered path read two images, repeated
a write after path normalization and lost a dispatched receipt on
reopen when a result hook inverted its status.

`f850eb022fe38f9da7157590b96938a0602a6682` shares the image allowance,
checks final inputs before approval and at reservation, and preserves
a fixed record of the actual outcome without either rejected payload.
The same three regressions passed. In mixed and corrected batches one
read produced one image and a second refusal. Both write and edit
started once across earlier and same-batch replays. At either result
hook a rejected receipt stopped the next admission. Reopening showed
one pair, with a verification diagnostic only for an uncertain effect.
The original image quota test and a direct reservation test passed.
The agent filters above now cover 7 recovery, 5 ledger and 7 Computer
tests, with one shared test. Repeat the integration gate on this head.

## Verified merge

Completion Commit: 58d7e2a92a00d80c89a0b8bf60e5567c7eb92391

[PR #1646](https://github.com/wjhuang88/talos/pull/1646) merged head `5cb05ea2f8857c7ddbfe55bb4cfe08b8f6255b96` as the second parent.
The two parents and tree `1aaaec281ac14cc40403fd309e0ece45f5ed8366` matched the reviewed candidate.
[PR CI](https://github.com/wjhuang88/talos/actions/runs/52926398966) and
[mainline CI](https://github.com/wjhuang88/talos/actions/runs/52939575343) were checked separately. All 6 selected mainline jobs passed.
All 22 selected PR checks passed. Native [Windows tests](https://github.com/wjhuang88/talos/actions/runs/52926398966/job/163859537231)
exercised the counted correction, protected operation comparisons,
receipt rejection, image limit, uncertainty and cancellation. The
[first macOS run](https://github.com/wjhuang88/talos/actions/runs/52926398966/job/163859537182)
failed the unchanged TUI language revocation test with an unavailable
language. Five local isolated runs and all 23 transport tests passed.
[Attempt two](https://github.com/wjhuang88/talos/actions/runs/52926398966/job/163883021702)
passed without a change. The first failure remains unexplained.

The first full Linux candidate run stopped in
`durable_discovery_searches_beyond_compaction_source_limit` preparing
a host context. Cause unknown. Three isolated reruns and the unchanged
`RUST_TEST_THREADS=1 ./scripts/release_preflight.sh` passed. This included
862 Agent tests, locked workspace checks and tests, both governance
validators with two existing Search warnings, all six SDK configurations
and the SQLite consumer. One existing Git child fixture runs only through
its isolated parent. No change to budgets, flags or assertions in CI.

From clean checkouts of the GitHub merge candidate and the resulting
main commit on Linux x86_64, ran
`cargo install --offline --debug --locked --target-dir "$CARGO_TARGET_DIR" --path crates/talos-cli --root "$root" --bin talos`.
Used an isolated target for these two identical trees and a fresh
installation root each time. The installed binaries matched byte for
byte with SHA-256
`5312fe72823b9822c122c9f955adc0727379d7d2bb9721ab2a5f66f26a763309`.
Both passed the eight I448 CLI cases and the I168 terminal suite.
On both checkouts the independent SDK, 19 native integration tests,
7 recovery tests and 5 ledger tests also passed.

The offline fixtures demonstrate the supported cases. No paid request,
release or reconstruction of the original Windows incident. Do not
treat differing arguments as proof of distinct external effects.
The implementation is complete. Synchronize #1641 after this owner
update reaches main. Keep the separate OBS-003 scope under #1632.
