# PLUGIN-002-P Inspect a native TBND without running it

Status: Complete

Completion Commit: 8a523ac37c43bce7b44f83b414efb01f2f4ce2f7

[PLUGIN-002 / #1189](PLUGIN-002-official-bundle-delivery.md#bundled-executable-resources) needs a shared static contract before independent authors can check a native helper and its tools. [I387](../../iterations/I387-native-tbnd-inspection.md) covers two read-only commands under [ADR-136](../../decisions/136-native-tbnd-inspection.md). The assignment took effect with [#1382](https://github.com/wjhuang88/talos/pull/1382).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-P static native TBND inspection in the host and standalone Kit |
| Claimed At | 2026-12-17 |
| Source Issue | #1189 |
| Governance Claim PR | #1382 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1382 review](https://github.com/wjhuang88/talos/pull/1382#issuecomment-7792468898) and [maintainer authorization](https://github.com/wjhuang88/talos/pull/1382#issuecomment-7792633521) cover the claim at 332d34a3. [#1384](https://github.com/wjhuang88/talos/pull/1384) passed [independent security and API review](https://github.com/wjhuang88/talos/pull/1384#issuecomment-7795051637), [native CI](https://github.com/wjhuang88/talos/actions/runs/49974894122) and [five Kit jobs](https://github.com/wjhuang88/talos/actions/runs/49974894120). The separate [maintainer decision](https://github.com/wjhuang88/talos/pull/1384#issuecomment-7796098610) covered `986fa070`. |
| Implementation PR | #1384 |
| Last Updated | 2026-12-17 |
| Handoff / Release Condition | Check the same archives in both tools and preserve portable, signed and runtime boundaries. |

## Authors and operators

The [Computer workspace](https://github.com/wjhuang88/talos-plugins/tree/7a2bd277229ae7e69a054e6024a6811cd134199d/computer) now builds independently. Authors need to detect the wrong executable, target or digest before handing a package to a signer. Operators need the same answer using Talos without trusting the publisher, installing a version or running code.

Have `talos bundle inspect-native --target TRIPLE FILE.tbnd` and `talos-plugin-testkit inspect-native --target TRIPLE FILE.tbnd` consume a shared, bounded reader in `talos-plugin`. Report the exact ID, version, target, file digest and all checked entries. Explicitly identify static checks and unverified publisher status. The requested target is an assertion for this file. It never overrides the running build during installation.

## Acceptance

| Given | When | Required result |
|---|---|---|
| One valid schema 4 file with a helper, CLI, service and asset | Both tools inspect the same file and target | The same report covers the complete file and all entries. No store, network, extraction or child process. |
| The caller, Bundle, component, binary header or resource disagree | Either command inspects the file | Exit nonzero even if the archive digest or filename looks right. Demonstrate wrong CPU, wrong OS family, incompatible interpreter and GNU versus musl declarations. Explain the limits of header checks. |
| Missing entries, repeated IDs, invalid role/lifetime pairs, aliasing, corrupted data, invalid schema or exceeded budgets | Both commands inspect the file | Fail consistently before emitting a success report. Include same logical resource ID in different components as a positive control. |
| A valid native file | The old reader, a portable-only command or signed installer sees it | Refuse native input. No fallback to a language module or asset. No installed native selection. |
| Existing Rust and Python packages, or a schema 1 development directory | The author runs ordinary language commands | Existing language commands and signatures retain their behavior. Native inspection refuses those inputs. |
| A candidate Kit with the new command | The platform jobs qualify the executable and release record | Check actual command behavior and the exact schema and command list. Reject mismatched records and preserve the previous language tests. |

## Ownership and recovery

Talos owns the manifest contract, read-only commands, common test vectors and Kit qualification. [B](PLUGIN-002-B-testkit-distribution.md) retains publication and immutable release evidence. The plugin repository owns packaging, test helpers, independent CI, notices, signatures and updating its strict [consumer](https://github.com/wjhuang88/talos-plugins/blob/7a2bd277229ae7e69a054e6024a6811cd134199d/scripts/check_testkit_release.py). Coordinate that change separately before releasing a Kit. Cross-check the same file with both repositories as a follow-up under #1189. Do not claim a qualified device or an installed application from a static report.

Keep installation target selection and signing, installation, discovery, rollback, startup activation, process supervision and domain dispatch in separate assignments. No change to the existing host or plugin producers, storage, trust, launch policy or permission grants. On regression withdraw the commands and affected qualification record before publication and retain the original portable paths. No stored data migration.

## Required Reads

Read [ADR-136](../../decisions/136-native-tbnd-inspection.md), [ADR-118](../../decisions/118-tbnd.md), [ADR-117](../../decisions/117-signed-offline-bundle-installation.md), the [native proposal](../../proposals/PLUGIN-002-native-bundle-targets.md), [resource contract](../../proposals/PLUGIN-002-official-delivery-contract.md#bundled-cli-tools-and-managed-services), [host trust boundary](HOST-TRUST-001-external-native-program-trust.md) and [I387 validation and documentation](../../iterations/I387-native-tbnd-inspection.md#validation-and-documentation). Keep the [independent language producer](https://github.com/wjhuang88/talos-plugins/issues/4), [Browser backend](https://github.com/wjhuang88/talos-plugins/issues/9) and [Computer workspace](https://github.com/wjhuang88/talos-plugins/issues/10) with their existing owners.

## Candidate checks on 2026-12-17

The [assignment](https://github.com/wjhuang88/talos/pull/1382) reached main at `332d34a3ce3eff4d8534cf11f513f0619a44fca9`. The [CLI](../../../crates/talos-cli/src/bundle.rs) and [Kit](../../../crates/talos-plugin-testkit/src/main.rs) now share the [schema 4 inspector](../../../crates/talos-plugin/src/archive/native.rs). Their process tests failed on the old commands and passed on this candidate. See [I387 evidence](../../iterations/I387-native-tbnd-inspection.md#local-validation-on-2026-12-17) and [operator steps](../../reference/LOCAL-BUNDLES.md#inspect-a-native-file).

The [Kit release job](../../../scripts/package_plugin_testkit.py) checks each new executable against its own bytes and rejects a different target. The acceptance below covers the corrected candidate.

## Acceptance on 2026-12-17

[#1384](https://github.com/wjhuang88/talos/pull/1384) merged [986fa070](https://github.com/wjhuang88/talos/commit/986fa0705bb1e0eb3ede31fc63028ba314099e66) at [8a523ac3](https://github.com/wjhuang88/talos/commit/8a523ac37c43bce7b44f83b414efb01f2f4ce2f7). The [combined main checks](https://github.com/wjhuang88/talos/actions/runs/49983163607) passed. The [iteration record](../../iterations/I387-native-tbnd-inspection.md#acceptance-on-2026-12-17) covers the five downloads, both commands, the corrected Windows header check and the portable regression checks. The static report identifies the publisher as unverified. Neither command extracts or starts the payload.

The [plugin consumer](https://github.com/wjhuang88/talos-plugins/blob/ef585e6ea84dd29bc0e1c20f405c09ef4694f234/scripts/check_testkit_release.py) now checks the schema 4 field and the additional command after [plugin #76](https://github.com/wjhuang88/talos-plugins/pull/76). The [handoff](https://github.com/wjhuang88/talos-plugins/issues/4#issuecomment-7795758373) used a candidate Kit. [B](PLUGIN-002-B-testkit-distribution.md) still needs a published Kit. Native packaging belongs to [plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10) for Computer. Keep #1189 open for verified selection, installation, recovery and process supervision.
