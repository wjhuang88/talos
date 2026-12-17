# I387 Inspect a native TBND with Talos and the standalone Kit

Status: Review

[PLUGIN-002-P](../backlog/active/PLUGIN-002-P-native-tbnd-inspection.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) covers offline inspection of one native archive without extraction or execution. The assignment and [ADR-136](../decisions/136-native-tbnd-inspection.md) took effect with [#1382](https://github.com/wjhuang88/talos/pull/1382).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-P static native TBND inspection in the host and standalone Kit |
| Claimed At | 2026-12-17 |
| Source Issue | #1189 |
| Governance Claim PR | #1382 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1382 review](https://github.com/wjhuang88/talos/pull/1382#issuecomment-7792468898) and [maintainer authorization](https://github.com/wjhuang88/talos/pull/1382#issuecomment-7792633521) cover the claim at 332d34a3. The implementation needs independent security and API review and a separate decision. |
| Implementation PR | Not started |
| Last Updated | 2026-12-17 |
| Handoff / Release Condition | Check the same archives in both tools and preserve portable, signed and runtime boundaries. |

## Selection and dependencies

Inventory at `12e6f10b` on 2026-12-17 keeps I164 paused, defers Planned I249, and retains I277, I302 and I318 in Review for visual, Windows and physical keyboard evidence. Keep I324 blocked on the Git production decision. There is no separate Blocked header. Keep I334 with the CLI and SDK owner (#1381), I340 with the provider owner (#1089), I359, I360 and I362 with the Computer domain, I363 with Git and I386 in Review with the repeated-call owner (#1383). I364, I383, I384 and I385 are complete. None owns this archive profile.

The [delivery backlog](../backlog/active/PLUGIN-002-official-bundle-delivery.md#bundled-executable-resources) assigns native packaging to the plugin repository. This host slice supplies static inspection after [#1361](https://github.com/wjhuang88/talos/pull/1361), [I367](I367-tbnd.md) and the [Computer handoff](https://github.com/wjhuang88/talos-plugins/pull/74). The signed target selector already recognizes eight triples. Current admission permits only portable language archives. The new commands leave that restriction in place. Start the implementation from the effective claim merge or later.

## Runnable outcome

An author can run `talos-plugin-testkit inspect-native --target TRIPLE FILE.tbnd`. An operator can run `talos bundle inspect-native --target TRIPLE FILE.tbnd`. Compare the complete output and failure status on the [same fixtures](../backlog/active/PLUGIN-002-P-native-tbnd-inspection.md#acceptance). A successful report establishes structural consistency only. Leave the signed installer, ordinary Kit commands and existing language package validation unchanged.

## Validation and documentation

1. Check the effective claim, [required reads](../backlog/active/PLUGIN-002-P-native-tbnd-inspection.md#required-reads), runner targets and isolated build dependencies. Write failing contract tests before changing the runtime. Include property tests for parsing, all recognized triples, both roles and multiple components. Validate closed schemas, exact ID/entry mapping, executable headers, frame and expansion limits, corruption, cancellation and the old reader's refusal.
2. Exercise both executables with the same input including a real Computer helper built in the separate plugin repository. Record both revisions, file and entry digests. Use an isolated home, empty PATH, no tools and no network. Confirm no helper, store or extraction and demonstrate both language packages still work. Repeat the standalone checks on the five Kit targets. Use the repository MSVC procedure for any Windows cross-check.
3. Run pinned formatting, locked tests and strict Clippy for affected crates, archive-only and signed builds, Kit release fixtures, both governance validators and `./scripts/release_preflight.sh`. Check the five downloads and their records, native CI and independent security and API review. A separate decision is required to merge the implementation.
4. Update the [Kit guide](../../crates/talos-plugin-testkit/README.md), [local Bundle guide](../reference/LOCAL-BUNDLES.md), English and Chinese READMEs, [architecture](../reference/ARCHITECTURE.md#plugin-system), qualification instructions, owners and indexes. Record the new consumer contract with the plugin maintainer before any release.

If compatibility, bounds or execution isolation regress, withdraw the inspection path and its record changes. Do not change installed state. [The delivery owner](../backlog/active/PLUGIN-002-official-bundle-delivery.md) retains production publication, platform qualification, activation, execution, lifecycle and final cutover.

## Local validation on 2026-12-17

The first review of [#1384](https://github.com/wjhuang88/talos/pull/1384) found that the PE checks accepted an EFI application. Both commands reproduced that result with a systemd boot image used as inert data. Requiring a Windows GUI or console subsystem fixed it. The revised candidate passed the same isolation checks, 57 archive-only tests, 155 signed tests, 841 affected-crate tests, strict Clippy and the Windows MSVC test build. Repeat the five platform jobs on the corrected revision.

Start point [332d34a3](https://github.com/wjhuang88/talos/commit/332d34a3ce3eff4d8534cf11f513f0619a44fca9) contains the reviewed claim. On Linux x86_64 with Rust 1.99.0, the archive-only and signed feature runs passed 56 and 154 tests. The minimal build, affected-crate Clippy with warnings denied, MSVC `cargo xwin check --locked --tests` and seven Kit qualification tests passed. A signed fixture rejected both native admission and a native file relabeled portable without creating a store.

In a private Linux mount and network namespace with an empty home and PATH, both [commands](../reference/LOCAL-BUNDLES.md#inspect-a-native-file) returned identical reports. A local fixture reused one Linux GNU [Computer helper](https://github.com/wjhuang88/talos-plugins/tree/7a2bd277229ae7e69a054e6024a6811cd134199d/computer) as inert data in all three executable slots. Computer tree `f7206bee328dd912ed0d09058fe603136f035cff` matched the checkout at `ff300beb`. Each entry was 1,334,304 bytes with SHA-256 `7c42d947ba20e7cf7feb666e312c42b33a975d963fdabbbf0fe219e1f3b734e0`. The test archive SHA-256 was `59ac5e7c109038f1317ab094ec5058727cce9df02487ee495593c1406945f5b0`. No process or service behavior is inferred.

The five [earlier Kit binaries](https://github.com/wjhuang88/talos/actions/runs/49843254742) supplied additional ELF, Mach-O and PE data. Both commands agreed on these five files and rejected target, OS, CPU, interpreter, resource, lifetime and digest mismatches. The earlier Linux Kit and current portable commands refused native input. Both [language directories and all four portable files](https://github.com/wjhuang88/talos-plugins/actions/runs/49943123585) passed ordinary Kit verification and failed native inspection. No store or extracted files appeared. The five new Kit jobs, downloaded records and independent review remain acceptance gates.
