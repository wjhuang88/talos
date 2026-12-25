# COMPUTER-001-H Managed Computer session

Status: Complete

Completion Commit: 0d67b7ae99e1594670087718ac096201abc9e12f

[Parent](COMPUTER-001-managed-computer-use.md) · [#1192](https://github.com/wjhuang88/talos/issues/1192) · [Producer #10](https://github.com/wjhuang88/talos-plugins/issues/10)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I411 local Computer TBND, supervised v1 session, explicit host approval, recovery and cross-repository acceptance |
| Claimed At | 2026-12-23 |
| Source Issue | #1192 |
| Governance Claim PR | #1481 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1481](https://github.com/wjhuang88/talos/pull/1481) took effect at `70109919`. [Independent technical, security and API approval](https://github.com/wjhuang88/talos/pull/1483#issuecomment-7982637793) covered `5c928235`. The [sole maintainer decision](https://github.com/wjhuang88/talos/pull/1483#issuecomment-7983982993) authorized the verified merge. The maintainer assigned further device qualification and publication to plugin #10. |
| Implementation PR | #1483 |
| Last Updated | 2026-12-23 |
| Handoff / Release Condition | Reproduce authorized semantic input and no replay on an isolated Linux desktop. Record separate platform, release and recovery evidence. |

## Delivery

An operator selects a locally built Computer package and application explicitly. Talos runs an authorized session only on demand. SDK hosts may embed the same Rust backend. Reuse the existing managed host, versioned domain and TBND reader. Keep the native code in the plugin repository.

The maintainer selected the Linux end-to-end path for host acceptance on 2026-12-23. The new Windows and macOS interactive receipts and formal release now belong to plugin #10. Windows logoff remains under #1267. The [claim merge](https://github.com/wjhuang88/talos/commit/7010991939d240502520fe2e41e338ac260e476c) preceded implementation.

## Acceptance

- Given no selection or an invalid, missing, incompatible or simulated package, starting Talos must leave the desktop untouched. Registration and diagnostics may not start a process. Given an explicit selection, reject stale or denied requests before effects.
- Given the [producer](https://github.com/wjhuang88/talos-plugins/pull/148) and an authorized isolated Linux application, open, enumerate, observe an empty and editable window without capture, replace a Unicode value exactly once and close. Verify a second window independently. A stale window, consumed control, pixel action or changed target must receive no input.
- Given an interruption after a real write, keep a durable uncertain outcome across reconnect. Confirm the actual value independently and one dispatch. Require explicit recovery, fresh discovery and approval. Compare with a delivered receipt. Exercise pre-dispatch cancellation, malformed peers, bounded cleanup, default registries and original provider ingress.
- Exercise the reusable Rust path and local TBND with no added interpreter dependency. Document procedures, supported operations and limits in both READMEs, the SDK and operator guides.

## Required Reads

Follow the [parent](COMPUTER-001-managed-computer-use.md#required-reads), [G](COMPUTER-001-G-product-composition.md), [ADR-155](../../decisions/155-computer-session.md), the [execution plan](../../iterations/I411-computer-session.md), the [native trust study](HOST-TRUST-001-external-native-program-trust.md) and [helper format](../../reference/HELPER-PROTOCOL.md). The new claim and decision take effect only when #1481 reaches main. Do not change the Browser, signed store, protocol recordings or language delivery contract.

## Linux candidate on 2026-12-23

The [operator guide](../../reference/COMPUTER.md) covers a local package and PID, manual operation, a single configured model turn and recovery. The [SDK](../../reference/RUNTIME-SDK-CONTRACT.md#local-computer-sessions-on-linux) retains explicit injection. The supervised Linux backend uses one verified image, private pipes, no shell, a per-request grant and the original v1 input boundary. A content-free marker survives lost acknowledgement and blocks restart until independent inspection. The dormant signed store, defaults and simulator cannot launch this command.

The [I411 run](../../iterations/I411-computer-session.md#local-acceptance-on-2026-12-23) covers two editable GTK windows and an empty one, approval, separate bus dispatch counts and re-observation after interruption. The [producer](https://github.com/wjhuang88/talos-plugins/issues/10) also exposes the same backend as a Rust session. The [accepted implementation](https://github.com/wjhuang88/talos/commit/0d67b7ae99e1594670087718ac096201abc9e12f) passed [installed CLI and Kit checks](../../iterations/I411-computer-session.md#acceptance-on-2026-12-23) with [plugin #149](https://github.com/wjhuang88/talos-plugins/pull/149). [Plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10#issuecomment-7983281789) retains formal release and the new macOS and Windows sessions.
