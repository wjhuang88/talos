# I395 Refresh an installed language's signed metadata

Status: Complete

Completion Commit: 46ee39e05bfc83667637bc5384504c5f4148a9ca

[PLUGIN-002-V](../backlog/active/PLUGIN-002-V-refresh.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) gives an operator an explicit way to receive renewals and withdrawals. [ADR-144](../decisions/144-bundle-refresh.md), the assignment and activation took effect together on the reviewed governance merge.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-V explicit metadata refresh for one installed language from GitHub Releases |
| Claimed At | 2026-12-18 |
| Source Issue | #1189 |
| Governance Claim PR | #1417 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1417](https://github.com/wjhuang88/talos/pull/1417) established the claim at `c0970429`. [#1418](https://github.com/wjhuang88/talos/pull/1418) records independent technical, security and API review of `4019cf7f` and the separate maintainer decision after all 17 checks passed. |
| Implementation PR | #1418 |
| Last Updated | 2026-12-18 |
| Handoff / Release Condition | Verify renewal and withdrawal using the CLI with isolated stores. Retain production trust and publication under #1189. |

## Inventory and dependencies

At `82e7a44c`, 386 numbered iteration files were inspected. Keep I164 paused and defer Planned I249. Keep I277, I302 and I318 in Review for visual, Windows and physical keyboard evidence. Keep I324 active with its Git production decision blocked. No further Blocked header surfaced. Retain I334 with #1381 for CLI and SDK parity, I340 with #1089 for providers, I359, I360 and I362 with Computer, and I363 with Git. Their scopes and the two open PRs do not cover metadata refresh. Recheck the main branch and open PRs before implementation.

Follow the [roadmap](../roadmap/IMPLEMENTATION-ROADMAP.md) and the [delivery contract](../proposals/PLUGIN-002-official-delivery-contract.md#installation-and-startup). Depend on signed storage, [I389](I389-github-releases.md) and the [release layout](https://github.com/wjhuang88/talos-plugins/blob/ab214889eda7de3065533a7f1cbad5ba9b281835/docs/decisions/008-github-releases.md). Use isolated candidates for host validation. Producer publication stays with [plugin #80](https://github.com/wjhuang88/talos-plugins/issues/80).

## Deliverable and validation

1. Add a bounded trust refresh in `talos-plugin` and an explicit CLI command. Preview one installed Rust or Python package against an operator-selected GitHub release. After exact approval update only trusted metadata. Use the [Story acceptance cases](../backlog/active/PLUGIN-002-V-refresh.md#acceptance). Preserve the published install, rollback and download APIs, consent formats and store schema.
2. Run the locked plugin and CLI tests. Verify both languages, an expired local index, renewal, rotation, withdrawal, stale history, invalid input, changed consent, concurrent writers, transport failure and cancellation. Prove no payload request, guest launch or change to a different ID. Compare offline status after restart. Check that a withdrawn package loses access on the next use.
3. Run the real CLI in an isolated store against signed fixtures. Use controlled HTTPS and the existing redirect harness to check request paths, count, host policy and absence of archive fetches. Run pinned format, strict Clippy and `./scripts/release_preflight.sh`, applicable CI, independent technical, security and API review, then compare the final merge tree. Record both revisions, commands and results before closure.

Update both READMEs, CLI help and [operator guidance](../reference/OFFLINE-BUNDLES.md). On regression suspend the refresh command. Keep authenticated history and prior selections. Never restore stale metadata. Leave production trust, scheduled updates, catalog discovery, actual publication and source removal under #1189.

## Local rehearsal

The implementation branch starts at [the #1417 merge](https://github.com/wjhuang88/talos/commit/c0970429b75ba0769b7d6ec63660859e47275100). The original host lacked `signed::refresh`. Run `cargo test --locked -p talos-plugin --features signed-bundles,wasm,code-intelligence --lib refresh` to exercise the eight consent, trust, policy, recovery and session cases. Use `cargo test --locked -p talos-cli --bin talos bundle:: -- --nocapture` with the three [I389 test inputs](I389-github-releases.md#local-rehearsal-on-2026-12-17). All 26 CLI cases passed with both versions of each language from [plugin main](https://github.com/wjhuang88/talos-plugins/actions/runs/50288639200) at [12cf9901](https://github.com/wjhuang88/talos-plugins/commit/12cf990164737da4ea01908e2768f3ae07cac30f). The 20 files matched the build record with SHA-256 `080bce280e07af5b82a42589d923f9130bffb72d863d7fda139f9c2843905cc7`.

For a separate rehearsal, the [publisher](https://github.com/wjhuang88/talos-plugins/blob/12cf990164737da4ea01908e2768f3ae07cac30f/docs/releases/README.md) staged and restored four disposable snapshots per language. The public preview Kit verified the inputs. The locked CLI installed 0.3.0 offline. The CLI test harness then served the metadata over two isolated TLS endpoints with one GitHub asset redirect per available file. For each language it used test locators 0.3.1 for renewal, 0.3.2 for dual-quorum root rotation and withdrawal of all targets, and 0.3.3 for restoring the original identity. Each preview made five origin and four asset requests with one root, or six and five with two. Approval repeated each inspection twice. No payload was requested. Reusing a superseded digest failed.

Fresh CLI processes checked `bundle status` before and after every approval. Both sequences moved from eligible to eligible, withdrawn and eligible. File comparisons found only the corresponding trust record changed. The isolated run used an empty executable search path and no external network. The GitHub endpoints were test fixtures. Production signing, published attachments and automatic requests remain outside this change.

Pinned strict Clippy on all plugin and CLI targets and `cargo xwin check --locked -p talos-plugin -p talos-cli --tests --target x86_64-pc-windows-msvc` passed. Require workspace preflight, native CI, Kit qualification and independent review before merge.

## Acceptance on 2026-12-18

The [implementation](https://github.com/wjhuang88/talos/commit/4019cf7f0a31cdfc4ab2134709c283fc5bfd8c56) merged in [#1418](https://github.com/wjhuang88/talos/pull/1418) at [46ee39e0](https://github.com/wjhuang88/talos/commit/46ee39e05bfc83667637bc5384504c5f4148a9ca). The resulting tree matched `a0de474d48db5f872d3c03a2cc7daabe71b90c33`. With Rust 1.99.0, `RUST_TEST_THREADS=2 ./scripts/release_preflight.sh` passed 6,230 workspace tests, five runtime SDK configurations and the external SQLite example. The existing isolated Git case runs through its parent. Both governance validators passed with the two existing Search warnings.

All [12 CI checks](https://github.com/wjhuang88/talos/actions/runs/50295827203) and [five Kit jobs](https://github.com/wjhuang88/talos/actions/runs/50295827047) passed. The five downloaded ZIP digests and all ten files matched the candidate. The Linux x86_64 musl Kit had SHA-256 `005dff42ef4eb42cdf9e60f50473ed0463c162739c3f3da0c9f7c6bc4918eb8f`. With the candidate CLI and no external network or PATH tools, the [plugin main downloads](https://github.com/wjhuang88/talos-plugins/actions/runs/50294732348) passed offline checks in both language orders, including wrong pins, invalid signatures, inactive installation, upgrade, cache reuse and rollback. All 20 inputs matched the build record with SHA-256 `0f3a9a6ce8eaa20210e455a1ffb231880b7b5ded2de18732b1a93cb9cafbe863`.

The same CLI also exercised Rust and Python with a loopback model. Print, pipe, inline and RPC each dispatched four calls across the two real WASM modules with explicit choices and again with saved choices. A fresh profile without a choice and a run bypassing saved choices made no guest calls. The request, output and log checks found no private choice material.

The refresh rehearsal used temporary keys and controlled endpoints. [I396](I396-snapshot-download.md) covers the separate case of a new installation from a renewed snapshot. Production trust and release qualification remain open under #1189.
