# I397 Check recorded helper messages offline

Status: Complete

Completion Commit: 4b02f1c30ac539d966f4655cb0101b28300cb747

[PLUGIN-002-X](../backlog/active/PLUGIN-002-X-helper-protocol.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) covers [ADR-146](../decisions/146-helper-protocol.md). The claim, activation and decision took effect together in #1421.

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

## Inventory and dependencies

At `4862e234` we checked 388 numbered iterations. Retain I164 paused, defer Planned I249, and keep I277, I302 and I318 in Review for visual, Windows and physical keyboard acceptance. I324 stays active with its Git decision blocked. There is no additional Blocked header. Retain I334 under #1381 for SDK parity, I340 under #1089 for provider authorization, I359 and I360 for Computer backends, I362 for Computer composition and I363 for Git approval. [I396](I396-snapshot-download.md) closes here with the prior implementation commit. No existing claim covers offline recording checks.

Follow the [roadmap](../roadmap/IMPLEMENTATION-ROADMAP.md) and the [Story's required reads](../backlog/active/PLUGIN-002-X-helper-protocol.md#required-reads). Recheck the effective claim before creating the implementation branch. The plugin repository keeps [Browser implementation](https://github.com/wjhuang88/talos-plugins/issues/9) and [Computer packaging](https://github.com/wjhuang88/talos-plugins/issues/10). Keep their existing producers and platform tests.

## Deliverable and verification

1. Add a bounded offline recording checker in `talos-plugin` and expose the same check in the CLI and the independent Kit. Reuse the native capability rules and existing Rust dependencies. Test the [Computer vectors](../../crates/talos-core/tests/fixtures/computer/v1) from `d1df3c93` for unchanged domain text and compare typed outcomes. Include repeated calls, errors, malformed input, bounds, wrong session or ID, cancelled and timed-out calls, lost replies, shutdown and redaction. Distinguish a cancelled check from a recorded cancellation and a missing receipt from a missing shutdown. Include escaped duplicate names, repeated payloads under new IDs and exact limits.
2. Run both commands on identical fixtures with networking disabled, empty PATH and private temporary homes. Compare reports, exit status and filesystem effects. Verify the standalone Kit dependency tree. Check help, update both READMEs, the [Kit guide](../../crates/talos-plugin-testkit/README.md) and the operator reference. Supply a reproducible example that needs no device or host process.
3. Run pinned formatting, locked targeted tests, strict Clippy, the MSVC cross-check under [LOCAL-DEV](../sop/LOCAL-DEV.md), both governance validators and `./scripts/release_preflight.sh`. Require independent technical, security and API review, applicable CI, five candidate Kit downloads and final merge checks. Add the new command to candidate records and host verification. Run positive and negative recordings with each actual binary during packaging. Verify each download and its companion record. The plugin repository must review candidate support separately and preserve the [published Kit pin](https://github.com/wjhuang88/talos-plugins/blob/04be51ec798bc8e3ab8a65c83fd47824c0fdd34b/.github/testkit-release.json).

A recording cannot establish identity, grant authority or recover a real effect. Keep launch, live timeouts, persistence, Browser integration, native devices and publication under their respective owners. On regression withdraw the additive commands. Existing archives and installed state need no migration.

## Acceptance on 2026-12-18

[#1422](https://github.com/wjhuang88/talos/pull/1422) merged [`5022966e`](https://github.com/wjhuang88/talos/commit/5022966ee3259cecbd1ff473954ce03d5589eada) at [`4b02f1c3`](https://github.com/wjhuang88/talos/commit/4b02f1c30ac539d966f4655cb0101b28300cb747). The tree matched `3d9d1ac407760ae930abfd32ba297ab6a1b92b18`. Both governance checks passed with two existing Search warnings. The initial preflight stopped on two checkpoint tests. Both passed in isolation and the complete locked `./scripts/release_preflight.sh` rerun passed 6,239 tests. Formatting, strict Clippy, MSVC test compilation, backtrace redaction, the example and eleven packaging tests passed. The Kit dependency check kept the CLI, agent, runtime, provider and interactive clients out of its build.

All 17 checks passed across [native CI](https://github.com/wjhuang88/talos/actions/runs/50323146200) and [Kit qualification](https://github.com/wjhuang88/talos/actions/runs/50323146362). We checked the five Actions archive digests, then ran `scripts/verify_plugin_testkit_release.py` on the ten downloaded files with the source commit above. The binaries used the development version `0.12.0-preview.2`. The published preview still provides four commands. [Plugin #110](https://github.com/wjhuang88/talos-plugins/pull/110) at [`52c4cc96`](https://github.com/wjhuang88/talos-plugins/commit/52c4cc962f779e7759250acd7b44fd9c1171504a) accepted each Linux pair only in the matching mode.

| Kit target | Executable SHA-256 |
|---|---|
| `aarch64-apple-darwin` | `9ba2887a137b3a5385a35d566fd2e2573c9658e5c0f4cf76fe28158ad90d80cb` |
| `aarch64-unknown-linux-musl` | `484b0f91595218e437b5cf14b5539725fd7bccc0a2d81985d9fdd26c7d892917` |
| `x86_64-apple-darwin` | `adf2f05b2881c8299f34765d71b7bc951ca7a896fabe54c94e58d391c1466388` |
| `x86_64-pc-windows-msvc` | `161cbe69ad718d89fe31e84aed328a817c62fe506451858b57d2b7142d5f3c9c` |
| `x86_64-unknown-linux-musl` | `c85b0f0d57cf4f9cf62e6f4bd9791d589c27cd5a61bfdeb51956fc1a59521675` |

The Linux x86_64 musl download and Talos returned identical output, diagnostics and exit codes for 15 recordings with networking disabled, an empty PATH and private homes. Inputs and homes stayed unchanged. The same Kit matched nine [language inputs](https://github.com/wjhuang88/talos-plugins/actions/runs/50323026651) and twelve [native package reports](https://github.com/wjhuang88/talos-plugins/actions/runs/50323026591). No downloaded helper ran.

The two [Computer v1 fixture trees](https://github.com/wjhuang88/talos-plugins/tree/52c4cc962f779e7759250acd7b44fd9c1171504a/computer/v1) matched `972c36d882dee84dec060ce4f8ca3f3f613b1f21`. Two invocations of a locally built Linux GNU simulator returned the original success and stale-target replies. A synthetic [recording](../reference/HELPER-PROTOCOL.md) with these replies reported one result and one error. Losing the second reply or receiving it after cancellation produced an indeterminate result. [#1189](https://github.com/wjhuang88/talos/issues/1189) still owns live transport, supervision, recovery, installed acceptance and publication.
