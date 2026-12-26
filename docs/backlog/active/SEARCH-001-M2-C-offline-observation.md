# SEARCH-001-M2-C Independent external-effect observation

Status: Cancelled

Infrastructure Story under [SEARCH-001-M](SEARCH-001-M-provider-plugins.md) / [#1392](https://github.com/wjhuang88/talos/issues/1392).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Dot / GPT-6 |
| Work Slice | SEARCH-001-M2-C independently observe external effects of bounded offline Search WASM probes |
| Claimed At | 2026-12-25 |
| Source Issue | #1392 |
| Governance Claim PR | #1509 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer, no second human approver. On 2026-12-25 at 10:16 UTC+08 the maintainer authorized #1509, claim-document and necessary review corrections, and parallel activation with I324, I340 and I363, conditional on exact-head CI, independent technical, API and security review and final ownership and head verification. Implementation merge requires a separate decision. |
| Implementation PR | #1510 (excluded from delivery) |
| Last Updated | 2026-12-27 |
| Handoff / Release Condition | Reproducible observation receipts, positive and negative controls, explicit limits and a disposition. Keep live delegation NO-GO. |

Ownership and activation take effect only on merge of [#1509](https://github.com/wjhuang88/talos/pull/1509) to main. See [I417](../../iterations/I417-search-offline-observation.md).

## Outcome

An independent observer can distinguish an actual attempted filesystem or network operation from the synthetic counters in the existing [I416 probes](../../reference/SEARCH-001-M2-B-OFFLINE.md). Close only the reproducible observation gap for the bounded fixture on Linux x86_64; do not infer general confinement or authorize live delegation.

## Acceptance

1. Reuse the existing I416 test binary and fixed repository-authored fixtures. Build with Rust 1.99.0, locked dependencies, existing `wasm,archive` features and no new Rust dependency. Separate normal CI dependency preparation from the observation phase; compile before tracing. Run in an isolated, disposable Linux environment, with no routed interfaces or inherited network-capable descriptors, a clean environment without credentials or proxy settings, only synthetic inputs, and an outer timeout/watchdog. Verify the isolation and observer preconditions before invoking a guest. If unavailable, record the exact failed precondition and do not run the guest there.
2. Independently observe the test process, threads and descendants using a syscall observer (e.g. strace on a suitable Linux CI runner), with explicit coverage for attempted network socket/connect/send and file open/create/write/rename/delete, process lifetime and descriptor-based operations. Capture denied calls too. Distinguish process startup, runtime/library reads, test-output descriptors and observer artifacts from unexpected accesses; record the allowlist and rationale, never infer absence from a filtered summary. Use bounded, sanitized receipts; no raw sensitive paths, environment or payloads.
3. Prove observer sensitivity with a separate bounded control that creates and deletes a synthetic scratch file and creates a local socket without connecting or sending; verify the observer records both. Include an inert negative control, and a deliberate failed observation/control to prove the gate rejects missing traces, missing test counts and observer failures. No DNS, external connect, vendor traffic or public peers, including in the controls. Failure to establish safety is an inconclusive/NO-GO result, not a pass.
4. Execute all seven I416 focused tests (including the existing drift and malformed terminal controls), using the reviewed test filters, serial execution and bounded outer duration. Record exact commit, runner/observer/toolchain versions, case inventory, process exits, observed events and any unclassified effects. Verify no expected test is skipped and the prior I414 consumers still pass. Unexpected effects, incomplete tracing, timeout, runaway process or lost cleanup invalidate the result. Preserve independent library and test-target lint outcomes including the pre-existing Computer diagnostic; no waived CI.
5. Publish a replay command/script and sanitized evidence matrix that clearly separates directly observed events, untested paths, host startup behavior, fixture behavior, platform limitations and remaining requirements. Require independent technical/API/security review and exact-head CI. Even successful Linux evidence does not qualify a carrier, production dispatch, a real body, proxy revocation, installed-host withdrawal, another platform, or M3.

## Required reads

[Parent references](SEARCH-001-M-provider-plugins.md#required-reads), [ADR-157](../../decisions/157-search-provider-boundary.md), [I414 evidence](../../reference/SEARCH-001-M2-A-OFFLINE.md), [I416 evidence](../../reference/SEARCH-001-M2-B-OFFLINE.md), [existing probes](../../../crates/talos-plugin/src/wasm/search_offline.rs), [invocation](../../../crates/talos-plugin/src/wasm/language_execution.rs), and [claim procedure](../../sop/AGENT-COLLABORATION.md). Recheck both repositories, CI runner and current claims before execution.

## Limits and recovery

Test/evidence tooling only. A narrowly scoped separate CI job is permitted if required to reproduce the isolated offline observation; no broad CI gate changes, native helper, new loader, production or public ABI changes, real provider, network request, plugin install, receiving claim, or M3 activation. Do not modify the earlier owners or their accepted evidence. On failure stop safely, record the evidence gap, and revert only the isolated test tooling through review if necessary. Keep #1392, #624 and M2 open and the existing Auto and live-delegation NO-GO decisions unchanged.

## Scope reduction on 2026-12-27

The maintainer removed general syscall auditing from SEARCH. This cancels the I417 plan above and closes only its claim. Preserve the published acceptance baseline for historical review. The [#1510 experiment](https://github.com/wjhuang88/talos/pull/1510) is excluded from delivery. Commit `a7a474e7` removed the proposed job from that branch.

[Run #6282](https://github.com/wjhuang88/talos/actions/runs/51984999257/job/160731701296) at `0c79adc4` passed the controls and first observation. The second assertion passed but 12 events remained unresolved (two creations, two writes, four descriptor controls and four private mappings). The labels did not prove object continuity. Five cases did not run. Independent isolation evidence remains inconclusive.

I416 stays intact. SEARCH retains authorization, request and response contracts, budgets and cancellation. Any general confinement audit needs separate runtime or sandbox ownership. No receiving team is assigned here. M2, #1392 and #624 remain open. Live delegation stays NO-GO, Auto is unchanged and M3 is not activated.
