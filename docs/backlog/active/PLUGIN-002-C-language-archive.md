# PLUGIN-002-C Offline portable language archive validation

Status: Review. [I365](../../iterations/I365-portable-language-archive.md) selects the first stage 2 reader under [PLUGIN-002 / #1189](PLUGIN-002-official-bundle-delivery.md).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | Shared offline schema 2 portable language ZIP reader and standalone Test Kit qualification |
| Claimed At | 2026-12-12 |
| Source Issue | #1189 |
| Governance Claim PR | #1290 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer selected official Bundle delivery under #1189. Require independent API and security review of the offline profile and implementation, exact-head CI and a separate merge decision. |
| Implementation PR | Not started |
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

The [platform qualifier](../../../scripts/package_plugin_testkit.py) exercises directory and archive contracts on the packaged binary. The release gate requires both schema mappings and both ABIs. Record the final candidate CI and independent review before closure. Resume B with an authorized release and pinned consumer run. The maintainer deferred the whole-workspace release on 2026-12-12. Continue candidate development without publishing a tag or crates.
