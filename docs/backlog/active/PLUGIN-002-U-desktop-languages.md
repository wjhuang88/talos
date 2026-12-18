# PLUGIN-002-U Use installed languages in a Desktop task

Status: Review

A Desktop user can explicitly select installed Rust and Python packages when starting or resuming one live task. Scope belongs to [#1189](https://github.com/wjhuang88/talos/issues/1189) under [stage 3](PLUGIN-002-official-bundle-delivery.md#remaining-stage-3-ownership), [I394](../../iterations/I394-desktop-languages.md) and [ADR-142](../../decisions/142-desktop-languages.md).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-U explicit language selection and consent for a new or resumed live Desktop task |
| Claimed At | 2026-12-18 |
| Source Issue | #1189 |
| Governance Claim PR | #1407 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1407](https://github.com/wjhuang88/talos/pull/1407) took effect at [664dc8fe](https://github.com/wjhuang88/talos/commit/664dc8fe079a1280051eb475da945a03808e806d). The implementation needs independent UI, security and API review, applicable CI and a separate maintainer decision. |
| Implementation PR | Not started |
| Last Updated | 2026-12-18 |
| Handoff / Release Condition | Verify both live entry points, signed guests, permission denial, local recovery and shutdown. |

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

The [live application](../../../crates/talos-desktop/README.md#choose-installed-languages-for-a-task) presents a private review before new and resumed tasks use the SDK. The [local verification record](../../iterations/I394-desktop-languages.md#local-verification-on-2026-12-18) includes the two entry points, denial, local invalidation, upgrade and version protection. Keep this story in Review through independent UI, security and API review, native checks and merge verification. Retain release, production trust, native programs and first setup under their existing owners.
