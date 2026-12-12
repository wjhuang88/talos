# Talos Plugin Test Kit

Build the standalone executable with `cargo build --locked -p talos-plugin-testkit`. Run it from any directory with a schema 1 language Bundle directory or a schema 2 portable ZIP. Each successful check prints the Bundle identity, version and digest. Diagnostics go to stderr and failures return a nonzero exit status.

```sh
talos-plugin-testkit validate path/to/bundle
talos-plugin-testkit test path/to/bundle
talos-plugin-testkit verify path/to/bundle
talos-plugin-testkit validate path/to/talos-languages-portable.zip
talos-plugin-testkit verify path/to/talos-languages-portable.zip
```

`validate` runs without executing the guest. For a directory, keep its files stable during the check. The root manifest must reference the same provider as the Bundle artifact and supply a matching SHA-256. The reported digest covers the provider.

For a ZIP, follow [ADR-116](../../docs/decisions/116-portable-language-archives.md) and the [independent producer example](https://github.com/wjhuang88/talos-plugins/blob/e92b146db27d7ddabef0b2c9282c55c22ab72a74/README.md#build-the-language-guests). Supply a single root `manifest.toml` and regular files with Stored or Deflate encoding. Use an ordinary single-disk central directory and end record. The reader checks the entire archive, including every asset and provider digest, canonical names, host protocol 1, language capability version 1.0.0 and binary WASM structure. The first digest covers the exact ZIP. Each subsequent line identifies a component, language, declared ABI and module digest. No files are extracted. Limit the ZIP to 128 MiB compressed, 256 MiB expanded and 256 files. The manifest limit is 1 MiB and the individual payload limit is 64 MiB.

`test` and `verify` run all static checks first. They then invoke each provider on the source text `42` through the production WASM runtime with bounded resources. For a ZIP the Kit probes the validated bytes and compares the reported ABI with the declared value. A valid plain-text or span response passes. No model credentials, user configuration or installed Talos application are required. The checks establish local conformance only. Publisher authentication, installation, native helpers and session composition have separate acceptance gates.

## Release binaries

The release workflow builds a standalone executable for each advertised target. For releases carrying the Kit, select the asset named `talos-plugin-testkit-<target>` (append `.exe` on Windows). Download its matching `.json` record to find the source commit, version, target, supported contract, length and SHA-256. Pin the expected version and executable digest from a trusted release before using it in CI. On Unix, set the executable bit after download.

For example, with a pinned digest and the downloaded Linux x86_64 executable in the current directory:

```sh
binary=talos-plugin-testkit-x86_64-unknown-linux-musl
printf '%s  %s\n' "$EXPECTED_SHA256" "$binary" | sha256sum --check - &&
  chmod +x "$binary" &&
  "./$binary" --version &&
  "./$binary" verify path/to/bundle
```

On macOS use `shasum -a 256` and on Windows use `Get-FileHash -Algorithm SHA256` to compare the executable with the pinned digest. Check the JSON record for `bundle_schemas` with `directory` equal to 1 and `portable_zip` equal to 2, and `language_abi` equal to `[1, 2]`. Earlier directory-only candidates cannot validate ZIP files. The published v0.11.7 release predates the standalone Kit.
