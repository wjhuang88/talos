# PLUGIN-002-B Standalone Test Kit binary distribution

Status: Proposed activation on claim merge. Implementation depends on [stage 1](PLUGIN-002-A-wasm-testkit.md) reaching main.

Source: [PLUGIN-002 / #1189](PLUGIN-002-official-bundle-delivery.md).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | Standalone Test Kit binary build, release and consumer handoff |
| Claimed At | 2026-12-12 |
| Source Issue | #1189 |
| Governance Claim PR | #1284 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer selected the official Bundle delivery scope in #1189; record exact-head governance checks and the merge decision in the claim PR |
| Implementation PR | Not started |
| Last Updated | 2026-12-12 |
| Handoff / Release Condition | Hand off immutable binary URLs, supported targets, host contract range and digests to the receiving repository. |

## Deliverable and acceptance

Talos owns a standalone locked build and release of the Test Kit for the supported host targets. Build the binary independently from the Talos application, test the packaged executable on each advertised platform and publish the exact tested bytes. Record version, supported contract and commands, OS, architecture, ABI, tag, source revision, byte length and SHA-256. Follow the host release preflight and immutable tag rules. A failed or missing required artifact blocks publication.

In a clean directory without a Talos checkout, use the downloaded executable to verify a valid language Bundle and reject a modified provider with an actionable nonzero result. Document the download and verification commands. The plugin repository owns pinning that released executable and digest in its author workflow and CI. Link a successful consuming run and binary digest before closing the handoff.

Schema 2 archive validation, signed Bundle publication, selection of an official storage provider and production trust decisions remain with the parent delivery stages. This slice publishes the tool with its actual supported contract and records that limit in the release metadata.
