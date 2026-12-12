# PLUGIN-002-C Offline portable language archive validation

Status: In Progress upon #1290 merge. [I365](../../iterations/I365-portable-language-archive.md) selects the first stage 2 reader under [PLUGIN-002 / #1189](PLUGIN-002-official-bundle-delivery.md).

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
