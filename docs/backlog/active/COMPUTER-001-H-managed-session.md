# COMPUTER-001-H Managed Computer session

Status: Active

[Parent](COMPUTER-001-managed-computer-use.md) · [#1192](https://github.com/wjhuang88/talos/issues/1192) · [Producer #10](https://github.com/wjhuang88/talos-plugins/issues/10)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I411 local Computer TBND, supervised v1 session, explicit host approval, recovery and cross-repository acceptance |
| Claimed At | 2026-12-23 |
| Source Issue | #1192 |
| Governance Claim PR | #1481 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer authorized independently reviewed, verified merges and the revised #1192 scope. Record independent Agent technical, security and API review separately from the decision under the shared account. |
| Implementation PR | Not started |
| Last Updated | 2026-12-23 |
| Handoff / Release Condition | Reproduce authorized semantic input and no replay on an isolated Linux desktop. Record separate platform, release and recovery evidence. |

## Delivery

An operator selects a locally built Computer package and application explicitly. Talos runs an authorized session only on demand. SDK hosts may embed the same Rust backend. Reuse the existing managed host, versioned domain and TBND reader. Keep the native code in the plugin repository.

The maintainer selected the Linux end-to-end path for host acceptance on 2026-12-23. The new Windows and macOS interactive receipts and formal release now belong to plugin #10. Windows logoff remains under #1267. This proposal has no effect before merge.

## Acceptance

- Given no selection or an invalid, missing, incompatible or simulated package, starting Talos must leave the desktop untouched. Registration and diagnostics may not start a process. Given an explicit selection, reject stale or denied requests before effects.
- Given the [producer](https://github.com/wjhuang88/talos-plugins/pull/148) and an authorized isolated Linux application, open, enumerate, observe an empty and editable window without capture, replace a Unicode value exactly once and close. Verify a second window independently. A stale window, consumed control, pixel action or changed target must receive no input.
- Given an interruption after a real write, keep a durable uncertain outcome across reconnect. Confirm the actual value independently and one dispatch. Require explicit recovery, fresh discovery and approval. Compare with a delivered receipt. Exercise pre-dispatch cancellation, malformed peers, bounded cleanup, default registries and original provider ingress.
- Exercise the reusable Rust path and local TBND with no added interpreter dependency. Document procedures, supported operations and limits in both READMEs, the SDK and operator guides.

## Required Reads

Follow the [parent](COMPUTER-001-managed-computer-use.md#required-reads), [G](COMPUTER-001-G-product-composition.md), [ADR-155](../../decisions/155-computer-session.md), the [execution plan](../../iterations/I411-computer-session.md), the [native trust study](HOST-TRUST-001-external-native-program-trust.md) and [helper format](../../reference/HELPER-PROTOCOL.md). The new claim and decision take effect only when #1481 reaches main. Do not change the Browser, signed store, protocol recordings or language delivery contract.
