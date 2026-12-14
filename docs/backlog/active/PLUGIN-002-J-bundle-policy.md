# PLUGIN-002-J Manage local Bundle exclusions

Status: In Progress

Product and storage Story under [#1189](https://github.com/wjhuang88/talos/issues/1189). The [stage 3 plan](PLUGIN-002-official-bundle-delivery.md#remaining-stage-3-ownership) reserves policy writes for an independent decision. [I373](../../iterations/I373-bundle-policy.md), [ADR-124](../../decisions/124-bundle-policy.md) and this assignment take effect only after the reviewed governance merge.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-J explicit operator changes to one managed Bundle exclusion in the private store |
| Claimed At | 2026-12-14 |
| Source Issue | #1189 |
| Governance Claim PR | #1316 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [PR #1316](https://github.com/wjhuang88/talos/pull/1316) requires independent security and API review, both governance checks, CI and a separate maintainer decision under the shared GitHub account. The assignment takes effect only on merge to main. |
| Implementation PR | Not started |
| Last Updated | 2026-12-14 |
| Handoff / Release Condition | Prove isolated, approved policy changes and recovery with unchanged installs and trust. Keep offers, removal of files and runtime authority with #1189. |

## User outcome

An operator can exclude a managed Bundle before or after installation, record a previous removal decision, or clear exactly one exclusion without editing JSON by hand. Use `talos bundle policy <ID> <disabled|removed|clear>` to inspect the proposed change. Repeat with the reviewed `--approve SHA256` to apply it. Follow with `talos bundle list` to check the result independently. A retained package can still be verified on disk. Clearing a choice gives no installation, activation or execution permission.

## Baseline and dependencies

[Discovery](PLUGIN-002-G-local-discovery.md#acceptance-on-2026-12-14) already reads the operator's schema 1 policy. The [installer](PLUGIN-002-D-signed-offline-installation.md) and [language downloader](PLUGIN-002-F-language-download.md) leave it untouched. On Linux with the [I372 binary](LANG-004-C-language-capabilities.md#candidate-validation-on-2026-12-14), the proposed command exited 2. In a private root, a hand-written policy kept disabled Rust and removed Python visible despite missing files. A separate `discovery.pending` file caused an inventory issue. With 64 empty ID directories and the policy, inspection reported incomplete packages. Adding the pending file reported the candidate limit with no arbitrary prefix. Preserve those conservative results.

## Required Reads

Read [ADR-124](../../decisions/124-bundle-policy.md), the [operator policy](../../decisions/120-local-bundle-discovery.md#operator-policy), the [local storage boundary](../../decisions/117-signed-offline-bundle-installation.md#authority-and-threats), [ADR-077](../../decisions/077-consented-on-demand-bundle-resolution.md), [first use](../../proposals/PLUGIN-002-official-delivery-contract.md#language-demand-and-first-run) and the [operator guide](../../reference/LOCAL-BUNDLES.md). Inspect [policy validation](../../../crates/talos-plugin/src/signed/discovery/policy.rs), [root enumeration](../../../crates/talos-plugin/src/signed/discovery/inventory.rs), [local I/O](../../../crates/talos-plugin/src/signed/local.rs), [consent](../../../crates/talos-plugin/src/signed/mod.rs) and the [CLI](../../../crates/talos-cli/src/bundle.rs).

## Acceptance

1. Given an absent or private store, preview each operation. Require deterministic output binding the exact destination, ID, requested choice, prior choice and policy bytes. Invalid consent, an altered request or an altered file must preserve the store. On a fresh root, clearing an absent entry creates nothing. No-op requests preserve bytes and modification time.
2. Given two languages, set different exclusions, change and clear one at a time, then restart. Check both present and absent packages, both installation orders, reinstallation, upgrade and explicit rollback with signed producer candidates. Check the other ID and the retained selections and trust separately. Confirm the shared inspection API and CLI agree. No new network, guest, model, activation or permission event.
3. Given malformed, oversized, duplicate, unsupported or unreadable policy data, invalid IDs, links, unexpected files, unsafe paths or contention, fail without replacement. Exercise the 16 KiB and 64 exclusion boundaries, independently of the 64 candidate limit. Prove valid noncanonical JSON survives a no-op and other choices survive a genuine edit.
4. Given competing writers on the same prior bytes, require at most one conflicting commit, preserve the winner and retry the other after a fresh preview. Cover cancellation, timeout, failed staging, abandoned writes, interruption around rename, file preservation and recovery on a private filesystem. Prove a reader never reports positive eligibility from partial policy bytes. Follow the [iteration checks](../../iterations/I373-bundle-policy.md#validation-and-recovery).

## Boundary and handoff

This owner covers the public operation in `talos-plugin` and explicit administration in `talos-cli`. Document the workflow in both READMEs, [local inspection](../../reference/LOCAL-BUNDLES.md), [offline installation](../../reference/OFFLINE-BUNDLES.md) and [architecture](../../reference/ARCHITECTURE.md). Other clients continue to read policy. Keep automatic offers and setup with H and I. Keep deletion of files, active-session revocation, leases and managed activation with the parent. Preserve [language routing](LANG-004-language-provider-composition-migration-closure.md), the public Kit, producer responsibilities, signing, CI and release boundaries.
