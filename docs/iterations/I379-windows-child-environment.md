# I379 Windows child environment inheritance

Status: Review / Claimed

[TOOL-029](../backlog/active/TOOL-029-windows-child-environment.md) / [#1341](https://github.com/wjhuang88/talos/issues/1341) enables Windows users to run `exec` and PowerShell even when a private entry appears in the inherited environment between launches. Assignment and activation take effect together on merge to main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | TOOL-029 filter inherited Windows private entries for foreground and background shell tool launches |
| Claimed At | 2026-12-15 |
| Source Issue | #1341 |
| Governance Claim PR | #1343 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1343](https://github.com/wjhuang88/talos/pull/1343) merged at `a2b56f46c56e26fa4801075801f78c14f990d475` after [CI](https://github.com/wjhuang88/talos/actions/runs/49485015999). The implementation requires separate independent security review. |
| Implementation PR | Not started |
| Last Updated | 2026-12-15 |
| Handoff / Release Condition | Verify both Windows tools, parent isolation and strict validation before closure. |

## Selection and dependencies

Inventory on 2026-12-15 at `b91e2f01efd1ec2609408686fba485f3d32ffa91` retains I164 paused, I249 planned and deferred, I277, I302 and I318 in Review, and I324 blocked on the Git decision. No other Blocked header was present. Keep I334 in CLI/SDK parity review, I340 on provider authorization, I359/I360/I362 on Computer, I363 on native Git, I364 on hosted MCP, I376 on language revocation and I378 on turn limits. The separate I377 proposal in #1335 covers session leases. These owners and open PRs have no overlap with this child environment repair.

The existing Windows shell and Job Object paths are sufficient. Preserve I170 and I226. Recheck target ownership and changes to both launch paths before merge.

## Delivery and verification

1. After the claim merges, reproduce the failure with a synthetic private name. Filter before inheritance and explicit overrides lose their distinction. Verify [all acceptance cases](../backlog/active/TOOL-029-windows-child-environment.md#scope-and-acceptance), including a child with only private entries in its inherited input.
2. Update the command tool sections of the [English](../../README.md) and [Chinese](../../README.zh-CN.md) READMEs. Run focused tests, both governance validators and `./scripts/release_preflight.sh` with the pinned toolchain. Follow [local development](../sop/LOCAL-DEV.md) for `cargo xwin check --locked -p talos-tools --all-features --tests --target x86_64-pc-windows-msvc`.
3. Require native Windows execution, independent security review of the process boundary and applicable CI for the implementation commit. Record evidence and remaining work here. If the change affects validation or inheritance beyond the specified entries, revert the repair and recheck both tools. Close only after the reviewed implementation reaches main.

## Execution on 2026-12-15

The original encoder accepted `=C:` and a normal value containing `=`. Adding the synthetic `=ExitCode` entry reproduced the reported error. [Rust 1.99's Windows iterator](https://github.com/rust-lang/rust/blob/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/library/std/src/sys/env/windows.rs#L48-L59) retains a leading equals sign. The foreground and background adapters now filter that source before merging overrides. No host name or value was collected.

The first Linux shell run detected changes to the two launcher files in the native inventory. Source comparison showed the edits precede native setup and preserve handle acquisition, assignment, transfer, cleanup and instrumentation. Only those two fingerprints changed. The rerun of `cargo test --locked -p talos-tools --features shell --lib` passed all 148 tests, including the mutation and line-ending checks. The planned MSVC check with tests passed.

The Windows integration test starts an isolated host with a synthetic private variable, a drive directory and an ordinary value, then runs both tools and verifies the parent after each launch. It supplies the entry at host creation. Its origin and timing on the reporting machine remain unknown. Native Windows execution, independent review of the candidate and both fingerprints, and merge to main remain open.

Independent review found that the background builder could remove a dangerous name before checking an embedded NUL in its explicit value. Both adapters now validate all overrides first. The regression pairs removal of a valid filtered entry with refusal of a malformed value under the same name. A second isolated host checks the actual background block and parent retention.
