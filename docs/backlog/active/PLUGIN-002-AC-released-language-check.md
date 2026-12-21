# PLUGIN-002-AC Check published language packages in the host checkout

Status: In Progress

Technical Story under [PLUGIN-002](PLUGIN-002-official-bundle-delivery.md#migrate-ci-and-establish-independent-plugin-releases) and [#1189](https://github.com/wjhuang88/talos/issues/1189). The proposed claim and [I403](../../iterations/I403-released-language-check.md) take effect together only on merge of #1441. A host maintainer needs to repeat the language checks after a CI artifact expires, using only the public release files and the Talos checkout.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-AC check the two published language previews against host consumers without the source producer |
| Claimed At | 2026-12-21 |
| Source Issue | #1189 |
| Governance Claim PR | #1441 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer authorized merging validated PRs. Record independent technical, security and API review separately from that decision in [#1441](https://github.com/wjhuang88/talos/pull/1441) and the implementation PR. |
| Implementation PR | Not started |
| Last Updated | 2026-12-21 |
| Handoff / Release Condition | Reproduce the checks from the ten reviewed public files without plugin sources. Retain the producer and its CI until replacement and a real rollback pass. |

## Acceptance

1. From the two reviewed flat directories of five files each, a single opt-in command runs offline with locked build inputs. Pin both initial roots, all ten filenames, lengths and digests, release IDs and WASM identities. Reject substitutions, surplus files, links, special files, damage or expiry before running either guest. Require a fresh operator review for grant status and withdrawal. Never send an approval digest or a private path to a job summary.
2. Use the host's signed repository and TBND code to verify both public targets and install them inactive in private temporary storage. Use separate test-only selections for the two installed guests. Confirm actual language operations and independent stop. Run all [six existing host checks](../../../scripts/validate_language_consumers.sh) on temporary development fixtures made from the same verified modules with fixed names. An install alone must never run code.
3. Remove the whole plugin source tree from the validation checkout. Verify positive and negative results, no user state, unchanged inputs, failure propagation and cleanup. Record exact revisions, digests, clock limit, local commands and CI. Document repeat and stop conditions in [the host guide](../../../plugins/README.md) and [offline reference](../../reference/OFFLINE-BUNDLES.md).

Only host test infrastructure is in scope. Reuse locked dependencies and existing checks. Leave the shipping binaries, permissions, publisher table, default startup, regular CI routes, signing, release, native code and old producer unchanged. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) owns actual packages and producer checks. [LANG-004](LANG-004-language-provider-composition-migration-closure.md) owns routing and static grammar retirement. Keep real upgrade, rollback, replacement and regional acceptance with #1189.

## Required reads

Read [ADR-151](../../decisions/151-released-language-check.md), [signed installation](../../decisions/117-signed-offline-bundle-installation.md), [TBND](../../decisions/118-tbnd.md), [managed sessions](../../decisions/125-managed-language-session.md), [preview admission](../../decisions/150-preview-publisher-review.md) and the [published records](https://github.com/wjhuang88/talos-plugins/blob/ef1a2b454adc4f75ae1180ba837c9941e0781192/docs/releases/language-0.3.0.md). Follow [I403](../../iterations/I403-released-language-check.md#verification) and the collaboration and testing procedures.
