# I397 Check recorded helper messages offline

Status: Active on merge of #1421

[PLUGIN-002-X](../backlog/active/PLUGIN-002-X-helper-protocol.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) covers [ADR-146](../decisions/146-helper-protocol.md). The claim, activation and decision take effect together on merge.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-X inspect a bounded helper protocol recording offline in Talos and the Test Kit |
| Claimed At | 2026-12-18 |
| Source Issue | #1189 |
| Governance Claim PR | #1421 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1421](https://github.com/wjhuang88/talos/pull/1421) proposes claim and activation together. Require independent technical, security and API review, both validators, applicable CI and a separate maintainer decision before merge. |
| Implementation PR | Not started |
| Last Updated | 2026-12-18 |
| Handoff / Release Condition | Verify identical recording results with both consumers and a pinned Computer fixture. Real process handling, Browser and device acceptance stay open under #1189. |

## Inventory and dependencies

At `4862e234` we checked 388 numbered iterations. Retain I164 paused, defer Planned I249, and keep I277, I302 and I318 in Review for visual, Windows and physical keyboard acceptance. I324 stays active with its Git decision blocked. There is no additional Blocked header. Retain I334 under #1381 for SDK parity, I340 under #1089 for provider authorization, I359 and I360 for Computer backends, I362 for Computer composition and I363 for Git approval. [I396](I396-snapshot-download.md) closes here with the prior implementation commit. No existing claim covers offline recording checks.

Follow the [roadmap](../roadmap/IMPLEMENTATION-ROADMAP.md) and the [Story's required reads](../backlog/active/PLUGIN-002-X-helper-protocol.md#required-reads). Recheck the effective claim before creating the implementation branch. The plugin repository keeps [Browser implementation](https://github.com/wjhuang88/talos-plugins/issues/9) and [Computer packaging](https://github.com/wjhuang88/talos-plugins/issues/10). Keep their existing producers and platform tests.

## Deliverable and verification

1. Add a bounded offline recording checker in `talos-plugin` and expose the same check in the CLI and the independent Kit. Reuse the native capability rules and existing Rust dependencies. Test the [Computer vectors](../../crates/talos-core/tests/fixtures/computer/v1) from `d1df3c93` for unchanged domain text and compare typed outcomes. Include repeated calls, errors, malformed input, bounds, wrong session or ID, cancelled and timed-out calls, lost replies, shutdown and redaction. Distinguish a cancelled check from a recorded cancellation and a missing receipt from a missing shutdown. Include escaped duplicate names, repeated payloads under new IDs and exact limits.
2. Run both commands on identical fixtures with networking disabled, empty PATH and private temporary homes. Compare reports, exit status and filesystem effects. Verify the standalone Kit dependency tree. Check help, update both READMEs, the [Kit guide](../../crates/talos-plugin-testkit/README.md) and the operator reference. Supply a reproducible example that needs no device or host process.
3. Run pinned formatting, locked targeted tests, strict Clippy, the MSVC cross-check under [LOCAL-DEV](../sop/LOCAL-DEV.md), both governance validators and `./scripts/release_preflight.sh`. Require independent technical, security and API review, applicable CI, five candidate Kit downloads and final merge checks. Add the new command to candidate records and host verification. Run positive and negative recordings with each actual binary during packaging. Verify each download and its companion record. The plugin repository must review candidate support separately and preserve the [published Kit pin](https://github.com/wjhuang88/talos-plugins/blob/04be51ec798bc8e3ab8a65c83fd47824c0fdd34b/.github/testkit-release.json).

A recording cannot establish identity, grant authority or recover a real effect. Keep launch, live timeouts, persistence, Browser integration, native devices and publication under their respective owners. On regression withdraw the additive commands. Existing archives and installed state need no migration.
