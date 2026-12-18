# I398 Use a reviewed GitHub snapshot in the TUI

Status: Review

[PLUGIN-002-Y](../backlog/active/PLUGIN-002-Y-tui-snapshots.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) covers [ADR-147](../decisions/147-tui-snapshots.md). Claim, activation and decision took effect together on merge.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-Y use the reviewed GitHub index tag independently of the approved package version in the TUI |
| Claimed At | 2026-12-19 |
| Source Issue | #1189 |
| Governance Claim PR | #1424 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1424](https://github.com/wjhuang88/talos/pull/1424) established the claim and activation at `5b58ac70`. Require independent technical, security and API review, both validators, applicable CI and a separate maintainer decision before merge. |
| Implementation PR | Not started |
| Last Updated | 2026-12-19 |
| Handoff / Release Condition | Check both languages with renewed metadata and preserve explicit consent, exact package identity and offline defaults. Leave production trust with #1189. |

## Inventory and dependencies

At `55c8626e` the inventory covered 389 numbered iterations. Keep I164 paused and defer Planned I249. Keep I277, I302 and I318 in Review pending visual, Windows and keyboard evidence. I324 stays active with its Git decision blocked. No other Blocked header was present. Retain the SDK and provider assignments I334 (#1381) and I340 (#1089), Computer platform and composition work in I359, I360 and I362, and Git approval in I363. I397 closed in #1423. No existing assignment covers TUI use of a renewed GitHub index.

Follow the [roadmap](../roadmap/IMPLEMENTATION-ROADMAP.md) and [required reads](../backlog/active/PLUGIN-002-Y-tui-snapshots.md#required-reads). Build on I385, I389 and I396. Verify #1424 and both target-branch owners before creating an implementation branch.

## Delivery and verification

1. Reproduce the mismatch in a focused test. Validate the reviewed GitHub location independently for review and installation. Preserve the exact package identity, exclusions, session checks and separate approvals. Explain the choice and empty publisher table in [the guide](../reference/LANGUAGE-DOWNLOAD.md) and both READMEs.
2. Exercise the interactive transport and verifier with signed Rust and Python fixtures, temporary stores and controlled endpoints. Check metadata requests, consent, installed bytes, receipts and the Story's rejection cases. Verify ordinary offline behavior and manual CLI checks.
3. Run pinned formatting, locked targeted tests, strict Clippy, the [MSVC cross-check](../sop/LOCAL-DEV.md), both governance validators and `./scripts/release_preflight.sh`. Require independent technical, security and API review, native CI and final merge verification.

On regression restore the matching-tag restriction for interactive requests. The manual snapshot command remains available. Keep production trust, first setup and release separate.

## Local rehearsal

The implementation starts at [5b58ac70](https://github.com/wjhuang88/talos/commit/5b58ac707b42860983040df15073a90cd18848ec). The new [regression test](../../crates/talos-cli/src/bundle/interactive/tests.rs) first failed with `Endpoint`. It now accepts the reviewed tag for each language and rejects mismatched paths, IDs, aliases, noncanonical versions and GitHub mirror pairs. All 28 cases in `cargo test --locked -p talos-cli --bin talos bundle::` passed, including the original manual URL restriction. Strict Clippy for all CLI targets and the locked MSVC test cross-check passed.

A separate checkout used temporary publisher records and injected [loopback HTTPS clients](../../crates/talos-cli/src/bundle/transport/tests/github.rs) for both steps of the [dialog](../../crates/talos-cli/src/bundle/interactive.rs). It ran with no external network and an empty executable search path. The [I395 inputs](I395-bundle-refresh.md) supplied the signed renewal, rotated withdrawal and actual 0.3.0 packages. These were local test endpoints. No test publisher or transport override ships with this candidate.

For each language the panel showed the package ID, 0.3.0 and the URL ending in `-v0.3.1/` before any request. Review fetched five metadata paths and followed four asset redirects. Declining installation or cancelling the session prevented further requests and writes. A signed empty index served before review or at confirmation stopped the operation after metadata alone, with no selection or version installed. A successful confirmation repeated the inspection twice and fetched one archive. The receipt named the reviewed release URL. Discovery found the exact package inactive.

| Package | Installed SHA-256 |
|---|---|
| Rust 0.3.0 | `c1c3d33fd89709ded2a67e18caf2bff66b175f92565afb18e58c6dac91e28210` |
| Python 0.3.0 | `fb58f4a4f41b1cdb7b45379abe00cfcd1ad79979577e21f7a0a074a67d9ef645` |

Require workspace preflight, independent review and native CI before merge. Production custody, enrollment and live release downloads remain open under #1189.
