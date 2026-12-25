# Talos Plugin Test Kit

Get the standalone executable from the [v0.12.0-preview.5 release](https://github.com/wjhuang88/talos/releases/tag/v0.12.0-preview.5) or use `cargo install talos-plugin-testkit --locked --version '=0.12.0-preview.5'` once available on crates.io. To build from a checkout, run `cargo build --locked -p talos-plugin-testkit`. Run it from any directory with a schema 1 language Bundle directory or a portable `.tbnd` file. Each successful check prints the Bundle identity, version and digest. Diagnostics go to stderr and failures return a nonzero exit status.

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

## Cancel a language probe

With v0.12.0-preview.5, use `test --cancel-after-ms N PATH` on either input type. This option first shipped in v0.12.0-preview.3. Use ASCII decimal milliseconds from 0 through 499. Run the first example on an intact package and the second on a test guest whose `talos_language_run` loops.

```sh
talos-plugin-testkit test --cancel-after-ms 0 path/to/talos-language-rust-1.0.0-portable.tbnd
talos-plugin-testkit test --cancel-after-ms 10 path/to/looping-bundle
```

The Kit completes static checks first, including every entry digest. Zero stops before the first guest is admitted. A positive delay starts a fresh timer for each component after compilation and ABI admission, just before its request. A fast request can finish first and produce the usual report. The timer is cooperative and does not extend the 500 ms execution limit or the fuel budget.

For a cancelled request expect exit code 1, empty stdout and both the component name and `language probe cancelled` on stderr. The Kit skips subsequent components. A timeout, fuel exhaustion or process termination fails this cancellation check. Run `verify` on a healthy package afterward to check normal operation.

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

## Inspect a native archive

Use `talos-plugin-testkit inspect-native --target aarch64-apple-darwin demo.tbnd` for a macOS arm64 build. Use [the same target in Talos](../../docs/reference/LOCAL-BUNDLES.md#inspect-a-native-file) to compare reports. Files must be regular local inputs with the lowercase suffix. Keep the parent directory under your control. The Kit neither extracts nor executes native files. Existing `validate`, `test` and `verify` commands accept language inputs only.

Use the [schema 4 manifest](../../docs/decisions/136-native-tbnd-inspection.md#manifest) inside the same TBND v1 envelope. Set one exact target throughout. A helper at `plugins/demo/helper` may declare `plugins/demo/bin/query` as a CLI with request lifetime and `plugins/demo/bin/worker` as a service with session lifetime. Append `.exe` to all three on Windows. Each resource ID belongs to one component. Sort all paths together when assembling payload bytes. Include declared assets such as licenses in the same ordering and budgets.

| Format | Accepted target assertions |
|---|---|
| ELF64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl` |
| Thin Mach-O 64 | `x86_64-apple-darwin`, `aarch64-apple-darwin` |
| PE32+ | `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc` |

The reader checks a little-endian header, CPU and file-backed executable entry. ELF position-independent executables need an interpreter or a PIE flag. An explicit GNU or musl interpreter must agree with the declaration. Thin Mach-O requires `LC_MAIN`. PE images must be Windows GUI or console applications. DLLs, drivers and EFI applications are rejected. The checks do not establish the actual libc or toolchain, OS version, dependencies, signatures, ABI behavior or device compatibility. Record native build and device evidence separately. The publisher remains unverified.

## Check a recorded exchange

Use `talos-plugin-testkit check-protocol --capability test.computer exchange.bin` with v0.12.0-preview.5. The [example and protocol limits](../../docs/reference/HELPER-PROTOCOL.md) apply to both the standalone Kit and Talos. Supply one regular local file of at most 1 MiB. The check reports request, result and error counts after an orderly stop. It never launches a helper. A missing reply leaves the outcome indeterminate and returns a nonzero status.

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

On macOS use `shasum -a 256` and on Windows use `Get-FileHash -Algorithm SHA256` to compare the executable with the pinned digest. Require `bundle_schemas` equal to `{"directory": 1, "tbnd": 1, "manifest": 3, "native_manifest": 4}`, `language_abi` equal to `[1, 2]` and, for v0.12.0-preview.3 through v0.12.0-preview.5, `commands` equal to `["validate", "test", "verify", "inspect-native", "check-protocol"]`. The [v0.12.0-preview.2 Kit](https://github.com/wjhuang88/talos/releases/tag/v0.12.0-preview.2) has the original four commands `["validate", "test", "verify", "inspect-native"]`. Use the reviewed record for the selected binary. The published v0.11.7 release predates the standalone Kit.

Before upload, [qualification](../../scripts/package_plugin_testkit.py) exercises the language cases and builds a native probe on each target. It uses the Kit's own bytes as a helper, two distinct copies as a request CLI and a session service, and a sample license. The Kit inspects these files without running them. It must report each path, size and digest with the declared roles and lifetimes. It must reject a different target, a wrong digest for any file and either swapped lifetime. The three language commands must also reject this native archive. The same binary must report one result and one error for the two-call recording, treat a lost reply or a timeout with a late reply as indeterminate, and reject missing shutdown.

Run `python3 scripts/test_plugin_testkit_release.py` with Python 3.14 on the build machine and [verify all five pairs](../../scripts/verify_plugin_testkit_release.py) against the reviewed source commit and version. Use the [five-command offline check](https://github.com/wjhuang88/talos-plugins/blob/021ba1aa7484e1e8bf8fc57d961826c3e8bde054/docs/language-ci.md#check-a-protocol-candidate-offline) to verify the Linux x86_64 musl pair. The plugin repository still pins the four-command Kit. Review its download checks before upgrading that pin.
