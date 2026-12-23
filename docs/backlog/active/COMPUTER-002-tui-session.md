# COMPUTER-002 Use Computer in a normal TUI conversation

Status: Review

Product Story · [#1486](https://github.com/wjhuang88/talos/issues/1486) · [I412](../../iterations/I412-tui-computer.md) · No parent

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I412 opt-in Computer in ordinary TUI chat, exact GitHub asset and cache, application selection, one-use grants and lifecycle |
| Claimed At | 2026-12-23 |
| Source Issue | #1486 |
| Governance Claim PR | #1488 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer requested ordinary TUI integration and authorized verified merges. Require independent technical, security and API review, exact candidate checks and a separate recorded decision under the shared account. |
| Implementation PR | Not started |
| Last Updated | 2026-12-23 |
| Handoff / Release Condition | Verify the installed TUI and recovery on isolated Linux. Keep publication and additional devices with the producer. |

The [claim and activation](https://github.com/wjhuang88/talos/pull/1488) took effect on main at `06e2b1ca0af94d88f7daad27addc3783e5683afc`. The implementation number will be recorded at closeout.

## Goal and ownership

An operator can use the Linux backend from [#1192](https://github.com/wjhuang88/talos/issues/1192) in the conversation already on screen. Talos handles explicit acquisition, selection, approval, ordinary tool registration and cleanup. The plugin repository owns the native adapter and release. Preserve the completed CLI and SDK scope.

## Acceptance

- Given a fresh TUI, ordinary prompts and status checks do not list processes, download, register Computer or start a helper. Given an explicit enable request, identify the exact platform and source. Offer a bounded GitHub Releases download on a cache miss with operator consent. Recheck the private cached package offline on reuse. Permit explicit local selection before publication. Missing, corrupt, redirected outside policy, wrong-target or simulated packages cannot run.
- Given a local Linux session, show selectable running application candidates with unambiguous process identity. Keep selection local. Confirm the specific build and target before enabling Computer in just this conversation. Retain ordinary tools and chat history. Selecting a target alone must cause no desktop operation.
- Given an actual model call, use the existing original-argument path. Show the exact action, target and complete escaped replacement privately. Each operation needs a new human decision. Cancellation, rejection, stale targets, unsupported actions and expired approvals produce no new desktop effects. No permission mode, hook or stored response bypasses this step.
- Given disable, session change, restore or exit, revoke access and stop the helper. Never restore a grant from history. After an uncertain write require independent inspection and the existing recovery procedure without replay. Validate with an installed TUI, loopback model, disposable GTK application, independent readback and dispatch counts.
- Document activation, limitations, unavailable releases, local builds and recovery in the README and [operator guide](../../reference/COMPUTER.md). Record results here and in I412 before updating the indexes and Issue.

## Required reads

[ADR-156](../../decisions/156-tui-computer.md), [ADR-155](../../decisions/155-computer-session.md), [original composition](COMPUTER-001-G-product-composition.md), [approved local session](COMPUTER-001-H-managed-session.md), [direct delivery](../../decisions/153-direct-releases.md), [native trust study](HOST-TRUST-001-external-native-program-trust.md) and [producer acceptance](https://github.com/wjhuang88/talos-plugins/blob/b25ec752b83fbeebf54c22969db43bae1d92fbe9/docs/tasks/computer-extraction.md#linux-session-acceptance-on-2026-12-23). Keep the release, rollback and additional platform checks in [plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10). No production signing, new runtime utilities, native desktop adapter in Talos, new global input, screenshots, Desktop app changes or general native plugin loader.

## Candidate evidence on 2026-12-23

The ordinary [TUI procedure](../../reference/COMPUTER.md#use-computer-in-chat) uses the public GNU x86_64 release or a trusted local build. The first download and the choice of native code are separate decisions. The Actor reserves a redaction route while off. No desktop executor is attached or offered to the model until confirmation. A turn pins only a weak reference. Changing the target cannot redirect an earlier request. The standalone CLI and explicit embedding path remain available.

The [I412 evidence](../../iterations/I412-tui-computer.md#linux-acceptance) covers the public download, independent rebuild, application selection, model requests, dispatch counts and recovery. Keep this Story open through candidate validation, independent review and verified merge. The producer handles other devices. A new Talos release is separate.
