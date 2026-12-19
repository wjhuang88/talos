# PLUGIN-002-Z Interrupt a language probe in the standalone Test Kit

Status: Refinement / Unclaimed

[Official delivery](PLUGIN-002-official-bundle-delivery.md#stage-0-test-kit-and-language-extraction-baseline) under [#1189](https://github.com/wjhuang88/talos/issues/1189) requires a reproducible WASM cancellation case shared with the host. [Existing qualification](PLUGIN-002-B-testkit-distribution.md#development-directory-qualification-on-2026-12-14) proves the fuel and time bounds. Authors also need to distinguish a cancelled request from a failed or slow plugin.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | PLUGIN-002-Z cancel a WASM language probe and verify isolation in the host and standalone Kit |
| Claimed At | Not applicable |
| Source Issue | #1189 |
| Governance Claim PR | Pending |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-19 |
| Handoff / Release Condition | Verify a cancelled probe, concurrent isolation, cleanup and subsequent success with the standalone Kit and production execution boundary. |

## Deliverable and acceptance

Add an opt-in cancellation exercise to the Kit's `test` command and reuse the production language provider. Give authors a component-specific cancellation diagnostic, a failing exit status and no success record when cancellation wins. Preserve static checks, ordinary probe results and existing execution limits. Keep production publication, installation and native execution with their current owners.

## Required Reads

Read [the Test Kit contract](../../proposals/PLUGIN-002-official-delivery-contract.md#test-kit-and-release-acceptance), [ADR-079](../../decisions/079-rust-language-plugin-guest-buffer-boundary.md), [the execution boundary](../../../crates/talos-plugin/src/wasm/language_execution.rs) and [the author guide](../../../crates/talos-plugin-testkit/README.md).
