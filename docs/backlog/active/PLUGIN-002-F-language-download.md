# PLUGIN-002-F On-demand language package download

Status: In Progress upon #1300 merge for [I368](../../iterations/I368-language-download.md) under [PLUGIN-002 / #1189](PLUGIN-002-official-bundle-delivery.md). The assignment, activation and decision require a reviewed merge to main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | PLUGIN-002-F operator-requested HTTPS retrieval and consented inactive installation of one Rust or Python TBND |
| Claimed At | 2026-12-13 |
| Source Issue | #1189 |
| Governance Claim PR | #1300 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested separate language packages on demand. Require independent security and API review, exact-head CI and a separate maintainer decision. No release or automatic activation. |
| Implementation PR | Not started |
| Last Updated | 2026-12-13 |
| Handoff / Release Condition | Record the single-language wire, user approval and install evidence. Leave official bootstrap, discovery and same-session composition with the named owners. |

## Outcome and dependencies

An operator can request Rust alone or Python alone over HTTPS before configuring a model. The host verifies the offer against an independently authenticated test root and shows the requested language, package, exact version, origin, target, size and digest. Only an approved operation retrieves the payload and installs the verified inactive selection. The first release path is a candidate exercised against isolated HTTPS fixtures. Use of the command with a supplied fingerprint conveys no official endorsement.

## Required reads

Read [ADR-072](../../decisions/072-capability-provider-bundle-boundary.md), [ADR-076](../../decisions/076-language-provider-default-distribution-policy.md), [ADR-077](../../decisions/077-consented-on-demand-bundle-resolution.md), [ADR-117](../../decisions/117-signed-offline-bundle-installation.md), [ADR-118](../../decisions/118-tbnd.md), [ADR-119](../../decisions/119-language-download.md), the [delivery mapping](../../proposals/PLUGIN-002-official-delivery-contract.md#language-demand-and-first-run) and [offline guide](../../reference/OFFLINE-BUNDLES.md). Preserve the offline path and its per-ID trust, withdrawal and rollback history. The [experiment](PLUGIN-002-official-bundle-delivery.md#split-package-feasibility) establishes feasibility. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) owns deterministic producer output and CI. Use independent fixtures until the new producer is available. Record the actual producer and host revisions and downloaded bytes before cross-repository acceptance.

## Behavior and acceptance

- Given a clean private store, requesting a supported language shows verified metadata for that ID only. A decline, invalid pin or changed offer must cause zero payload requests and no store change. A local path or different language approval cannot authorize an online request.
- Given exact approval, an operator receives a verified, inactive TBND containing the one requested guest. Prove this on loopback HTTPS with normal certificate checks using a fixture-only CA. Test both languages in both installation orders. Inspect actual requests and byte counts. Reject wrong IDs, capabilities, carrier, ABI, component count, file names, lengths and digests even with test signatures.
- Given the same locally eligible target, avoid downloading its file again. During concurrent requests, interruption or a failed update, preserve immutable bytes, the prior selection and all verified trust progress. Confirm independent rollback without modifying the other language.
- Given an ordinary startup, script, SDK, Desktop, missing optional plugin or offline operation, this change sends no network traffic. Test cancellation, limits, failure diagnostics and the existing offline commands. Require independent API and security review.

## Documentation and remaining work

Update both READMEs, installation documentation, architecture reference, the operator guide, owner and iteration records. Keep the transport in the application and the trust and validation rules in `talos-plugin`. Keep HTTP out of the Test Kit. Follow [I368](../../iterations/I368-language-download.md) for checks and recovery.

No implicit installation, execution, production root, real service provisioning, automatic update, public release or removal of the incumbent producer. Return local discovery, first-use UI, first-run installation of approved non-language plugins and distribution policy to [the parent](PLUGIN-002-official-bundle-delivery.md#official-installation-and-language-demand). [LANG-004](LANG-004-language-provider-composition-migration-closure.md) still owns multi-provider routing and fallback.
