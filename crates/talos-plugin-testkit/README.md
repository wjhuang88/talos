# Talos Plugin Test Kit

Build the standalone executable with `cargo build --locked -p talos-plugin-testkit`. Run it from any directory with a schema 1 language Bundle directory or a portable `.tbnd` file. Each successful check prints the Bundle identity, version and digest. Diagnostics go to stderr and failures return a nonzero exit status.

```sh
talos-plugin-testkit validate path/to/bundle
talos-plugin-testkit test path/to/bundle
talos-plugin-testkit verify path/to/bundle
talos-plugin-testkit validate path/to/talos-languages-portable.tbnd
talos-plugin-testkit verify path/to/talos-languages-portable.tbnd
```

`validate` runs without executing the guest. For a directory, keep its files stable during the check. The root manifest must reference the same provider as the Bundle artifact and supply a matching SHA-256. The reported digest covers the provider.

For a file, follow [ADR-118](../../docs/decisions/118-tbnd.md) and the [independent producer instructions](https://github.com/wjhuang88/talos-plugins/blob/3ea1bc614da455b9dce06159c68f9f0a60c232d5/README.md#build-the-language-guests). Use a 16-byte TBND v1 header, one readable UTF-8 TOML manifest with `schema_version = 3`, and a single Zstandard frame. Each component and asset declares its exact uncompressed `size` and SHA-256. Concatenate the payloads in ascending ASCII entry path order. Rebuild previous ZIP candidates from source. Only the lowercase `.tbnd` suffix is accepted for files.

The reader checks every entry, canonical paths, host protocol 1, language capability version 1.0.0 and binary WASM structure before returning any component. The first digest covers the complete file. Each following line identifies a component, language, declared ABI and module digest. No files are extracted. Allow at most 128 MiB per encoded file, 1 MiB for the manifest, 256 MiB expanded including the manifest, 255 entries and 64 MiB per entry. A frame must declare its content size, use at most an 8 MiB window and contain at most 65,536 blocks. Omit dictionaries and frame checksums. Static validation uses a 30-second cooperative deadline.

`test` and `verify` run all static checks first. They then invoke each provider on the source text `42` through the production WASM runtime with bounded resources. For a TBND file the Kit probes the validated bytes and compares the reported ABI with the declared value. A valid plain-text or span response passes. No model credentials, user configuration or installed Talos application are required. The checks establish local conformance only. Publisher authentication, installation, native helpers and session composition have separate acceptance gates.

## Development directory checks

For a schema 1 directory, compare the single output line with the expected Bundle name, version and provider digest. An intact directory can pass `validate` even if its guest reports an unsupported ABI, returns an invalid response or exceeds the execution budget. Run `test` or `verify` as well. If the digest differs, rebuild the package from the intended module before trying any of the three commands.

The [binary qualification script](../../scripts/package_plugin_testkit.py) runs all three commands on ABI 1 and 2 examples and checks their failure diagnostics on separate fixtures. An over-budget guest must return a runtime timeout or fuel error. A timeout of the test process itself fails the check. Each command starts a new process.

## Check one language

Run the Kit against the exact file you intend to distribute. For a single-provider file the report contains two lines. Compare the first line with the expected Bundle ID, version and complete file SHA-256. Compare the second line with the expected component ID, capability, ABI and the SHA-256 from the independent WASM build. For example, a Rust file can use `talos-language-rust` for both IDs and `language.rust` for the capability.

```sh
talos-plugin-testkit validate path/to/talos-language-rust-1.0.0-portable.tbnd
talos-plugin-testkit verify path/to/talos-language-rust-1.0.0-portable.tbnd
```

A structurally valid module can implement a different language. The dynamic probe sends the declared language and detects a guest that refuses it. A guest that always returns plain text can pass that probe. Exercise the expected language with source-dependent tests before signing. Check each file on its own, including its license and notices.

For an independently signed file, follow the [publisher and operator instructions](../../docs/reference/OFFLINE-BUNDLES.md#independent-publishers). Use the Kit for conformance and the host CLI for the signature chain. The [single-language download command](../../docs/reference/LANGUAGE-DOWNLOAD.md) belongs to the host. The Kit never contacts that repository.

## Release binaries

The standalone Kit runs without Python, Node.js, a shell or an external archive tool. Python in the build workflow prepares and checks release files. For Windows x64 the workflow links the Visual C++ runtime statically so authors can use the executable without installing the Visual C++ Redistributable. For a local build set `CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS` to `-C target-feature=+crt-static` for the [Windows Kit build step](../../.github/workflows/plugin-testkit.yml).

The release workflow builds a standalone executable for each advertised target. For releases carrying the Kit, select the asset named `talos-plugin-testkit-<target>` (append `.exe` on Windows). Download its matching `.json` record to find the source commit, version, target, supported contract, length and SHA-256. Pin the expected version and executable digest from a trusted release before using it in CI. On Unix, set the executable bit after download.

Save the executable and its record as separate, nonempty regular files. The release check rejects symbolic links. Each qualification record is a UTF-8 JSON object of at most 65,536 bytes. Reject repeated field names in any object, including `bundle_schemas`. Compare `source_commit` with the commit of the reviewed release tag and check the executable against its independently pinned digest before running it.

With a pinned digest and the downloaded Linux x86_64 executable in the current directory, run

```sh
binary=talos-plugin-testkit-x86_64-unknown-linux-musl
printf '%s  %s\n' "$EXPECTED_SHA256" "$binary" | sha256sum --check - &&
  chmod +x "$binary" &&
  "./$binary" --version &&
  "./$binary" verify path/to/bundle
```

On macOS use `shasum -a 256` and on Windows use `Get-FileHash -Algorithm SHA256` to compare the executable with the pinned digest. Check the JSON record for `bundle_schemas` equal to `{"directory": 1, "tbnd": 1, "manifest": 3}` and `language_abi` equal to `[1, 2]`. Directory-only and ZIP candidates cannot qualify a TBND file. The published v0.11.7 release predates the standalone Kit.
