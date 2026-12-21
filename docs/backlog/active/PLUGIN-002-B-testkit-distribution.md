# PLUGIN-002-B Standalone Test Kit binary distribution

Status: Complete

Completion Commit: bd9248f79a5dab4fd004543553781aefd23b33de

[Stage 1](PLUGIN-002-A-wasm-testkit.md) reached main in #1282. Claim #1284 covered the release workflow in #1285 and the binary handoff.

Source: [PLUGIN-002 / #1189](PLUGIN-002-official-bundle-delivery.md).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | Standalone Test Kit binary build, release and consumer handoff |
| Claimed At | 2026-12-12 |
| Source Issue | #1189 |
| Governance Claim PR | #1284 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer selected the official Bundle delivery scope in #1189; record exact-head governance checks and the merge decision in the claim PR |
| Implementation PR | #1285, #1413 |
| Last Updated | 2026-12-18 |
| Handoff / Release Condition | Hand off immutable binary URLs, supported targets, host contract range and digests to the receiving repository. |

## Deliverable and acceptance

Talos owns a standalone locked build and release of the Test Kit for the supported host targets. Build the binary independently from the Talos application, test the packaged executable on each advertised platform and publish the exact tested bytes. Record version, supported contract and commands, OS, architecture, ABI, tag, source revision, byte length and SHA-256. Follow the host release preflight and immutable tag rules. A failed or missing required artifact blocks publication.

In a clean directory without a Talos checkout, use the downloaded executable to verify a valid language Bundle and reject a modified provider with an actionable nonzero result. Document the download and verification commands. The plugin repository owns pinning that released executable and digest in its author workflow and CI. Link a successful consuming run and binary digest before closing the handoff.

Schema 2 archive validation, signed Bundle publication, selection of an official storage provider and production trust decisions remain with the parent delivery stages. This slice publishes the tool with its actual supported contract and records that limit in the release metadata.

[I367](../../iterations/I367-tbnd.md) supersedes the pre-release ZIP input. For a new handoff require the [TBND qualification record](../../../crates/talos-plugin-testkit/README.md) on each platform. Preserve the earlier run below as historical directory-mode evidence. The maintainer authorized preview publication under REL-0120.

## Published binaries and consumer acceptance on 2026-12-18

[REL-0120](../../tasks/2026-12-18-v0120-preview.md#published-preview-2-on-2026-12-18)
published [v0.12.0-preview.2](https://github.com/wjhuang88/talos/releases/tag/v0.12.0-preview.2)
from the completion commit. The [release run](https://github.com/wjhuang88/talos/actions/runs/50236132740)
passed all five platform jobs. Each runner built the standalone executable with
the committed lock, qualified it before upload and recorded its contract. The
downloaded binaries and JSON files matched the build outputs byte for byte.
Use the [author verification steps](../../../crates/talos-plugin-testkit/README.md#release-binaries)
and compare each download against its own row. The byte count links to the original record.

| Executable by target | Bytes | Executable SHA-256 |
|---|---|---|
| [aarch64-apple-darwin](https://github.com/wjhuang88/talos/releases/download/v0.12.0-preview.2/talos-plugin-testkit-aarch64-apple-darwin) | [11776528](https://github.com/wjhuang88/talos/releases/download/v0.12.0-preview.2/talos-plugin-testkit-aarch64-apple-darwin.json) | `dcfbaab7b4a68efab5bf9a82e2d4497526cba0655eb0f79e4ec4aa799beddf2d` |
| [aarch64-unknown-linux-musl](https://github.com/wjhuang88/talos/releases/download/v0.12.0-preview.2/talos-plugin-testkit-aarch64-unknown-linux-musl) | [11868824](https://github.com/wjhuang88/talos/releases/download/v0.12.0-preview.2/talos-plugin-testkit-aarch64-unknown-linux-musl.json) | `f167b497e473f00a750e03e364468c0892c62b10fc7c0de84dcc7349c321db8d` |
| [x86_64-apple-darwin](https://github.com/wjhuang88/talos/releases/download/v0.12.0-preview.2/talos-plugin-testkit-x86_64-apple-darwin) | [15208936](https://github.com/wjhuang88/talos/releases/download/v0.12.0-preview.2/talos-plugin-testkit-x86_64-apple-darwin.json) | `3849a957132a118d9bbce75ff32a71023d95639c312512b32dce7137018a49d1` |
| [x86_64-pc-windows-msvc](https://github.com/wjhuang88/talos/releases/download/v0.12.0-preview.2/talos-plugin-testkit-x86_64-pc-windows-msvc.exe) | [18077184](https://github.com/wjhuang88/talos/releases/download/v0.12.0-preview.2/talos-plugin-testkit-x86_64-pc-windows-msvc.exe.json) | `02db78dada486fd9c1076121c5326501c5a8d1fd54646800e4fa4bb73e9e9426` |
| [x86_64-unknown-linux-musl](https://github.com/wjhuang88/talos/releases/download/v0.12.0-preview.2/talos-plugin-testkit-x86_64-unknown-linux-musl) | [16538824](https://github.com/wjhuang88/talos/releases/download/v0.12.0-preview.2/talos-plugin-testkit-x86_64-unknown-linux-musl.json) | `005dff42ef4eb42cdf9e60f50473ed0463c162739c3f3da0c9f7c6bc4918eb8f` |

All five support directory schema 1, TBND 1, language manifest 3 and language
ABI 1 and 2 for `validate`, `test` and `verify`. The fourth command,
`inspect-native`, inspects schema 4 without executing a helper.

[Plugin PR #92](https://github.com/wjhuang88/talos-plugins/pull/92) pinned the
Linux x86_64 musl record. The [first pinned main run](https://github.com/wjhuang88/talos-plugins/actions/runs/50249060028)
passed all five jobs at `655a6e82dbb75314f4d950461f70d92b26844f8f`.
The [receiving evidence](https://github.com/wjhuang88/talos-plugins/blob/78c4f4a0b15773f7c0d331d45f897fa5b9eadc0e/docs/tasks/language-extraction.md#published-kit-record)
records the nine offline Kit inputs, 20 files per run and host installation and
rollback using disposable test roots.

In an isolated Linux x86_64 directory without a checkout, network or tools on
PATH, the downloaded Kit accepted the Rust and Python development directories
from that main run with all three language commands. Flipping one bit in the
last byte of each copy of `provider.wasm` made all six calls exit 1 with
`bundle artifact digest mismatch`. The original downloads stayed read-only.
This completes the tool handoff. Signed plugin publication, production trust
and first-run delivery remain open under [#1189](https://github.com/wjhuang88/talos/issues/1189).

## Release record checks on 2026-12-15

Under claim #1284, the [release verifier](../../../scripts/verify_plugin_testkit_release.py) checks each UTF-8 JSON file before publication. Limit each file to 65,536 bytes and reject duplicate keys at every object level, including identical values. This matches the [proposed Linux consumer](https://github.com/wjhuang88/talos-plugins/blob/18e0ecfead9bf0068c02b766f47ba0a5ed44ec81/scripts/check_testkit_release.py). Continue to compare each record with the exact release source and the downloaded executable.

Using copies of [five candidate pairs](https://github.com/wjhuang88/talos/actions/runs/49362006055) at `ad8b59d2c294ca782e6b7c9577636f71f8484d26`, the original verifier accepted four invalid records per target. The [regression test](../../../scripts/test_plugin_testkit_release.py) covers the size boundary, duplicate version, conflicting digest and nested schema key. The corrected verifier accepted the unmodified records and the inclusive limit. It rejected all twenty invalid copies. The Linux consumer agreed on these cases. Keep B in Review until the published binaries and pinned consumer run are available.

## Windows standalone build on 2026-12-16

The x86_64 MSVC [candidate](https://github.com/wjhuang88/talos/actions/runs/49700819543) at `3e5b7b33` imported `VCRUNTIME140.dll`. A hosted runner with developer tools can run that binary even if a clean machine cannot. Under #1284, use [Rust's static CRT setting](https://doc.rust-lang.org/reference/linkage.html#r-link.crt.crt-static) for the Windows Kit. [Microsoft's deployment guidance](https://learn.microsoft.com/en-us/cpp/windows/choosing-a-deployment-method?view=msvc-170#dynamic-linking-is-better-than-static-linking) identifies the servicing cost. Rebuild and redistribute the Kit when a bundled runtime needs a fix.

The [workflow](../../../.github/workflows/plugin-testkit.yml) checks direct and delayed DLL imports with the Windows runner's LLVM tool before upload. Compare the candidate with the reviewed OS libraries and require a native run of the packaged commands. If the tool or expected output is unavailable, stop qualification. Review any new import before admitting it. This build check adds no user prerequisite. It covers the Kit alone and cannot detect every dynamically loaded module.

With Rust 1.99.0 on Linux, `cargo xwin build --locked --offline --release -p talos-plugin-testkit --target x86_64-pc-windows-msvc` and the workflow's target flags produced a 17,935,360-byte executable with SHA-256 `969bbda6aa60314121b23a683a4afb3413d07a7737964a2f4edfa6baa893f0d2`. The linker reported missing Microsoft debug symbols (LNK4099). The import check accepted the four system libraries and rejected the earlier Windows candidate. Keep B in Review for native qualification, publication and pinned consumption.

## Candidate verification and handoff

[Candidate run 48940300434](https://github.com/wjhuang88/talos/actions/runs/48940300434) built the five platform binaries at `914a08399b56d4ddbc58d5214797138b189dc8be`. Each runner checked the version, exercised ABI 1 and 2 and rejected a modified guest. The release verifier accepted the five downloaded executables and their qualification records together. The Linux x86_64 musl executable had SHA-256 `b845ee19e83d847fbdeada59297e6caba7d816f89908b4de60020693a812ab0d`. It verified the standalone example and the Rust and Python packages from [plugin CI](https://github.com/wjhuang88/talos-plugins/actions/runs/48953063782).

The candidate reports 0.11.7. The existing v0.11.7 release predates the Kit. Preserve the distribution workflow commit `afc34a40f7a0827646d05b1adf00091a618f6404` in the merge history so release recovery can distinguish older tags. Qualify the final candidate again and follow the [release workflow](../../sop/RELEASE-WORKFLOW.md) on a new immutable tag. Record the released binary URLs and hashes here, then have [the receiving owner](https://github.com/wjhuang88/talos-plugins/issues/4) pin the published executable in CI and link that run before closing this handoff.

## Single-provider binary qualification on 2026-12-13

Continue the existing #1284 assignment from main `21ef9304e264d05707fab87457b591627952f66e`. The [packager](../../../scripts/package_plugin_testkit.py) exercises each candidate in isolated directories with one Rust or Python ABI 2 component, a license and notices. It checks exact reports and unchanged inputs for all three commands. It retains the mixed ABI test and rejects altered modules, damaged assets, a wrong ABI and a fixture that refuses the declared language. The [host comparison](../../../crates/talos-plugin-testkit/tests/archive.rs) checks the same language-sensitive fixture against the production runtime and the Kit. These are synthetic contract tests. The [author guide](../../../crates/talos-plugin-testkit/README.md#check-one-language) explains the separate real-guest checks.

All five downloaded records from [run 49069543264](https://github.com/wjhuang88/talos/actions/runs/49069543264) matched `b2b4d79eada3c3f99a2d7198bd16b4c2df189c59` and version 0.11.7. Requalifying its Linux x86_64 musl binary with the expanded script preserved the exact binary SHA-256 `dd47e4bbbe18b64d3f3cf4e37dba34622b7203f40b661de3668a2d7fd9fe5f64` and JSON record. Require a fresh five-platform candidate run and independent review. Keep this owner in Review for the deferred release and pinned consumer CI. No change to the release trigger, trust, production code, installer, plugin producer or language routing.

An independent local fixture split the two [producer CI modules](https://github.com/wjhuang88/talos-plugins/actions/runs/49071073386) into separate 0.3.0 files with their license and notices. In two otherwise empty directories, run the downloaded Linux Kit with `env -i`, local `HOME` and `XDG_CONFIG_HOME` and an empty search path. Each of `validate`, `test` and `verify` reported the exact file and sole guest digest. Neither input changed and no files were added. The Rust file SHA-256 was `43bf5f7f015f5cabfe704c3061ac66756dce83fdf9d1f8dd09f4c8684890500f` and Python was `87d00e9adbd6fca44e45460f05899cf073b73f27775b4b31886af85a6ea3d68c`. The receiving producer still needs its own per-language build and CI evidence.

## Development directory qualification on 2026-12-14

Continue the binary handoff under claim #1284 from `f19d5125fc15c42a24a5992dce2f10d62bb91513`. The [packager](../../../scripts/package_plugin_testkit.py) previously exercised only `verify` on development directories. For each packaged executable, run all three commands on six temporary directories. Require the exact identity and digest on success, unchanged inputs, and a normal exit with code 1, the probe identity and the expected reason on rejection. Static validation must accept intact bytes even when a dynamic response would fail. A hung process or an unrelated error fails qualification. Keep the existing TBND probes and the [author contract](../../../crates/talos-plugin-testkit/README.md#development-directory-checks).

The downloaded Linux x86_64 musl candidate from [run 49337224065](https://github.com/wjhuang88/talos/actions/runs/49337224065), artifact 16779554859, reported 0.11.7 with SHA-256 `5cf465d7c71ef9b6b7e4724610aacc5607dc9b00e29ff9b3209695eb9e350c23`. Requalification preserved its executable and JSON record byte for byte. Two runs each on that executable and a local debug build passed 72 command checks in total. All eight over-budget dynamic calls reported a 500 ms execution timeout. Each subsequent check of a valid ABI 2 guest succeeded in a fresh process. This tests bounded execution and process exit. Operator cancellation and live session recovery require separate evidence.

Repeat the [release script tests](../../../scripts/test_plugin_testkit_release.py) and five native Kit jobs on the reviewed candidate before merge. Keep B in Review for the deferred publication and the [receiving workflow](https://github.com/wjhuang88/talos-plugins/issues/4). No release trigger, runtime, signer or compatibility record change.

## Release file checks on 2026-12-16

Under #1284, check the executable and its record as nonempty regular files before reading them. Reject symbolic links. A zero-byte executable with a matching size and digest previously passed [release verification](../../../scripts/verify_plugin_testkit_release.py) but failed the [Linux consumer check](https://github.com/wjhuang88/talos-plugins/blob/636f206e183a15cb13a30c1ed4428ba360af133e/scripts/check_testkit_release.py).

On Linux, copies of the five pairs from [run 49770426919](https://github.com/wjhuang88/talos/actions/runs/49770426919) reproduced the difference. At `41755820` the release check accepted all fifteen modified pairs, one empty executable with matching metadata and two link substitutions per target. The revised check accepted the original set and rejected all fifteen cases. Run `python3 -B scripts/test_plugin_testkit_release.py` to repeat the [regression checks](../../../scripts/test_plugin_testkit_release.py). Keep B in Review for publication and pinned consumption.

## Native resource qualification on 2026-12-17

Under #1284, the [packager](../../../scripts/package_plugin_testkit.py) now checks the [schema 4](../../decisions/136-native-tbnd-inspection.md) resource report on each target. The previous helper-only probe let an inspector that omitted all resources pass. Use distinct bytes for the helper, CLI, service and sample license. Check the complete report, the target assertion, each digest failure and both invalid role and lifetime combinations. Require clean rejection by all three language commands and unchanged inputs after each command.

The [five candidate pairs](https://github.com/wjhuang88/talos/actions/runs/50043317841) from `a205cd56` supplied inert sample data. In an offline Linux environment with an empty search path, the x86_64 musl Kit passed 55 checks. A Linux Talos build from the same revision agreed on all 40 native inspections. Repackaging preserved the Linux Kit and its JSON record byte for byte. Run the five native jobs on the new candidate before merge. These checks cover static inspection only. Keep B in Review until the maintainer resumes publication and the plugin repository pins and consumes the released Kit.
