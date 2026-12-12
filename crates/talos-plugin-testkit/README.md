# Talos Plugin Test Kit

Build the standalone executable with `cargo build --locked -p talos-plugin-testkit`. Run it from any directory with an explicit schema 1 language Bundle directory. Each invocation prints the Bundle identity, version and digest on success. Diagnostics go to stderr and failures return a nonzero exit status.

```sh
talos-plugin-testkit validate path/to/bundle
talos-plugin-testkit test path/to/bundle
talos-plugin-testkit verify path/to/bundle
```

Validate reads the root manifest and its declared provider file, checks the language entry matches the Bundle artifact, and verifies the required SHA-256 digest. Test and verify perform these checks and invoke the declared language provider on the source text `42` through the production WASM runtime. A valid plain-text or span response passes. The probe uses the host's bounded language execution and ABI admission, without model credentials or user configuration.

Inputs are unpacked development directories. Use a stable directory while checking. The manifest limit is 1 MiB and the provider limit is 64 MiB. Archive, publisher, process-helper and installed-host qualification belong to subsequent delivery stages.
