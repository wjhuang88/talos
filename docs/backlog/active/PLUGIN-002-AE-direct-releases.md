# PLUGIN-002-AE Direct GitHub Releases delivery and producer cutover

Status: Complete

Completion Commit: 56b45f39cbb36f14336d3860eb6c740c4685838a

[PLUGIN-002](PLUGIN-002-official-bundle-delivery.md) / [#1189](https://github.com/wjhuang88/talos/issues/1189). The maintainer requested a direct, usable installation path on 2026-12-21. This assignment and [I406](../../iterations/I406-direct-releases.md) took effect together on main at `f0fd1fd5`.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-AE direct GitHub language delivery and migration of duplicate plugin producers |
| Claimed At | 2026-12-21 |
| Source Issue | #1189 |
| Governance Claim PR | #1448 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1448](https://github.com/wjhuang88/talos/pull/1448) took effect at `f0fd1fd5`. [#1451](https://github.com/wjhuang88/talos/pull/1451) at [`56b45f39`](https://github.com/wjhuang88/talos/commit/56b45f39cbb36f14336d3860eb6c740c4685838a) records independent Agent technical, security and API approval of `d38e388d` and the sole maintainer’s separate decision authorizing verified merges. |
| Implementation PR | #1451 |
| Last Updated | 2026-12-22 |
| Handoff / Release Condition | Verify direct download, offline use, recovery and equivalent producer coverage. Keep host contracts and independent product work with their owners. |

## Acceptance

- A user requests Rust or Python. Talos fetches only that GitHub Release asset and saves the selected language under the user profile. No extra runtime tool, developer key, signed metadata, publisher enrollment or separate approval token is needed. A new offline CLI or TUI session uses the language on demand.
- Verify both installation orders, concurrent use of both languages in one session, explicit overrides, opt-out, independent removal and recovery. A missing, invalid, incompatible or interrupted input must not replace a working selection or start native code. Test replacement with the plain 0.3.2 builds and restoration of public 0.3.0. Report the origin of each version accurately.
- Keep host conformance, permission and lifecycle tests. Replace the duplicate producer jobs with consumer checks and retire their sources only after checking the corresponding plugin builds and the actual host inputs. Hand off the Computer implementation and probes to [#10](https://github.com/wjhuang88/talos-plugins/issues/10). Leave domain acceptance under [#1192](https://github.com/wjhuang88/talos/issues/1192). [#9](https://github.com/wjhuang88/talos-plugins/issues/9) owns the future Browser backend.
- A contributor can start in the plugin repository and build and test independently. Document the user path, the two repository revisions and the remaining independent owners. No release or real device operation is implied.

## Required reads

[ADR-153](../../decisions/153-direct-releases.md), [TBND](../../decisions/118-tbnd.md), [GitHub transport](../../decisions/138-github-bundle-delivery.md), [saved language choices](../../decisions/140-saved-languages.md), [handoff](PLUGIN-002-official-bundle-delivery.md#current-migration-scope) and [verification](../../iterations/I406-direct-releases.md#verification). Preserve existing signed clients. Route all future trust and key work to [PLUGIN-003](PLUGIN-003-publisher-trust.md).

## Producer handoff

The effective [claim merge](https://github.com/wjhuang88/talos/commit/f0fd1fd558a40d90edd90353f80d148c1d75c35f) is the last host baseline with the duplicate workspace. All 65 tracked paths have counterparts in the [standalone repository](https://github.com/wjhuang88/talos-plugins/tree/90697170abd34de8a2866a201301fe59e409de86). The language workspace has its own queries, lock, guests, build and package tools. Follow the [language guide](https://github.com/wjhuang88/talos-plugins/blob/90697170abd34de8a2866a201301fe59e409de86/README.md#build-the-language-guests). Do not edit both trees.

The [Computer workspace](https://github.com/wjhuang88/talos-plugins/tree/90697170abd34de8a2866a201301fe59e409de86/computer) has 52 byte-identical files and an expanded README. The helper, probes, workflow and pinned toolchain match [six helper targets and five published host checks](https://github.com/wjhuang88/talos-plugins/actions/runs/50443370543). That workflow compiles the macOS Swift probes. An isolated export outside Talos passed 13 default fixture tests, 10 Linux adapter tests, all-target Linux adapter checks and the host [SDK example](../../../crates/talos-core/examples/computer_helper_interop.rs). The fixture did not operate a real device. The [Computer owner](COMPUTER-001-managed-computer-use.md) retains device and integration work. The Browser backend stays with [plugin #9](https://github.com/wjhuang88/talos-plugins/issues/9).

## Candidate on 2026-12-22

On Linux x86_64 the CLI fetched each 0.3.0 GitHub Release asset directly in an isolated profile with an empty PATH. Both install orders passed 44 local model sessions across print, pipe, inline and RPC, including mixed-language calls, bypass, one damaged file, restoration and removal. An additional 13 sessions in a network namespace with only a local model covered offline restart, explicit directory selection, exclusions, malformed policy, failed re-download, damage and removal. A private terminal session cancelled and retried the Rust offer, installed both languages from GitHub, and displayed both bindings after restart without creating a signed store. Separate loopback HTTPS tests counted one versioned asset URL and one GitHub asset redirect per attempted download, with no requests for metadata.

| Language | Public 0.3.0 bytes and SHA-256 | Independent 0.3.2 build SHA-256 |
|---|---|---|
| Rust | [535922](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-rust-v0.3.0) `c1c3d33fd89709ded2a67e18caf2bff66b175f92565afb18e58c6dac91e28210` | `e92bb289b152ca83adb4cc36d50564aacb7f1a882fcd257b0252679dc6050d47` |
| Python | [430942](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-python-v0.3.0) `fb58f4a4f41b1cdb7b45379abe00cfcd1ad79979577e21f7a0a074a67d9ef645` | `8c92eaaaf6636b1a3062709af1c82d11f43a0ae9bfa1be334837523bf7189933` |

The ordinary 0.3.2 files from [#145](https://github.com/wjhuang88/talos-plugins/pull/145) match [plugin main CI](https://github.com/wjhuang88/talos-plugins/actions/runs/50837095698) artifact 17453772767. Only the version changed. The digests above identify the test files. They carry no publisher authority. No 0.3.2 release was published.

Run `bash scripts/validate_language_plugins.sh` on Linux or macOS. To repeat the migration exercise set `TALOS_DIRECT_TEST_SUCCESSOR` to the absolute path of the unpacked 0.3.2 development bundle directory. The test uses the same checked replacement and read functions with the successor version in its disposable profile. Production only selects the two public 0.3.0 assets. Replacing one language at a time and restoring both original files passed five mixed-version states, including real symbols, TUI highlighting, lazy initialization and retirement. The six existing host consumer checks passed before and after removing the duplicate producer, including permission denial. No production root, new key or service was used. Revert the host change through review if coverage fails.

Review found two edge cases. A default store recorded for an existing choice must still allow a separate direct offer for the other language. A module exceeding the sandbox’s table count or initial element limit must fail before replacement. The regression cases also check that a guest which cannot initialize is retired.

## Acceptance on 2026-12-22

[#1451](https://github.com/wjhuang88/talos/pull/1451) at [`56b45f39`](https://github.com/wjhuang88/talos/commit/56b45f39cbb36f14336d3860eb6c740c4685838a) transferred the producer after [CI](https://github.com/wjhuang88/talos/actions/runs/50849459935) and [all five Kit builds](https://github.com/wjhuang88/talos/actions/runs/50849461060) passed on `d38e388dc870e6a8da02fc50f4aa789281a3a8ce`. The [macOS consumer job](https://github.com/wjhuang88/talos/actions/runs/50849459935/job/156944801261) fetched both public 0.3.0 packages directly from GitHub Releases. [Main CI](https://github.com/wjhuang88/talos/actions/runs/50859571562) passed on the merged implementation. All five downloaded executables matched their target, commit and record. In an isolated Linux x86_64 profile with no network or PATH, the new Kit passed validate, test and verify on the two public files, the two ordinary 0.3.2 files and their development directories. The other four downloads were checked statically here.

The final Linux candidate passed the 44 CLI sessions, 13 isolated sessions and terminal checks described above, including bypass, failure and removal. Simultaneous first installs into an empty home with umask 002 kept private permissions. An active Rust writer excluded competing writers while Python could be removed. There was no signed store. Six host consumer checks, the five replacement states, Computer SDK fixture, MSVC cross-check, strict Clippy and full preflight passed with 6,275 passing workspace tests, zero failures, one existing parent-invoked fixture and both external consumers. Two unrelated Search claim warnings were unchanged.

The [standalone language handoff](https://github.com/wjhuang88/talos-plugins/blob/021ba1aa7484e1e8bf8fc57d961826c3e8bde054/docs/tasks/language-extraction.md#current-language-handoff) and [Computer transfer](https://github.com/wjhuang88/talos-plugins/blob/021ba1aa7484e1e8bf8fc57d961826c3e8bde054/docs/tasks/computer-extraction.md#producer-transfer-on-2026-12-22) landed in [plugin #147](https://github.com/wjhuang88/talos-plugins/pull/147) at [`021ba1aa`](https://github.com/wjhuang88/talos-plugins/commit/021ba1aa7484e1e8bf8fc57d961826c3e8bde054). [Plugin CI](https://github.com/wjhuang88/talos-plugins/actions/runs/50939165008) retained both ordinary package bytes. In a network-isolated export at `90697170` without a Talos checkout, the single-language test suites passed 5 Rust and 6 Python cases. Both independent builds reproduced the same 0.3.2 files and passed the published Linux Kit checks. The current [CLI guide](../../reference/LANGUAGE-DOWNLOAD.md#add-a-github-release) applies to builds containing #1451. No new release, keys, publisher admission, external service or live device qualification.
