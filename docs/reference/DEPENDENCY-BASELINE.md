# Accepted Dependency Baseline

Cargo manifests define build requirements and Cargo.lock defines exact resolution. The
[generated JSON snapshot](dependency-baseline.json) is the sole machine-owned accepted version
representation. The table below is derived from that snapshot, not independently maintained.
See [Dependency Upgrade](../sop/DEPENDENCY-UPGRADE.md) for refresh and advancement rules.

## Accepted Snapshot Evidence

The accepted source is [bae81dce](https://github.com/wjhuang88/talos/commit/bae81dcebc1340e681b4d7bb8f0fbb5c1875bb70) from [I390](../iterations/I390-rmcp-upgrade.md#acceptance-on-2026-12-18), recorded at `2026-12-17T16:06:53Z`. [#1397](https://github.com/wjhuang88/talos/pull/1397) passed [independent security and API review](https://github.com/wjhuang88/talos/pull/1397#issuecomment-7804622458), [native CI](https://github.com/wjhuang88/talos/actions/runs/50043318420) and [five Kit jobs](https://github.com/wjhuang88/talos/actions/runs/50043317841). The separate [maintainer decision](https://github.com/wjhuang88/talos/pull/1397#issuecomment-7811961087) covered `a205cd56`. The locked workspace preflight and all-feature tests passed.

The earlier [I309 snapshot](https://github.com/wjhuang88/talos/commit/8b8c43e684bfd7c6bf326ea9cffd192b2cc480db) had 83 rows. Before I390 there were 36 new rows, 15 changes in direct consumers, two changes in resolution and two removed rows. [#1295](https://github.com/wjhuang88/talos/pull/1295) updated thiserror for both requirements. [#901](https://github.com/wjhuang88/talos/pull/901) removed rust-websearch. [#917](https://github.com/wjhuang88/talos/pull/917) replaced the old rusqlite requirement and [#966](https://github.com/wjhuang88/talos/pull/966) added its test dependency. I390 changed only the three rmcp rows in the 117-row inventory.

## Generated Direct Dependency Inventory

<!-- dependency-baseline:begin -->
| Name | Manifest | Accepted resolutions | Direct consumers | Kind | Target |
|---|---|---|---|---|---|
| proptest | ^1.10.0 |  | talos-plugin, talos-provider | dev | all |
| gpui_platform | * |  | talos-desktop | normal | all |
| gpui | * |  | talos-desktop | normal | all |
| anyhow | ^1.0.104 | 1.0.104 | talos-cli, talos-mcp, talos-rpc | normal | all |
| anyhow | ^1 | 1.0.104 | talos-plugin-testkit | normal | all |
| arboard | =3.6.1 | 3.6.1 | talos-cli | normal | all |
| arborium | ^2.18.2 | 2.18.2 | talos-text | normal | all |
| async-trait | ^0.1.92 | 0.1.92 | talos-agent, talos-cli, talos-core, talos-desktop, talos-evolution, talos-mcp, talos-plugin, talos-provider, talos-runtime, talos-sandbox, talos-session, talos-tools | normal | all |
| async-trait | ^0.1 | 0.1.92 | talos-rpc | normal | all |
| aws-credential-types | ^1.3.1 | 1.3.1 | talos-provider | normal | all |
| aws-sigv4 | ^1.6.6 | 1.6.6 | talos-provider | normal | all |
| aws-smithy-eventstream | ^0.61.6 | 0.61.6 | talos-provider | normal | all |
| aws-smithy-types | ^1.9.4 | 1.9.4 | talos-provider | normal | all |
| axum | ^0.8 | 0.8.9 | talos-dashboard | normal | all |
| base64 | ^0.23.1 | 0.23.1 | talos-provider | normal | all |
| brotli | ^8.0.4 | 8.0.4 | talos-tools | normal | all |
| bytes | ^1 | 1.12.1 | talos-provider | normal | all |
| cap-fs-ext | ^4.0.3 | 4.0.3 | talos-agent, talos-desktop, talos-runtime, talos-tools | normal | all |
| cap-std | ^4.0.3 | 4.0.3 | talos-agent, talos-conversation, talos-desktop, talos-runtime, talos-tools | normal | all |
| chrono | ^0.4 | 0.4.45 | talos-evolution, talos-exploration, talos-memory, talos-session | normal | all |
| clap | ^4.6.6 | 4.6.6 | talos-cli | normal | all |
| crossterm | ^0.29 | 0.29.0 | talos-cli, talos-tui | normal | all |
| dirs | ^7 | 7.0.0 | talos-cli, talos-desktop, talos-evolution | normal | all |
| ed25519-dalek | =3.0.0 | 3.0.0 | talos-cli | dev | all |
| ed25519-dalek | =3.0.0 | 3.0.0 | talos-plugin | normal | all |
| flate2 | ^1.1.9 | 1.1.9 | talos-tools | normal | all |
| futures-core | ^0.3.34 | 0.3.34 | talos-dashboard | normal | all |
| futures-util | ^0.3.34 | 0.3.34 | talos-agent, talos-mcp, talos-plugin, talos-provider | normal | all |
| futures | ^0.3.34 | 0.3.34 | talos-cli, talos-conversation, talos-rpc, talos-tui | normal | all |
| getrandom | ^0.4 | 0.4.3 | talos-cli, talos-plugin | dev | all |
| gix-attributes | =0.37.1 | 0.37.1 | talos-tools | dev | all |
| gix | ^0.90.0 | 0.90.0 | talos-tools, talos-tui | normal | all |
| glob | ^0.3.4 | 0.3.4 | talos-permission, talos-tools | normal | all |
| google-cloud-auth | =1.18.0 | 1.18.0 | talos-provider | normal | all |
| grep-matcher | ^0.1.9 | 0.1.9 | talos-tools | normal | all |
| grep-regex | ^0.1 | 0.1.14 | talos-tools | normal | all |
| grep-searcher | ^0.1.17 | 0.1.17 | talos-tools | normal | all |
| hex | ^0.4.3 | 0.4.3 | talos-cli | dev | all |
| hex | ^0.4.3 | 0.4.3 | talos-plugin | normal | all |
| hex | ^0.4 | 0.4.3 | talos-exploration, talos-memory, talos-session | normal | all |
| ignore | ^0.4.33 | 0.4.33 | talos-tools, talos-tui | normal | all |
| image | ^0.25 | 0.25.10 | talos-provider | dev | all |
| image | ^0.25 | 0.25.10 | talos-cli, talos-tools | normal | all |
| jiff | ^0.2.38 | 0.2.46 | talos-plugin | normal | all |
| jsonschema | ^0.58.6 | 0.58.6 | talos-tools | dev | all |
| jsonschema | ^0.58.6 | 0.58.6 | talos-plugin | normal | all |
| libc | ^0.2 | 0.2.186 | talos-sandbox, talos-session, talos-tools | normal | cfg(unix) |
| mermaid-text | ^0.57 | 0.57.0 | talos-tui | normal | all |
| mockito | ^1 | 1.7.2 | talos-provider | dev | all |
| notify | ^8.2.0 | 8.2.0 | talos-tui | normal | all |
| object | ^0.39.1 | 0.39.1 | talos-plugin | normal | all |
| pulldown-cmark | ^0.13.4 | 0.13.4 | talos-skill | normal | all |
| ratatui | ^0.30 | 0.30.2 | talos-tui | normal | all |
| rcgen | ^0.14.10 | 0.14.10 | talos-cli | dev | all |
| rcgen | ^0.14.5 | 0.14.10 | talos-tools | dev | all |
| regex | ^1.13.1 | 1.13.1 | talos-tools | normal | all |
| reqwest | ^0.13.4 | 0.13.4 | talos-cli, talos-mcp, talos-provider, talos-tools | normal | all |
| rmcp | =3.15.0 | 3.15.0 | talos-tools | normal | all |
| rmcp | ^3.15.0 | 3.15.0 | talos-cli | dev | all |
| rmcp | ^3.15.0 | 3.15.0 | talos-cli, talos-mcp | normal | all |
| rusqlite | ^0.43.0 | 0.43.0 | talos-session | dev | all |
| rusqlite | ^0.43.0 | 0.43.0 | talos-evolution, talos-exploration, talos-memory, talos-models, talos-session | normal | all |
| rustix | ^1.1.4 | 1.1.4 | talos-tools | normal | cfg(unix) |
| rustls | ^0.23.41 | 0.23.41 | talos-tools | normal | all |
| ruzstd | =0.9.1 | 0.9.1 | talos-plugin | normal | all |
| same-file | =1.0.6 | 1.0.6 | talos-tools | normal | cfg(windows) |
| schemars | ^1.2.2 | 1.2.2 | talos-agent, talos-config, talos-core, talos-dashboard, talos-memory, talos-permission, talos-plugin, talos-session, talos-tools | normal | all |
| scraper | ^0.27 | 0.27.0 | talos-tools | normal | all |
| serde_json | ^1.0.151 | 1.0.151 | talos-config | build | all |
| serde_json | ^1.0.151 | 1.0.151 | talos-agent, talos-cli, talos-config, talos-conversation, talos-core, talos-dashboard, talos-desktop, talos-evolution, talos-exploration, talos-mcp, talos-memory, talos-models, talos-permission, talos-plugin, talos-provider, talos-rpc, talos-runtime, talos-session, talos-tools, talos-tui | normal | all |
| serde_json | ^1 | 1.0.151 | talos-agent, talos-plugin, talos-text | dev | all |
| serde_json | ^1 | 1.0.151 | talos-text | normal | all |
| serde | ^1 | 1.0.229 | talos-config | build | all |
| serde | ^1 | 1.0.229 | talos-agent, talos-cli, talos-config, talos-conversation, talos-core, talos-dashboard, talos-evolution, talos-exploration, talos-mcp, talos-memory, talos-models, talos-permission, talos-plugin, talos-provider, talos-rpc, talos-session, talos-skill, talos-text, talos-tools | normal | all |
| sha2 | ^0.10 | 0.10.9 | talos-plugin, talos-plugin-testkit | normal | all |
| sha2 | ^0.11 | 0.11.0 | talos-agent, talos-cli, talos-desktop, talos-exploration, talos-memory, talos-permission, talos-provider, talos-runtime, talos-session, talos-tools | normal | all |
| similar | ^3.2.0 | 3.2.0 | talos-tools | normal | all |
| socket2 | ^0.6.4 | 0.6.4 | talos-tools | dev | all |
| sse-stream | ^0.2.6 | 0.2.6 | talos-mcp | normal | all |
| tempfile | ^3 | 3.27.0 | talos-agent, talos-conversation, talos-evolution, talos-exploration, talos-mcp, talos-memory, talos-models, talos-permission, talos-plugin, talos-plugin-testkit, talos-provider, talos-runtime, talos-sandbox, talos-session, talos-skill, talos-tools, talos-tui | dev | all |
| tempfile | ^3 | 3.27.0 | talos-sandbox | normal | cfg(target_os = "macos") |
| tempfile | ^3 | 3.27.0 | talos-cli | normal | all |
| thiserror | ^2.0.20 | 2.0.21 | talos-config, talos-exploration, talos-mcp, talos-memory, talos-models, talos-permission, talos-provider, talos-runtime, talos-sandbox, talos-session, talos-skill, talos-tools | normal | all |
| thiserror | ^2 | 2.0.21 | talos-agent, talos-core, talos-dashboard, talos-evolution, talos-plugin, talos-rpc | normal | all |
| tokio-rustls | ^0.26.4 | 0.26.4 | talos-cli, talos-tools | dev | all |
| tokio-stream | ^0.1.19 | 0.1.19 | talos-conversation | normal | all |
| tokio-util | ^0.7.19 | 0.7.19 | talos-desktop | dev | all |
| tokio-util | ^0.7.19 | 0.7.19 | talos-agent, talos-cli, talos-provider, talos-runtime, talos-tools | normal | all |
| tokio-util | ^0.7 | 0.7.19 | talos-rpc | normal | all |
| tokio | ^1.53.1 | 1.53.1 | talos-agent, talos-core, talos-dashboard, talos-desktop, talos-evolution, talos-runtime, talos-sandbox, talos-session, talos-tools, talos-tui | dev | all |
| tokio | ^1.53.1 | 1.53.1 | talos-agent, talos-cli, talos-conversation, talos-core, talos-dashboard, talos-desktop, talos-mcp, talos-rpc, talos-runtime, talos-sandbox, talos-tools, talos-tui | normal | all |
| tokio | ^1 | 1.53.1 | talos-plugin, talos-provider | dev | all |
| tokio | ^1 | 1.53.1 | talos-plugin, talos-provider | normal | all |
| toml | ^1.1.5 | 1.1.5+spec-1.1.0 | talos-config, talos-tools | build | all |
| toml | ^1.1.5 | 1.1.5+spec-1.1.0 | talos-cli, talos-config, talos-plugin | normal | all |
| tower | ^0.5 | 0.5.3 | talos-dashboard | dev | all |
| tracing-subscriber | ^0.3 | 0.3.23 | talos-plugin | dev | all |
| tracing-subscriber | ^0.3 | 0.3.23 | talos-cli | normal | all |
| tracing | ^0.1 | 0.1.44 | talos-agent, talos-cli, talos-config, talos-evolution, talos-exploration, talos-mcp, talos-memory, talos-models, talos-plugin, talos-provider, talos-rpc, talos-runtime | normal | all |
| tuffet | =0.1.0 | 0.1.0 | talos-plugin | normal | all |
| tui-markdown | ^0.3.9 | 0.3.9 | talos-tui | normal | all |
| unicode-segmentation | ^1.13.3 | 1.13.3 | talos-desktop, talos-tui | normal | all |
| unicode-width | ^0.2 | 0.2.2 | talos-tui | normal | all |
| url | ^2.5.8 | 2.5.8 | talos-config | build | all |
| url | ^2.5.8 | 2.5.8 | talos-config | normal | all |
| url | ^2 | 2.5.8 | talos-permission | normal | all |
| uuid | ^1.26.0 | 1.26.0 | talos-agent, talos-cli, talos-conversation, talos-core, talos-dashboard, talos-desktop, talos-evolution, talos-exploration, talos-memory, talos-permission, talos-provider, talos-runtime, talos-session, talos-tools | normal | all |
| walkdir | ^2 | 2.5.0 | talos-skill, talos-tools | normal | all |
| wasmparser | ^0.258.0 | 0.258.0 | talos-plugin | normal | all |
| wasmtime | ^48.0.1 | 48.0.1 | talos-plugin, talos-text | normal | all |
| wat | ^1 | 1.258.0 | talos-cli, talos-plugin, talos-plugin-testkit | dev | all |
| webpki-roots | ^1.0.9 | 1.0.12 | talos-tools | normal | all |
| windows-sys | ^0.61.2 | 0.61.2 | talos-tools | dev | cfg(windows) |
| windows-sys | ^0.61.2 | 0.61.2 | talos-session, talos-tools | normal | cfg(windows) |
| yaml_serde | ^0.10.7 | 0.10.7 | talos-skill | normal | all |
| zstd | ^0.14 | 0.14.0 | talos-config | build | all |
| zstd | ^0.14 | 0.14.0 | talos-config, talos-session | normal | all |
<!-- dependency-baseline:end -->

## Human-Maintained Risk And Exception Notes

Registry freshness is separate from acceptance. Security and deprecation coverage are unknown
unless separately investigated; a current version is not an advisory clearance. Native/parser,
persistence, permission, runtime and rendering dependencies require their domain-specific gates.
The offline snapshot does not grant exceptions for prereleases. Review them in their own upgrade scope.

[ADR-117](../decisions/117-signed-offline-bundle-installation.md) records the temporary I366 exception for the RustCrypto backend of tuffet 0.1.0. Its exact rsa 0.10.0-rc.19 dependency precedes the RustSec fix. Admit Ed25519 only. Recheck the upstream pin before official publication and on dependency updates.

An audit is read-only and cannot advance this baseline. After a governed upgrade merges and its
validation is accepted, regenerate the JSON snapshot and derive this table together, retaining
human-maintained notes. The snapshot's evidence must identify that already-merged implementation.
