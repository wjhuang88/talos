# PLUGIN-002-D Signed offline Bundle installation

Status: Review under #1292. [I366](../../iterations/I366-signed-offline-installation.md) is a stage 2 host deliverable under [PLUGIN-002 / #1189](PLUGIN-002-official-bundle-delivery.md).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | PLUGIN-002-D signed offline Bundle verification, consented installation and rollback for portable language archives |
| Claimed At | 2026-12-12 |
| Source Issue | #1189 |
| Governance Claim PR | #1292 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer selected candidate development and permits a higher Rust minimum. Require independent security and API review, exact-head CI and a separate merge decision. No publication. |
| Implementation PR | Not started |
| Last Updated | 2026-12-12 |
| Handoff / Release Condition | Record installed offline candidate evidence, trust and recovery tests. Return online transport, production keys, activation and discovery to the parent. |

## Deliverable

Use [ADR-117](../../decisions/117-signed-offline-bundle-installation.md) to verify independently pinned local repository metadata, select a signed release for this host, import its intact portable ZIP into a private user directory and explicitly return to the previous eligible version. Provide read-only verification and status plus consented install and rollback commands. Require a shared host library with bounded inputs, typed failures and no guest execution. Preserve directory loading, explicit resolution and existing state.

[Plugin task #26](https://github.com/wjhuang88/talos-plugins/issues/26) owns independent signed test output. Pin the reviewed decision there. Test identical producer bytes in both repositories and record the source revisions, initial public root digest, ZIP digests and checks. Keep disposable keys outside production trust. The published executable and fixed consumer digest stay with [B](PLUGIN-002-B-testkit-distribution.md).

## Boundaries

Do not enable online access, automatic startup, tool dispatch, new grants, native activation, publication or source removal. The [regional route](../../proposals/PLUGIN-002-official-delivery-contract.md#mainland-china-delivery-and-fallback) must later use the same signed identity and verification rules. Keep the three-carrier field tests, signed official releases, #616 multi-language composition, Browser #452 and Computer #1192 in their existing scopes. The parent owns separate HTTPS transport and offline discovery decisions.

## Candidate evidence on 2026-12-12

[Claim #1292](https://github.com/wjhuang88/talos/pull/1292) merged at `5fedefd9e0c9fbe0bfac22011041eba57aad9bcd`. The CLI uses the optional `talos-plugin/signed-bundles` feature before model initialization. The [operator guide](../../reference/OFFLINE-BUNDLES.md) covers initial trust, consent, installation, recovery and withdrawal. A successful install leaves the ZIP inactive.

The Linux host candidate consumed [plugin PR #30](https://github.com/wjhuang88/talos-plugins/pull/30) at `3529df6fe4c0eaf0077fd626bd3375d0249909bf`. [CI run 48987709007](https://github.com/wjhuang88/talos-plugins/actions/runs/48987709007) passed all four checks. The disposable root fingerprint came from the trusted test run log. Its metadata expires at `2026-12-19T14:51:20Z`. These values identify one rehearsal only.

| Signed input | SHA-256 |
|---|---|
| Initial public root | `520aef8b2dee911b9c9c5b9acc40927d908a7dd13026f1bcb65cd4534802d21e` |
| Portable 0.1.0 | `c76447371d0166b6811cbcc16e226381622621bf833679dd32f2cca45c91f620` |
| Synthetic 0.1.1 | `6d8a9f94b07c4ad37169dae65f87ffae6fbb3876b7f1f9c01f3d05c844211ff9` |

Both ZIPs were 1,143,975 bytes. The first matched the separate unsigned development artifact byte for byte. The standalone Kit verified both Rust and Python providers in each ZIP. Separate CLI invocations rejected incorrect consent without creating a store, installed 0.1.0, upgraded to 0.1.1, reinstalled identical bytes, rejected ordinary downgrade, rolled back once and refused a second rollback. A wrong pin, altered timestamp signature, changed targets metadata and truncated ZIP each failed read-only verification without creating the destination. A separate local signing fixture verified withdrawal, stale replay rejection, root recovery and interruption around both publish steps. The CI private keys were discarded.

Independent review of the first local candidate found that initial recovery could delete unrelated files with staging names. Regression tests reproduced the failure before the fix. Before a verified trust record exists, the installer now checks the directory before and after acquiring the lock. It resumes only an exact prefix of the expected initial record under a digest-specific name. Destructive recovery is confined to an initialized store. Repeat the independent review on the corrected candidate.

## Dependencies and remaining checks

Rust 1.96 is the workspace minimum. Development and CI stay on 1.99.0. Linux checks covered the locked 1.96 workspace, no default plugin features, the independent Kit build and graph, focused host tests, strict Clippy and a Windows MSVC test cross-check. The standalone Kit excludes tuffet, RSA and Ed25519. The verifier uses tuffet 0.1.0 and hex under MIT or Apache-2.0, ed25519-dalek 3.0.0 under BSD-3-Clause and jiff under Unlicense or MIT. The [temporary RSA exception](../../decisions/117-signed-offline-bundle-installation.md) requires another upstream check before publication. Only Ed25519 keys reach verification.

Before closure, record the exact host and producer commits, workspace preflight, native CI, independent security and API reviews and the separate maintainer decisions. Repeat the receipt against that host revision and link it from [plugin #26](https://github.com/wjhuang88/talos-plugins/issues/26). If the old repository has expired, regenerate both candidates under a fresh disposable root and record new evidence. Do not relax expiry or reset an existing store.
