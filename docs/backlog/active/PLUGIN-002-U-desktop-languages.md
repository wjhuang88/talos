# PLUGIN-002-U Use installed languages in a Desktop task

Status: Complete

Completion Commit: 98a4322b9f1365ab241d16b24b508369a9e83abd

A Desktop user can explicitly select installed Rust and Python packages when starting or resuming one live task. Scope belongs to [#1189](https://github.com/wjhuang88/talos/issues/1189) under [stage 3](PLUGIN-002-official-bundle-delivery.md#remaining-stage-3-ownership), [I394](../../iterations/I394-desktop-languages.md) and [ADR-142](../../decisions/142-desktop-languages.md).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-U explicit language selection and consent for a new or resumed live Desktop task |
| Claimed At | 2026-12-18 |
| Source Issue | #1189 |
| Governance Claim PR | #1407 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1407](https://github.com/wjhuang88/talos/pull/1407) took effect at [664dc8fe](https://github.com/wjhuang88/talos/commit/664dc8fe079a1280051eb475da945a03808e806d). [#1409](https://github.com/wjhuang88/talos/pull/1409) passed [independent UI, security and API review](https://github.com/wjhuang88/talos/pull/1409#issuecomment-7826506524) and all [12 checks](https://github.com/wjhuang88/talos/actions/runs/50198371378). The [maintainer decision](https://github.com/wjhuang88/talos/commit/98a4322b9f1365ab241d16b24b508369a9e83abd) records the reviewed commit and tree. |
| Implementation PR | #1409 |
| Last Updated | 2026-12-18 |
| Handoff / Release Condition | Accepted both live entry points in [#1409](https://github.com/wjhuang88/talos/pull/1409). Keep #1189 open for release and migration. |

## Acceptance

| Situation | Operator action | Required observation |
|---|---|---|
| Clean profile, existing CLI choices or saved task history | Start or restore in the ordinary way | No implicit language selection, preview, fetch or guest execution. Settings remains read-only. |
| Signed Rust and Python packages installed in a private profile | Choose one or both on a new or resumed task | Review each exact preview in the live window, including workspace, session and source access. Approve once per package. No model submission or tool call before all required approvals and successful binding. |
| Decline, changed workspace, stale reply, invalid evidence, partial admission, timeout, switch or close | Try the old controls or wait for a late worker | Never publish that selection or replay a queued prompt. Give a local recovery path. Preserve existing tasks. Never persist private authorization data. |
| A normal permission denial followed by a permitted symbol request | Inspect results, session state and the other language | No guest execution on denial. Show pinned versions and lazy first use. Use real guest outputs and preserve the Go built-in. The language decision grants no tool permissions. |
| Upgrade, disable followed by clear, or end of host | Compare the old and next tasks | Retain the live version until shutdown. Revocation affects just that language. Reject late output, release used versions and require new decisions on resume. |

## Required reads

Follow [Desktop scheduling](../../decisions/059-desktop-renderer-host-motion-boundary.md), [local discovery](../../decisions/120-local-bundle-discovery.md), [signed session use](../../decisions/125-managed-language-session.md), [revocation](../../decisions/127-managed-language-revocation.md), [saved choices](../../decisions/140-saved-languages.md), [SDK admission](../../decisions/141-sdk-languages.md), [the SDK contract](../../reference/RUNTIME-SDK-CONTRACT.md#installed-languages-in-one-runtime), [the live host](../../../crates/talos-desktop/README.md) and [I394 validation](../../iterations/I394-desktop-languages.md#validation-and-recovery). The producer provides the same packages through [plugin issue 4](https://github.com/wjhuang88/talos-plugins/issues/4).

## Candidate on 2026-12-18

The [live application](../../../crates/talos-desktop/README.md#choose-installed-languages-for-a-task) presents a private review before new and resumed tasks use the SDK. The [local verification record](../../iterations/I394-desktop-languages.md#local-verification-on-2026-12-18) includes the two entry points, denial, local invalidation, upgrade and version protection. Retain release, production trust, native programs and first setup under their existing owners.

## Acceptance on 2026-12-18

Desktop can use the installed Rust and Python guests in a single new or resumed task after separate decisions. Declining either guest withholds the batch and the queued prompt. Task history carries no approval. The [iteration record](../../iterations/I394-desktop-languages.md#acceptance-on-2026-12-18) links the checks and runtime evidence for [#1409](https://github.com/wjhuang88/talos/pull/1409) at [`98a4322b`](https://github.com/wjhuang88/talos/commit/98a4322b9f1365ab241d16b24b508369a9e83abd).
