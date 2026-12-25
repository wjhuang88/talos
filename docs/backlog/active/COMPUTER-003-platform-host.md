# COMPUTER-003 Managed Computer host for Windows and macOS

Status: Complete

Completion Commit: 83d4262f34b5f5420d242d95e79df95a6f90d1c6

Product Story · [#1492](https://github.com/wjhuang88/talos/issues/1492) · [I413](../../iterations/I413-computer-platforms.md) · No parent

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I413 Windows and macOS Computer local package, application identity, supervised session, CLI, TUI and recovery |
| Claimed At | 2026-12-24 |
| Source Issue | #1492 |
| Governance Claim PR | #1493 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Independent process, API and security reviews](https://github.com/wjhuang88/talos/pull/1494#issuecomment-8020815219) approved `c658b36b`. The [delegated maintainer decision](https://github.com/wjhuang88/talos/pull/1494#issuecomment-8021665966) is separate under the shared account. |
| Implementation PR | #1494 |
| Last Updated | 2026-12-24 |
| Handoff / Release Condition | Verify both native hosts without desktop actions and regress Linux. Supply the host revision and commands to plugin #10 for device checks and publication. |

The [claim and activation](https://github.com/wjhuang88/talos/pull/1493) took effect on main at `977d10e4cf5264739f5b4ce383bb1352e91b11cf`.

## Outcome

An operator on Windows x86_64 MSVC or macOS arm64 or x86_64 can use a matching, explicitly chosen local Computer package with the standalone CLI and ordinary TUI. The producer can qualify a build before publishing it. Preserve Linux and the existing SDK injection path.

## Acceptance

1. Given a local schema 4 package, verify the whole file, exact compile target, real component and executable before launch. Reject simulation, wrong architecture, mismatched digest or ABI, malformed input and unsupported systems. Status and setup must perform no implicit download or activation.
2. Given an explicit choice of a live application, validate its OS identity and session, explain the native risk and ask before enabling. Use private pipes, bound each exchange, revoke on loss and confirm cleanup. Reject inaccessible or changed targets. Keep accessibility operations in the producer.
3. Given a request, enforce the original arguments and private, complete, fresh consent through dispatch. Refusal, cancellation, expiry, stale selection and revocation must produce no new write. After uncertainty retain a content-free pending record through restart, block reuse and require explicit independent recovery without replay.
4. Exercise the real host entry points with a local, no-device peer on Windows and macOS. Check framing, capabilities, open, close, stop, teardown and failure handling without reading windows or changing the desktop. Repeat Linux isolated installation and integration. Record the host revision, target, source and digest for producer interoperability where available. Report device and published-package status separately.
5. Document local commands, risk, unsupported modes and recovery in both READMEs, the [operator guide](../../reference/COMPUTER.md) and [SDK contract](../../reference/RUNTIME-SDK-CONTRACT.md). Reconcile this owner, I413, indexes, Board, Issue and the existing producer session.

## Required reads

[ADR-158](../../decisions/158-computer-platforms.md), [ADR-155](../../decisions/155-computer-session.md), [ADR-156](../../decisions/156-tui-computer.md), [ADR-068](../../decisions/068-windows-job-object-process-ownership.md), [I412](../../iterations/I412-tui-computer.md) and [producer handoff](https://github.com/wjhuang88/talos-plugins/pull/157). Keep UI Automation, Accessibility, native packaging, interactive device readback and publication with [plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10). Windows logoff remains with [#1267](https://github.com/wjhuang88/talos/issues/1267). No general loader, production trust, automatic new download targets, global input, screenshots, Desktop UI changes, interpreter or release.

## Session lifetime clarification

The [producer candidate](https://github.com/wjhuang88/talos-plugins/pull/159) confirmed the same protocol. Check for loss of the active OS session during idle time and pending calls as well as at admission. Revoke on observed lock, logout, disconnection or identity change. Verify cleanup without a second dispatch. Device access still needs the producer's own checks at the action boundary.

## Local candidate

The [I413 execution record](../../iterations/I413-computer-platforms.md#local-validation) covers the shared CLI and chat paths, private process ownership and restart behavior. Verify the exact submitted revision on all three native targets before closing. The [Linux musl preview](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-computer-v0.1.0-linux-musl) arrived during implementation. It can already be selected as an explicit local package. Keep its built-in retrieval separate from this implementation, which preserves Linux behavior.

The [first CI run](https://github.com/wjhuang88/talos/actions/runs/51488133713) exposed issues before the installed session could start. [I413](../../iterations/I413-computer-platforms.md#native-validation-follow-up) records the changes to the terminal and build environment. Keep this Story in Review until the same revised host passes all three native jobs.

## Accepted host

[#1494](https://github.com/wjhuang88/talos/pull/1494) merged at [`83d4262f`](https://github.com/wjhuang88/talos/commit/83d4262f34b5f5420d242d95e79df95a6f90d1c6). The [installed host evidence](../../iterations/I413-computer-platforms.md#verified-merge) covers both Mac architectures and Windows x64 with locally built peers. The producer received the host revision and commands. [Plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10) owns device readback and publication. The host release and real Windows logoff are separate.
