# I420 Confirm one local Browser action in Talos

> Document status: Active
> Published plan date: 2026-12-26
> Planned objective: Connect an explicitly selected native Browser to the existing v2 permission path.
> MVP deliverable: A real terminal session with one approved frame-local click, independent readback and supervised shutdown.

[WEB-007-G](../backlog/active/WEB-007-G-browser-session.md) ·
[#452](https://github.com/wjhuang88/talos/issues/452) ·
[ADR-160](../decisions/160-browser-session.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I420 verify the explicit Browser terminal session and host integration with the isolated producer fixture |
| Claimed At | 2026-12-26 |
| Source Issue | #452 |
| Governance Claim PR | #1523 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer delegated the Talos side of the Browser handoff and verified merges. Require independent technical, security and API review and record the merge decision separately under the shared account. |
| Implementation PR | Not started |
| Last Updated | 2026-12-26 |
| Handoff / Release Condition | Require a verified local package, real browser effects with exact grants, independent readback, refusal and cleanup evidence. |

Ownership and activation take effect only on merge of [#1523](https://github.com/wjhuang88/talos/pull/1523) to main.

## Selection and change control

At `af1c393f6` the 411 numbered iterations retain I164 and I404
paused, I249 planned and deferred, I277, I302 and I318 in Review for
their existing evidence, and I324 decision-blocked on Git. No separate
Blocked header. Preserve the other actors on I340, I363 and I417 and
the separate work in #1089, #1445, #1473 and #1510. The preceding
record reconciles I419 with its implementation in #1522. No open PR
or effective assignment covered this Browser consumer at selection.

The maintainer requested the real Browser path across both projects.
The [existing handoff](../backlog/active/WEB-007-optional-managed-browser-tool-core.md#interactive-executor-handoff)
retains host integration here. Use the completed [I295](I295-web007f-frame-aware-browser-contract.md)
contract and [external example](../backlog/active/WEB-007-F1-browser-host-lock.md).
This new deliverable leaves v1 and the wider parent open. It does not
extend the read-only connector or the command, Computer or Search work.

## Working agreement

Use Standard mode with no deferred tracker. The maintainer delegated
the host work, coordination and verified merges. Use a separate
worktree and an implementation branch from the reviewed claim merge.
Keep the numbered stages below in order. Record commands, failures,
results and the next step here before moving on. Each stage depends
on the preceding one. On failure stop dependent work, preserve the
case and correct it locally or record the missing prerequisite here.
Use normal local build limits, existing CI and the explicit protocol
deadlines. No paid resources, release, production credentials, personal
browser state, external web action or destructive migration. Use
GitHub for the existing Issue and reviewed PRs. Keep other checkouts
untouched and coordinate the package through the producer session.

## Execution and gates

1. After the claim reaches main, test closed package identity and
   framing in `talos-plugin`. Preserve the recorded protocol and
   Computer checks. Test original ingress, fresh host references,
   trusted topology, operation scope and cancellation in `talos-tools`.
   Exercise malformed, stale, cross-frame and oversized cases before
   and after dispatch. Include property tests and bounded fault cases.
2. Add the terminal entry to `talos-cli`. Reuse the browser-specific
   prepared invocation and one-shot grant. No default registration or
   changes to ordinary prompts. Test via a PTY with private directories.
   Run the [external consumer](../reference/I295-BROWSER-HOST-MIGRATION.md#runnable-local-example)
   and current Runtime tests. Preserve the embedded API and its default
   denial. Check the isolated adapter feature and the CLI build.
3. Obtain the [plugin team's](https://github.com/wjhuang88/talos-plugins/issues/9)
   pinned, independently built B5 package and evidence before installed
   acceptance. Never execute an arbitrary download. Use an operator-
   supplied root-owned browser, sandbox enabled, private local test
   pages and a disposable user environment. Run the actual
   `talos browser session` command and apply the
   [Story checks](../backlog/active/WEB-007-G-browser-session.md#acceptance).
   Compare frame reads with the producer's independent observations.
   Use three test builds with separate digests. In each PTY run list
   tabs, discover frames, take a snapshot of the third frame and approve
   its click. Replacement and changed origin must report no execution.
   A lost reply after a click must report an unknown outcome. Check
   the producer’s independent action counts for these cases. Never add hidden fault switches to
   the regular package. Confirm process and filesystem cleanup. Record
   revisions, tool and package digests, browser version, platform,
   commands, refusal and recovery evidence.
4. Update [README](../../README.md), [中文说明](../../README.zh-CN.md),
   [host guide](../reference/I295-BROWSER-HOST-MIGRATION.md), owners,
   decision index, backlog, iteration list, Board, issue matrix and
   #452. Use pinned Rust, locked tests and Clippy, both governance
   validators and `./scripts/release_preflight.sh`. Check the changed
   process sources independently before updating any protected inventory.
   Require independent technical, security and API reviews, applicable
   CI, separate delegated decision and final ownership, feedback and
   merge-tree verification.

## Recovery

Stop the session on loss of identity or control. Do not infer an effect
from a missing reply. Verify cleanup before another explicit selection.
Withdraw the optional path on regression. Keep incomplete integrated
evidence here and on #452, with backend gaps on plugin #9. Resume at the
first unmet gate after rechecking main, the claim and producer revision.
No ordinary browser session, external site, signing or release.
