# PLUGIN-002-L Uninstall a managed Bundle

Status: Review

[PLUGIN-002](PLUGIN-002-official-bundle-delivery.md#remaining-stage-3-ownership) / [#1189](https://github.com/wjhuang88/talos/issues/1189) owns actual uninstall and retention of removal intent. [I375](../../iterations/I375-managed-bundle-uninstall.md), this claim and [ADR-126](../../decisions/126-managed-bundle-uninstall.md) took effect together on main through [#1321](https://github.com/wjhuang88/talos/pull/1321) at `5c464185`.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-L operator-approved uninstall of one signed Bundle with version leases and retained trust |
| Claimed At | 2026-12-14 |
| Source Issue | #1189 |
| Governance Claim PR | #1321 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1321](https://github.com/wjhuang88/talos/pull/1321) established the claim at 5c464185 after [independent review](https://github.com/wjhuang88/talos/pull/1321#issuecomment-7702935128), [CI](https://github.com/wjhuang88/talos/actions/runs/49312923584) and a [maintainer decision](https://github.com/wjhuang88/talos/pull/1321#issuecomment-7703660250). The implementation needs separate review and approval. |
| Implementation PR | Not started |
| Last Updated | 2026-12-15 |
| Handoff / Release Condition | Verify removal of only approved payloads, cross-process leases, interrupted recovery and safe reinstall. Keep publication and default loading with #1189. |

## User outcome

An operator can see exactly which versions and bytes Talos will remove for one signed Bundle, approve that removal offline and recover from interruption. A live reference protects its version across processes. Uninstall keeps publisher trust, release identities and a durable removal choice. Reinstall needs fresh installation consent. Clearing a choice alone never restores an installation.

## Baseline and ownership

On [#1320](https://github.com/wjhuang88/talos/pull/1320) at `a7e65467`, a fresh Linux home held Rust and Python 0.3.0 and 0.3.1 from [producer run 49216046638](https://github.com/wjhuang88/talos-plugins/actions/runs/49216046638). After approved `bundle policy <id> removed` for each ID, both session previews failed and every one of the 14 original file hashes was unchanged. The two Rust TBND files retained 1,071,844 bytes and Python retained 861,884. The CLI rejected `bundle uninstall` with exit 2. Preserve the policy-only command.

Talos owns removal, local policy, version leases, discovery and reinstall in its signed library and CLI. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) owns the guests, independent producer, signing and publication. Use pinned inputs in isolation. No sibling checkout or producer change.

## Required Reads

Read [ADR-126](../../decisions/126-managed-bundle-uninstall.md), [offline storage](../../decisions/117-signed-offline-bundle-installation.md#operator-workflow-and-recovery), [download](../../decisions/119-language-download.md), [inspection](../../decisions/120-local-bundle-discovery.md#bounded-inspection), [policy](../../decisions/124-bundle-policy.md), [session lifetime](../../decisions/125-managed-language-session.md#lifetime-and-local-revocation) and the [operator guide](../../reference/LOCAL-BUNDLES.md). Inspect [storage](../../../crates/talos-plugin/src/signed/store.rs), [trust](../../../crates/talos-plugin/src/signed/trust.rs), [paths and locks](../../../crates/talos-plugin/src/signed/local.rs), [inventory](../../../crates/talos-plugin/src/signed/discovery/inventory.rs), [the editor](../../../crates/talos-plugin/src/signed/policy/edit.rs) and [guarded contexts](../../../crates/talos-plugin/src/signed/session/provider.rs).

## Acceptance

1. Given both installation orders and multiple versions, run `talos bundle uninstall ID [--root PATH]` before model setup. Prove deterministic preview, exact byte totals, version digests, unchanged files and zero network or guest execution. Repeat from an independent Rust consumer. Reject absent, unmanaged, unsafe and ambiguous inputs and stale or cross-operation approvals without mutation.
2. With `--approve SHA256`, uninstall one ID. Prove removal of every approved TBND file, no installed selection or rollback slot, a retained `removed` exclusion and unchanged trust, receipts and unrelated packages. Check status, list, session, restart and a repeated no-op. The other installed language must still run. Test expired or withdrawn metadata without authorizing new execution.
3. Retain a previous version across upgrade in a separate process. Demonstrate that current and old bindings, retained clones and queued work protect bytes through the final reference. Exercise concurrent installation, rollback, policy changes, uninstall and abrupt process exit. Refuse contention before removing anything. After the last lease ends let the operator retry and verify actual reclaimed files.
4. Interrupt before and after policy publication, deselection and each deletion. Recover with fresh preview and approval. Verify cancellation, bounded work, rejected unknown entries, altered receipts or payloads, unsafe paths and failed locks. Never silently finish an abandoned deletion.
5. Reinstall explicitly from local and HTTPS repositories with fresh signatures. Reject identity changes, replay and downgrades. Preserve independent history, exclusions and trust. Verify the operator can clear the exclusion separately and explicitly choose the new installation. Cover old on-disk records, older reader behavior and recovery in [I375](../../iterations/I375-managed-bundle-uninstall.md#validation-and-recovery).

## Limits

Use only disposable test homes. No removal from a real user's store, automatic collection, legacy directory deletion, trust reset, activation, new permission, production key, release, guest migration or Desktop and SDK product changes. Retain H, I, #616 and #1189.

## Review on 2026-12-15

The source candidate adds [CLI and library removal](../../reference/LOCAL-BUNDLES.md#uninstall-one-bundle). The existing exclusion command still retains files. Only an approved uninstall can deselect and remove the listed managed payloads. An interrupted attempt requires inspection and another explicit decision.

Used [producer #49](https://github.com/wjhuang88/talos-plugins/pull/49) at `dbe33b02` from [run 49318593196](https://github.com/wjhuang88/talos-plugins/actions/runs/49318593196). Verified three downloads and 20 inventory entries. The eight development files and four signed targets matched [run 49216046638](https://github.com/wjhuang88/talos-plugins/actions/runs/49216046638). The two disposable roots changed. These pins identify only this test input.

| Language | Initial root SHA-256 | 0.3.0 and 0.3.1 bytes removed |
|---|---|---:|
| Rust | `2f79070f4510184dd54a1607df8859913d273db3197f824af4ffe8c5c566a23c` | 1,071,844 |
| Python | `a890e0b4c9115334dd177d21ac2f1a76ec0ef1bafd4ece2df471a39eb7eb3f69` | 861,884 |

On Linux, four disposable stores covered both installation orders and each removal through both the CLI and an independent Rust consumer. Across 208 separate process invocations the I374 host installed 0.3.0 and the candidate upgraded to 0.3.1. Both readers agreed on the active state. The consumer and CLI matched every preview field and independently calculated digests. Checks compared all 14 starting files, rejected live use and unrelated approvals, verified the two exact unlinks, retained trust, receipts and the other language, and exercised repeat removal. The other language still produced symbols and highlighting. The I374 reader refused the removed record. Clear alone restored nothing. Reinstall left the exclusion and no rollback slot. The old reader accepted the fresh active selection and new explicit consent restored dispatch after a separate clear.

The loopback HTTPS exercise covers both orders with generated and producer inputs. It includes install, upgrade, rollback, uninstall, rejected stale consent, fetching the missing payload again and explicit policy clear. Keep the separate publication, production authority, first-use and release gates under [#1189](https://github.com/wjhuang88/talos/issues/1189). There is no change to the producer or a real operator store.
