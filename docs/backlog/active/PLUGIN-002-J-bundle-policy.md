# PLUGIN-002-J Manage local Bundle exclusions

Status: Complete

Completion Commit: 1ae574ee697d1a078a8728445161dd405296df9e

Product and storage Story under [#1189](https://github.com/wjhuang88/talos/issues/1189). The [stage 3 plan](PLUGIN-002-official-bundle-delivery.md#remaining-stage-3-ownership) reserves policy writes for an independent decision. [I373](../../iterations/I373-bundle-policy.md), [ADR-124](../../decisions/124-bundle-policy.md) and this assignment took effect at `271817ed` on main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-J explicit operator changes to one managed Bundle exclusion in the private store |
| Claimed At | 2026-12-14 |
| Source Issue | #1189 |
| Governance Claim PR | #1316 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Claim #1316](https://github.com/wjhuang88/talos/pull/1316) took effect at 271817ed. [Implementation #1317](https://github.com/wjhuang88/talos/pull/1317) passed [independent security and API review](https://github.com/wjhuang88/talos/pull/1317#issuecomment-7692408568) and [CI](https://github.com/wjhuang88/talos/actions/runs/49244882214). The [separate maintainer decision](https://github.com/wjhuang88/talos/pull/1317#issuecomment-7693563710) applied only to 11d057c7. |
| Implementation PR | #1317 |
| Last Updated | 2026-12-14 |
| Handoff / Release Condition | Prove isolated, approved policy changes and recovery with unchanged installs and trust. Keep offers, removal of files and runtime authority with #1189. |

## User outcome

An operator can exclude a managed Bundle before or after installation, record a previous removal decision, or clear exactly one exclusion without editing JSON by hand. Use `talos bundle policy <ID> <disabled|removed|clear>` to inspect the proposed change. Repeat with the reviewed `--approve SHA256` to apply it. Follow with `talos bundle list` to check the result independently. A retained package can still be verified on disk. Clearing a choice gives no installation, activation or execution permission.

## Baseline and dependencies

[Discovery](PLUGIN-002-G-local-discovery.md#acceptance-on-2026-12-14) already reads the operator's schema 1 policy. The [installer](PLUGIN-002-D-signed-offline-installation.md) and [language downloader](PLUGIN-002-F-language-download.md) leave it untouched. On Linux with the [I372 binary](LANG-004-C-language-capabilities.md#candidate-validation-on-2026-12-14), the proposed command exited 2. In a private root, a hand-written policy kept disabled Rust and removed Python visible despite missing files. A separate `discovery.pending` file caused an inventory issue. With 64 empty ID directories and the policy, inspection reported incomplete packages. Adding the pending file reported the candidate limit with no arbitrary prefix. Preserve those conservative results.

## Required Reads

Read [ADR-124](../../decisions/124-bundle-policy.md), the [operator policy](../../decisions/120-local-bundle-discovery.md#operator-policy), the [local storage boundary](../../decisions/117-signed-offline-bundle-installation.md#authority-and-threats), [ADR-077](../../decisions/077-consented-on-demand-bundle-resolution.md), [first use](../../proposals/PLUGIN-002-official-delivery-contract.md#language-demand-and-first-run) and the [operator guide](../../reference/LOCAL-BUNDLES.md). Inspect [policy validation](../../../crates/talos-plugin/src/signed/policy.rs), [approved editing](../../../crates/talos-plugin/src/signed/policy/edit.rs), [root enumeration](../../../crates/talos-plugin/src/signed/discovery/inventory.rs), [local I/O](../../../crates/talos-plugin/src/signed/local.rs), [consent](../../../crates/talos-plugin/src/signed/mod.rs) and the [CLI](../../../crates/talos-cli/src/bundle.rs).

## Acceptance

1. Given an absent or private store, preview each operation. Require deterministic output binding the exact destination, ID, requested choice, prior choice and policy bytes. Invalid consent, an altered request or an altered file must preserve the store. On a fresh root, clearing an absent entry creates nothing. No-op requests preserve bytes and modification time.
2. Given two languages, set different exclusions, change and clear one at a time, then restart. Check both present and absent packages, both installation orders, reinstallation, upgrade and explicit rollback with signed producer candidates. Check the other ID and the retained selections and trust separately. Confirm the shared inspection API and CLI agree. No new network, guest, model, activation or permission event.
3. Given malformed, oversized, duplicate, unsupported or unreadable policy data, invalid IDs, links, unexpected files, unsafe paths or contention, fail without replacement. Exercise the 16 KiB and 64 exclusion boundaries, independently of the 64 candidate limit. Prove valid noncanonical JSON survives a no-op and other choices survive a genuine edit.
4. Given competing writers on the same prior bytes, require at most one conflicting commit, preserve the winner and retry the other after a fresh preview. Cover cancellation, timeout, failed staging, abandoned writes, interruption around rename, file preservation and recovery on a private filesystem. Prove a reader never reports positive eligibility from partial policy bytes. Follow the [iteration checks](../../iterations/I373-bundle-policy.md#validation-and-recovery).

## Boundary and handoff

This owner covers the public operation in `talos-plugin` and explicit administration in `talos-cli`. Document the workflow in both READMEs, [local inspection](../../reference/LOCAL-BUNDLES.md), [offline installation](../../reference/OFFLINE-BUNDLES.md) and [architecture](../../reference/ARCHITECTURE.md). Other clients continue to read policy. Keep automatic offers and setup with H and I. Keep deletion of files, active-session revocation, leases and managed activation with the parent. Preserve [language routing](LANG-004-language-provider-composition-migration-closure.md), the public Kit, producer responsibilities, signing, CI and release boundaries.

## Candidate validation on 2026-12-14

[Claim #1316](https://github.com/wjhuang88/talos/pull/1316) merged at `271817edb7a2d2146195b0626090dfdcb0f6a02a`. The original CLI rejected `bundle policy` with exit 2 and the API test could not import the module. The candidate shares schema 1 and the existing consent digest. It accepts no package contents, endpoint or key as input. The [operator guide](../../reference/LOCAL-BUNDLES.md#record-exclusions) explains the three choices and recovery.

On Linux with Rust 1.99.0, the [policy tests](../../../crates/talos-plugin/src/signed/tests/policy_tests.rs) covered distinct-ID contention, fresh approval after a lost race, cancellation and timeout, malformed and duplicate data, an altered prior file and damaged staging. One child process exited before staging bytes, another after sync and another after publication. Before publication inspection withheld eligibility and the next edit preserved the pending file. After publication the verified, excluded package retained its trust and selection. Tests also covered 64 exclusions with 64 candidate directories, a 16 KiB input, preservation of valid noncanonical bytes, and rejection of aliases, unexpected files and overflow. The [CLI tests](../../../crates/talos-cli/tests/bundle_discovery.rs) used a broken configuration and an unrelated project policy.

An independent Rust executable used the public policy API and the opt-in runtime discovery SDK. A separate harness compared them with fresh CLI processes in disposable private homes. The four signed files from [producer CI 49210510124](https://github.com/wjhuang88/talos-plugins/actions/runs/49210510124) used disposable roots. For Rust first and Python first, preview and apply both exclusions, repeat a no-op, clear individual entries, install and reinstall 0.3.0, upgrade to 0.3.1 and roll back independently. The harness checked every retained file under each ID around edits, the other ID and policy around installation, and independent status and list results. All 36 SDK and CLI reports agreed across 242 processes, including 18 approved policy operations and 16 install or rollback operations. No configured model or proxy connection was observed. All 23 producer input files remained unchanged.

On Linux, 60 pairs of concurrent CLI and external API processes edited different IDs from identical initial bytes. Each pair committed once, then a new preview let the other writer commit without losing either choice. An unreadable input and an unwritable staging directory preserved the original policy. A separate observer watched 16 files and directories including configuration, project, explicit guest and managed package inputs. A control read generated six events. Twelve CLI runs covering previews, invalid approvals, approved changes and stale approvals produced no watched events or connections to the configured loopback model or proxy. These observations cover the selected paths and endpoints only.

Independent review found that the shared directory check followed a final symbolic link with a trailing separator or dot component on Linux. The regression test failed on the original candidate. [Local path validation](../../../crates/talos-plugin/src/signed/local.rs) now checks each directory using the validated components while the preview retains the exact original path. The test checks both valid and linked roots, denial of publication, discovery, status and repository separation.

Keep this child in Review for the [remaining checks](../../iterations/I373-bundle-policy.md#validation-and-recovery). No production trust, automatic offers, installation on startup, execution, deletion or release.

## Acceptance on 2026-12-14

[Implementation #1317](https://github.com/wjhuang88/talos/pull/1317) merged `11d057c7eca4ba60ae23999409a1416ac7ca4375` into `271817ed` at `1ae574ee697d1a078a8728445161dd405296df9e`. The resulting tree matched the reviewed tree `23babe357a0a8df3d4dd1e7e41b17bc9fe4d76a4`. The [independent reviewers](https://github.com/wjhuang88/talos/pull/1317#issuecomment-7692408568) verified the directory correction and final diff. The [maintainer decision](https://github.com/wjhuang88/talos/pull/1317#issuecomment-7693563710) was separate because both reviewers shared the account.

The final locked workspace preflight passed 6,048 tests with Rust 1.99.0. The two focused packages passed 745 tests and the reduced feature run passed 41. Strict Clippy, MSVC test compilation and both governance validators passed. All 12 [native CI checks](https://github.com/wjhuang88/talos/actions/runs/49244882214) and five [Kit builds](https://github.com/wjhuang88/talos/actions/runs/49244882240) succeeded. The [Windows job](https://github.com/wjhuang88/talos/actions/runs/49244882214/job/151501991554) passed all seven applicable policy tests, including open-reader replacement and simultaneous edits. The [download record](https://github.com/wjhuang88/talos/pull/1317#issuecomment-7692878156) covers ten files, 12 Linux Kit commands across four producer archives and three rejections of a modified example.

[Main CI](https://github.com/wjhuang88/talos/actions/runs/49252863352) succeeded at `1ae574ee` with six successful and six skipped jobs. The [workflow](../../../.github/workflows/ci.yml) reuses [verified full PR evidence](../../../scripts/verified_pr_ci.py) for an identical merge tree. Count the native platform results once.

This closes the editor only. A removal marker leaves the selected version and files intact. Windows ACLs, manual edit coordination and interrupted staging still require the [operator procedure](../../reference/LOCAL-BUNDLES.md#recover-an-interrupted-edit). Keep actual uninstall, runtime authority, setup and delivery open under #1189. Keep language migration under #616.
