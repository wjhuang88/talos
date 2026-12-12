# Talos Plugin Test Kit

Build the standalone executable with `cargo build --locked -p talos-plugin-testkit`. Run it from any directory with an explicit schema 1 language Bundle directory. Each invocation prints the Bundle identity, version and digest on success. Diagnostics go to stderr and failures return a nonzero exit status.

```sh
talos-plugin-testkit validate path/to/bundle
talos-plugin-testkit test path/to/bundle
talos-plugin-testkit verify path/to/bundle
```

Validate reads the root manifest and its declared provider file, checks the language entry matches the Bundle artifact, and verifies the required SHA-256 digest. Test and verify perform these checks and invoke the declared language provider on the source text `42` through the production WASM runtime. A valid plain-text or span response passes. The probe uses the host's bounded language execution and ABI admission, without model credentials or user configuration.

Inputs are unpacked development directories. Use a stable directory while checking. The manifest limit is 1 MiB and the provider limit is 64 MiB. Archive, publisher, process-helper and installed-host qualification belong to subsequent delivery stages.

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

On macOS use `shasum -a 256` and on Windows use `Get-FileHash -Algorithm SHA256` to compare the executable with the pinned digest. The stage 1 binary accepts unpacked schema 1 language directories and guest ABIs 1 and 2.
