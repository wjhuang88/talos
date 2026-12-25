# SEARCH-001-M2-B Evaluate offline WASM isolation for Search

Status: Review

Infrastructure Story under [SEARCH-001-M](SEARCH-001-M-provider-plugins.md) / [#1392](https://github.com/wjhuang88/talos/issues/1392).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | SEARCH-001-M2-B evaluate offline WASM isolation with synthetic Search frames |
| Claimed At | 2026-12-24 |
| Source Issue | #1392 |
| Governance Claim PR | #1502 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer, no second human approver. The maintainer authorized #1502, necessary documentation corrections and parallel activation with I324, I340 and I363 while active, subject to exact-head CI, independent technical, API and security review and final ownership and head verification. Implementation merge requires a separate decision. |
| Implementation PR | Not started |
| Last Updated | 2026-12-24 |
| Handoff / Release Condition | Record reproducible observations, missing controls and a decision for each case. Keep live delegation blocked. |

Ownership and activation take effect only on merge of [#1502](https://github.com/wjhuang88/talos/pull/1502) to main. See [I416](../../iterations/I416-search-offline-wasm.md).

## Outcome

Determine which [ADR-157](../../decisions/157-search-provider-boundary.md) isolation requirements the existing WASM machinery can enforce for synthetic [M2-A](SEARCH-001-M2-A-offline-contract.md) frames. Report gaps without changing production behavior.

## Acceptance

1. Use only repository-authored, bounded synthetic WASM fixtures in tests. Pin the input and expected frame to the [offline corpus](../../reference/SEARCH-001-M2-A-OFFLINE.md). Demonstrate a valid response and a rejected malformed response through actual guest execution. Do not pass query, credentials or live data.
2. Reject imports including WASI, unexpected exports and start sections before instantiation. Distinguish structural rejection from traps. Exercise invalid copy ranges, output size and memory growth limits. Use a fresh store and instance for each call and verify state does not carry over.
3. Separate fuel exhaustion, absolute deadline, pre-cancellation and in-flight cancellation. Demonstrate independent interruption of non-cooperative work, worker cleanup and an unaffected sibling. Bound the whole test externally. An external kill is a failed observation.
4. Record what was independently observed about external effects and which controls lack evidence. Never attempt real external operations. A synthetic counter, lack of imports or a passing language test alone cannot establish confinement. If a required control cannot be exercised safely, skip execution of the unsafe case, identify the missing enforcement and report NO-GO. Do not mark an unobserved property as passing.

## Required Reads

Read the [parent references](SEARCH-001-M-provider-plugins.md#required-reads), [ADR-157](../../decisions/157-search-provider-boundary.md), [language limits](../../decisions/079-rust-language-plugin-guest-buffer-boundary.md), [cancellation precedent](../../decisions/148-wasm-cancellation.md), [WASM host](../../../crates/talos-plugin/src/wasm.rs), [invocation lifecycle](../../../crates/talos-plugin/src/wasm/language_execution.rs) and [collaboration SOP](../../sop/AGENT-COLLABORATION.md). Recheck both repositories before testing.

## Limits and recovery

Reuse existing machinery under test configuration only. No second loader, production change, public ABI, manifest, new dependency, real provider, network, package installation, receiving claim or M3. No change to the routing, proxy or withdrawal gates. Stop on an unexplained effect, runaway guest or leaked state. Revert the isolated test change through review and keep the built-ins. A documented NO-GO can conclude the investigation after independent review, leaving M2 and #1392 open.

## Candidate review

[Claim #1502](https://github.com/wjhuang88/talos/pull/1502) activated this slice at edbb8f75. The [replay and observation matrix](../../reference/SEARCH-001-M2-B-OFFLINE.md) records 109 plugin library passes, eight I414 consumer passes and ten repeated focused runs. The additional strict test-target lint reproduces an unrelated Computer assertion diagnostic on the activation baseline. Independent external effect observation is unavailable. Recommend NO-GO for live delegation. Require independent technical, API and security review, exact-head CI and separate authorization before implementation merge. Keep M2 open.
