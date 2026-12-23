# I411 Managed Computer sessions

Status: Active

[COMPUTER-001-H](../backlog/active/COMPUTER-001-H-managed-session.md) / [#1192](https://github.com/wjhuang88/talos/issues/1192) and [ADR-155](../decisions/155-computer-session.md) take effect together when #1481 reaches main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I411 local Computer TBND, supervised v1 session, explicit host approval, recovery and cross-repository acceptance |
| Claimed At | 2026-12-23 |
| Source Issue | #1192 |
| Governance Claim PR | #1481 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer authorized independently reviewed, verified merges and the revised #1192 scope. Record independent Agent technical, security and API review separately from the decision under the shared account. |
| Implementation PR | Not started |
| Last Updated | 2026-12-23 |
| Handoff / Release Condition | Reproduce authorized semantic input and no replay on an isolated Linux desktop. Record separate platform, release and recovery evidence. |

## Selection

At `b803fc26c` the 402 numbered iteration files retain I164 and I404 paused, I249 Planned and deferred and I277, I302, I318 and I405 in Review. I324 remains blocked on its Git decision. Retain I340 for provider authorization, I363 for Git approval and I410 for TUI image insertion. Keep I359 and I360 for standalone platform evidence and I362 for injected composition. I411 consumes their merged work and owns only the previously missing live carrier and acceptance. No other Blocked header. Open #1089, #1445, #1473 and #1476 have separate scopes. Coordinate shared CLI files with #1277 without taking over that branch.

## Execution record

- **Outcome and scope**. Use the same Rust session in a trusted embedding application and through an explicitly selected local Computer TBND. Talos owns the public contract, exact approval, lifecycle, recovery and installed consumer. [Plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10) owns implementation and production. The maintainer selected isolated Linux for this host acceptance on 2026-12-23. Formal release and new macOS and Windows device acceptance now belong to #10. Keep #1267 deferred. No changes to keys, trust services, browser, automatic installation, OS permissions, user desktops or global input.
- **Work mode**. Standard. No deferred validation tracker for this iteration. This changes ownership of release and additional device qualification, not the timing of an I411 gate.
- **Prerequisites**. [G](../backlog/active/COMPUTER-001-G-product-composition.md) supplies existing injection and admission. I406 transferred production. Both repositories share v1 tree `972c36d882dee84dec060ce4f8ca3f3f613b1f21`. Check each effective claim on main before creating that implementation branch. Preserve the original signed and offline checks.
- **Order**. Agree on the Computer profile, then expose the reusable Rust backend and real package under [plugin #148](https://github.com/wjhuang88/talos-plugins/pull/148). Exercise the independent producer. Integrate the selected bytes in talos-plugin, talos-tools and talos-cli. Check both against each other, then merge and reconcile E through I with existing commits, release ownership, the Board, backlog, indexes, issue register and both Issues.
- **Checks**. Follow the [Story criteria](../backlog/active/COMPUTER-001-H-managed-session.md#acceptance). Test strict parsing, negotiation, refusal, approval, cancellation, panic, timeout, exit, cleanup and no replay. Check SDK, CLI and interactive integration, isolated Linux readback and user-facing documentation. Use pinned formatting, locked tests and Clippy, MSVC test cross-checks, both governance validators, `./scripts/release_preflight.sh`, native CI, applicable Kit checks and independent technical, API and security review. Record head, base, digests, platform, results and gaps before closure.
- **Limits and recovery**. Use separate worktrees of the designated local repositories. Use resource-limited builds per LOCAL-DEV, no paid providers or deployment. The maintainer authorizes commits, PRs, status updates and verified merges. Review staged changes, repeat claim, CI, feedback and merge-tree checks before each merge. Record progress and resumption at stage boundaries. On failure stop the candidate, diagnose locally and repeat affected verification. Preserve user state and outstanding uncertain outcomes. No tags, irreversible actions, real logoff or publication. Keep unresolved host behavior here and producer work in #10.
