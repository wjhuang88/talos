# PLUGIN-002-M Remember a language exclusion across session calls

Status: In Progress upon merge of #1333

[PLUGIN-002](PLUGIN-002-official-bundle-delivery.md#remaining-stage-3-ownership) / [#1189](https://github.com/wjhuang88/talos/issues/1189) requires revocation to prevent new work. An operator can disable a managed language in a second process, then clear the exclusion before the next request. The original runtime should stay retired for that language. Using the same package again requires a fresh explicit session decision.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-M retain per-language revocation across local policy changes and session admission |
| Claimed At | 2026-12-15 |
| Source Issue | #1189 |
| Governance Claim PR | #1333 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1333](https://github.com/wjhuang88/talos/pull/1333) requires independent security and API review, applicable CI and a separate maintainer decision for this exact governance change. Implementation requires its own decision. |
| Implementation PR | Not started |
| Last Updated | 2026-12-15 |
| Handoff / Release Condition | Verify cross-process revocation, rejection of old approvals, independent language use and explicit readmission. |

[ADR-127](../../decisions/127-managed-language-revocation.md), this claim and [I376](../../iterations/I376-managed-language-revocation.md) take effect together only on main. No implementation before that merge.

## Baseline and ownership

The [Linux reproduction](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7722658352) used Talos `25dc0907` with the same application sources and lock as main `505e3f82`. In eight private stores, install both [0.3.0 candidates](https://github.com/wjhuang88/talos-plugins/actions/runs/49456177045) in either order. Approve each through `talos bundle session`. In a print invocation with both `--use-language` choices, request symbols three times per language, alternating the languages with equivalent files at different paths. After the first pair, apply `disabled` or `removed` to the first language through `bundle policy` in another process. Clear that exclusion just before or just after the second pair. Review and approve each edit separately.

When the second pair sees the exclusion, the affected provider denies both further requests. When both edits finish before the second pair, all six requests reach the guests. Both session approvals are identical before and after the edits. The control language always works. The result matches [ADR-125](../../decisions/125-managed-language-session.md#lifetime-and-local-revocation). Keep [I374](../../iterations/I374-managed-language-session.md) and [I375](../../iterations/I375-managed-bundle-uninstall.md) closed.

Talos owns local policy, session admission, guarded dispatch and recovery. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) retains the producer, signed files and distribution. No guest, ABI, public repository, TBND or producer change. [LANG-004](LANG-004-language-provider-composition-migration-closure.md) retains routing. Leave startup, installation defaults, automatic activation, remote withdrawal notification, process supervision and collection outside this work.

## Acceptance

1. With both approved language providers running, disable or mark one removed and clear it before its next call. Require denial before new guest dispatch, including through queued work, retained handles, diagnostics and runtime replacement. Preserve already admitted work under its existing limits. Keep the other provider usable in the active runtime. Never fall back from a denied call to a different provider.
2. Reject the prior approval for that language in a new invocation even after the exclusion is cleared. A newly reviewed preview must work if the package remains eligible. The other language's approval stays valid. Keep the initial batch all-or-nothing. No new source data, paths, policy or approvals in logs or model messages.
3. Test missing and schema 1 policy, changed and unchanged settings, older readers, unsupported or ambiguous records, interrupted writes, exhausted counters, unrelated edits and simultaneous processes. An edit to an unrelated ID must preserve both approvals. Keep recovery and manual maintenance explicit.
4. Check upgrade, rollback, uninstall and approved reinstall including the same version. Preserve the trust history, exclusion rules and version leases. Test signed API consumers, both CLI installation orders and TUI runtime replacement with actual guest calls. Reproduce the baseline under isolated homes. Check file identity and dispatch counts, including at least one positive call after new approval.

## Required Reads

Read the [delivery contract](../../proposals/PLUGIN-002-official-delivery-contract.md#installation-and-startup), [local guide](../../reference/LOCAL-BUNDLES.md), [discovery](../../decisions/120-local-bundle-discovery.md), [policy](../../decisions/124-bundle-policy.md), [session](../../decisions/125-managed-language-session.md), [removal](../../decisions/126-managed-bundle-uninstall.md), [editor](../../../crates/talos-plugin/src/signed/policy/edit.rs), [selection](../../../crates/talos-plugin/src/signed/session.rs) and [guarded provider](../../../crates/talos-plugin/src/signed/session/provider.rs).
