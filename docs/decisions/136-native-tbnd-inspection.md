# ADR-136 Static inspection of native TBND archives

Status: Proposed for [PLUGIN-002-P](../backlog/active/PLUGIN-002-P-native-tbnd-inspection.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189). Effective only on the reviewed merge of [#1382](https://github.com/wjhuang88/talos/pull/1382).

## Scope

An author should be able to check a packaged helper, a one-shot CLI and a managed service with either Talos or its standalone Kit on a build machine. A Linux maintainer may need to check a Windows artifact. The inspection therefore takes the expected target explicitly. The [signed installer](117-signed-offline-bundle-installation.md) continues to derive the running target itself and reject native files. No new executable can be installed or started under this decision.

Extend [ADR-118](118-tbnd.md) only for static inspection. Retain its TBND v1 header, single Zstandard frame, framing checks, limits and byte order. A native file has one closed TOML manifest with `schema_version = 4`. A version of a Bundle containing native resources needs one self-contained archive per supported target. Schema 3 remains the sole portable distribution profile. Old readers and all language paths must reject schema 4. Embedding a program in an asset never declares a tool. The [target proposal](../proposals/PLUGIN-002-native-bundle-targets.md) retains future installation and rollback decisions.

## Manifest

Use the existing ID, version, protocol, SHA-256 and path rules in [ADR-116](116-portable-language-archives.md) as amended by [ADR-118](118-tbnd.md). Keep exact TOML types, reject duplicate or unknown fields and validate the schema before relying on any field. The complete field set is below. Brackets in the first column denote TOML tables or arrays of tables.

| Table | Fields and constraints |
|---|---|
| Top level | Required integer `schema_version = 4`, one `bundle`, one or more `components` and optional `assets`. |
| `[bundle]` | `id`, `version`, `host_protocol_min`, `host_protocol_max` as in schema 3 and required `target`. |
| `[[components]]` | Unique `id`, unique `capability`, `capability_version`, `carrier = "helper"`, positive u32 `abi`, `target`, `entry`, `size`, `digest` and optional `resources`. |
| `[[components.resources]]` | `id` unique within its component, `role`, `lifetime`, `target`, `entry`, `size`, `digest`. Allow only the pairs `cli` with `request` and `service` with `session`. |
| `[[assets]]` | Inert `entry` under `assets/`, `size` and `digest`. Include required notices in distributed packages. |

A capability is a UTF-8 string of up to 128 ASCII bytes consisting of one or more dot-separated IDs. Reserve the `language` namespace for existing language contracts. Apply the Bundle version grammar to `capability_version`. The service lifetime is a declaration for a future host-managed session. The CLI lifetime is a single authorized request. Keep the [carrier](072-capability-provider-bundle-boundary.md) separate from domain support, registration, permission, supervision and activation. Inspection grants none of these. Mixed WASM and native components, scripts and dynamically loaded plugin libraries require further review.

Require a single exact target across caller, Bundle, every component and every resource. Share the [existing eight triples](../../crates/talos-plugin/src/signed/target.rs) with selection. Exclude `portable`, aliases and inferred defaults. Each component entry is `plugins/<component>/helper`. Each resource entry is `plugins/<component>/bin/<resource>`. Append `.exe` on Windows only. Require nonempty executable bytes. Count components, resources and assets together. Check every size, digest and file/directory conflict before reporting success. Apply the existing 1 MiB manifest, 128 MiB file, 255 payload entries, 64 MiB per entry, 256 MiB expansion including the manifest and 8 MiB window ceilings. Sort all payload paths together in ascending ASCII order. Never follow a path from the archive on disk.

## How far a static check goes

Check 64-bit little-endian machine headers for the declared OS family and CPU on the helper and every executable resource. Limit this first profile to Linux ELF executables including position-independent builds, thin macOS Mach-O executables and Windows PE32+ executables. Reject malformed headers, wrong architectures and ordinary libraries or relocatable objects. Use the read-only Rust [object 0.39.1](https://docs.rs/object/0.39.1/object/read/index.html) API already present in Cargo.lock under Apache-2.0 or MIT. Minimize enabled features, check lengths and bound parsing. Never decompress binary sections, load or execute input. Keep dependency faults inside the archive error boundary. No new system library, external command, native binding or Talos-authored unsafe code.

Header checks detect a class of packaging mistakes. They cannot prove a particular C library, toolchain, OS version, platform signature, dependency availability, domain ABI or executable behavior. Compare declared triples including GNU versus musl exactly. Where the ELF interpreter explicitly identifies a supported libc family, reject disagreement. The plugin repository must supply build and native device evidence before publication. A size check on earlier Computer builds measured 1,215,232 bytes for Linux x86_64 GNU, 764,688 for musl and 375,296 for Windows x86_64 MSVC. Those examples fit the current limit. Measure new backends and complete packages separately.

## Commands and compatibility

Run `talos bundle inspect-native --target TRIPLE FILE.tbnd` or `talos-plugin-testkit inspect-native --target TRIPLE FILE.tbnd` on an explicit regular file. Keep the checks independent of user configuration, models, network, persistent stores and tools on PATH. Bound reads, reject symlink inputs and check the lowercase suffix. The shared Rust reader returns a report without payloads. For the same input print the same deterministic report, including static-only and untrusted status, target, Bundle identity, file SHA-256 and each component, resource and asset with size and digest. Include component capability, version and ABI, resource ownership, role and lifetime. On failure exit nonzero with bounded diagnostics and no partial success output.

Keep `validate`, `test` and `verify` scoped to their existing language inputs. Record the additive command last in the Kit release record's `commands` list and extend `bundle_schemas` with `"native_manifest": 4`. Preserve `directory`, `tbnd`, `manifest` and `language_abi`. Qualify the command on the exact binaries before upload. Reject partial records. The unreleased [Kit handoff](../backlog/active/PLUGIN-002-B-testkit-distribution.md) retains its owner. The plugin repository must review and pin the new contract, align its consumer and keep the release pin empty until an actual release. Retire the previous candidate record for new builds. Older consumers fail closed on the extra fields. Coordinate any reversal on both sides before publication.

The [plugin repository](https://github.com/wjhuang88/talos-plugins/blob/7a2bd277229ae7e69a054e6024a6811cd134199d/docs/migration.md) owns real packaging, target qualification, licensing and release. Keep the original producers and host checks. A subsequent signed installation decision must bind the complete archive to the authenticated index and handle storage collisions, withdrawal and rollback. A separate carrier decision must address execution and recovery.
