# I403 Run host acceptance from two signed language releases

Status: Review

[PLUGIN-002-AC](../backlog/active/PLUGIN-002-AC-released-language-check.md), this claim and [ADR-151](../decisions/151-released-language-check.md) took effect in [#1441](https://github.com/wjhuang88/talos/pull/1441) at `e2da26a4`. This infrastructure iteration delivers an offline maintainer command. It makes no change to the installed product.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-AC check the two published language previews against host consumers without the source producer |
| Claimed At | 2026-12-21 |
| Source Issue | #1189 |
| Governance Claim PR | #1441 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer authorized merging validated PRs. Record independent technical, security and API review separately from that decision in [#1441](https://github.com/wjhuang88/talos/pull/1441) and the implementation PR. |
| Implementation PR | Not started |
| Last Updated | 2026-12-21 |
| Handoff / Release Condition | Reproduce the checks from the ten reviewed public files without plugin sources. Retain the producer and its CI until replacement and a real rollback pass. |

## Inventory and scope

At [7d0d89e8](https://github.com/wjhuang88/talos/commit/7d0d89e83c765afe62403779b4faf64fb7d596bc) the 394 numbered iteration documents retain I164 paused, I249 planned and deferred and I277, I302 and I318 in Review for visual, Windows and keyboard evidence. I324 remains active with its Git decision blocked. Retain I334 (#1381) with SDK, I340 (#1089) and I402 (#1440) with Provider, I359, I360 and I362 with Computer, and I363 with Git. No separate Blocked header. I401 is complete. No overlapping effective claim or open PR covers testing published TBND files in the host without the guest workspace.

Use the [roadmap](../roadmap/IMPLEMENTATION-ROADMAP.md) and [story requirements](../backlog/active/PLUGIN-002-AC-released-language-check.md#required-reads). Work mode is Standard. No deferred validation tracker. Start a separate implementation worktree at the effective merge or later. Retain the two [release records](https://github.com/wjhuang88/talos-plugins/blob/ef1a2b454adc4f75ae1180ba837c9941e0781192/docs/releases/language-0.3.0.md) and [prior operator evidence](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7901711691). The two existing public announcements and grant decisions must be rechecked before live use. Use disposable test stores only. No signing, public writes beyond reviewed PRs and issue records, or changes to repository settings.

## Verification

1. Cover exact pairing, missing and changed bytes, foreign or duplicate inputs, unsafe file types, deadline and cleanup with focused tests. Run the opt-in Rust check and the six host assertions against both published modules. Verify it cannot silently skip tests or execute one member before admission of the other.
2. Repeat on an isolated Linux export without `plugins/`, using a clean temporary home, a trusted clock, cached dependencies, read-only downloads and no network. Check valid installs, actual guest results, revocation, control failures and unchanged inputs. Compare the release and host receipts. Do not substitute a synthetic rollback for a real predecessor.
3. Run locked tests and strict Clippy, [Windows checks](../sop/LOCAL-DEV.md) where applicable, both governance validators, workspace preflight and native CI with the five Kit builds. Require independent technical, security and API review and final merge checks. Update the owner and iteration, derived indexes, guides and #1189. On failure stop the affected check, preserve sanitized evidence and keep the current producer and tests. Resume from the last verified files and the reviewed host revision.

## Candidate checks on 2026-12-21

The claim merged at [e2da26a4](https://github.com/wjhuang88/talos/commit/e2da26a4e3b6a1c2ce4b7ff45f8a5ba5659caed4). [#1442](https://github.com/wjhuang88/talos/pull/1442) then closed the independent I402 documents. No host code changed between those bases. This check is a maintainer tool. It adds no shipped command or test dependency to the product.

```sh
cargo test --locked --offline -p talos-plugin --features signed-bundles,wasm,code-intelligence --example verify_released_languages
cargo clippy --locked --offline -p talos-plugin --features signed-bundles,wasm,code-intelligence --example verify_released_languages -- -D warnings
bash scripts/validate_released_languages.sh --reviewed-previews /absolute/pair
```

- Verified the current grants separately and matched the immutable release IDs, annotated tags, five asset IDs per release, sizes and SHA-256 values with the [published inventory](https://github.com/wjhuang88/talos-plugins/blob/ef1a2b454adc4f75ae1180ba837c9941e0781192/docs/releases/language-0.3.0.md#published-files). Stop at 2027-01-19 14:10:00 UTC or earlier on withdrawal or uncertainty.
- Four focused tests failed with unchecked inputs and passed with the guards. A long temporary path reproduced an unrelated socket name length limit in one test. Using a character device for the special-file check lets the same four tests pass under a 130-character temporary path. Strict example Clippy and locked MSVC cross-check of tests and examples passed. The driver is for Unix maintainers. The Rust example refuses live checks on systems without the Unix file link count. Native Windows CI covers the existing host. The new command was exercised on Linux.
- On Linux x86_64, an isolated run with an empty executable search path checked the signed pair and rejected 45 variations. They included changing, dropping or growing each of ten files, substituting same-length metadata, duplicate or foreign inputs, links, a FIFO and invalid destinations. No rejected case produced a fixture. A separate driver test replayed controlled outputs. One control passed. Eight missing and eight duplicate result lines, three failed or skipped stages and five invalid invocations all failed with no scratch files left.
- The offline export excluded all of `plugins/` and used Rust 1.99.0, a read-only source tree, cached dependencies, read-only public inputs, an empty home and no network. Both installed previews matched their independent initial roots, TBND lengths and digests, module digests and versions. Neither binding initialized before dispatch. The Rust call left Python uninitialized. Disabling and clearing Rust invalidated the retained handle while Python returned a fresh symbol. Stopping Python also retired its cloned context.
- Six host checks passed with those same modules. The two ABI and installation examples ran for both guests. Named tests confirmed TUI segments, all four symbol tools, real permission denial and independent lifetimes. All ten files were unchanged. The home and temporary parent were empty on return.

[The claim push](https://github.com/wjhuang88/talos/actions/runs/50731466705) was cancelled by a newer main revision after the [Windows Desktop job](https://github.com/wjhuang88/talos/actions/runs/50731466705/job/156547249128) timed out waiting for an Auto tool result. The same [Windows job on the next documentation-only main](https://github.com/wjhuang88/talos/actions/runs/50733011445/job/156552406709) passed. The cause remains undetermined. The candidate requires its own native validation, Kit downloads and independent review.
