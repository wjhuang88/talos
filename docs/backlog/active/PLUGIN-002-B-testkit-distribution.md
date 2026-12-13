# PLUGIN-002-B Standalone Test Kit binary distribution

Status: Review. [Stage 1](PLUGIN-002-A-wasm-testkit.md) reached main in #1282. Claim #1284 covers the release workflow in #1285 and the remaining binary handoff.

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
| Implementation PR | #1285 |
| Last Updated | 2026-12-12 |
| Handoff / Release Condition | Hand off immutable binary URLs, supported targets, host contract range and digests to the receiving repository. |

## Deliverable and acceptance

Talos owns a standalone locked build and release of the Test Kit for the supported host targets. Build the binary independently from the Talos application, test the packaged executable on each advertised platform and publish the exact tested bytes. Record version, supported contract and commands, OS, architecture, ABI, tag, source revision, byte length and SHA-256. Follow the host release preflight and immutable tag rules. A failed or missing required artifact blocks publication.

In a clean directory without a Talos checkout, use the downloaded executable to verify a valid language Bundle and reject a modified provider with an actionable nonzero result. Document the download and verification commands. The plugin repository owns pinning that released executable and digest in its author workflow and CI. Link a successful consuming run and binary digest before closing the handoff.

Schema 2 archive validation, signed Bundle publication, selection of an official storage provider and production trust decisions remain with the parent delivery stages. This slice publishes the tool with its actual supported contract and records that limit in the release metadata.

[I367](../../iterations/I367-tbnd.md) supersedes the pre-release ZIP input. For a new handoff require the [TBND qualification record](../../../crates/talos-plugin-testkit/README.md) on each platform. Preserve the earlier run below as historical directory-mode evidence. Publication remains deferred by the maintainer.

## Candidate verification and handoff

[Candidate run 48940300434](https://github.com/wjhuang88/talos/actions/runs/48940300434) built the five platform binaries at `914a08399b56d4ddbc58d5214797138b189dc8be`. Each runner checked the version, exercised ABI 1 and 2 and rejected a modified guest. The release verifier accepted the five downloaded executables and their qualification records together. The Linux x86_64 musl executable had SHA-256 `b845ee19e83d847fbdeada59297e6caba7d816f89908b4de60020693a812ab0d`. It verified the standalone example and the Rust and Python packages from [plugin CI](https://github.com/wjhuang88/talos-plugins/actions/runs/48953063782).

The candidate reports 0.11.7. The existing v0.11.7 release predates the Kit. Preserve the distribution workflow commit `afc34a40f7a0827646d05b1adf00091a618f6404` in the merge history so release recovery can distinguish older tags. Qualify the final candidate again and follow the [release workflow](../../sop/RELEASE-WORKFLOW.md) on a new immutable tag. Record the released binary URLs and hashes here, then have [the receiving owner](https://github.com/wjhuang88/talos-plugins/issues/4) pin the published executable in CI and link that run before closing this handoff.
