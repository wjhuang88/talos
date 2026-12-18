# I396 Install a language from an exact GitHub snapshot

Status: Complete

Completion Commit: 4862e234e67c4d01938b4e3e43d5fabf6cf12089

[PLUGIN-002-W](../backlog/active/PLUGIN-002-W-snapshot-download.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) covers [ADR-145](../decisions/145-snapshot-download.md). Claim, activation and decision took effect together on the reviewed merge.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-W select a signed GitHub snapshot independently of the requested language version |
| Claimed At | 2026-12-18 |
| Source Issue | #1189 |
| Governance Claim PR | #1419 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1419](https://github.com/wjhuang88/talos/pull/1419) established the claim at `c06713bd`. [#1420](https://github.com/wjhuang88/talos/pull/1420) records independent technical, security and API review of `1f5b2a43` and the separate maintainer decision after all 12 checks passed. |
| Implementation PR | #1420 |
| Last Updated | 2026-12-18 |
| Handoff / Release Condition | Verify both languages against renewed snapshots in empty stores and preserve original download behavior. Production trust and publication remain under #1189. |

## Inventory and dependencies

At `46ee39e0`, the inventory covers 387 numbered iterations. Retain I164 paused and defer Planned I249. Keep I277, I302 and I318 in Review for visual, Windows and physical keyboard evidence. Keep I324 active with the Git decision blocked. No other Blocked header surfaced. Keep I334 under #1381 for SDK parity and I340 under #1089 for provider authorization. Computer work stays with I359, I360 and I362. I363 retains Git approval. [I395](I395-bundle-refresh.md) delivered installed metadata refresh and closes here against prior implementation evidence. No existing owner covers a separate GitHub Release locator on first download.

Follow the [roadmap](../roadmap/IMPLEMENTATION-ROADMAP.md) and [the release mapping](https://github.com/wjhuang88/talos-plugins/blob/8ed4f6087627e4bf57ad996809bb92d5a633b4d2/docs/decisions/008-github-releases.md). Depend on the verified [GitHub transport](I389-github-releases.md) and the shared GitHub base constructor in I395. Recheck the current target and open PRs before implementation.

## Deliverable and validation

1. Extend only the explicit CLI download path. Add the optional GitHub locator in [the Story](../backlog/active/PLUGIN-002-W-snapshot-download.md#deliverable). Verify both versions before any request. Preserve direct URL checks, alternate site policy, the release asset redirect and existing approval and installation semantics. Document the command in CLI help, both READMEs and [the download guide](../reference/LANGUAGE-DOWNLOAD.md).
2. Run the locked CLI tests. Exercise preview, inactive installation, receipt, offline status, retry, stale or crossed approval, invalid inputs and withdrawal for independent Rust and Python test repositories. Check the requested names and absence of unintended payloads through the existing two-origin TLS harness. Compare selected bytes with a pinned producer record.
3. Run pinned format, strict Clippy, both governance checks, `./scripts/release_preflight.sh`, applicable CI and independent technical, security and API review. Verify the merge tree and report release limits. On regression use restored signed repositories offline, retain exclusions and trust history, and withdraw the option. Keep [production delivery](https://github.com/wjhuang88/talos-plugins/issues/80) separate.

## Local rehearsal

The branch starts at the [#1419 merge](https://github.com/wjhuang88/talos/commit/c06713bd7a4dcb1f28d36d3e4a8af50e8f35fc0c). The old CLI rejected the separate release argument. Run `cargo test --locked -p talos-cli --bin talos bundle:: -- --nocapture` with the three [I389 inputs](I389-github-releases.md#local-rehearsal-on-2026-12-17) from [plugin build 50294732348](https://github.com/wjhuang88/talos-plugins/actions/runs/50294732348) at [8ed4f608](https://github.com/wjhuang88/talos-plugins/commit/8ed4f6087627e4bf57ad996809bb92d5a633b4d2). The 20 files matched the build record with SHA-256 `0f3a9a6ce8eaa20210e455a1ffb231880b7b5ded2de18732b1a93cb9cafbe863`.

The [two local TLS servers](../../crates/talos-cli/src/bundle/transport/tests/github.rs) simulated GitHub and its asset host. Each language started with an empty store. Using test release 0.3.1 and package 0.3.0, the preview fetched five metadata paths with four asset redirects. The approved operation repeated that inspection twice and fetched only the signed file. Installed SHA-256 values matched the Rust and Python inputs. Offline discovery reported the exact versions inactive. Changing the tag, target or destination invalidated consent. Reuse under a second approved tag fetched only metadata. The version receipt and package stayed byte-identical while the selection recorded the reviewed source.

Disposable signed indexes with one target and zero targets both refused an absent version. Approval preserved verified trust alone. No replacement or archive request occurred. A separate offline rehearsal covered both installation orders, upgrades and rollback with the [I395 Kit candidate](https://github.com/wjhuang88/talos/actions/runs/50295827047). Pinned CLI Clippy with all targets and `cargo xwin check --locked -p talos-cli --tests --target x86_64-pc-windows-msvc` passed. Require workspace preflight, native CI and independent review before merge. Real GitHub attachments and production root custody remain open.

## Acceptance on 2026-12-18

The [implementation](https://github.com/wjhuang88/talos/commit/1f5b2a430d04eaf57cbd77ef0caeb46be894d13f) merged in [#1420](https://github.com/wjhuang88/talos/pull/1420) at [`4862e234`](https://github.com/wjhuang88/talos/commit/4862e234e67c4d01938b4e3e43d5fabf6cf12089). The resulting tree matched `d876853c4e63fb2f2dedea6d6210fa0118caf881`. All [12 checks](https://github.com/wjhuang88/talos/actions/runs/50309743317) passed. On Rust 1.99.0 both governance validators passed with two existing Search warnings. All 27 CLI bundle tests, strict Clippy and the MSVC cross-check passed. An initial workspace run timed out in the unchanged session model rebuild test. It passed five times in isolation. The full `./scripts/release_preflight.sh` rerun passed 6,231 tests, including the parent of the existing isolated Git case.

A further isolated rehearsal used the CLI with SHA-256 `34ac4192aaa460d6330ec114d3e3d7eda968651ad4b9ec82683670de6dd83280`. For each language the 0.3.1 snapshot supplied 0.3.0 once. After root rotation and withdrawal in 0.3.2, the 0.3.3 test snapshot reauthorized the original bytes. Neither step transferred a payload. Both original receipts stayed intact, old snapshots failed and the other language stayed unchanged. These controlled inputs exercise cache reuse. The [publisher recovery plan](https://github.com/wjhuang88/talos-plugins/blob/04be51ec798bc8e3ab8a65c83fd47824c0fdd34b/docs/proposals/language-releases.md#recovery-before-a-previous-release-exists) instead requires new bytes under a new version to repair a defective release.

The [published preview](https://github.com/wjhuang88/talos/releases/tag/v0.12.0-preview.2) still requires a matching tag or offline restoration. Production roots, protected GitHub publication and acceptance against actual published packages remain open.
