# ADR-116 Portable language Bundle archives

Status: Accepted for the offline stage 2 reader and author tooling only upon independent review and merge of #1290 under [PLUGIN-002](../backlog/active/PLUGIN-002-official-bundle-delivery.md). Review of the format is separate from publisher trust, installation and discovery decisions.

## Context

The [receiving workspace](https://github.com/wjhuang88/talos-plugins/issues/4) already builds Rust and Python as two explicit schema 1 directories. They each contain a legacy activation file. A release needs one unambiguous manifest over both providers. The producer must be able to build the archive without a checkout of Talos. The host and the standalone Test Kit must agree on exactly which bytes passed validation.

## Portable profile

Use a single-disk ZIP with a root UTF-8 `manifest.toml`, regular files only, and either Stored or Deflate encoding. The manifest below describes the provider bytes from [plugin CI](https://github.com/wjhuang88/talos-plugins/actions/runs/48953063782). An official producer must also declare the applicable license and notice files as assets.

```toml
schema_version = 2

[bundle]
id = "talos-languages"
version = "0.1.0"
host_protocol_min = 1
host_protocol_max = 1

[[components]]
id = "talos-language-rust"
capability = "language.rust"
capability_version = "1.0.0"
carrier = "wasm"
abi = 2
target = "portable"
entry = "plugins/talos-language-rust/provider.wasm"
digest = "sha256:a41dd2d712ef3d256d6abbda9aa190bcc16947d3f8ef22ad7fa9a8dc3f705757"

[[components]]
id = "talos-language-python"
capability = "language.python"
capability_version = "1.0.0"
carrier = "wasm"
abi = 2
target = "portable"
entry = "plugins/talos-language-python/provider.wasm"
digest = "sha256:7b2714dd0828d39f692180f591fdcd74b98115ed4883e3c2d8c6d65d0ac5f94e"
```

Require these fields exactly. Optional `[[assets]]` records each contain `entry` under `assets/` and `digest` in the same format. Assets are inert bytes. The archive grants no authority to execute them. Reject unknown fields, duplicate keys, competing manifests and undeclared files. A release checksum for the entire ZIP belongs in the separate authenticated index described in the [delivery proposal](../proposals/PLUGIN-002-official-delivery-contract.md).

* Bundle versions use three unsigned decimal u64 fields without leading zeroes except zero itself. Host protocol 1 must fall inside the inclusive positive u32 range. Neither the host application version nor the Bundle version determines ABI support.
* Require one or more components. IDs and language names are 1 to 64 bytes of lowercase ASCII letters, digits, hyphens or underscores, starting with a letter or digit. Use canonical `LanguageId` names. A capability is `language.<name>` at version `1.0.0`, matching the existing host descriptor. Reject duplicate plugin IDs, capabilities or entry paths. Component order has no routing meaning.
* Require `wasm`, `portable`, a binary core WASM entry at `plugins/<id>/provider.wasm` and ABI 1 or 2. Each digest is `sha256:` followed by 64 lowercase hex digits over the uncompressed bytes. Check every entry before any probe. The author tool rejects unsupported components. Production per-component availability after whole-archive integrity checks remains a separate host responsibility.
* Use slash-separated relative paths of at most 240 bytes. Each segment starts with a lowercase ASCII letter or digit and uses only those characters, dots, hyphens and underscores. Reject trailing dots, Windows device names even with extensions, file/directory collisions, path aliases, links and special files. Refuse encryption, overlapping entries and inconsistent local and central headers. Use regular-file entries without directory records.
* Limit the ZIP to 128 MiB, expanded contents to 256 MiB, entries to 256 including the manifest, the manifest to 1 MiB and each other file to 64 MiB. Bound actual reads as well as declared sizes. Keep this initial profile small enough for in-memory inspection. Revisit limits with measured native package sizes before approving other profiles.

## Reader and execution boundary

Expose an additive archive reader from `talos-plugin` taking bounded bytes and returning immutable validated content or a typed error. The shared reader checks the closed schema, paths, limits, CRC, SHA-256, supported declarations and WASM structure without instantiation. Use the Rust [zip library](https://docs.rs/zip/9.9.0/zip/) with default codecs disabled and a Rust Deflate backend. Validate header consistency and bound directory processing before constructing an unbounded index. Do not invoke an external unzip utility. Contain dependency panics at the boundary.

The standalone Kit accepts an explicit ZIP file in addition to its existing directory input. `validate` runs only static checks. `test` and `verify` then use the existing isolated, bounded language runtime for every component, compare the actual ABI to the declaration and report component-specific results. The dynamic check must use the validated bytes without reopening a path. A nonzero result identifies a failed check. Validation does not establish publisher identity.

## Compatibility and rollback

[ADR-072](072-capability-provider-bundle-boundary.md) and [ADR-073](073-bundle-manifest-migration-contract.md) continue to govern explicit loading and migration. Preserve legacy manifests, schema 1 directories, public entry points, installed files and user configuration. There is no conversion on read. If archive support is withdrawn, existing directory workflows continue unchanged.

This decision covers offline contract validation only. Native targets, trust anchors, key rotation, online metadata, installation, activation, permission grants and discovery have separate decisions and acceptance. A tool that only handles directories cannot qualify this ZIP. Each subsequent release must report its actual formats and pass qualification with the advertised inputs.
