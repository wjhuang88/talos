# TEST-005-B native platform coverage

This document maps the 23 Cargo workspace members to declared features and the native CI lanes
that compile or execute them. It describes configured coverage separately from execution observed
in [#1090](https://github.com/wjhuang88/talos/pull/1090). A green workspace job is evidence that
the configured command completed on that runner; it is not evidence that every platform-specific
branch or assertion in every crate was exercised.

## Platform lanes

The source of configured commands and conditions is
[.github/workflows/ci.yml](../../.github/workflows/ci.yml). CI installs the pinned Rust 1.99.0
toolchain for its native validation jobs.

| Lane | Native coverage and configured commands | Applicability |
|---|---|---|
| macOS workspace preflight | `./scripts/release_preflight.sh` runs workspace formatting, check, Clippy, and tests, plus project validation. The lane also explicitly checks, lints, and tests `talos-runtime --features local-storage`, runs selected `talos-session` permission-denial coverage, CLI/TUI acceptance, and the dependency audit. | Full validation path; omitted when the trusted change classifier selects reduced documentation validation. |
| Windows workspace validation | `cargo fmt --all -- --check`; `cargo check --workspace --locked`; `cargo clippy --workspace --locked -- -D warnings`; `cargo test --workspace --locked --no-fail-fast -- --nocapture`. Adds selected `talos-tools` tests for `project-management` and `git`, Windows PowerShell/process tests, `talos-runtime --features shared-composition`, `talos-mcp` prepared Git pull coverage, and a CLI mock smoke. | Full validation path; omitted for reduced documentation validation. |
| Linux Desktop explicit feature | Installs native display/font libraries and Bubblewrap; runs `cargo test -p talos-sandbox --features bwrap_installed --locked`, then Clippy (`--all-targets`) and tests for `talos-desktop --features desktop-ui`. | Full validation path; this is not a Linux workspace-wide build or test lane. |
| macOS Desktop explicit feature | Clippy (`--all-targets`) and tests for `talos-desktop --features desktop-ui`. | Full validation path; omitted for reduced documentation validation. |
| Windows Desktop explicit feature | Clippy (`--all-targets`) and tests for `talos-desktop --features desktop-ui`. | Full validation path; omitted for reduced documentation validation. |
| Linux language bundle host checks | `scripts/validate_language_plugins.sh` downloads both pinned GitHub Release language packages with the built CLI into a disposable profile, checks direct CLI and TUI use, verifies guests with `talos-plugin` features `wasm` and `wasm,code-intelligence`, and runs installed-plugin tests for TUI, tools, and CLI with `plugin-acceptance`. | Full validation only. The dedicated suite now runs on Linux. |

Two Ubuntu jobs aggregate the results. `Format + Check + Clippy + Test` requires
the macOS preflight and, for full validation, the Linux language bundle checks
and macOS Desktop. `Windows Rust workspace` requires the applicable Windows jobs.
The gates, governance, change classification, remote reconciliation and Windows
installer fixture provide no additional crate-level execution coverage.

## Workspace crate and feature map

The “workspace lanes” column below refers to the macOS workspace preflight and Windows workspace
validation commands above. Both invoke workspace-wide checks/tests on their native runners.
Linux has no equivalent workspace-wide lane in the current workflow.

| Workspace crate | Declared features | Applicable native platform lanes |
|---|---|---|
| `talos-agent` | — | macOS and Windows workspace lanes |
| `talos-cli` | `plugin-acceptance` | macOS and Windows workspace lanes plus Linux language-plugin acceptance with `plugin-acceptance` |
| `talos-config` | — | macOS and Windows workspace lanes |
| `talos-conversation` | — | macOS and Windows workspace lanes |
| `talos-core` | — | macOS and Windows workspace lanes |
| `talos-dashboard` | — | macOS and Windows workspace lanes |
| `talos-desktop` | `default` (empty), `desktop-ui`, `visual-test` | macOS and Windows workspace lanes; explicit `desktop-ui` lanes on Linux, macOS, and Windows |
| `talos-evolution` | — | macOS and Windows workspace lanes |
| `talos-exploration` | — | macOS and Windows workspace lanes |
| `talos-mcp` | — | macOS and Windows workspace lanes; Windows prepared Git pull test |
| `talos-memory` | — | macOS and Windows workspace lanes |
| `talos-models` | — | macOS and Windows workspace lanes; retained as a workspace member but marked quarantined from the production dependency graph in `Cargo.toml` |
| `talos-permission` | — | macOS and Windows workspace lanes |
| `talos-plugin` | `code-intelligence`, `wasm` | macOS and Windows workspace lanes plus Linux guest verification with `wasm` and `wasm,code-intelligence` |
| `talos-provider` | — | macOS and Windows workspace lanes |
| `talos-rpc` | — | macOS and Windows workspace lanes |
| `talos-runtime` | `default` (empty), `language-provider`, `local-storage`, `shared-composition` | macOS and Windows workspace lanes; macOS explicitly validates `local-storage`; Windows explicitly tests `shared-composition` |
| `talos-sandbox` | `bwrap_installed` | macOS and Windows workspace lanes; Linux explicitly enables `bwrap_installed` with Bubblewrap installed |
| `talos-session` | `archive-compress-zstd`, `default` (`archive-compress-zstd`) | macOS and Windows workspace lanes |
| `talos-skill` | — | macOS and Windows workspace lanes |
| `talos-text` | `code-intelligence`, `wasm-provider` | macOS and Windows workspace lanes plus Linux language bundle checks with the related `talos-plugin` features |
| `talos-tools` | `code-intelligence`, `coding`, `default` (`file-read`, `search`), `document`, `file-read`, `file-write`, `git`, `image`, `network`, `plugin-acceptance`, `project-management`, `search-integration-test`, `shell` | macOS and Windows workspace lanes, Linux plugin acceptance and explicit Windows tests for `project-management` and `git` |
| `talos-tui` | `plugin-acceptance` | macOS and Windows workspace lanes plus Linux installed-language-plugin acceptance |

Cargo target-specific dependencies further constrain code by platform: `talos-sandbox` uses
`cfg(unix)` dependencies and a macOS-specific dependency; `talos-session` and `talos-tools` declare
both `cfg(unix)` and `cfg(windows)` dependencies. Native workspace runs compile and test only the
target-selected code, not both sides of those conditional branches on one runner.

## Conditional coverage and exclusions

- The trusted CI change classifier can choose reduced documentation validation. In that case the
  macOS preflight job runs only its reduced site/installer/classifier checks instead of full
  workspace validation, while workspace, Desktop, Windows, and language-plugin validation steps
  are skipped. A skipped lane is not execution evidence.
- `talos-desktop` declares `visual-test`, but the listed native lanes explicitly select
  `desktop-ui`; they do not enable `visual-test`.
- `bwrap_installed` is exercised only in the Linux Desktop lane, after Bubblewrap is installed. The
  macOS and Windows workspace commands do not establish that Linux Bubblewrap isolation path.
- Windows workspace test setup uses the `TALOS_TEST_CHECKPOINT_FIXTURE` selection. When set to
  `full`, it runs `session::tests::registered_model_checkpoint_discovers_admits_and_applies_through_actor`
  separately and passes `--skip` for that same test in the workspace run; when `compact`, it does
  not run the separate full-fixture invocation.
- Several Windows workflow steps are PR-specific (for example I324 probes) or diagnostic-only
  (the Linux diagnostic is restricted to PR #735). They are not general workspace coverage.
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
