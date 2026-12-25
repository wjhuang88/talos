# COMPUTER-001-G Product composition

Status: Complete

Completion Commit: 3e4666db71f3fd9716303dc20e6c6fb8305d3ee3

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | I362 explicit computer executor composition and provider-to-host conformance |
| Claimed At | 2026-12-10 |
| Source Issue | #1192 |
| Governance Claim PR | #1246 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Claim #1246 took effect on main. The maintainer accepted the revised #1192 scope on 2026-12-23 and assigned formal release and new Windows and macOS interaction checks to [plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10#issuecomment-7983281789). |
| Implementation PR | #1249 (provider ingress), #1251 (SDK and default registries), #1250 (semantic observation), #1253 (CLI diagnostics), #1255 (SDK interruption), #1257 (accessibility selection), #1260 (application entry points) |
| Last Updated | 2026-12-23 |
| Handoff / Release Condition | Record independently reviewed product-entry tests and native and E2E residuals. |

Source: #1192. Parent: [Managed Computer Use](COMPUTER-001-managed-computer-use.md).

## Proposed implementation order

1. Preserve original provider argument bytes through Agent preparation for the managed computer tool. Exercise nested operations, duplicate fields, invalid wrappers and safe message projection. Keep browser parsing compatible.
2. Record the public contract decision for semantic observation. Exercise an empty window and an editable window with capture denied. Verify zero screenshot calls, successful authorized SetValue and rejection of pixel input before dispatch. Retain the existing pixel fixtures at both display scales.
3. Exercise explicit executor injection through SDK, CLI, TUI and Desktop entry points. Verify that default startup registers no computer tool and performs zero probes. Drive a provider turn through Agent admission into an instrumented host, including cancellation and refusal.

## Dependencies and evidence

The merged C host and D helper permit local composition work once its claim takes effect. E and F retain platform qualification and native evidence. Record fixture, native standalone and reviewed end-to-end results separately. Production helper dispatch requires the trusted carrier from #1189. Formal installation and cross-repository delivery stay with its owner. Document opt-in configuration, supported operations and unavailable-backend diagnostics alongside the implementation.

## Provider ingress validation

The signed Gemini native HTTP fixture runs the real provider, Agent session and injected ComputerHost. The executor receives one capabilities request under an exact grant and zero under denial. Both cases send the tool response and signed model turn on the next HTTP request. Compatibility fixtures check original bytes, duplicate rejection and signed public projection. These tests use an instrumented executor. The implementation reached main in `91edbcf17879afa830b0dba17a88866d8843b538`.

## Product integration evidence

SDK injection and default registry tests reached main in `92a9ea43830c9ea1ced69113bed38a21bcd69d65` (#1251). They exercise explicit SDK registration and inspect the default CLI, TUI and Desktop tool inventories. CLI availability diagnostics reached main in `89b86b369`. Application entry points accept explicit injection as of `3e4666db7`, including session-scoped TUI and Desktop binding. Native helper dispatch through an installed application remains open.

PR #1257 reached main in `f6998b123`. Its candidate at `62651492` covers explicit selection between two adapters sharing a desktop. The computer-enabled tools library suite passed 51 tests with `cargo test --locked -p talos-tools --features computer --lib`. Instrumented adapters verify that revocation during qualification or before the first execution poll produces zero dispatches and zero fallback queries. E and F own native qualification. Full G acceptance still requires product integration with qualified adapters and the trusted carrier.

Semantic observation landed in `454e5c4ce` (#1250). The managed-host fixture exercised capture denial and rejected pixel input against semantic identities before dispatch. The separate GTK replay on X11 and nested niri verified empty and editable semantic observations and Unicode replacement. See [ADR-115](../../decisions/115-computer-semantic-observation.md) for the platform and fixture evidence.

SDK interruption tests reached main in `63e845a1d` (#1255). After dispatch and SDK interruption, the test verifies that the cancellation token delivered to the instrumented executor is cancelled. Losing the cleanup receipt quarantines the desktop and prevents a second dispatch.

## Post-merge acceptance, 2026-12-11

The macOS host suite passed 10 instrumented-executor tests at `6a902359e`, including at-most-once dispatch and quarantine after a lost cleanup receipt. The Windows device reproduced a completed write without a caller receipt. Once #1189 supplies the trusted carrier, G/H must reproduce the interruption through an installed application, independently read the target and count dispatches across reconnect. I owns clean-install three-platform acceptance against published artifacts. [Host suite](https://github.com/wjhuang88/talos/issues/1192#issuecomment-7612050323) · [Carrier handoff](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7591964538)

## Host scope on 2026-12-23

The explicit injection path and original provider ingress are accepted with the [I411 live consumer](../../iterations/I411-computer-session.md#acceptance-on-2026-12-23) at `0d67b7ae99e1594670087718ac096201abc9e12f`. A locally installed CLI in a fresh profile exposed only Computer to a loopback model. The manual path lost a reply after an actual GTK change. Independent readback and a D-Bus method counter verified one dispatch across restart and manual reconciliation. TUI and Desktop retain explicit injection. There is no default executor or general native loader.
