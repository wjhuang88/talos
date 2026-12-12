# PLUGIN-002-A Standalone WASM Bundle Test Kit

Status: In Progress upon #1278 merge

Source: [PLUGIN-002 / #1189](PLUGIN-002-official-bundle-delivery.md). The receiving [language workspace](https://github.com/wjhuang88/talos-plugins/pull/7) supplies the first real inputs. This child owns the stage 1 test harness for the current explicit schema 1 directory and language guest ABI. The parent retains archive and publisher decisions, production discovery and process carriers.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | Standalone directory and WASM language Test Kit |
| Claimed At | 2026-12-12 |
| Source Issue | #1189 |
| Governance Claim PR | #1278 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer selected the official Bundle delivery scope; exact-head checks and merge decision recorded in #1278 |
| Implementation PR | Not started |
| Last Updated | 2026-12-12 |
| Handoff / Release Condition | Record independent build, dependency tree and positive and negative guest evidence; hand off archive support and binary publication to stage 2. |

## Deliverable and acceptance

Build a standalone Rust target named talos-plugin-testkit using the production manifest, integrity and WASM execution boundaries. Document the author commands in both repositories. Validate a development Bundle directory without executing its guest, then run a bounded, isolated language probe with no production user configuration, model, network or live agent. Provide noninteractive outcomes and component-specific diagnostics for bad manifests, digests, unsupported ABI and failed probes. Exercise both received language bundles and shared negative fixtures against host and Kit.

Run locked build, tests and dependency tree for this target. Record a clean-directory invocation using only the built executable and fixture bundles, including failure exit codes. Confirm no dependency on talos-agent, CLI, Desktop, TUI or model providers, and no reverse production dependency on the test tool. Review new public API or permission boundaries separately. Archive verification, released binaries, installation/discovery and real-device acceptance remain with their published stages.
