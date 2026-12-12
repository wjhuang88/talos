# PLUGIN-002-A Standalone WASM Bundle Test Kit

Status: Complete / Closed

Completion Commit: 42e179c5f86c9e72ecda09fcfda248db02c0d636

Source: [PLUGIN-002 / #1189](PLUGIN-002-official-bundle-delivery.md). The receiving [language workspace](https://github.com/wjhuang88/talos-plugins/pull/7) supplies the first real inputs. This child owns the stage 1 test harness for the current explicit schema 1 directory and language guest ABI. The parent retains archive and publisher decisions, production discovery and process carriers.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | Standalone directory and WASM language Test Kit |
| Claimed At | 2026-12-12 |
| Source Issue | #1189 |
| Governance Claim PR | #1278 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer selected the official Bundle delivery scope; exact-head checks and merge decision recorded in #1278 |
| Implementation PR | #1282 |
| Last Updated | 2026-12-12 |
| Handoff / Release Condition | Record independent build, dependency tree and positive and negative guest evidence; hand off archive support and binary publication to stage 2. |

## Deliverable and acceptance

Build a standalone Rust target named talos-plugin-testkit using the production manifest, integrity and WASM execution boundaries. Document the author commands in both repositories. Validate a development Bundle directory without executing its guest, then run a bounded, isolated language probe with no production user configuration, model, network or live agent. Provide noninteractive outcomes and component-specific diagnostics for bad manifests, digests, unsupported ABI and failed probes. Exercise both received language bundles and shared negative fixtures against host and Kit.

Run locked build, tests and dependency tree for this target. Record a clean-directory invocation using only the built executable and fixture bundles, including failure exit codes. Confirm no dependency on talos-agent, CLI, Desktop, TUI or model providers, and no reverse production dependency on the test tool. Review new public API or permission boundaries separately. Archive verification, released binaries, installation/discovery and real-device acceptance remain with their published stages.

## Local verification on 2026-12-12

Copied the standalone debug executable and both unpacked artifacts from talos-plugins CI run 48927767088 into an empty temporary directory. From that directory, `./kit verify rust` and `./kit verify python` each exited 0. Replacing the copied Rust provider with three invalid bytes made the same command exit 1 and identify the Rust artifact digest mismatch. The locked Test Kit integration suite passed all five cases, including unsupported ABI and mismatched manifest entry.

Plugin authors can build their guests and run both Test Kit commands from the [receiving repository README](https://github.com/wjhuang88/talos-plugins/blob/a45ff353ce4017ac65f93450f762df3a7a1d7540/README.md#check-the-packaged-language-guests). The author instructions landed in talos-plugins PR #12.

## Stage 1 handoff

[Implementation #1282](https://github.com/wjhuang88/talos/pull/1282) merged after independent review and [CI run 48932008164](https://github.com/wjhuang88/talos/actions/runs/48932008164). The locked binary dependency tree contains the production plugin, core, permission and text crates. No production crate depends on the Test Kit.

The host language verifier and Test Kit each exited 1 for the same empty WASM module with missing language exports. The [fixture bytes, digest and results](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7645511550) supplement the two positive receiving CI bundles above. [PLUGIN-002-B](PLUGIN-002-B-testkit-distribution.md) owns binary publication and pinned consumer CI. The parent retains archive, installation, same-session and real-device acceptance.
