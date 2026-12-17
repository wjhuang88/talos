# PLUGIN-002-S Remember an installed language across sessions

Status: Complete

Completion Commit: 08d64ff0bf2eccaf629e10ed114affa4a3266038

[PLUGIN-002](PLUGIN-002-official-bundle-delivery.md) / [#1189](https://github.com/wjhuang88/talos/issues/1189) assigns stage 3 host selection to Talos. [I392](../../iterations/I392-saved-languages.md) provides a separate opt-in for future CLI and TUI sessions.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-S local startup choices and lazy use of installed Rust and Python in CLI and TUI |
| Claimed At | 2026-12-17 |
| Source Issue | #1189 |
| Governance Claim PR | #1400 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1400 review](https://github.com/wjhuang88/talos/pull/1400#issuecomment-7811006272) and [maintainer decision](https://github.com/wjhuang88/talos/pull/1400#issuecomment-7812191622) cover the claim at `1b382c1a`. [#1402](https://github.com/wjhuang88/talos/pull/1402) passed [independent security and API review](https://github.com/wjhuang88/talos/pull/1402#issuecomment-7815400226), [native checks](https://github.com/wjhuang88/talos/actions/runs/50118384042) and [five Kit builds](https://github.com/wjhuang88/talos/actions/runs/50118384022). The [maintainer decision](https://github.com/wjhuang88/talos/commit/08d64ff0bf2eccaf629e10ed114affa4a3266038) covers `57619837`. |
| Implementation PR | #1402 |
| Last Updated | 2026-12-18 |
| Handoff / Release Condition | Verify restart, first use, revocation, version changes and recovery with both signed languages. |

## Outcome

An operator who reviewed a signed language package can choose it once for future sessions in all workspaces. A new session finds the exact package offline and waits for the first matching operation before starting WASM. Show the user which version is installed, which one this session selected and whether its guest has actually run. Keep [single-session choices](PLUGIN-002-K-managed-language-session.md) available.

## Acceptance

| Given | When | Required result |
|---|---|---|
| A fresh profile or an inactive installation | Restart without flags, inspect, preview or cancel | No guest, download, prompt or store write. Built-ins still work. |
| An eligible legacy selection | Preview and approve `bundle prepare-choice`, then restart | Only the selected record migrates. No remembered use. A legacy preview can never approve execution. Reject a repeat conversion. |
| An empty migrated choice at A | Preview the first remember, upgrade to B, roll back to A, then submit the unused digest | Reject it even when the two A releases and trust are byte-identical. Keep the choice empty. A fresh preview and decision can save A. |
| An eligible migrated Rust or Python file in the default private store | Preview and confirm `talos bundle remember rust` or `python` | Bind just that language and show future scope, data exposure, expiry, revocation and compatibility. Reject stale input, other operations and crossed approvals. Show no private evidence in session output. |
| Either or both choices in either order | Restart the TUI and exercise print, pipes, inline and RPC without plugin flags | See the exact selected versions. Count zero guest probes during startup and diagnostics. Verify real calls on matching files, private diagnostics, correct mixed results and unchanged unrelated languages. |
| A saved choice plus explicit inputs or an invocation opt-out | Build or resume a session | Use the documented explicit route only. Check aliases and collisions. Keep existing protocol output and permission decisions. |
| A new selection, rollback, uninstall, disable then clear, changed trust or expired evidence | Restart or try an old confirmation | No inherited startup choice, including after returning to identical bytes. Require a fresh operator decision. Check the other language independently. |
| A pinned or queued handle | Upgrade, revoke, switch session, cancel or stop | Respect leases, check before first use and every dispatch, reject retired work and discard late results. Verify zero source delivery on denial. |
| A conflicting, interrupted, corrupt, incompatible or failing package | Inspect, resume or make a request | Explain rejection locally. Isolate provable component failures. Reject an incomplete inventory. Never retry a failed call through a different provider. |
| A previous host or competing writer | Change or forget a choice, interrupt publication or recover | Demonstrate old-reader rejection, atomic replacement, no lost changes and explicit return to inactive storage. Preserve receipts, trust and revocation history. |

## Required Reads

Use [ADR-140](../../decisions/140-saved-languages.md), the [delivery contract](../../proposals/PLUGIN-002-official-delivery-contract.md#installation-and-startup), [language routing](LANG-004-language-provider-composition-migration-closure.md), [discovery](PLUGIN-002-G-local-discovery.md), [revocation](PLUGIN-002-M-managed-language-revocation.md), [uninstall](PLUGIN-002-L-managed-bundle-uninstall.md) and the [iteration checks](../../iterations/I392-saved-languages.md#validation-and-recovery).

Talos owns verification and runtime composition. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) owns guest builds and signed releases. Keep SDK and Desktop execution, production trust, first setup, native execution, release qualification and source removal open under #1189. [#616](https://github.com/wjhuang88/talos/issues/616) owns grammar retirement.

## Implementation review on 2026-12-18

The [I392 rehearsal](../../iterations/I392-saved-languages.md#local-rehearsal-on-2026-12-18) covers the default private store, per-language approvals, restart and lazy use in all five CLI and TUI paths. Inspect [saved choices](../../reference/LOCAL-BUNDLES.md#remember-an-installed-language) and [recovery](../../reference/OFFLINE-BUNDLES.md#recover-a-language-choice) before migrating. No migration happens during inspection or startup. The approved record changes old-reader compatibility even after forget. This scope completed in [#1402](https://github.com/wjhuang88/talos/pull/1402) at `08d64ff0` under claim #1400. See the [validation and limitations](../../iterations/I392-saved-languages.md#acceptance-on-2026-12-18).
