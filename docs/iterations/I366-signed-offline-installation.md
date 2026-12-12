# I366 Signed offline Bundle installation

Status: Complete

Completion Commit: ea5d1934352ce973418b8385b741e07b29671496

The [PLUGIN-002-D owner](../backlog/active/PLUGIN-002-D-signed-offline-installation.md) holds this claim. The table mirrors that same assignment. Activation and [ADR-117](../decisions/117-signed-offline-bundle-installation.md) depend on a reviewed governance merge.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | PLUGIN-002-D signed offline Bundle verification, consented installation and rollback for portable language archives |
| Claimed At | 2026-12-12 |
| Source Issue | #1189 |
| Governance Claim PR | #1292 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer selected candidate development and permits a higher Rust minimum. Require independent security and API review, exact-head CI and a separate merge decision. No publication. |
| Implementation PR | #1295 |
| Last Updated | 2026-12-13 |
| Handoff / Release Condition | Record installed offline candidate evidence, trust and recovery tests. Return online transport, production keys, activation and discovery to the parent. |

## Selection and dependency disposition

At main `257f805c898b6a8903dd5de8d755503bcc69be4e`, I365 delivered the offline archive reader. Close that bounded scope with its existing implementation evidence. Retain B in Review for deferred publication. I249 remains deferred. I277, I302 and I318 retain human or platform review. I324 retains the production decision blocker. I334 and I340 keep runtime and provider work. I359, I360 and I362 continue Computer platform qualification and composition. I363 retains Git approval. Leave I364 Planned with the search owner in #1288. There is no separate Blocked status header. No open PR owns this installer. The plugin publisher is registered separately in [#26](https://github.com/wjhuang88/talos-plugins/issues/26).

## Published acceptance

1. From a clean user root, run the actual CLI to inspect a signed local language repository, approve an exact digest, install it and display the selected version after restart. Upgrade, retry identical bytes and explicitly roll back under current signed eligibility. Verify the resulting ZIP using the shared ADR-116 reader. Preserve schema 1 behavior. No model, activation or network is needed.
2. Reject wrong roots, weak or aliased keys, wrong roles, insufficient thresholds, missing rotation signatures, revoked keys, expired or replayed metadata, same-version substitutions, mixed snapshots, unsupported profiles, missing or ambiguous targets, a changed ZIP, mismatched identity, unsupported carriers and malformed or excessive inputs. Test target selection across OS, architecture and ABI. Exercise one and two online key rotations after a fast-forward, unchanged online keys on renewal, expiry on unchanged versions, same-version child rebindings, interrupted role updates, timestamp renewal and independent publisher bytes.
3. Verify read-only operations and denial cause no writes. Reject changed previews. Exercise two concurrent installers, bounded cancellation, lock contention, interrupted staging and both sides of each publish step. Check the previous selection survives failed admission and that retained trust floors prevent rollback. Reject links and special files. Cover private Unix directories and native Windows replacement, open handles and reparse points. Test restart and rollback after an interrupted upgrade. Recheck the stored digest before use.
4. Update the English and Chinese READMEs, install pages, operator guide and architecture reference. Run locked tests and strict Clippy for affected packages, workspace preflight with both governance validators, focused feature and dependency-tree checks, Linux Rust 1.96 compatibility, and exact-head native CI plus independent security and API review. Verify Kit independence. Record dependency exceptions, licenses and rollback evidence.

## Residuals and recovery

Return to explicit directory use if admission fails. Retain managed state and trust floors. Restore no superseded producer or revoked key. Production trust provisioning, automatic discovery and registration, online mirrors, native execution, publication and cutover are outside this slice. The [owner](../backlog/active/PLUGIN-002-D-signed-offline-installation.md) tracks the receiving handoff and validation evidence.

## Execution

Claim #1292 merged at `5fedefd9e0c9fbe0bfac22011041eba57aad9bcd`. The [candidate receipt](../backlog/active/PLUGIN-002-D-signed-offline-installation.md#candidate-evidence-on-2026-12-12) records the Linux CLI run against the plugin publisher's CI artifacts and the negative tests. At that point, native CI, independent review, maintainer decisions and implementation merge were outstanding. Follow the [operator guide](../reference/OFFLINE-BUNDLES.md) to repeat the offline rehearsal.

The [final qualification](../backlog/active/PLUGIN-002-D-signed-offline-installation.md#final-qualification) records the corrected independent review, maintainer decision, exact-head CI and five Kit filesets for #1295. Preserve this baseline. The maintainer has requested a single .tbnd distribution file in a separate iteration before publication.
