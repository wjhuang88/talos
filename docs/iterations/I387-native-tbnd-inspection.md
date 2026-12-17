# I387 Inspect a native TBND with Talos and the standalone Kit

Status: Active on merge of #1382

[PLUGIN-002-P](../backlog/active/PLUGIN-002-P-native-tbnd-inspection.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) proposes offline inspection of one native archive without extraction or execution. The proposed assignment and [ADR-136](../decisions/136-native-tbnd-inspection.md) require a reviewed governance merge before implementation.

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
| Authorization Evidence | [#1382](https://github.com/wjhuang88/talos/pull/1382) requires independent security and API review, applicable checks and a separate maintainer decision. The implementation needs its own review and decision. |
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
