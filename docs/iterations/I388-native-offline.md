# I388 Signed offline installation of inactive native Bundles

Status: Active on merge of #1387

[PLUGIN-002-Q](../backlog/active/PLUGIN-002-Q-native-offline.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) covers matching the running build, verifying the full archive and keeping an inactive selection with a safe way back. The assignment and [ADR-137](../decisions/137-native-offline.md) take effect only on the reviewed governance merge.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-Q signed offline installation and rollback of inactive native TBND archives |
| Claimed At | 2026-12-17 |
| Source Issue | #1189 |
| Governance Claim PR | #1387 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1387](https://github.com/wjhuang88/talos/pull/1387) requires independent security and API review, applicable checks and a separate maintainer decision. The implementation requires its own review and decision. |
| Implementation PR | Not started |
| Last Updated | 2026-12-17 |
| Handoff / Release Condition | Verify exact host selection, inactive storage, withdrawal, rollback and portable isolation with signed fixtures. |

## Inventory and dependencies

Inventory at `335211d5` on 2026-12-17 keeps I164 paused and defers Planned I249. Retain I277, I302 and I318 in Review for visual, Windows and physical keyboard evidence. I324 remains active with its Git production decision blocked. No other owner has a Blocked header. Keep I334 with the CLI and SDK owner (#1381), I340 with the provider owner (#1089), I359, I360 and I362 with Computer, and I363 with Git. I386 and I387 are complete. None of those assignments covers this offline admission profile.

Use the existing [signed installer](I366-signed-offline-installation.md), [TBND format](I367-tbnd.md) and [static reader](I387-native-tbnd-inspection.md). The [plugin producer](https://github.com/wjhuang88/talos-plugins/pull/78) delivered three unsigned simulated helper archives in `4ab47105`. [The receipts](https://github.com/wjhuang88/talos-plugins/blob/fb7ea5ed9d55f0c517f931afc261bfee25fc4225/docs/tasks/computer-extraction.md#fixture-receipts-on-2026-12-17) identify the files for separate cross-repository qualification. Keep tests self-contained. No adjacent checkout, live CI artifact or external utility is required by Talos.

## Runnable outcome

An operator can run `talos bundle verify ID --native --version X.Y.Z --source DIR --root-sha256 PIN --root STORE` with absolute private paths. Repeat with `install` to preview and with the reviewed `--approve SHA256` to select. Check `status` and `list`, upgrade and use `rollback --native` with the repository and store arguments and its own approval. Check removal and recovery in that private store. The [acceptance table](../backlog/active/PLUGIN-002-Q-native-offline.md#acceptance) governs the whole operation.

## Validation and documentation

1. Verify the merged claim and [required reads](../backlog/active/PLUGIN-002-Q-native-offline.md#boundaries-and-required-reads). Start implementation from that merge or later. First demonstrate rejection by the old installer. Exercise all eight target mappings including GNU versus musl with signed vectors. Check CLI flags, portable compatibility, TUF progress, integrity, cancellation, budget, trust, replay, collision, concurrent installation, interruption, removal and rollback cases.
2. Use an isolated offline store, an empty PATH and disposable keys. Compare the selected archive with an actual [plugin CI download](https://github.com/wjhuang88/talos-plugins/actions/runs/49997681246). Confirm foreign targets are skipped, failed requests cannot select an alternative and no helper or extra executable appears. Test both installed language choices in a mixed inventory. Preserve the Kit and host static checks. Do not execute downloaded contents.
3. Run formatting, locked focused tests and Clippy, both governance validators, `./scripts/release_preflight.sh` and applicable CI. Use the [Windows MSVC procedure](../sop/LOCAL-DEV.md) for cross-checks. Record native Windows and macOS checks separately from local Linux results. Verify any Kit artifacts built by CI. Require independent security and API review and a separate maintainer merge decision for the final implementation.
4. Update the [offline guide](../reference/OFFLINE-BUNDLES.md), [local management](../reference/LOCAL-BUNDLES.md), English and Chinese READMEs, [architecture](../reference/ARCHITECTURE.md#plugin-system), owners and indexes. Document the receipt version and older host limitations. On a regression suspend native installation, preserve trust and use a compatible host for recovery.

[PLUGIN-002](../backlog/active/PLUGIN-002-official-bundle-delivery.md) retains production distribution and trust, online delivery, automatic activation, process supervision, true device qualification, source cutover and release. No signing infrastructure, backend, execution authority or release change.
