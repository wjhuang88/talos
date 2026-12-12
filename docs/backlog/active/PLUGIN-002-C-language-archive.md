# PLUGIN-002-C Offline portable language archive validation

Status: Complete

Completion Commit: 257f805c898b6a8903dd5de8d755503bcc69be4e

[I365](../../iterations/I365-portable-language-archive.md) delivered the first stage 2 reader under [PLUGIN-002 / #1189](PLUGIN-002-official-bundle-delivery.md).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | Shared offline schema 2 portable language ZIP reader and standalone Test Kit qualification |
| Claimed At | 2026-12-12 |
| Source Issue | #1189 |
| Governance Claim PR | #1290 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer selected official Bundle delivery under #1189. Require independent API and security review of the offline profile and implementation, exact-head CI and a separate merge decision. |
| Implementation PR | #1291 |
| Last Updated | 2026-12-12 |
| Handoff / Release Condition | Record the reviewed archive contract, shared vectors and candidate results, then hand off release qualification to B and production trust and installation to the parent. |

## Deliverable

The [offline archive profile](../../decisions/116-portable-language-archives.md) is additive to ADR-073. The [stage 1 Kit](PLUGIN-002-A-wasm-testkit.md) and the existing host validation library are prerequisites. Use the same archive reader in both. Authors must be able to run `talos-plugin-testkit validate`, `test` and `verify` against a ZIP of one or more language modules without a Talos checkout, user installation, model, network or process helper.

Prove the host and Kit agree on the static vectors. Verify the actual ABI of every component in the bounded dynamic probe. Exercise a real Rust and Python candidate together, with reversed order and independently altered entries. Preserve explicit directory mode and report supported formats in the packaged executable qualification. Record release and producer handoff separately from this offline check.

## Boundaries

The [binary distribution owner](PLUGIN-002-B-testkit-distribution.md) retains release execution, URLs and pinned consumption. Integrate qualification changes only after the #1285 workflow has landed. The [plugin owner](https://github.com/wjhuang88/talos-plugins/issues/4) owns independent archive production and applicable notices. Only reviewed versioned contract material crosses the repository boundary. Retain the old producer through the installed acceptance and rollback gates.

There is no filesystem extraction, automatic discovery, native execution, production trust decision, installation, release, source deletion or change to #616 routing in this slice. Keep the signed index, mirror fallback and [mainland acceptance](../../proposals/PLUGIN-002-official-delivery-contract.md#mainland-china-delivery-and-fallback) with the parent. Successful static validation cannot substitute for those checks.

## Candidate checks

Reader and Kit source `770ed2cb0122bd8c5fae274d6812d7e4cc12c1d1` builds on #1285. Locked tests and strict Clippy with all features passed for both crates. The standalone normal dependency tree includes only the core, permission, text and plugin Talos libraries. The new locked packages are zip 9.9.0 (MIT), typed-path 0.13.0 (MIT or Apache-2.0) and constant_time_eq 0.6.2 (CC0-1.0, MIT-0 or Apache-2.0). Their Rust requirements are at most 1.89. Pin zip exactly for its iterable reader and header inspection APIs. Use the Rust Deflate backend with other codecs disabled.

The [plugin producer](https://github.com/wjhuang88/talos-plugins/pull/25) merged as `e92b146db27d7ddabef0b2c9282c55c22ab72a74`. Its [PR run](https://github.com/wjhuang88/talos-plugins/actions/runs/48958370923) at `59b8c16328be0a15b3f39c6ae6512495243fee75` provided a 1,143,975-byte ZIP with SHA-256 `c76447371d0166b6811cbcc16e226381622621bf833679dd32f2cca45c91f620`. Both WASM digests match ADR-116. The locally built x86_64 Linux musl Kit at the reader revision had SHA-256 `9bd5fc01d1650277d605394935404f032260a1a9ab5bb463f7895fc0df74ee97`. The receiving verification script accepted the example, both development directories and this ZIP. All three actions in a clean temporary home accepted the ZIP and a reversed declaration order, and rejected independent changes to each provider, license and notice. Keep the [producer evidence](https://github.com/wjhuang88/talos-plugins/issues/4#issuecomment-7649322174) separate from published release qualification.

The [platform qualifier](../../../scripts/package_plugin_testkit.py) exercises directory and archive contracts on the packaged binary. The release gate requires both schema mappings and both ABIs. Resume B with an authorized release and pinned consumer run. The maintainer deferred the whole-workspace release on 2026-12-12. Continue candidate development without publishing a tag or crates.

## Final qualification

[PR #1291](https://github.com/wjhuang88/talos/pull/1291) passed independent API and security review at base `ebed669535950240ba4702fde460c26e7dd5c5b3`, head `4031b34a73bec44f3acb048cb03b8e5642eda3e1`. After the initial registration failure, I365 mirrored the Story claim. Both validators, `./scripts/release_preflight.sh` with the explicit base, [workspace CI](https://github.com/wjhuang88/talos/actions/runs/48976819533) and [five native Kit jobs](https://github.com/wjhuang88/talos/actions/runs/48976819496) passed on that final head. The release verifier accepted all ten downloaded files for 0.11.7, directory schema 1, portable ZIP schema 2, both language ABIs and all three commands.

| Target | Bytes | Executable SHA-256 |
|---|---:|---|
| aarch64-apple-darwin | 11792976 | `e0fd9aa3407b41d326f779dcf306065aebae08fc4479713bbd6b76ecbe4fd516` |
| aarch64-unknown-linux-musl | 11868824 | `dc6ab61181fabc469e782d9ebc941f06c91925f96a85288a28951faa75524754` |
| x86_64-apple-darwin | 15225280 | `21b92ae7726bc437bec810ce51d3af8131efe5f3901471a4567cb8c4d9a454dc` |
| x86_64-pc-windows-msvc | 17947136 | `df722c805792494060499dabf2c3523a8f110391ac5caec990fcf208848c767e` |
| x86_64-unknown-linux-musl | 16551112 | `8895c0f761d28f3f8c715a4fff45f0be41e40236af5c92516be60685c064667a` |

The downloaded x86_64 musl binary passed the [receiving checks](https://github.com/wjhuang88/talos-plugins/issues/4#issuecomment-7652204099) with the actual producer ZIP above. In an empty home, all three commands accepted original and reversed declarations and rejected independent changes to both modules and both notice assets. [Plugin PR #27](https://github.com/wjhuang88/talos-plugins/pull/27) records the handoff. B remains in Review because the maintainer deferred whole-workspace publication. The existing v0.11.7 release predates the tool.

The first [Windows workspace job](https://github.com/wjhuang88/talos/actions/runs/48976819533/job/150640915903) on that head timed out waiting two seconds for `canonical_turn_events_are_contiguous_and_actor_persistence_replays_messages`. The focused test passed locally on Linux and again in 20 repetitions with four processes. The [failed-job rerun](https://github.com/wjhuang88/talos/actions/runs/48976819533/attempts/2) passed without a code or test change. The [second Windows log](https://github.com/wjhuang88/talos/actions/runs/48976819533/job/150653657078) explicitly reports this test as passed. The cause of the initial timeout is unconfirmed.
