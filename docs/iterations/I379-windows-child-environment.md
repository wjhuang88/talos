# I379 Windows child environment inheritance

Status: Active upon merge of #1343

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
| Authorization Evidence | [#1343](https://github.com/wjhuang88/talos/pull/1343) covers documentation only. Require both validators, applicable CI and the maintainer decision. Independent security review remains mandatory for the implementation. |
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
