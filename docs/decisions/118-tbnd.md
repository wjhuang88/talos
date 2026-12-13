# ADR-118 One Talos Bundle file format

Status: Accepted upon independent review and merge of #1297 under [PLUGIN-002-E](../backlog/active/PLUGIN-002-E-tbnd.md) for [#1189](https://github.com/wjhuang88/talos/issues/1189). Requires independent security and API review and the governance merge. The maintainer chose the `.tbnd` name and direct replacement of the unpublished ZIP candidate.

## Decision

Use `.tbnd` for every distributed Bundle. A versioned prefix, one readable manifest and one bounded [Zstandard frame](https://www.rfc-editor.org/rfc/rfc8878.html) describe the whole file. There is no second archive directory or embedded ZIP. A reader can show untrusted metadata without decompressing. Only full validation establishes internal consistency. Only [ADR-117](117-signed-offline-bundle-installation.md) with an independently trusted root establishes publisher authority. Installation leaves components inactive.

This replaces the ZIP container and manifest schema 2 of [ADR-116](116-portable-language-archives.md) and revises the target and storage names of ADR-117. Retain their other integrity, identity, approval, trust, recovery and execution rules. Schema 1 development directories and explicit loading remain separate from file distribution. A file with an old suffix, a renamed ZIP, a naked compressed stream, or an unsupported version cannot be installed as a Bundle. No automatic conversion or alternate decoder.

## TBND v1 wire layout

All integers are unsigned little-endian. Offsets count from zero. The first 16 bytes have this exact layout.

| Offset | Bytes | Value |
|---:|---:|---|
| 0 | 4 | ASCII `TBND` |
| 4 | 4 | Envelope version 1 |
| 8 | 4 | UTF-8 TOML manifest length M, 1 through 1 MiB |
| 12 | 4 | Compressed payload length P, positive |
| 16 | M | One closed schema 3 manifest |
| 16 + M | P | One standard Zstandard frame |

Check lengths with checked arithmetic before slicing. Require exactly 16 + M + P bytes and at most 128 MiB in total. v1 has a single encoding. Reject unknown versions, nonstandard magic, reserved or unused descriptor bits, dictionary IDs, checksum flags, skippable frames, multiple frames, truncation and trailing bytes. Require a declared frame content size equal to the sum of the manifest lengths, at most 256 MiB expanded including the manifest. Limit the decoder window to 8 MiB before allocation. Enforce actual output limits and exact frame consumption through end of input. Bound per-frame work, contain dependency panics and apply the host cancellation and timeout policy. The signed file SHA-256 and per-entry SHA-256 supply integrity.

Keep the ADR-116 manifest fields, including explicit protocol range, platform, ABI, carrier and relative entry. Set `schema_version = 3`. Add one required integer `size` for the uncompressed byte count of each component and asset. Each is at most 64 MiB. Require one or more components and at most 255 files total. Reject duplicate keys, paths, plugin IDs, conflicting capabilities, manifest aliases, path traversal, device names, file/directory conflicts, unsupported declarations, unknown fields and overflows. Only regular file bytes can be represented. No implicit permissions, links, file modes, optional headers or additional manifests.

Combine components and assets and sort by ascending ASCII entry path. Concatenate the exact file bytes in that order and compress once. A public packager must use a stable order and deterministic settings. Changing declaration order alone leaves byte assignment and provider selection unchanged. Read exactly each declared size and check its digest. Reject missing or extra data before probing any component. Validate all WASM structures. Only explicit Kit tests and authorized runtime operations may instantiate guests. A new native profile will require its own reviewed declaration and platform rules. No native execution is added here.

## Signed identity and migration

The TUF target name is `<id>-<version>-<target>.tbnd` and the consistent snapshot filename is `<sha256>.<name>`. Use target custom schema 2 with the existing bundle ID, version and target fields. Identify exactly one artifact per supported target. Bind the entire file including header and manifest by length and SHA-256. Validate the target name, custom fields, signature threshold, release identity and inner metadata before acceptance. Sign no separate preview. The host verifies the installed `bundle.tbnd` before use. Preserve immutability, state checks, approval binding, expiry, withdrawal and explicit rollback. Repository mirrors must serve identical signed bytes.

No published Kit or official release uses the superseded candidate. Preserve the Rust public signatures. The change in accepted inputs requires new author and operator instructions. Regenerate from source, use a new candidate version, generate and authenticate fresh disposable test metadata, use a separate fresh rehearsal store and rerun independent qualification. Keep any old private state intact. Never delete it, rewrite old versions, reset trust in place, reinterpret approval or retry with an old decoder. A previous checkout and its isolated fixture remain available for investigating historical results. Roll back only to an eligible TBND selection within the current store. Preserve unrelated development directories. Stop distribution on a failed qualification.

The Kit reports directory schema 1, TBND envelope 1 and manifest schema 3. Reject superseded qualification records. Both repositories update author and operator guides, CI inputs, filenames, artifact checks, notices and examples together. Keep release publication, production keys, discovery, activation and removal of the incubated host producer separate.

## Evidence and dependencies

An isolated Linux experiment used the four uncompressed files from [plugin main CI](https://github.com/wjhuang88/talos-plugins/actions/runs/48989450093) in their original ZIP order, before the wire layout was selected. The original ZIP measured 1,143,975 bytes. Its two modules and two notice files totalled 5,077,145 bytes. A Python 3.14.10 comparison found 959,214 bytes for ZIP with Zstandard 9, 647,095 for tar with Zstandard 9 and 484,388 for tar with XZ 6. XZ read more slowly in this in-memory check. These are single-input observations. They do not establish native package performance.

A Rust 1.99.0 locked release probe on the concatenated input (`3330661d60a74023012f80c62d2ed2ace7081246d7f0b0e66ebfac6ca0927eac`) reproduced a 645,793-byte Zstandard frame twice at level 9, before adding metadata. [ruzstd 0.9.1](https://docs.rs/ruzstd/0.9.1/ruzstd/decoding/struct.StreamingDecoder.html) decoded it with an 8 MiB window limit. The reference Zstandard 1.6.0 tool also verified it. Use the MIT-licensed Rust decoder in the host, including the Kit. The producer can use [zstd-pure-rs 0.2.0](https://docs.rs/zstd-pure-rs/0.2.0/zstd_pure_rs/) under BSD-3-Clause for compression of its own build outputs. Its internal unsafe implementation warrants isolation in the build tool, a fixed version, independent decoding and a review at each upgrade. No Talos-authored unsafe code, native codec binding or runtime utility dependency. [ADR-036](036-zstd-compression-dependency.md) remains scoped to session archives.

The fast encoder in ruzstd produced 1,706,559 bytes in this probe. The chosen producer compressed at level 9 in about 36 ms and level 19 in about 938 ms. Select level 9 as the producer default. Decoders enforce the format and bounds independently of compression effort. Verify the actual sorted release bytes, reproducibility and platform results during implementation.

After sorting by entry path, the four inputs had SHA-256 `9153ae67a0188ab06488525a1d0d74f993c93f0d418a5cd10d5d0beb38cbb469`. A second repeatable probe produced a 645,976-byte frame (`e8fe49ded3a7120168abcfae1db58e5459ea3ea69b8ec01ce93df8b2a80f0d85`). Neither digest identifies a TBND file. Record the complete header, manifest and payload together when qualifying actual artifacts.
