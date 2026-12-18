# PLUGIN-002-X Check a recorded helper protocol exchange

Status: Complete

Completion Commit: 4b02f1c30ac539d966f4655cb0101b28300cb747

An author preparing a [helper](PLUGIN-002-official-bundle-delivery.md#bundled-executable-resources) needs a way to check the messages exchanged with Talos before any process can start. [#1189](https://github.com/wjhuang88/talos/issues/1189) assigns the common protocol to this repository. [I387](../../iterations/I387-native-tbnd-inspection.md) checks archives. [I388](../../iterations/I388-native-offline.md) stores them inactive. Neither checks a message exchange.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-X inspect a bounded helper protocol recording offline in Talos and the Test Kit |
| Claimed At | 2026-12-18 |
| Source Issue | #1189 |
| Governance Claim PR | #1421 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1421](https://github.com/wjhuang88/talos/pull/1421) established the claim at `00742f59`. [#1422](https://github.com/wjhuang88/talos/pull/1422) records independent technical, security and API review of `5022966e` and the separate maintainer decision after all 17 checks passed. |
| Implementation PR | #1422 |
| Last Updated | 2026-12-18 |
| Handoff / Release Condition | Verify identical recording results with both consumers and a pinned Computer fixture. Real process handling, Browser and device acceptance stay open under #1189. |

## Deliverable

Run `talos-plugin-testkit check-protocol --capability test.computer exchange.bin` and `talos bundle check-protocol --capability test.computer exchange.bin` on the same synthetic recording. Both commands use one checker in `talos-plugin`. The [offline trial](../../decisions/146-helper-protocol.md) leaves the domain request and reply text intact. Bind the fixture tests to the [Computer vectors](../../../crates/talos-core/tests/fixtures/computer/v1).

## Acceptance

| Recording | Result |
|---|---|
| Valid handshake, successful and error replies, orderly stop | Both tools agree on protocol and counts. A valid error frame counts separately. |
| Unexpected fields, duplicates, bad framing, incompatible version, wrong capability or limit outside a pending call | Refuse with nonzero status and a bounded diagnostic without any input text. |
| Mismatched session or invocation, timeout, cancellation or lost reply after dispatch | Report an indeterminate result and stop. Never retry, accept a late reply or infer success from EOF. |
| Incomplete shutdown, excess calls, extra bytes, a final link or a non-file | Refuse the input without partial success. |

## Required Reads

Read [I397](../../iterations/I397-helper-protocol.md), [ADR-146](../../decisions/146-helper-protocol.md), [the process proposal](../../proposals/PLUGIN-002-official-delivery-contract.md#process-envelope-and-recovery), [ADR-111](../../decisions/111-computer-executor-domain-contract.md), [ADR-086](../../decisions/086-frame-aware-browser-invocation-boundary.md), [native inspection](../../decisions/136-native-tbnd-inspection.md) and [native trust](HOST-TRUST-001-external-native-program-trust.md). Keep domain validation, authorization and execution with their owners. Publish the recording format, author example, limits and diagnostics in the Kit and CLI guides. Follow the verification and rollback plan in I397.

## Delivery evidence

[#1422](https://github.com/wjhuang88/talos/pull/1422) merged [`5022966e`](https://github.com/wjhuang88/talos/commit/5022966ee3259cecbd1ff473954ce03d5589eada) at [`4b02f1c3`](https://github.com/wjhuang88/talos/commit/4b02f1c30ac539d966f4655cb0101b28300cb747). [I397](../../iterations/I397-helper-protocol.md#acceptance-on-2026-12-18) records the five downloads and the offline Computer results. [The guide](../../reference/HELPER-PROTOCOL.md) covers both commands. Keep live execution and recovery under [#1189](https://github.com/wjhuang88/talos/issues/1189).
