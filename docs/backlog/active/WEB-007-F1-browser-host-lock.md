# WEB-007-F1 Restore the locked external BrowserHost example

Status: Complete

Completion Commit: e9b6d7cfc524cdd0c7b7057096521aa052e51136

[WEB-007 / #452](WEB-007-optional-managed-browser-tool-core.md) retains the host contract. [PLUGIN-002 / #1189](PLUGIN-002-official-bundle-delivery.md) needs a working downstream check before migrating a Browser backend to [the receiving project](https://github.com/wjhuang88/talos-plugins/issues/9). This infrastructure task keeps the existing opt-in [external consumer](../../../tests/fixtures/browser-host-external/Cargo.toml) runnable. It introduces no product behavior or numbered iteration. [#1325](https://github.com/wjhuang88/talos/pull/1325) established the assignment on main at `e04d759e`.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | WEB-007-F1 synchronize the independent BrowserHost fixture lock with the existing network dependencies |
| Claimed At | 2026-12-15 |
| Source Issue | #452 |
| Governance Claim PR | #1325 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1325](https://github.com/wjhuang88/talos/pull/1325) merged after [independent review](https://github.com/wjhuang88/talos/pull/1325#issuecomment-7711947056), [CI](https://github.com/wjhuang88/talos/actions/runs/49377675104) and a [maintainer decision](https://github.com/wjhuang88/talos/pull/1325#issuecomment-7721118629). [Implementation #1331](https://github.com/wjhuang88/talos/pull/1331) passed [technical review](https://github.com/wjhuang88/talos/pull/1331#issuecomment-7721691780), [CI](https://github.com/wjhuang88/talos/actions/runs/49450567264) and a [separate maintainer decision](https://github.com/wjhuang88/talos/pull/1331#issuecomment-7722896231). |
| Implementation PR | #1331 |
| Last Updated | 2026-12-15 |
| Handoff / Release Condition | Locked execution accepted. Keep native delivery with #452 and #1189. |

## Reproduction and scope

At `f19d5125fc15c42a24a5992dce2f10d62bb91513`, export the host without `plugins/`. With Rust 1.99.0 and a populated registry, the I295 example, 71 browser executor tests and two Runtime tests passed. The independent sample failed before execution because Cargo could not use its tracked lock. Run the first command below against [the parent](https://github.com/wjhuang88/talos/commit/1db8c18e8e4e4b871fcf2fe0a5f2416b45abc2e2) and [the network change](https://github.com/wjhuang88/talos/commit/d8cb94d2aa7b63fe05a9d32b76b1061f59533ec4). The same fixture lock passed on the parent and failed on the change that added `rmcp` to `talos-tools/network`.

```sh
cargo metadata --locked --offline --format-version 1 --manifest-path tests/fixtures/browser-host-external/Cargo.toml
cargo run --locked --offline --manifest-path tests/fixtures/browser-host-external/Cargo.toml
```

In a disposable export, `cargo update --offline --workspace --manifest-path tests/fixtures/browser-host-external/Cargo.toml` retained all 371 existing package versions. It supplied just `rmcp 3.2.0` and `futures-executor 0.3.34` with the root lock's registry checksums and the missing edges from `talos-tools` and `futures`. The fixture ran successfully. A package-specific update also changed Windows resolution, so reject that broader diff. This independent workspace changes its dependency graph and requires a claim.

## Acceptance and recovery

1. After the claim takes effect, reproduce the failure on the current base and regenerate only the fixture lock. Preserve both manifests, the root lock, all previously locked packages, features and sources. Compare registry checksums and edges. Stop on unexpected resolution changes.
2. Run both commands above. Require the external process to verify default denial and one authorized operation. Repeat the [I295 commands](../../reference/I295-BROWSER-HOST-MIGRATION.md#runnable-local-example) and `cargo test --locked -p talos-tools --features network --lib browser_executor::`. Record the external command in that guide. Keep [I295](../../iterations/I295-web007f-frame-aware-browser-contract.md) and [WEB-007-F](WEB-007-F-frame-aware-contract.md) closed.
3. Run the governance and claim validators and `./scripts/release_preflight.sh`. Require independent review, applicable CI, a separate maintainer decision and verification of the proposed merge. Record the implementation commit before closure. If the check regresses, withdraw the fixture change and keep the failed command visible.

No product dependency, runtime, API, permission, schema, process carrier, Browser backend, workflow or release change. This sample uses a deterministic executor. Native browser operations and the [read-only connector under #508](BROWSER-001-read-only-browser-provider-connector.md) retain separate owners.

## Selection and required reads

Retain I164 paused and I249 deferred. I277, I302 and I318 remain in Review for human or device evidence. I324 remains blocked on a production decision. Keep I334 and I340 with their CLI, SDK and provider owners, I359, I360 and I362 with Computer, I363 with Git, I364 with hosted MCP and I375 with Bundle removal. No separate Blocked header was found. The open candidates #1089, #1293, #1322, #1323 and #1324 leave this fixture untouched. Keep the language Test Kit, guest builds and the Browser implementation outside the assignment.

Read the [collaboration procedure](../../sop/AGENT-COLLABORATION.md), [testing guide](../../sop/TESTING.md), [frame boundary](../../decisions/086-frame-aware-browser-invocation-boundary.md), [conditional backends](TOOL-014-conditional-tool-backends.md), [plugin boundary](../../decisions/027-plugin-runtime-boundary.md) and [fixture source](../../../tests/fixtures/browser-host-external/src/main.rs).

## Candidate verification on 2026-12-15

On Linux x86_64 at `507ae02e617cf272a2abf61f50ad32f2ffe9145a`, Cargo 1.99.0 rejected locked offline metadata with exit 101 because the fixture lock needed an update. Repeating the workspace update above changed only [the fixture lock](../../../tests/fixtures/browser-host-external/Cargo.lock). The application lock and both manifests stayed unchanged.

Compared all 371 prior records by name, version and source. Every checksum and dependency list matched after accounting for the two additional edges. Both new registry packages matched the versions, sources and checksums in the root lock. Locked metadata resolved the same 373 identities as the updated lock. Its SHA-256 changed from `8d493a2ad02a702a83afeef03d777ed47627aab29f7404044fd560777e65b201` to `d6e9f1b0830e50b88fb6ef03cda0cd25c46660bc7412d80c299c6ba61870b17b`.

The [guide commands](../../reference/I295-BROWSER-HOST-MIGRATION.md#runnable-local-example) passed offline. The external fixture observed one authorized call and default denial. The I295 example rejected the invalidated reference. Both Runtime tests and all 71 browser executor tests passed. Keep the production carrier and native browser evidence open under #1189 and #452.

## Acceptance on 2026-12-15

[#1331](https://github.com/wjhuang88/talos/pull/1331) merged `25dc0907705b7d95a06dc37c98e1063d97386c21` onto `505e3f824cf66c5fe766f1235f7dffec95c63720` at [e9b6d7cf](https://github.com/wjhuang88/talos/commit/e9b6d7cfc524cdd0c7b7057096521aa052e51136). Both parents and tree `8ae2f4cb6debad3cfc682ef18413fa7bcd762b72` match the independent merge calculation. The candidate and the [base](https://github.com/wjhuang88/talos/actions/runs/49454615090) each passed twelve CI checks. On the combined tree the untagged preflight passed 6,087 top-level tests, the external Runtime SDK and SQLite checks and both governance validators. Two existing SEARCH claim warnings remain.

Repeated both [offline commands](#reproduction-and-scope) from the merge with the pinned Rust 1.99.0 toolchain and a populated registry. Metadata resolved all 373 expected package identities. The fixture verified default denial and one authorized call. The [receipt](https://github.com/wjhuang88/talos/issues/452#issuecomment-7722978569) records the unchanged lock digest. This closes only the independent example. [Plugin #9](https://github.com/wjhuang88/talos-plugins/issues/9#issuecomment-7722981437) retains backend qualification. The host still needs real authorized execution under #452 and transport under #1189.
