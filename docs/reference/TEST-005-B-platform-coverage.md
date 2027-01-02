# TEST-005-B native platform coverage

The configuration below maps the 24 [workspace members](../../Cargo.toml) and their declared
features to native CI jobs with the [CI-001 command update](ci-workspace-validation.md).
The [#1090 run](https://github.com/wjhuang88/talos/pull/1090)
is historical evidence for that revision. A successful job confirms only the commands and
assertions selected on that runner.

## Platform lanes

The source of configured commands and conditions is
[.github/workflows/ci.yml](../../.github/workflows/ci.yml). CI installs the pinned Rust 1.99.0
toolchain for its native validation jobs. In this workflow, failed Issue-owner reconciliation
skips project governance. Dependent native jobs require successful governance on both routes.
See [CI routing](../sop/TESTING.md#pull-request-ci-routing) for planned skips and retries.

| Lane | Native coverage and configured commands | Applicability |
|---|---|---|
| macOS workspace preflight | On the full route, `./scripts/release_preflight.sh --after-ci-governance` runs workspace formatting, check, Clippy and tests. The job checks SDK names against workspace and isolated `local-storage` results, runs the notebook host, requires a real session permission denial, exercises CLI/TUI processes and audits dependencies. | Full validation. The reduced route uses Ubuntu for documentation checks. Both routes check workflow inventory and whitespace. |
| Windows workspace validation | `cargo fmt --all -- --check`, `cargo check --workspace --locked`, `cargo clippy --workspace --locked -- -D warnings` and `cargo test --workspace --locked --features talos-runtime/shared-composition --config $env:TALOS_WINDOWS_CARGO_CONFIG --color never -- --nocapture` with the checkpoint rule below. Adds selected `talos-tools` tests for `project-management` and `git`, Windows PowerShell/process tests, eight required Runtime and MCP Pull results in the workspace, and a CLI mock smoke. | Full validation path; omitted for reduced documentation validation. |
| Linux Desktop explicit feature | Installs display and font libraries and Bubblewrap. Runs `talos-sandbox` tests with `bwrap_installed`, session lease tests, SDK checks and `talos-desktop` Clippy and tests with `desktop-ui`. | Full validation. Limited to the selected packages and features. |
| macOS Desktop explicit feature | Clippy (`--all-targets`) and tests for `talos-desktop --features desktop-ui`. | Full validation path; omitted for reduced documentation validation. |
| Windows Desktop explicit feature | Clippy (`--all-targets`) and the complete `talos-desktop --features desktop-ui` suite. The test harness runs cases consecutively with `--test-threads=1`. | Full validation. Tests keep their internal concurrency and deadlines. |
| Linux language bundle host checks | On 2026-12-30, [the suite](../../scripts/validate_language_plugins.sh) checks the standalone CLI and downloads all 23 pinned language releases into a temporary profile. It exercises CLI queries and TUI highlighting, then [checks Rust and Python](../../scripts/validate_language_consumers.sh) with the guest examples, symbol tools, permission denial and independent session lifetimes. | Full validation only. CI uses the online path. The [local offline check](LANGUAGE-PROVIDER-DISTRIBUTION.md#check-offline-copies) requires the current files. |
| SDK and storage contracts | [Shared verifier](../../scripts/validate_native_contracts.py) requires 20 Session, replay and Memory passes from the workspace or direct Linux tests, plus 25 isolated `local-storage` Runtime and notebook host passes. | Full route in macOS preflight, Windows workspace and Linux Desktop. |
| Computer host and download | Windows x64 and both Mac architectures install the CLI and exercise a pinned helper without device access. Linux x64 and ARM64 test musl downloads and a locally built helper with a GNU host. | Selected PR paths only. A full workspace run alone does not establish this coverage. |
| Standalone Plugin Test Kit | [Kit workflow](../../.github/workflows/plugin-testkit.yml) builds and verifies the standalone executable on the five release targets. | Selected PRs after successful governance, or a call from Release. |

Two Ubuntu jobs aggregate the results. `Format + Check + Clippy + Test` requires
successful classification, the Windows installer fixture, the selected Computer
and Kit matrices and either Ubuntu documentation checks or macOS preflight.
Full validation also requires the Linux language checks and both macOS and
Linux Desktop. On that route, `Windows Rust workspace` requires both the Windows
workspace and Desktop jobs. Summaries, governance, classification, reconciliation
and the installer fixture provide no additional crate-level execution coverage.

## Workspace crate and feature map

The “workspace lanes” column below refers to the macOS workspace preflight and Windows workspace
validation commands above. Both invoke workspace-wide checks/tests on their native runners.
Linux has no equivalent workspace-wide lane in the current workflow.

| Workspace crate | Declared features | Applicable native platform lanes |
|---|---|---|
| `talos-agent` | — | macOS and Windows workspace lanes |
| `talos-cli` | `plugin-acceptance` | macOS and Windows workspace lanes. Linux language acceptance and selected Linux Computer download tests use `plugin-acceptance`. Selected Computer PRs also run CLI entry tests on all five targets. |
| `talos-config` | — | macOS and Windows workspace lanes |
| `talos-conversation` | — | macOS and Windows workspace lanes |
| `talos-core` | — | macOS and Windows workspace lanes |
| `talos-dashboard` | — | macOS and Windows workspace lanes |
| `talos-desktop` | `default` (empty), `desktop-ui`, `visual-test` | macOS and Windows workspace lanes; explicit `desktop-ui` lanes on Linux, macOS, and Windows |
| `talos-evolution` | — | macOS and Windows workspace lanes |
| `talos-exploration` | — | macOS and Windows workspace lanes |
| `talos-mcp` | — | macOS and Windows workspace lanes; Windows prepared Git pull test |
| `talos-memory` | `default` (`sqlite`), `sqlite` | macOS and Windows workspace lanes. Named notebook storage tests on Linux, macOS and Windows. |
| `talos-models` | — | macOS and Windows workspace lanes; retained as a workspace member but marked quarantined from the production dependency graph in `Cargo.toml` |
| `talos-permission` | — | macOS and Windows workspace lanes |
| `talos-plugin` | `archive`, `code-intelligence`, `publisher-review`, `signed-bundles`, `wasm` | macOS and Windows workspace lanes. Linux guest verification enables `wasm` and `wasm,code-intelligence`. Selected Computer jobs test `archive`. |
| `talos-plugin-testkit` | — | macOS and Windows workspace lanes. Five-target standalone Kit builds in the separate workflow. |
| `talos-provider` | — | macOS and Windows workspace lanes |
| `talos-rpc` | — | macOS and Windows workspace lanes |
| `talos-runtime` | `bundle-discovery`, `default` (empty), `language-provider`, `local-storage`, `managed-languages`, `notebook`, `shared-composition` | macOS and Windows workspace lanes. Named `local-storage` and notebook host tests on all three systems. Windows also tests `shared-composition`. |
| `talos-sandbox` | `bwrap_installed` | macOS and Windows workspace lanes; Linux explicitly enables `bwrap_installed` with Bubblewrap installed |
| `talos-session` | `archive-compress-zstd`, `default` (`archive-compress-zstd`) | macOS and Windows workspace lanes. Named replay and storage tests on all three systems. Linux also runs `runtime_lease::`. |
| `talos-skill` | — | macOS and Windows workspace lanes |
| `talos-text` | `code-intelligence`, `wasm-provider` | macOS and Windows workspace lanes; Linux language-plugin verification enables the related `talos-plugin` features |
| `talos-tools` | `browser-helper`, `code-intelligence`, `coding`, `computer`, `computer-helper`, `default` (`file-read`, `search`), `document`, `file-read`, `file-write`, `git`, `image`, `network`, `plugin-acceptance`, `project-management`, `search-integration-test`, `shell`, `windows-shell-test-observer` | macOS and Windows workspace lanes. Linux language acceptance. Windows explicitly tests `project-management`, `git` and `shell`. Selected Computer jobs use `computer-helper` and the Linux host test also uses `plugin-acceptance`. The CLI enables `browser-helper`. The [installed Browser checks](../../scripts/accept_browser_host.py) require separate execution. |
| `talos-tui` | `plugin-acceptance` | macOS and Windows workspace lanes; Linux installed-language-plugin acceptance |

Cargo target-specific dependencies further constrain code by platform: `talos-sandbox` uses
`cfg(unix)` dependencies and a macOS-specific dependency; `talos-session` and `talos-tools` declare
both `cfg(unix)` and `cfg(windows)` dependencies. Native workspace runs compile and test only the
target-selected code, not both sides of those conditional branches on one runner.

## Conditional coverage and exclusions

- Reduced validation skips the Rust workspace, Desktop and language-plugin suites. The Windows
  installer fixture still runs after successful governance and classification. A skipped suite supplies no pass.
- The [running-shell cleanup tests](../../crates/talos-desktop/src/runtime_host/cancellation_tests.rs)
  compile for Linux and macOS. macOS CI requires native sandbox availability. On Linux these
  tests can return early if the sandbox is unavailable. Check actual execution separately.
- `talos-desktop` declares `visual-test`, but the listed native lanes explicitly select
  `desktop-ui`; they do not enable `visual-test`.
- `bwrap_installed` is exercised only in the Linux Desktop lane, after Bubblewrap is installed. The
  macOS and Windows workspace commands do not establish that Linux Bubblewrap isolation path.
- Both workspace jobs disable incremental builds and dev/test debug
  information. macOS uses Apple Clang with Rust's Mach-O linker and
  matching LLVM tools. Windows selects Rust's MSVC linker, omits unused
  PDBs and optimizes one signature dependency in the workspace tests
  and standalone CLI smoke. Keep debug assertions and overflow checks.
  [Reproduction and rollback](../sop/TESTING.md#workspace-build-settings)
  are scoped to these two jobs.
- Windows workspace test setup uses the `TALOS_TEST_CHECKPOINT_FIXTURE` selection. When set to
  `full`, it runs `session::tests::registered_model_checkpoint_discovers_admits_and_applies_through_actor`
  separately using workspace libraries. Only after a verified pass can the workspace command
  skip that exact case. Compact mode requires it in the ordinary workspace results.
- Normal Windows steps require prior success. The WAL probe follows an attempted workspace
  test even after failure. On a failed test step the upload includes the available
  checkpoint transcript, workspace log, failure summary and process samples.
  A failed isolated checkpoint stops the job before ordinary execution and WAL.
- `cargo fetch --locked` and the dependency audit inspect dependency resolution; fetching optional
  dependencies is not equivalent to compiling or testing each optional feature.
- Workspace checks use configured/default feature resolution. The explicit feature lanes above
  are the evidence for the named non-default feature selections; they do not imply an all-features
  matrix.

## #1090 execution evidence

The workflow definition above is configuration, not proof of a particular run. In #1090,
[attempt 1](https://github.com/wjhuang88/talos/actions/runs/46601089209/attempts/1) and
[attempt 2](https://github.com/wjhuang88/talos/actions/runs/46601089209/attempts/2) ran on the
same head:

- Attempt 1: the [Windows workspace job](https://github.com/wjhuang88/talos/actions/runs/46601089209/job/142483839031) failed in
  `talos-session::fork_receipt::tests::append_cannot_exceed_physical_limit_when_logical_records_still_fit`;
  the expected physical-bound error was replaced by “fork inheritance receipt unavailable.”
  The [macOS Desktop job](https://github.com/wjhuang88/talos/actions/runs/46601089209/job/142483839017) also failed in
  `runtime_host::cancellation_tests::running_shell_shutdown_waits_for_descendant_cleanup` before
  inspecting process state. The underlying causes were left unverified.
- Attempt 2: the Windows workspace, Windows Desktop, Linux Desktop, macOS Desktop, macOS language
  plugins, macOS workspace preflight, and aggregate result gates completed successfully. Logs for
  [Windows workspace](https://github.com/wjhuang88/talos/actions/runs/46601089209/job/142501022074),
  [Windows Desktop](https://github.com/wjhuang88/talos/actions/runs/46601089209/job/142501024904),
  [Linux Desktop](https://github.com/wjhuang88/talos/actions/runs/46601089209/job/142501025354),
  [macOS Desktop](https://github.com/wjhuang88/talos/actions/runs/46601089209/job/142501022055),
  [macOS language plugins](https://github.com/wjhuang88/talos/actions/runs/46601089209/job/142501024879),
  and [macOS workspace preflight](https://github.com/wjhuang88/talos/actions/runs/46601089209/job/142501025506)
  show those jobs completed successfully. The macOS Desktop log reports 118 tests passed; the
  Linux Desktop log also reports 118 passed. The Windows retry resolved the test failure for that
  attempt, without changing the original attempt-1 evidence.

These are observed results for #1090 only. They do not establish a general pass rate, prove
platform-wide assertion completeness, or turn the missing Linux workspace-wide lane into coverage.

### Feature-level interpretation

For each row, macOS and Windows workspace test commands select that package's
default closure. Feature selections named explicitly in a platform lane apply
only to the named command. A clippy or check invocation establishes compilation
coverage; only the corresponding test invocation establishes test-target execution.
For every declared feature without a named lane or default activation, transitive
activation and feature-specific assertion coverage are unknown on that platform.
Linux coverage outside the explicit Desktop and sandbox selections is unknown.
In particular, tools/search-integration-test, tools/image and runtime/language-provider
have no independently verified feature-specific assertion run in this audit.
