# Talos

[![Release](https://github.com/wjhuang88/talos/actions/workflows/release.yml/badge.svg)](https://github.com/wjhuang88/talos/actions/workflows/release.yml)
[![Latest Release](https://img.shields.io/github/v/release/wjhuang88/talos)](https://github.com/wjhuang88/talos/releases)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.96%2B-orange)](https://www.rust-lang.org/)

[中文文档](README.zh-CN.md)

### SQLite migration (development candidate)

The SQLite upgrade candidate uses bundled SQLite 3.54.1 and rusqlite 0.43.
Rust consumers that directly use rusqlite errors must migrate to the same version;
recovery index operations now require a mutable index. See [ADR-106](docs/decisions/106-sqlite-native-upgrade-and-error-type-migration.md)
for API, data compatibility and rollback requirements. This breaking dependency-type
change requires the next minor release; it is not a 0.10 patch upgrade or an
instruction to rewrite existing session data. Native and installed-host acceptance
remain required before delivery.


### Process memory policy (I316 development)

Foreground shell output on Unix and Windows retains up to 1 MiB of raw bytes per stream,
reports truncation, and exposes an owner for process-group or Job cleanup confirmation.
It displays stdout followed by stderr; arrival ordering between streams is not retained.

Shell and `exec` accept optional `memory_limit_mib`, an integer from 64 to 65536
(1 MiB = 1048576 bytes); omission retains the 2048 MiB default policy. Exec steps
inherit the request value, with explicit per-step overrides in sequential,
parallel and pipeline modes. Limits apply to each process separately. Background
execution supports a single command, not compositions.

Unix uses virtual address-space limits (`RLIMIT_AS`), not RSS. Omitted limits are
best-effort; explicit setup failure refuses startup, including on macOS hosts
that reject the requested limit. Inherited hard limits are never raised. Windows
uses Job per-process committed-memory limits; default enforcement on Windows is
new and may reject commands previously allowed to allocate more than 2 GiB.
Neither mechanism is an aggregate process-tree quota. Tool output describes the
policy; it does not turn best-effort setup into proof of enforcement. Permissions
still apply to the full request. This development change requires next-minor API
migration and is not a 0.10 patch-release promise.

Talos is a Rust-native local coding agent for developers who want a safety-first runtime they can
inspect, extend, and operate from their own machine. It combines a terminal UI, provider adapters,
session history, built-in coding tools, explicit permissions, runtime Skills, MCP/RPC integration,
and project-governance support while keeping the default core local and auditable.

This workspace targets [`v0.12.0-preview.5`](docs/releases/v0.12.0-preview.5.md).
Drop images between words in a terminal draft. To try
[Computer](docs/reference/COMPUTER.md), select one application and approve
each operation separately. Computer stays off until you enable it.

The installers on `main` select the [latest stable release](https://github.com/wjhuang88/talos/releases/latest)
by default. To try the preview, first check [GitHub Releases](https://github.com/wjhuang88/talos/releases)
for your platform and use the [pinned install commands](#install). Older installer scripts
can select previews automatically. Review the [project status](#project-status) for planned work.

## Highlights

- **Local-first coding agent**: interactive TUI, inline mode, and print mode for scripts and smoke tests.
- **Configurable providers and models**: use the parameterless `/connect` and `/model` pickers to add an OpenAI- or Anthropic-compatible provider, discover its models, and switch the live session without command-string parsing.
- **Truthful provider progress**: model requests show `Connecting...` initially and
  `Reconnecting... (attempt n/m)` during provider-reported retry dispatch or backoff; the values
  come from typed provider events and do not change retry policy or infer progress from timers.
- **Vision attachments** support PNG, JPEG, GIF and WebP. [Drop a local image into a TUI draft](#inline-images-in-the-tui), use `/attach`, or pass `--attach` in print mode. Model capability, permission, format, size, pixel and replacement checks apply.
- **Safety-first tool runtime**: file writes, deletes, Git writes, shell execution, network actions, and MCP tools route through explicit permission boundaries.
- **Rust-native core**: workspace-oriented crates with minimal runtime assumptions and no Node/Python runtime dependency.
- **Embeddable Rust runtime**: an initial `talos-runtime` facade lets Rust projects construct a safe in-process agent runtime without depending on Talos CLI/TUI crates.
- **Auditable internals**: oversized memory, config, CLI/TUI, and agent compaction modules are split into focused Rust modules with behavior-preserving gates.
- **One ordered runtime flow**: TUI, inline, print, embedded, and RPC modes share the session actor's sequenced turn lifecycle; live text, thinking, and tool output preserve FIFO order.
- **Built-in coding tools**: file, search, edit, shell, symbol, directory tree, diff/stat, Git, HTTP request, and web search operations.
- **Explicit web search overrides (SEARCH-001-H)**: default search stays zero-key DuckDuckGo; Tavily and self-hosted SearXNG require an explicit `[search]` selection, with optional ordered fallback and retained `web_search` permissions. See the [SEARCH-001-H configuration, privacy and rollback guide](docs/reference/SEARCH-001-H-EXPLICIT-OVERRIDES.md).
- **Durable sessions and memory**: SQLite-backed session history, search, branch/fork support, export, semantic memory consolidation, and retention previews.
- **Progressive context**: runtime Skill discovery plus explicit Skill body/reference activation without dumping hidden content into visible history.
- **Request context budget**: the TUI shows `?` before admission evidence and `~N%` for the local request estimate, including tool definitions, safety margin and output reservation, not billing usage. Bounded recovery omits older complete tool exchanges from a request only, retaining instructions and the latest complete exchange; irreducible requests are rejected without replaying tools. Unreleased whole-request checkpoints preserve original Actor history; derived projections remain rebuildable and manual compaction is available in TUI/inline. Automatic attempts keep a visible preparation indicator while running; token estimates and bounded terminal reasons remain in the TUI display history without displaying checkpoint content. Large restored histories are packed by request budget within the existing bounded deadline. Summarization uses request-local short source identifiers that are restored and validated before installation. One oversized generated checkpoint may be shortened within the same deadline; incomplete responses are refused. A later model-submitted checkpoint receives its own preparation budget after source identity and live authority are revalidated. Eligible checkpoint sources can be located with `history_search` mode `source_search`, then read with `source_detail`, including sources beyond the initial text cache. Search covers bounded safe text projections; durable-history search references remain separate from checkpoint authority. The checkpoint replaces the eligible older prefix; the suffix starting at the tenth most recent user message remains unchanged and is excluded from checkpoint-source search.
- **Model-directed checkpoints (unreleased, partial)**: Runtime and CLI register `compact_context` and `history_search`. The model first discovers an opaque snapshot; compaction admission is followed by a separate final outcome, while bounded search/detail recover eligible original history without rerunning the original tool. Durable recovery requires supported local storage and permitted recovery projections; legacy unverified tool results may be unavailable. Unreleased CLI TLOG recovery binds the selected session in place and supports eligible user/assistant search/detail, revalidating the captured prefix after diagnostic appends. Legacy CLI tool results without recovery receipts remain unavailable. Legacy count-placeholder histories can restore and search original user/assistant records when exact archive overlap proves a unique order; ambiguous branches, conflicting records and missing sources are refused. Original parent IDs are retained, not repaired. Windows durable recovery/fork has an unmerged candidate with passing native workspace tests; full platform acceptance remains open. See [Runtime SDK contract](docs/reference/RUNTIME-SDK-CONTRACT.md) and [I313 acceptance status](docs/iterations/I313-model-checkpoint-history.md).
- **Extensible surface**: MCP tools, hooks, JSON-RPC, governance-aware project status, and explicit local read-only WASM packages are implemented; remote plugin distribution and browser control remain bounded separately.

Unreleased CLI startup history restoration uses cancellable bounded pages in TUI,
interactive and inline modes. Read failures now stop startup instead of silently
using empty history. Oversized individual records and malformed/unsupported sources
return errors; raw history is preserved. `/resume` and model switching also use
paged restoration; failed resume retains the active session. CLI fork stages
bounded raw-byte pages from the same captured history, with cleanup on cancellation;
it requires filesystem hard-link support. See the [startup compatibility limits](docs/reference/RUNTIME-SDK-CONTRACT.md#cli-startup-history-restoration-i313-candidate).

### TUI responsiveness (unreleased)

The TUI waits for input, output or a visible update instead of continuously
redrawing while idle. Git status refreshes asynchronously on filesystem changes,
with a 30-second reconciliation scan while native notifications are healthy. If
watch setup or delivery fails, it falls back to two-second polling and retries
watch setup. macOS currently retains two-second polling because the native
backend cannot enforce bounded registration. Changes are coalesced by the existing event loop. `Git ?` means no fresh
status is available, including a failed or timed-out scan. A stalled scan does not
block typing or create additional scan threads. For reproducible CPU, memory and
input-latency diagnostics, see [local development](docs/sop/LOCAL-DEV.md).

### TUI tool-result display (unreleased)

Tool-result lines that exceed the available terminal width end with `…` instead of
wrapping. Explicit newlines remain separate rows; summaries and head/tail previews
follow the same width limit. This affects display only: original tool results and
`/export` content remain unchanged. Tool-call arguments and chat messages retain
their existing wrapping behavior. The default Nord composer and user-message
background is slightly closer to the base color for a less prominent surface.

### TUI thinking and activity

Completed displayable thinking appears as a collapsed `Thinking` title in history.
Click the title to expand or collapse that entry; dragging selects text without
toggling it. Restored sessions start collapsed, and expansion does not change
stored messages or add reasoning to ordinary copy/export commands.

Live thinking shows a separate title and the total number of body display rows at
the current terminal width, with up to ten newest body rows below it. Resizing can
change the count without new model output. Wrapped ordinary and thinking history
retain the shared three-column continuation padding whenever width permits.

Tool activity is correlated by invocation ID, including concurrent same-name calls.
`requested` means complete arguments arrived, not that permission was granted or
execution began. `succeeded` and `failed` reflect structured results, not parsed
output text. Activity counts describe available arguments/results, not a process
output stream. Tool history remains separate from these transient status rows.
After a result enters history, its transient activity keeps only the status/count
title; the completed result body is not repeated below it.

These I279 changes passed native-terminal acceptance and first shipped in v0.10.0.

The current development candidate animates pending tool activity and keeps queued message
bodies visible in constrained-height layouts. Process summaries include the requested action,
job ID and read/wait bounds. Edit results use soft red/green backgrounds that cover wrapped
rows, including CJK text; raw stored results and exports remain unchanged.
Live native Todo results use producer-recorded status glyphs and active-item highlighting.
Multiline user text cannot create additional status tokens. Restored results without transient
metadata remain literal. Rust SDK callers should follow the
[I299 migration notes](docs/reference/I299-TODO-PRESENTATION-MIGRATION.md).

### Shared text semantics

`talos-text` exposes renderer-independent language IDs, highlight spans and streaming Markdown
block classification. The TUI consumes the shared classifier while retaining its own colors,
padding and progress wording. Oversized held blocks fall back to plain source; invalid highlight
ranges reject the entire result instead of displaying partially accepted coloring. Final partial
lines are flushed as source, not as progress labels, and CRLF line delimiters work across chunks.
The classifier's 200-line / 16-KiB hold limits exclude delimiters and do not limit an incoming
unfinished line in the TUI adapter.

Embedders can use `talos_text::stream::StreamBlockClassifier` with complete UTF-8 lines, and
`HighlightResult::validated_spans(source)` to validate source ranges before rendering. Callers
assemble incoming chunks and render the resulting semantic decisions. Default `talos-text`
does not load parsers or import TUI/Desktop types; the existing optional `code-intelligence`
adapter remains unchanged. These shared semantics first shipped in v0.10.0; this API
does not itself perform dynamic LanguageProvider loading or Bundle installation.

### Check and install language bundles

In this preview, [add the language you need](docs/reference/LANGUAGE-DOWNLOAD.md).
Each `add` command requests one versioned 0.3.0 preview from GitHub Releases and selects it for future CLI and TUI sessions.

```sh
talos bundle add rust
talos bundle add python
talos bundle list
```

Restart Talos. The first matching highlight or symbol query initializes the isolated WASM guest.
Both languages can be active together. Startup works offline. Use `--no-saved-languages` to skip them once
or `talos bundle remove python` to remove one direct download. Existing sessions keep their own bytes.
The guest can process matching source. This path relies on GitHub and your local profile.
It checks the package and ABI **without verifying the publisher**. No key setup, Python or external downloader is required.
Preview 2 lacks `bundle add`. Normal startup downloads no language packages.

Run [`talos diagnostics languages`](docs/reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#inspect-this-build)
to see file extensions, aliases used by the text library, available grammars and recognized download IDs.
Add `--json` for scripts. The command works offline without a project, model or configuration.
For example, the current build recognizes `.yaml` files but has no direct YAML grammar.

The [standalone Plugin Test Kit](crates/talos-plugin-testkit/README.md) checks explicit language
directories and portable `.tbnd` files. Use `validate` for static integrity checks
or `verify` to also probe each guest in the bounded WASM runtime. The
[official guest workspace](https://github.com/wjhuang88/talos-plugins) builds both languages.
The single distribution format is [TBND v1](docs/decisions/118-tbnd.md). Rebuild old ZIP
candidates from source and use a fresh test store. The [v0.12.0-preview.5 release](https://github.com/wjhuang88/talos/releases/tag/v0.12.0-preview.5) includes the standalone Kit.

For a native helper, run [`talos bundle inspect-native --target x86_64-unknown-linux-gnu demo.tbnd`](docs/reference/LOCAL-BUNDLES.md#inspect-a-native-file)
in the preview. It checks the file and every declared tool offline, without installing or
running them. The report leaves the publisher unverified.
To check a synthetic exchange offline, use [`talos bundle check-protocol --capability test.computer exchange.bin`](docs/reference/HELPER-PROTOCOL.md)
in this preview. The standalone Kit accepts the same recording.

To use [Computer in chat](docs/reference/COMPUTER.md#use-computer-in-chat), install this preview
and run `talos diagnostics computer` to identify the matching target. On Linux, Windows
x64 MSVC and both Mac architectures, select a trusted local package in ordinary TUI chat with
`/computer enable SHA256 PATH`. Use the absolute path and the independently checked digest of
that exact build. On Linux x86_64 or ARM64 musl and on Linux x86_64 GNU, enter
`/computer enable` to review the [matching GitHub download](docs/reference/COMPUTER.md#linux-downloads).
Talos checks the cached package again before each offline use. The download grants no access to
the desktop. Windows and macOS still require a trusted local build while the
[plugin team](https://github.com/wjhuang88/talos-plugins/blob/main/docs/tasks/computer-extraction.md) completes device checks and prepares those releases.
On macOS, Talos now [keeps the helper file until the process exits](docs/tasks/computer-macos-image-lifetime.md)
so it remains available during startup and window selection.

Choose one application and confirm the native program. It runs with your privileges. Each
operation requires a fresh decision. Use `/computer status` to inspect or `/computer disable`
to stop. The standalone command is `talos computer session --help`. Both entry points are off
by default. If a write receipt is lost, check the application
independently and confirm that the old helper has exited before `talos computer recover`.

For a [signed offline repository](docs/reference/OFFLINE-BUNDLES.md#store-a-native-bundle),
add `--native` to `bundle verify`, `install` or `rollback`. Talos picks the exact OS, CPU and ABI
of the running build. An approved install saves the intact archive without extracting or
starting programs. Use a separate private store for each target.

In the TUI, enter [`/language rust` or `/language python`](docs/reference/LANGUAGE-DOWNLOAD.md#ask-in-the-tui)
to inspect the current provider locally. With a clean default profile, press **E** to consider
the direct release and confirm the displayed installation to download it. Esc returns without accepting.

#### Existing signed commands

For an approved publisher, the panel shows both the package version
and the exact release URL before you go online. A renewed index can still offer the same
package. Review the signed details before you confirm installation.

Talos uses Rust libraries and the packaged WASM guest. You can use the Python language
package without a Python interpreter.

To [download one signed language](docs/reference/LANGUAGE-DOWNLOAD.md) in the preview, run
`talos bundle download rust --version 0.3.0 --source "$BASE" --root-sha256 "$PIN"`.
Use `python` with its own HTTPS repository and separately authenticated root for Python.
This first command requests signed metadata only. Review the exact offer before repeating
it with `--approve`. The host retrieves only the selected file and reuses verified local bytes.
To prefer a regional copy, put it in `--source`. You can include [one alternate](docs/reference/LANGUAGE-DOWNLOAD.md#choose-an-alternate)
with `--mirror "$ALTERNATE"` in both commands. Check both addresses and their order before approval.
Talos can switch once during a temporary outage. A verification failure stops the download.

For a published [GitHub Release](docs/reference/LANGUAGE-DOWNLOAD.md#use-github-releases),
use `--source github` with the exact version and independent root fingerprint. Talos follows
one verified asset redirect automatically. Omit `--mirror` on this route.
The [Rust](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-rust-v0.3.0) and
[Python](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-python-v0.3.0)
0.3.0 developer previews also support signed downloads. Use a separate private store with
`--root "$STORE"`. Confirm the initial root independently for each language and check
[expiration and renewal](docs/reference/LANGUAGE-DOWNLOAD.md#use-github-releases).
Startup does not fetch languages. Talos has no built-in production root.

If the publisher renews the index in a new release, this preview accepts
`--source github --release 0.3.1 --version 0.3.0` on `bundle download` to install the
exact 0.3.0 package from that 0.3.1 snapshot. Confirm the current release independently.
Preview 2 requires the tag and package versions to match.

Run `talos bundle refresh rust --source github --release "$RELEASE" --root-sha256 "$PIN"`
to [review a renewal or withdrawal](docs/reference/OFFLINE-BUNDLES.md#refresh-an-installed-language)
for an installed language. Choose the release containing the signed index. Review the effect on
saved choices before approving. The command fetches only metadata.

The preview supports [signed offline installation](docs/reference/OFFLINE-BUNDLES.md)
using `talos bundle verify`, `install`, `status` and `rollback`. Authenticate the initial root
fingerprint separately and review the exact operation before approving a change. Installed bundles
are inactive by default.

Run `talos bundle list` to [inspect local selections](docs/reference/LOCAL-BUNDLES.md) without
network access or a model. The TUI's `/plugins` shows the current session and local inventory.
The Settings panel in Desktop live mode lists only managed packages and their exclusions. Discovery cannot
activate a guest or authorize installation.

To [check an installed publisher offline](docs/reference/LOCAL-BUNDLES.md#check-the-publisher-offline),
run `talos bundle status talos-language-rust --publisher` or use `talos-language-python`.
This build ships with an empty publisher table. For `no_record`, verify the initial root
fingerprint and exact package digests with the author through an independent channel.

Maintainers can [review the two initial developer preview applications offline](docs/reference/OFFLINE-BUNDLES.md#review-a-preview-publisher-offline)
with the optional Rust example. Its private decisions leave installed trust and permissions unchanged.

Preview a [local exclusion](docs/reference/LOCAL-BUNDLES.md#record-exclusions)
with `talos bundle policy talos-language-rust disabled`. Review the destination, ID and change,
then repeat with `--approve SHA256` using the displayed digest. Use `removed` to remember a
removal decision without deleting files, or `clear` to lift the exclusion. Even if you clear
it before the next call, that language needs a fresh `bundle session` approval. The other
language keeps its approval. Upgrade every client using this store before approving the first
Rust or Python policy change, including one made by uninstall. Older clients reject the
entire [updated policy](docs/reference/LOCAL-BUNDLES.md#record-exclusions).

To [uninstall one managed Bundle](docs/reference/LOCAL-BUNDLES.md#uninstall-one-bundle), close
older hosts and run `talos bundle uninstall talos-language-rust`. Review all versions, byte
counts and loss of rollback before repeating with `--approve SHA256`. Live references block
removal. Trust, receipts and the exclusion survive. Reinstall and clearing the exclusion
each require separate approval.

To [use an installed language in one invocation](docs/reference/LOCAL-BUNDLES.md#choose-an-installed-language),
run `talos bundle session rust` or `talos bundle session python`. Check the publisher's initial
root independently and review the selected version and digests. The guest can receive matching
source for highlighting and symbol queries. Pass the reviewed `approval_sha256` for each choice,
for example `talos --tui --use-language rust="$RUST_SHA" --use-language python="$PYTHON_SHA"`.
Omit either flag to leave that language at its default. These flags apply to this invocation only.

The preview also lets you [remember a language](docs/reference/LOCAL-BUNDLES.md#remember-an-installed-language).
Upgrade every client sharing the default store first. Older readers reject the migrated record.
Preview `talos bundle prepare-choice rust` and repeat it with the reviewed `--approve SHA256`.
This only migrates the record. Separately preview and approve `talos bundle remember rust`.
Use `python` for a separate Python choice. Future CLI and TUI sessions across workspaces verify
each choice offline and send matching source to that guest on first highlight or symbol use.
Use `--no-saved-languages` to skip both choices for one invocation. Any `--plugin` or
`--use-language` also overrides all saved choices. Preview and approve `talos bundle forget rust`
to withdraw future use. Disable the package to stop calls in existing sessions.

For an embedded application, enable the optional [`managed-languages` SDK feature](docs/reference/RUNTIME-SDK-CONTRACT.md#installed-languages-in-one-runtime)
in a source build. Obtain a fresh decision for each language in this runtime. The SDK verifies
the private store offline and initializes each guest on its first permitted symbol query.
CLI and TUI saved choices apply only to those clients.

In [Desktop live mode](crates/talos-desktop/README.md#choose-installed-languages-for-a-task),
select installed Rust or Python packages before the first **Send** or before **Resume**.
Verify each publisher fingerprint and approve each package for that task. Tool permissions
still apply. The first permitted symbol query initializes the matching guest.

## Current Release Boundary

`v0.12.0-preview.5` is suitable for local developer use where the operator reviews tool actions and keeps
configuration local. It is not yet a remote multi-user service, marketplace runtime, browser
automation surface, or autonomous background daemon.

Available in this preview:

- TUI, inline, and print execution modes.
- Read-only loopback dashboard in TUI mode; successful startup shows the complete local URL as a
  copyable plain-text entry in the display-only TUI Logo region. It occupies one row at ordinary
  widths and wraps without truncation at narrow widths. Startup failures remain transient error
  notices. In a browser, `/`, `/status`, `/history`, `/governance`, `/config`, and `/extensions`
  share a light, compact Nord-derived read-only shell with keyboard-visible navigation, responsive
  layouts, and deterministic empty states. Explicit `Accept: text/html` selects the rendered
  representation for all five data routes; requests without explicit HTML acceptance keep the
  existing JSON/plain-text API. `/activity` adds a GET/read-only live workspace over bounded SSE:
  it shows the current Session/model/Turn, allowlisted semantic activity, authoritative usage, and
  a secondary filtered view of successfully written, re-redacted runtime logs. Prompt/message text,
  thinking/reasoning, approval arguments, raw tool inputs/results, credentials, and unknown event
  variants are not projected. Reconnect uses process-local IDs and bounded replay/reset; it is not
  durable Session history. The Dashboard UI is English-only even though the user
  documentation is bilingual. Dynamic content is HTML-escaped and redacted before presentation,
  and configuration remains masked. The server binds to `127.0.0.1` and registers no write/action
  route; the per-process bearer token is off by default. Set `[dashboard] loopback_only = false` to
  require the token; the Logo entry then shows the token-free base URL plus
  `authentication required` and never displays or logs the credential. The current TUI emits no
  terminal hyperlink escape sequence. The default loopback mode is the supported browser-live path;
  auth-required mode remains explicit-header-only and adds no browser token-delivery mechanism.
- Local provider configuration with masked secrets.
- Parameterless provider/model pickers, custom compatible-provider registration, bounded model discovery, and structured session switching.
- Explicit local-image attachments for catalog-confirmed vision-capable models, with exact-path authorization and safe history summaries. Anthropic-compatible wire behavior is covered by fixtures; live-provider validation depends on operator credentials.
- Built-in coding tools with permission gating.
- Session storage, search, cleanup, maintenance, memory consolidation, and exploration ingestion.
- Runtime Skills from `.talos/skills/`, `~/.talos/skills/`, inherited parent `.talos/skills/`, and shared `~/.agents/skills/` (enabled by default; set `[skills] discover_shared = false` to disable). Symbolic-link traversal remains disabled by default and is governed separately by `SkillDiscoveryPolicy`.
- MCP tools via stdio, SSE, and Streamable HTTP transports.
- Explicit local read-only WASM packages via repeatable `--plugin DIRECTORY`; packages remain
  confined, permission-wrapped, provenance-bearing, and absent unless selected by the operator.
- On-demand Rust and Python packages from GitHub Releases. `talos bundle add` selects a language
  for future sessions without verifying its publisher. Signed installations still require separate selection.
  Run `talos bundle list` for an offline inventory. The standalone Plugin Test Kit has its own assets.
- Initial Rust embedding facade in the `talos-runtime` crate.

Outside this preview:

- Stable 1.0 SDK guarantees for the embedded runtime facade.
- Remote web control, browser automation, web approvals, and web write/action routes.
- A plugin marketplace, unattended installation, automatic activation, host calls and write-capable plugins.
- PDF/Office document extraction beyond the current web/fetch foundations.
- Remote or P2P session control.

## Install

### Download A Release

Install the latest stable release on macOS or Linux:

```bash
curl -fsSL https://raw.githubusercontent.com/wjhuang88/talos/main/install/install.sh | sh
```

Install the latest stable Windows x86_64 release from PowerShell:

```powershell
iex (irm https://raw.githubusercontent.com/wjhuang88/talos/main/install/install.ps1)
```

To install the preview, confirm the tag and archive on [GitHub Releases](https://github.com/wjhuang88/talos/releases)
and set the full tag explicitly. Back up `~/.talos` and any separate bundle store first.

```bash
curl -fsSL https://raw.githubusercontent.com/wjhuang88/talos/main/install/install.sh \
  | TALOS_VERSION=v0.12.0-preview.5 sh
~/.talos/bin/talos --version
```

```powershell
$env:TALOS_VERSION = 'v0.12.0-preview.5'
iex (irm https://raw.githubusercontent.com/wjhuang88/talos/main/install/install.ps1)
& "$env:USERPROFILE\.talos\bin\talos.exe" --version
Remove-Item Env:TALOS_VERSION
```

The installer replaces the executable. It does not roll back configuration or session data.
`TALOS_INSTALL_DIR` changes only the binary location. Use a separate test store or upgrade
all clients sharing a store before changing policy, saving a language choice or installing
a native package. Older clients may reject the new records. Preserve trust and revocation
history. To return to stable, clear `TALOS_VERSION` and run the default command again.
A missing tag or platform archive stops installation.

Installers live under `install/` because they are user-facing release entrypoints. Development and
governance scripts live under `scripts/`; the old `scripts/install.*` paths are intentionally not
kept after the pre-1.0 installer layout cleanup.

Or download the archive for your platform from
[GitHub Releases](https://github.com/wjhuang88/talos/releases), then unpack it:

```bash
tar -xzf talos-aarch64-darwin.tar.gz
chmod +x talos
./talos --help
```

Published archive names:

| Platform | Archive |
|---|---|
| Linux x86_64 | `talos-x86_64-linux.tar.gz` |
| Linux ARM64 | `talos-aarch64-linux.tar.gz` |
| macOS Intel | `talos-x86_64-darwin.tar.gz` |
| macOS Apple Silicon | `talos-aarch64-darwin.tar.gz` |
| Windows x86_64 | `talos-x86_64-windows.zip` |

Windows ARM64 artifacts are not published yet.

### Cargo Install Status

Cargo installs the latest stable version by default.

```bash
cargo install talos-cli --bin talos --locked
```

To try this preview after it appears on [crates.io](https://crates.io/crates/talos-cli), pin the exact version.
The standalone Kit is optional.

```bash
cargo install talos-cli --bin talos --locked --version '=0.12.0-preview.5'
cargo install talos-plugin-testkit --locked --version '=0.12.0-preview.5'
```

To install from a local checkout, run the following command.

```bash
cargo install --path crates/talos-cli --bin talos --locked
```

### First-Run Setup

When you start Talos without a model configured, the TUI opens with a model
picker instead of failing. Choose a model to get started. If the provider
needs credentials, Talos shows instructions for setting the API key.

To skip the wizard in CI or non-interactive environments:

```bash
talos --no-init -p "summarize this repo"
```

### Configuration Management

View and edit configuration without hand-editing TOML:

```bash
talos --config-list                          # print all settings (secrets masked)
talos --config-get model                     # get a single value
talos --config-set model=claude-sonnet-4-20250514  # set and persist
talos --config-set providers.anthropic.api_key_env=ANTHROPIC_API_KEY

# Subcommand form (equivalent to the flags above):
talos config list                                # print all settings (secrets masked)
talos config get model                           # get a single value
talos config set model claude-sonnet-4-20250514  # set and persist
talos config set auto.enabled false               # disable bounded auto-assistance attempts

# Remove a provider entry or clear a credential (--confirm required):
talos config unset providers.my-gateway --confirm             # remove entire custom provider
talos config unset providers.anthropic --confirm              # clear builtin provider credentials
talos config unset providers.my-gateway.api_key --confirm     # clear only the API key
```

`config unset` removes a `[providers.<name>]` entry or clears a single `api_key`
field. Without `--confirm`, the command refuses to modify config and the file is
left byte-identical. Removing a custom provider deletes it entirely; removing a
builtin-backed provider (e.g. `anthropic`) clears the user-saved credential and
overrides but the provider remains available via the builtin catalog. Removing
the active provider does not crash — the next session start or `/model` re-opens
the model picker. Environment variables you set yourself are never touched.

The `[auto] enabled` setting defaults to `true` as an attempted bounded-assistance mode, never an
unconditional permission. `/auto`, `/auto on`, and `/auto off` inspect or override the active
session without writing configuration or transcript state.

In the unreleased rolling-history candidate, built-in approval reviewers receive up to eight
previous judgments from the same live resolver/session: sanitized tool/review context, available
public effect summaries and decision points, and correlated fallback outcomes. History is held
in memory only, with at most 1024 serialized bytes per entry and 8192 bytes per envelope. Older
entries are removed when the current review's payload budget needs room; current evidence is
never truncated to fit history. A prior approval cannot override policy or authorize another call.
`/auto on`, resolver replacement and permission-session rotation discard prior history for new
requests. A reset cannot retract a request already constructed or sent to a provider.

Human choices are distinguished from legacy-host choices with unknown attribution, unavailable
approval surfaces and cancelled requests. The candidate uses correlated TUI requests that expire
on session changes, transport closure or cancellation of the TUI run. Full platform and integrated
acceptance remain pending; this is not a released completion claim. See the
[approval-history task](docs/tasks/auto-approval-rolling-history.md) for remaining acceptance.

With an interactive approval surface, registered built-in `delay`, `schedule`, and
`cancel_scheduled_task` requests can receive one-time model approval after review of
their exact arguments and current user intent. Scheduling may create recurring model
work; approval does not authorize tools called by future messages. Explicit Deny or
mandatory-human rules remain authoritative. Uncertain, failed, oversized or stale
reviews return to human approval. This support does not extend to caller-supplied
tools with matching names.

Set `[auto] locale = "zh-CN"` to choose the presentation locale for model explanations and human
decision points. Supported tags use `language[-Script][-REGION]` (for example `zh-Hans-CN`
or `en-001`); POSIX encoding/modifier suffixes are accepted and discarded. This bounded subset
rejects variants, extensions, malformed tails, and tags longer than 64 ASCII bytes. Invalid or
empty values fall back to valid `LC_ALL`, then valid `LANG`, then `en-US`. Locale is session-scoped and presentation-only: it never
changes Allow/Ask/Deny semantics, request digests, permission authority, or the bounded prompt's
transcript scope. Short, code-only, mixed, and unsupported observations retain the configured fallback.
Detection reuses derived digests, language and confidence for the most recent eight bounded user
messages. The cache retains no transcript text and resets on permission-session rotation; each
snapshot recomputes votes from its current window rather than accumulating repeated observations.
Delayed observations from older permission-session generations cannot reset newer language evidence.
Technical failures use fixed, content-free prompts in the configured fallback locale, independently
of detected history. Chinese (`zh`) and Japanese (`ja`) fixed copy is available; other locales use
English for these prompts. Diagnostic reason codes and permission decisions remain unchanged.

Native Git Checkout approvals show the operation, repository, branch, current
inspection/execution stage and effects. Both approval shortcuts are labelled as
single-use for this operation; full evidence is optional under `d`, with
`PageUp` / `PageDown` navigation. Approving inspection does not authorize the
later checkout stage or new effects. Other large approval scopes retain compact
counts and require complete detail display before reusable approval. Exact grants
and stale-source checks are unchanged. Approval owns paging and hides the input
cursor; closed requests are dismissed with an expiry/cancellation notice.

On terminals reporting key repeat/release events, pending repeated actions are
coalesced before redraw and discarded when the corresponding release arrives.
Independent key presses remain intact. Terminals without release reporting cannot
reliably distinguish auto-repeat from separate presses.

When auto assistance evaluates a shell approval request, the configured model receives a bounded
copy of the exact command as untrusted data plus structural risk facts, the current user instruction,
canonical workspace/cwd bindings, environment variable names and an opaque environment digest. A
configured or explicit `Ask` rule retains human confirmation even after model assessment. A valid high-confidence `read_only` result
may admit that one invocation only. Mutating, network, privileged, ambiguous, secret-bearing,
malformed, timed-out, or stale requests remain human-required or denied by the authoritative
permission and sandbox gates. The assessor has no tools, never sees raw environment values or
secret-like assignments, and cannot create a permanent grant.

Referenced local scripts can contribute complete bounded snapshots from the managed workspace;
missing, oversized, sensitive or unresolved dependencies are identified rather than silently
truncated. Mutable file snapshots do not authorize later execution. Such requests remain human-owned,
even if the model suggests approval. Approval panels show bounded model-reported effects and decision
points when available; failed or invalid assessment is explicitly distinguished from a risk verdict.

Auto review failures distinguish timeout, request/stream failure, incomplete response and byte-limit
exhaustion in the TUI. Local logs retain session/request correlation, safe failure categories and
timing; bounded-response failures include byte counters, while invalid JSON includes category and
line/column, never the raw review, prompt, command or provider error. The provider's 4096-token
generation limit is separate from the local review's 16 KiB combined text/reasoning byte budget.
Failures still require human approval; diagnostics do not authorize execution.
CLI/TUI success notices explicitly say when the model allowed a request once and
identify assessed Git commands, file mutations, network requests or other tool
invocations without displaying review payloads or provider identifiers.

GLM-5.3 Auto reviews explicitly request `thinking.type = enabled` and `reasoning_effort = low`:
this model cannot disable thinking. This request-local setting does not change conversation
reasoning or other auxiliary decisions. Interactive CLI/TUI Auto reviews no longer impose an
eight-second timer or a thirty-second resolver ceiling; they use the enclosing permission
request's remaining budget. Provider transport/idle limits, cancellation, output limits and
final permission validation still apply. Other models retain their existing bounded-decision
request shape; GLM-specific parameters are not sent to them.

Auto assistance requires an explicitly supplied interactive permission context and resolver
(Goal and interactive CLI/TUI supply these). Default headless CLI, embedded Runtime and
standalone MCP compositions keep their fail-closed behavior for unresolved `Ask` decisions;
enabling `auto` in config does not silently grant those surfaces model authority. MCP embedders
can supply a session-owned pipeline using `McpPermissionGate::with_pipeline`. Retained native
Git command review additionally requires `with_user_intent` from the current user turn, a fresh
gate for that turn, and production builtin registration. Configuration discovery still requires
host approval; missing intent, Headless context and explicit Ask/Deny cannot acquire model
authorization. Same-name external replacements cannot supply native Auto command evidence.
This MCP route covers retained Git command evidence, complete-image retained edit/delete
mutation review, ordinary HTTP/fetch, and registered `bash`/`powershell`/`exec` invocation review.
Command review binds exact arguments, implementation configuration, resolved execution directories
and the tool-owned starting directory; admission is consumed once before execution. Replaced
registrations cannot supply mutation or command evidence, and changed execution configuration
or directories refuse execution after review. Retained `save_url` replacement separately reviews
producer-owned capture configuration before downloading, then the complete before/after image
before writing. Capture refusal prevents download; write refusal preserves the destination after
an authorized download. Search and other protected prepared-network tools retain their dedicated
admission path. Disabling auto returns interactive surfaces to
human approval and headless surfaces to denial.

Session-owned `process(cancel)` can receive one-use Auto approval to stop the exact
background job named by the user. Review binds its job ID, cancellation resource,
current intent and permission session; it never approves starting another process.
Opaque IDs do not describe job contents: ambiguous target or interruption effects
require human review. Cancellation may interrupt writes/network activity and does
not undo completed effects. Unknown jobs and externally replaced registrations do
not gain this Auto route; explicit Deny and mandatory-human policy remain authoritative.

Product-owned `bash`/`powershell`, `exec`, `fetch_url` and ordinary `http_request` requests can
receive one-use Auto approval for the initial invocation. Each HTTP 302 from
`fetch_url`, `http_request` or `save_url` pauses before the next request, even on the
same site. Review the two origins, method and file effect. The prompt hides paths and
queries. Decline unexpected changes. Choosing **Always approve** on this prompt covers
only this hop. Closing the prompt, timing out or having no interactive handler stops
the redirect before the request or file write. The standard readline REPL has no HTTP tools.
[Official package downloads](docs/decisions/138-github-bundle-delivery.md) handle their own redirects.

`fetch_url` uses the configured redirect limit even with a custom timeout. Its body
reader retains up to one extra byte to detect truncation. Transport buffers can be larger.
Review binds the exact arguments, current intent, implementation configuration and
starting directory identity where applicable. Commands may run other programs,
change files and access the network; HTTP may follow redirects and inherited proxies.
This approval does not isolate every affected path or destination or provide rollback.
An Exec step may create a later step's directory; unresolved initial directories are
explicitly disclosed for review. Explicit Deny, mandatory-human rules and incompatible
fine-grained restrictions still take precedence. Uncertain, sensitive, oversized or
stale requests fall back to human approval (or denial without an interactive resolver).
External tools do not gain this route through matching names. WebSearch and tools
requiring prepared-network authority retain their separate admission and cannot
fall back to ordinary HTTP approval.

Product-owned new-file `write` requests now send the exact bounded contents and current
user intent to a separate tool-free Auto review. The existing direct-workspace-child,
text-file and atomic-create capability restrictions remain. The complete review payload
must fit 16 KiB; secret-like or oversized input requires human approval. A matching
high-confidence decision permits that invocation once. Custom assessors must implement
`assess_builtin_invocation` to support this path; the default is unsupported.

Registered native string and snapshot-anchored `edit` requests with `retain_backup=true` can receive
one-use Auto approval after review of the complete captured original and replacement,
exact arguments and user intent. The complete encoded review must fit 16 KiB;
oversized or secret-like content requires human approval. Execution refuses a changed
original and retains a recovery receipt on success. Anchored edits reuse existing
anchor/overlap validation and recheck the snapshot before execution. Custom assessors must implement
`assess_file_mutation`; the default is unsupported. Registered native text-file
`delete` with `retain_backup=true` uses the same complete-original review and refuses
deletion if the captured bytes have changed. Binary files remain eligible for human
approved recoverable deletion, but not this text review. Auto approval of directory
deletion and mutations without retained backups is not implemented.

## Development

### Build From Source

Requirements:

- Rust 1.96 or newer
- Cargo

```bash
cargo build --locked --release -p talos-cli
./target/release/talos --help
```

### Repeated tool failures

By default, the third consecutive equivalent failure tells the model how many attempts
failed, why and what to try next. An identical retry receives feedback without running the
tool again. The model can change the arguments or choose another permitted tool in the
same turn. Success or a new turn clears the streak. Repeated successful calls still have
their own pause rule. Each additional model request can cost time and tokens. Press
`Esc` in the TUI to interrupt the turn.

Browser and desktop tools that require the original private arguments keep their own
result format. Talos cannot compare those requests using their public placeholders,
so this feedback rule skips them.

Embedding hosts can pass a positive `std::num::NonZeroU32` to
`RuntimeBuilder::tool_failure_threshold` or `Agent::with_tool_failure_threshold`.

### Embedded Durable Runtime Session

An embedding host can keep Talos model history in a host-selected directory without using
`~/.talos`. The host persists only its stable logical ID; Talos maps it to a UUID-named TLOG and
keeps the binding/index under the supplied directory.

```rust
use std::sync::Arc;
use talos_runtime::RuntimeBuilder;
use talos_session::SessionManager;

let manager = SessionManager::with_dir(app_data_dir.join("messages"));
let session = manager.create_or_open_session("assistant:account-uuid")?;
let runtime = RuntimeBuilder::new()
    .provider(provider)
    .durable_session(session)
    .build()?;
```

When the pending-submission sidecar is absent, startup recovery treats it as an empty inbox
without creating directories or a database. A durable structured submission still creates its
journal before acknowledgement; existing journals retain their recovery and error checks.
Paths containing `..` conservatively retain the original database/directory initialization.

Durable runtime turns are finalized atomically with a Success, Error, or Cancelled outcome.
Rebuilding with the same external ID restores model context automatically. When an error or
interruption follows a completed tool exchange, Talos retains the latest closed, display-safe
prefix exactly once and records that the turn did not complete normally; cancellation before any
persistable fact records only hidden outcome evidence. The transcript excludes unfinished
assistant fragments, raw provider responses, private tool data, and authentication material; host
UI state, approval audits, artifacts, and provider conversation IDs remain host-owned.

To build all release artifacts locally:

```bash
./build.sh
```

The multi-platform build writes archives and checksums to `dist/`.

## Configure A Provider

Talos reads configuration from `~/.talos/config.toml`. Secrets can be stored
inline (`api_key`) or via environment variables (`api_key_env`). Inline keys
are persisted in the config file (chmod 600 recommended) and masked in all
display output (`talos config list`, `talos config get`, debug logs). See
[ADR-023](docs/decisions/023-inline-api-key-boundary.md) for the full boundary.

Anthropic example (env-var mode):

```toml
provider = "anthropic"
model = "claude-sonnet-4-20250514"

[providers.anthropic]
api_key_env = "ANTHROPIC_API_KEY"
```

Anthropic example (inline key):

```toml
provider = "anthropic"
model = "claude-sonnet-4-20250514"

[providers.anthropic]
api_key = "sk-ant-..."
```

OpenAI-compatible gateway example:

```toml
provider = "my-gateway"
model = "your-model"

[providers.my-gateway]
protocol = "openai-chat"
base_url = "https://your-gateway.example.com/v1"
api_key_env = "OPENAI_COMPAT_API_KEY"

[providers.my-gateway.models.your-model]
context_limit = 202752
output_limit = 4096
```

The unreleased I311 candidate adds catalog-assisted custom-model capabilities and explicit
negative overrides. See [capability inference and Rust migration](docs/reference/MODEL-CAPABILITY-INFERENCE.md)
for precedence, endpoint uncertainty and current delivery status.

Talos also supports `protocol = "openai-responses"` at provider or model scope. Official OpenAI
uses Responses when the protocol is omitted and support is confirmed; unconfirmed gateways retain
Chat. An explicit `openai-chat` override provides rollback, with no automatic cross-protocol retry.
The model picker and catalog browser show the effective protocol and its source. See
[wire-protocol configuration and migration](docs/reference/PROVIDER-PROTOCOLS.md) for precedence,
model overrides and the required pre-1.0 minor public-enum migration.

In this preview, [Chat Completions](docs/reference/PROVIDER-PROTOCOLS.md#chat-completions-tool-calls)
keeps a tool's ID and name when a later argument fragment sends empty placeholders.
Gateways must supply an index on every fragment of parallel calls.

For a model hosted at a different HTTP API root, set
`providers.<provider>.models.<model>.base_url` alongside its explicit `protocol`.
The model connection overrides the provider root; HTTPS and loopback HTTP are supported.

For public GitHub Copilot, use a Copilot-authorized static token (not an Anthropic API key).
The packaged provider advertises `GITHUB_TOKEN` to connection setup. Manual TOML must name the
credential source explicitly. Configure a model-level Messages override as follows:

```toml
provider = "github-copilot"
model = "claude-sonnet-4.6"

[providers.github-copilot]
api_key_env = "COPILOT_GITHUB_TOKEN"

[providers.github-copilot.models."claude-sonnet-4.6"]
protocol = "anthropic-messages"
```

The public Copilot connection uses Bearer authentication and truthful Talos attribution. Talos does
not perform OAuth login, token exchange/refresh or enterprise endpoint discovery; subscription,
token scopes and model/integration access remain service-side decisions. See the
[Copilot credential contract](docs/reference/PROVIDER-PROTOCOLS.md#public-github-copilot-static-credentials).

Set the matching environment variable before starting Talos:

```bash
export ANTHROPIC_API_KEY="..."
```


The unreleased Gemini implementation candidate (#838) supports `google-gemini` with an
explicit AI Studio or Vertex authentication profile, including Native, Compat and TalosStrict
browser tools with live-session-only signed replay. Only the exact `google/gemini-2.5-flash` and
`google-vertex/gemini-2.5-flash` catalog pairs infer this wire with matching profiles and unchanged
endpoints; explicit protocol overrides win. Final acceptance remains pending. Configuration examples, ADC discovery and migration limits are in the
[Gemini transport guide](docs/reference/PROVIDER-PROTOCOLS.md#explicit-gemini-transports-unreleased-implementation-candidate).

The Azure implementation candidate (I323 / #914) supports explicit `azure-openai` profiles,
per-model Chat/Responses selection and deployment aliases. V1 supports both bodies; explicit dated
deployment mode supports Chat only. Choose an API key or a supplied Entra token environment
variable, read at dispatch without automatic login or refresh. See the
[protocol guide](docs/reference/PROVIDER-PROTOCOLS.md) and
[SDK migration contract](docs/reference/RUNTIME-SDK-CONTRACT.md).
Full acceptance remains pending; no live Azure service validation or release is claimed.

The Bedrock development branch supports ConverseStream with an explicit `amazon-bedrock` protocol. Set `AWS_REGION` and supply AWS environment credentials to the Talos process. See the [Bedrock configuration example](docs/reference/PROVIDER-PROTOCOLS.md#amazon-bedrock-conversestream).

A frozen Azure catalog audit permits Responses inference for 22 exact packaged model pairs with a valid explicit v1 resource profile; explicit protocol and body choices win.

## Run Talos

Start the interactive TUI in the current directory:

```bash
talos "inspect this repository"
```

Run a one-shot prompt in print mode:

```bash
talos -p "summarize this repository"
```

If the provider reaches its output-token limit, Talos preserves the partial answer and prints an explicit truncation warning. Unsupported terminal reasons, transport failures, and streams that close without a protocol terminal signal fail instead of being reported as normal completion. See [`docs/reference/PROVIDER-TERMINAL-OUTCOMES.md`](docs/reference/PROVIDER-TERMINAL-OUTCOMES.md).

In the interactive TUI, a model request starts with `Connecting...`. Built-in OpenAI-compatible
and Anthropic providers replace it with `Reconnecting... (attempt n/m)` during an actual bounded
retry, using the provider's configured retry ordinal and ceiling. The activity is transient and
clears on content, failure, cancellation, or completion; providers that do not implement typed
progress retain the compatible static `Connecting...` display. A fast retry still leaves the
initial `Connecting...` phase visible for one activity frame before the truthful reconnect state.

You can enter steering while a TUI turn is running. After a complete tool batch, the Session
can insert one durably accepted user batch before the next model request in that same turn.
Insertion confirms that the input entered the continuation context; cancellation can still
prevent that next model request from being sent.
Inputs retain their FIFO order; an input accepted after that boundary waits for a later eligible
boundary. Streaming text and running tools are not interrupted. If no tool boundary remains,
pending input follows the existing next-turn behavior. Model errors and cancellation preserve
already injected input in the completed transcript prefix and do not replay that input as a new
turn; unstarted durable input follows the existing pause/resume rules.

Attach one or more local images to a print-mode prompt (requires a vision-capable model):

```bash
talos -p "describe these screenshots" --attach shot-1.png --attach shot-2.png
# shorthand: -a
talos -p "describe this" -a diagram.png
```

`--attach` enforces the same fail-closed capability gate, MIME/byte/pixel
limits, decoder panic containment, and TOCTOU guard as the TUI `/attach`
flow. `--attach` is refused before any file read when the active model's
catalog metadata does not confirm `image_input = true`. `--attach` is
print-mode-only; TUI and inline modes reject it with a pointer to the
`/attach` slash command.

Choose a workspace explicitly:

```bash
talos --workspace /path/to/project "analyze the current architecture"
```

Use the mock provider for deterministic local smoke tests:

```bash
talos -p --mock "/mock-request summarize this repository"
```

### Validation Plans

Preview the commands Talos expects for a validation profile without running them:

```bash
talos validate plan --profile workspace
talos validate plan --profile i076
talos validate plan --profile governance --json
```

The validation plan surface is read-only. It lists required checks and missing prerequisites, but it
does not execute commands, install dependencies, edit files, push, publish, or tag releases.

Execute an allowlisted validation profile and emit evidence:

```bash
talos validate run --profile governance --json
talos validate run --profile workspace
```

Validation execution accepts only built-in profiles. Each evidence record includes the command,
exit status and bounded stdout/stderr summaries. Cargo checks may run build scripts,
download dependencies and write build artifacts; run mode is not read-only.
Profile allowlisting is not a permission grant. Arbitrary commands and release
operations are not exposed by this interface. Each host check has a fixed 15-minute
deadline and a 2 MiB limit per output stream. Cargo tests use quiet progress output;
output overflow, timeout and unconfirmed cleanup remain failures, even if partial
output is available. Evidence summaries are bounded separately.

The model tools `agile_summary` and `validate_project` were delivered in I315. Use the summary for explicit progress/backlog requests or task-relevant
governance questions, not ordinary chat or repeated unchanged status refreshes.
A governance manifest or any two canonical Board/iteration-index/backlog files
enable summary discovery, including small or Planned projects. The built-in `validate_project` tool uses the same governance markers. It accepts `mode: plan|run` and an optional `profile: governance`. Both modes process governance metadata within the runtime. Missing prerequisites are reported, not created to enable discovery.

### Permission Preflight

Preview permission scopes for expected long-task tool operations without executing tools or
installing permission authority:

```bash
talos permissions preflight \
  --operation 'bash={"command":"cat Cargo.toml"}' \
  --operation 'bash={"command":"cargo test approval"}'

talos permissions preflight --json \
  --operation 'bash={"command":"rm generated.txt"}'
```

The preflight packet uses the real tool permission profile and the same compiler used by approval
surfaces. It shows the reusable Session scope that would be offered later: file writes remain exact
paths, safe shell operations may reuse an audited template descriptor, and high-risk shell commands
remain exact. Preflight neither executes a tool nor installs a grant. Configured deny rules always
win.

### Governance Mutation Preview

Preview a bounded governance owner-doc update before writing it:

```bash
talos governance iteration-record preview \
  --iteration I096 \
  --date 2026-07-04 \
  --record-type validation \
  --record "Recorded validation evidence."
```

Apply the same mutation only after reviewing the preview:

```bash
talos governance iteration-record write \
  --iteration I096 \
  --date 2026-07-04 \
  --record-type validation \
  --record "Recorded validation evidence." \
  --confirm-preview
```

The write path is intentionally narrow: it appends a row to the selected iteration owner doc and
runs governance validation after the write. If validation fails, the file is rolled back.

### Manage Local Storage

Check local storage usage (read-only):

```bash
talos storage status
```

Preview sessions that would be cleaned up (dry-run, no deletion):

```bash
talos storage cleanup --max-sessions 20
talos storage cleanup --max-age-days 30 --workspace /path/to/project
```

Delete old sessions with explicit apply and active-session protection:

```bash
talos storage cleanup --apply --max-age-days 90 --protect-session <active-uuid>
```

Run SQLite maintenance:

```bash
talos storage maintenance --checkpoint --vacuum --reconcile
```

### Memory

Consolidate session episodes into semantic memory:

```bash
talos memory consolidate --session <session-uuid>
talos memory consolidate                  # latest workspace session
```

Check memory store status (counts and sizes, no content exposed):

```bash
talos memory status
```

Preview memory retention candidates (dry-run, no deletion):

```bash
talos memory retention --min-confidence 0.5
talos memory retention --max-age-days 90 --unreinforced-only
```

### Exploration Library

Ingest local files into a searchable research library:

```bash
talos explore ingest --file README.md --title "Project README"
```

Search ingested sources:

```bash
talos explore search --query "session management" --limit 10
```

List packaged model metadata without dumping the full catalog by default:

```bash
talos --available-models
talos --available-models --available-models-filter openai/gpt-4
talos --available-models --available-models-all
talos --available-models-browser
```

Model rows are printed as `provider/model` to avoid ambiguity. `--available-models` stays bounded
for scripts and diagnostics; use `--available-models-browser` in a real terminal for a scrollable
catalog view with `j/k`, arrows, `g/G`, `/` search, `Enter` selection/setup, and `q` quit.

### Interactive Commands

In the interactive TUI, type `/` at the start of the composer to open the command menu. Continue
typing to filter commands and use `Up`/`Down` to move the selection. `Enter` runs commands that do
not need inline arguments and fills the composer for commands that need more input. `Tab` always
completes the selected command into the composer. `Backspace` edits the filter and `Esc` closes the
menu without clearing the composer. Use `/help` to list the commands available in the current
session.

The composer wraps long input to the terminal width. `Shift+Enter` inserts a newline while bare
`Enter` submits. Talos probes for the progressive keyboard protocol before enabling complete
modified-key reporting; `Ctrl+J` is the portable newline fallback for terminals or multiplexers
that do not support the protocol.

A turn can continue past 50 tool calls. If the same tool succeeds 20 times in a
row with identical arguments, Talos pauses before the 21st call. Using another
tool or changing the arguments starts a new count. For example, after 20 reads
of file A, reading file B lets the next read of A start at one. A new turn
also starts fresh. Repeated failures have [separate feedback](#repeated-tool-failures).

Alternating calls can keep a turn running and consume time, memory and paid
model requests. Press `Esc` to request cancellation. Permissions, tool timeouts
and context limits still apply.

`Ctrl+C` clears the composer locally. With an empty idle composer, press `Ctrl+C`
twice to exit Talos. A graceful exit restores terminal input and display modes. If Talos is unavoidably hard
killed and the shell remains in a raw or mouse-reporting state, run `reset` or open a fresh terminal.

If you type a message while the model is still processing, it queues automatically and is sent
FIFO after the current turn completes. The TUI shows a compact preview of queued messages
above the composer (up to 6 lines; longer queues show a `+N more` summary). Accepted input remains visible until it appears in history or its matching submission
resolves; acknowledgement alone does not hide it. When space permits, the queue reserves
a body row even during long live output. A completed shaded user block is separated from
live output by an unshaded blank row while following the latest output. Very short terminals
prioritize required controls and the composer over optional spacing. If `Esc` cancels the active turn, already-accepted queued input becomes the
next turn in the same session automatically. Model/provider switching remains blocked until that
queued input is accepted by the session and the queue is drained.
An idle first submission dispatches directly and does not show the queued-message hint.

Use `/model` to switch among models whose providers are already configured. The picker
uses **three-level navigation**: Level 1 lists recent models (when available, persisted
at `~/.talos/recent_models.json`) and providers; selecting a provider enters Level 2,
which lists that provider's models; selecting a model with declared invocation variants
(for example `high-reasoning` or `low-reasoning` on reasoning-capable models) enters
Level 3 to pick a variant, while selecting a variant-less model switches immediately.
`Esc` closes the picker at any level. Both `/model` and `/connect` are **strict
no-argument commands**: typing `/model gpt-4o` or `/connect openai` does not switch a
model or start credential setup — it shows a brief correction and opens the relevant
picker so you can search and select from the panel. Use `/connect` to add or update
provider credentials. `/connect` shows provider setup choices from the
packaged offline `models.toml`, asks for an API key, then offers an optional custom endpoint
(`base_url`) for gateway-compatible providers. Standard providers whose catalog metadata supplies a
default endpoint submit after the API key without prompting for a URL; custom providers (or any row
without a built-in endpoint) still require a non-empty `base_url`. The `/connect` picker also has an
**Add custom provider** entry that opens a cancel-safe wizard: enter a provider name (1–64 char
slug), choose a protocol (`openai-chat`, `openai-responses` or `anthropic-messages`), enter an HTTPS base URL (HTTP only
for loopback), enter an API key (masked), and confirm. The wizard saves all fields as one atomic
config update — cancellation or any validation error leaves your existing config unchanged. A fresh
install does not need a manual catalog initialization step: Talos does not create a runtime
`catalog.db` for model metadata. Model/provider metadata updates are build-time only through
`BUILD_MODELS=1`; the legacy `--import-models` flag is kept as a no-op compatibility notice.

Talos uses gix 0.90.0 for local repository inspection and uses prepared, permission-gated
Add/Commit, Checkout, Push and Pull operations for Git changes. With Auto assistance enabled,
each built-in operation has separate command review evidence and can receive one-invocation
approval. Review binds the retained executable, arguments, working directory and environment;
changed evidence requires fresh authorization. Approval authorizes the whole command and its
disclosed transitive effects, including configured hooks and helpers; it does not promise per-path
or endpoint confinement. Uncertain or unavailable model assessment falls back to human approval.
Explicit Deny and human-only policy remain binding. Conflicts and failures may leave partial Git
effects; Talos does not automatically reset or repair them. Direct mutation calls without a
prepared authorization plan are refused.

This gix upgrade does not remove the host Git dependency: admitted mutation and transport paths
still invoke Git for native behavior, and some configuration discovery also depends on Git. No
removal date is established. T7/I300 is complete at #735; broader built-in Auto behavior remains
active in I308/T8. See the [I300 migration inventory](docs/reference/I300-GIT-AUTHORIZATION-MIGRATION.md)
and [GIT-001](docs/backlog/active/GIT-001-embedded-git-tools.md) for the remaining operation
boundary.

On the tested Git for Windows build, default `git://` Push hangs even outside
Talos. Explicit repository configuration `git config sendpack.sideband false`
completes the tested transfer. Talos preserves your configuration and does not
automatically apply this workaround. A timeout can leave partial remote effects.
The candidate's nonrecursive checkout can replace a nonempty submodule directory
only after discovering its entries and obtaining explicit deletion permission for
each one, including untracked files and Unix FIFO/socket entries. Effective
configuration sources remain protected; symbolic links and unsupported special
entries are refused. Failures can leave partial Git effects.
Direct mutation calls without the prepared authorization plan are refused.
Admitted execution keeps automatic maintenance in the
foreground (`maintenance.autoDetach=false`, `gc.autoDetach=false`) so maintenance
shares the invocation lifetime; maintenance work is not disabled.

## Built-In Capabilities

Talos ships with built-in tools for common coding-agent work:

- Files and directories: `read`, `write`, `edit`, `delete`, `ls`, `tree`, `glob`
- Search and inspection: `grep`, `diff`, `stat`
- Code intelligence: `find_symbol`, `find_references`, `list_symbols`, `list_imports`
- Git: `git_status`, `git_diff`, `git_log`, `git_show`, `git_branch_list`, `git_add`, `git_commit`, `git_push`, `git_pull`, `git_checkout`

`diff` displays old and new file line numbers beside each comparison row. A blank
number means that row does not exist on that side (an insertion or deletion).
`edit` previews label removed fragments with their original file line numbers and
inserted fragments with their resulting file line numbers. Multiple anchored edits
account for earlier line insertions/deletions; long edit previews explicitly report omission.

Structured `git_checkout` and `git_commit` verify tracked file contents with streaming
SHA-256 evidence rather than retaining complete file bodies. Their tracked-source scan
is bounded to 4096 entries and 1 GiB of regular-file content per capture; content changes
still invalidate prepared operations. Recursive `git_add` and Git configuration/ref
snapshots retain their separate limits. Exceeding a scan budget does not execute the operation.
Auxiliary attribute/ignore paths share unchanged ancestor identity evidence within an
operation; each target still requires its own Read admission. Failures identify the
affected path and validation stage.
- Network: `fetch_url` (bounded URL context — public pages, HTML extraction, JSON), `http_request` (advanced HTTP/API inspection — custom methods/headers/bodies, disclosed on demand via continuation), `save_url` (download URL to local file — dual network+write permission), `web_search` (DuckDuckGo + Tavily + SearXNG + Wikipedia)

`http_request` stops reading the response once its body limit is exceeded (64 KiB
by default). Truncated responses report a lower bound on the received size;
the remaining body is not downloaded to calculate a total.

`save_url` stops retaining the download when its 10 MiB body limit is exceeded,
before writing the destination. For an existing regular file, `retain_backup: true`
enables a recoverable atomic overwrite (2 MiB maximum before and after).
It requires destination Read permission in addition to Network and Write.
Registered recoverable saves first admit Network and Read to capture the original
and download without writing. A fresh Read/Write approval then covers the retained
replacement; it does not download again. Complete UTF-8 before/after images are
available to the file review pipeline; binary images retain human approval.
For registered built-in recoverable saves, Auto can review the download stage
and then separately review complete text replacement images. Explicit Deny and
human-only rules remain authoritative; uncertain, binary, sensitive or incomplete
evidence requires the normal approval fallback. Saves without `retain_backup`
and recovery restoration do not gain model Auto approval through this route.
Relative destinations use the permission workspace, and changed targets or
contents are refused.
Use the returned `recovery_id` with the same `destination` to restore; supply a
`url` string for schema compatibility, but restoration ignores it and requires
only Read and Write. Recovery is available in the same tool instance for 15 minutes,
subject to a 64-record/16 MiB backup budget. It refuses changed destination content,
another path or instance, and already-consumed receipts. Backups are not durable
across restarts. This option does not create automatic download approval or promise
rollback of arbitrary network effects; default saves retain their overwrite behavior.
The shared replacement primitive checks content before an atomic rename; another
process can still race between that check and rename.
- Document extraction: `document_extract` (read-only bounded text extraction from local text/HTML/JSON/CSV/Markdown/XML files)
- Image reading: `read_image` (model-invoked image read for vision-capable models; validates PNG/JPEG/GIF/WebP through shared ingestion; exact-path authorization; returns a safe summary and a one-shot provider continuation artifact per ADR-051; only presented when the active model's catalog metadata confirms `image_input = true`)
- Process execution: `exec` (argv-only single process, no shell parsing), plus the
  permission-gated platform shell escape hatch: `bash` through `sh -c` on Unix and `powershell`
  through `powershell.exe -NoProfile -NonInteractive` on Windows. Command tools are
  non-interactive: stdin is closed unless an `exec` pipe supplies data, and Unix children are
  detached from the TUI controlling terminal, so password prompts fail instead of reading from
  the composer. On Windows, each `exec` or PowerShell launch skips inherited private
  entries such as `=ExitCode` and keeps drive directories such as `=C:`. Talos leaves
  the parent environment intact and rejects malformed `exec` environment overrides.
  In the development build, when the Windows host has no attached console, Talos
  requests no console window for foreground and background command tools. Existing
  consoles and pseudoconsoles keep their normal behavior. Programs can still open
  their own windows. [Desktop focus verification is pending](docs/iterations/I384-windows-console-visibility.md).
- Session planning: `todo_create`, `todo_update_status`, `todo_update`, `todo_delete`,
  `todo_add_dependency`, `todo_remove_dependency`, `todo_query` (session-scoped todo state)
- Session scheduling: `delay` (schedule a one-shot delayed follow-up message; session-scoped, dies on process exit; Execute/Ask permission), `schedule` (schedule a recurring follow-up at a bounded interval 5–3600s; MissedTickBehavior::Delay, no catch-up burst; Execute/Ask permission), `list_scheduled_tasks` (read-only list of active scheduled tasks; shows task ID, kind, and timing only — does not expose message content; Read/Allow), `cancel_scheduled_task` (cancel a scheduled task by ID; Execute/Ask permission)

The default prompt asks models to prefer built-in tools and use shell commands as a fallback when a
native tool cannot cover the task. It also emphasizes accuracy over approval: do not flatter,
fabricate citations, or hide uncertainty when evidence is missing.

In normal CLI/TUI/inline composition, `read` gives the active model compact two-hex line anchors
backed by a bounded in-memory file snapshot. `edit` can use that snapshot for stale-read-resistant
atomic line edits while retaining its legacy string-replacement input. Snapshot handles and hashes
are transient model coordination data: they are omitted from hooks, approval presentation, visible
history, exports, transcripts, and TLOG. Display/history retain ordinary sanitized file content; a
resumed or rebuilt Runtime must read the file again, and every write still passes the current
permission policy.

For long files, `read` returns complete lines within a 4,000-byte preview. When you see
`[continue read {...}]`, use the same path and copy the returned fields. The zero-based
`offset` advances by the lines actually shown. A long line may take several fragments.
Each gives a UTF-8 byte range and has no edit anchor. Follow `byte_offset` within that
line. If the path or contents change, read again to get a fresh revision.

For foreground `exec`, `bash` and `powershell`, look for `read_command_output` at the end
of the preview. Use its reference and byte offset to inspect retained text in the same
turn. Each page checks both the reader and the original command permissions. Reading a
page never runs the command. The oldest entries expire first at eight results or 4 MiB
per turn, including command details. Ending or cancelling the turn clears the cache.
The session keeps a preview and omits retrieved pages. Bytes lost during capture are
unavailable. Narrow searches and request smaller HTTP or document results when prompted.
Each additional page uses context in the next model request. When optional shell
compression is enabled, oversized results still show both streams. A missing exit code
can mean the process ended by signal. A timeout is reported separately.

For an existing-file edit, add `"retain_backup": true` to retain the original contents.
The result returns a `recovery_id`; restore with
`{"path":"src/example.rs","recovery_id":"<returned-id>"}` through the same `edit`
tool instance and current Write permission. Restoration refuses a different path or
contents changed since the edit and consumes the ID after success. Backups expire after
15 minutes, disappear on tool/runtime replacement or shutdown, and are limited to 2 MiB
per file (both before and after an edit), 16 MiB and 64 records per instance.
Backup capture also requires Read permission. A full store refuses the edit before mutation.
This restores file contents only, not historical metadata, deleted files or directories;
it is not durable recovery or protection against concurrent external writers.

For a single regular-file deletion, `delete` also accepts `"retain_backup": true`.
It requires Read permission for backup capture as well as Write permission for deletion.
Use the returned ID with `{"path":"file.txt","recovery_id":"<returned-id>"}` on the
same `delete` instance to restore under current Write permission. Restoration creates the
file exclusively and refuses to overwrite any recreated file or link. The same memory,
size and expiry limits apply; directories cannot be backed up. This restores bytes and
basic permissions, not ownership, ACLs or timestamps. Failures can leave a partially
restored file; inspect the reported effect before retrying. It does not provide isolation
from concurrent external path replacement or make destructive operations Auto-eligible.

In CLI/TUI/inline modes, ordinary built-in workspace read/write/edit operations are allowed by
default. Explicit Ask/Deny and sensitive-path restrictions retain precedence. External paths use
the existing permission pipeline: eligible automatic review may approve; otherwise interactive
modes ask the operator. Approval covers the selected operation and normalized path, and works
with the CLI's atomic file creator. Headless modes cannot invent human approval.

In interactive Sessions, successful foreground literal commands such as
`git worktree add -b feature ../feature` or `git worktree add --detach ../check HEAD`
register only the created root in that Session. The host owns directory creation and verifies
Git metadata and directory identities; sibling worktrees and the parent directory gain no
access. Resume revalidates the persisted receipt. Replacement or invalid metadata revokes
membership and old approvals; a fresh external-path approval remains possible.

Registration currently recognizes `git worktree add [-b branch|--detach] path [startpoint]`;
without `-b`/`--detach`, an explicit startpoint is required. Arguments may use simple quotes.
Dynamic/compound commands, background execution and sandbox-dispatched shell commands retain
normal execution/authorization and do not mint a host creation receipt. The command's ordinary
execution approval is still required. SDK users opt into product defaults and Session binding;
print mode has no durable Session binding. Registered-root searches use bounded capability traversal and never follow paths outside
the held root. Grep skips hidden entries, `target` and `node_modules`; it currently does not
apply `.gitignore` filtering. Glob includes directory and hidden-entry matches.

Approval choices are explicit authority classes. Approve once is consumed by one official adapter
invocation and is never stored. Always approve creates an in-memory grant for the active Talos
Session only; it is not written into permission policy or session history, does not survive
new/resume/fork/runtime replacement, and never overrides a configured deny. A different path, tool
provenance, provider identity, or uncovered permission facet still requires approval.

Approval outcomes in the TUI retain the associated tool name, and the temporary `Calling tools...`
compatibility marker is held until a real structured tool call is confirmed. Direct result or
approval events without a matching call keep the marker visible rather than creating a false
correlation.

Load a confined local read-only plugin package explicitly:

```bash
talos --plugin /path/to/plugin-package
```

Repeat `--plugin` for multiple packages. `/plugins` reports the packages that successfully loaded
and their registered capabilities. The preview also reports managed files independently of this flag.

With a source build and two trusted [development directories](https://github.com/wjhuang88/talos-plugins/blob/90697170abd34de8a2866a201301fe59e409de86/README.md#build-the-language-guests), try

```bash
talos --tui --plugin /path/to/rust --plugin /path/to/python
talos --print --plugin /path/to/rust --plugin /path/to/python "List symbols in this project"
```

The TUI, print, piped input, inline and RPC use the same selection for their four symbol
tools. The TUI also uses it for highlighting. Either order works. Choose one package per
canonical language. Other languages keep their built-ins. If a selected provider stops or
fails, the affected query may be unavailable and TUI code blocks may display as plain text.
For built-in defaults, omit `--plugin` and `--use-language` and add `--no-saved-languages`.
See [examples and recovery](docs/reference/LANGUAGE-PROVIDER-DISTRIBUTION.md).

An optional versioned declaration connects a package's existing WASM tools to the offline
capability registry (see `crates/talos-plugin/tests/fixtures/capability-demo`):

```toml
[capability_provider]
schema_version = 1
provider_id = "example.answer"
version = "2.0.0"

[[capability_provider.capabilities]]
id = "example.answer.value"
version = "1.0.0"
tool = "answer" # must name an existing [[tools]] entry
```

Capability versions describe their contract independently of the provider version. Parsing and
initialization do not publish availability or run guest start functions. Explicit CLI loading
activates the validated package; the existing permission and presentation policies still apply.
Legacy manifests need no edits: tools receive internal version-1 capability identities, preserving
their original public tool names and provenance. Invalid explicit declarations fail closed.

Embedders use `talos_plugin::lifecycle::PluginLifecycle` with one shared `CapabilityRegistry`.
The legacy `load_read_only_wasm_package` API remains for old packages and rejects explicit
`capability_provider` declarations with guidance to use the lifecycle API.
`stop()` withdraws only that registration and rejects calls through retained tool handles. Calls
admitted before stop may finish under the existing WASM fuel/timeout bounds; trap, timeout or
cancellation stops the affected Plugin. Dropping all controller/tool handles also withdraws it.
Stopped handles may remain in the host tool inventory but cannot execute; hosts may rebuild their
tool registry to remove presentation entries. MCP/helper/remote/built-in declarations do not gain
an executable adapter through this API. No installation, automatic discovery or new host calls
are provided.

## Inline images in the TUI

Select a model with confirmed image input. In an idle chat, place the cursor
between two words and drop an image or paste its local path by itself. You can
keep typing while `[Checking]` is visible. External files require permission for
the exact path. When the colored label appears, press Enter to send.

For example, `Compare [Image #1] with [Image #2]` sends the two images between
the words. Left and Right step over a label. Backspace and Delete remove one
image and renumber the rest. Ctrl+C clears the draft. You can also send just
images. The limits are four images, 20 MiB each and 50 MiB combined, including
any previously attached clipboard or `/attach` images. Those follow the draft.

Use an absolute path, a path relative to the Talos workspace, or a local
`file:///` URI. Quote paths containing spaces or escape the spaces with a
backslash. You can paste several paths at once. If one is a network share
path such as `//server/image.png`, Talos rejects the whole batch.

Talos recognizes the terminal's
bracketed paste event. If dropping a file only types characters, use
`/attach <path>`. Typing a path, pasting prose containing a path and typing
`[Image #1]` all produce ordinary text. Commands and credential fields do
not trigger a drop.

If a dropped file changes or disappears before Enter, Talos stops the send,
reports the problem and removes the affected images. The provider also checks
the files when building the request. After a model or session change or a
refused submission, drop the images again. Talos preserves newer input. Press
Up to recall earlier text. Reopened history shows the numbered labels in order.
It never reattaches files from labels.

## TUI Text Selection

In the interactive TUI, drag with the primary mouse button to select any visible cells, including
partial transcript lines, tool output, panels, composer text, and the status row. Releasing the
button copies the highlighted text through the same clipboard backends used by `/copy`; no Shift
modifier is required. Dragging at the top or bottom of the history viewport scrolls history while
extending the selection. Terminal resize clamps the selection to the resized frame instead of
clearing it. Selection reads only the rendered frame and never exposes hidden transcript, tool, or
credential data.

Keyboard PageUp/PageDown and Ctrl+Home/Ctrl+End remain the reliable history-navigation controls.
Ctrl+Down also returns to the latest history and resumes following new output. While history is
scrolled away from the bottom, the tips row shows this shortcut; transient notifications take
precedence until they clear. Esc retains its existing cancellation and panel behavior.
`/copy last` and `/copy all` remain available for semantic message/transcript copies.

Markdown tables wrap long values within their columns. At very narrow widths, each row displays as labelled fields.

## Slash Commands

Type `/` in the TUI to access these commands. The Skill commands are also available in inline
mode.

| Command | Description |
|---|---|
| `/help` | Show available commands |
| `/quit`, `/exit` | Exit Talos |
| `/status` | Show session info (model, token usage) |
| `/compact` | Unreleased TUI/inline: compact model context without rewriting original history; active turns defer until a complete tool-batch boundary or turn completion |
| `/auto`, `/auto on`, `/auto off` | Show or change bounded auto-assistance for this session only |
| `/plugins` | Show loaded plugins, registered capabilities and local Bundle diagnostics |
| `/mcp` | Show MCP server status and observed tool provenance |
| `/skills` | List available runtime skills and active state |
| `/skills activate <name>` | Activate one Skill body for subsequent provider requests |
| `/skills reference <path>` | Load a bounded reference file for the active Skill |
| `/copy last` | Copy the last assistant message to clipboard |
| `/copy all` | Copy the full transcript to clipboard |
| `/export <path>` | Export transcript to a file (permission-gated) |
| `/computer enable`, `/computer status`, `/computer disable` | Select one local application, inspect or stop Computer in this chat |
| `/new` | Start a fresh session (preserves old session) |
| `/resume` | List other non-empty resumable workspace sessions; `/resume <N>` selects by number, while `/resume <UUID>` accepts only an entry from the same filtered workspace list |
| `/fork` | Fork the active session (clones history into a child session) |
| `/delete` | Open the session picker (excluding the active session); choose a row to remove it |
| `/model` | Open the model picker — three-level navigation: Level 1 lists Recent (≤5 most-recently-used models, persisted) and providers; selecting a provider enters Level 2 (that provider's models); selecting a model with declared variants enters Level 3 (variant list), while variant-less models switch immediately; `Esc` closes the picker. No-argument only: `/model gpt-4o` shows a correction and opens the picker |
| `/connect` | Open the provider picker to connect a new provider (credential and optional custom endpoint/`base_url`). No-argument only: `/connect openai` shows a correction and opens the picker |
| `/todo`, `/todo list`, `/todo show <id>`, `/todo stats`, `/todo export [json|markdown]` | View or export active-session todos (read-only) |
| `/todo delete <id> --confirm` | Delete a session todo item by short-ID or full UUID; requires `--confirm` |
| `/hooks` | Show configured hook diagnostics (declared paths, presence, validation status) without executing hooks |
| `/agile [status]` | Show read-only governance status: board disposition, open iterations, manifest, and Rust validation findings |
| `/attach <path>` | Attach a local image (PNG/JPEG/GIF/WebP) to the next message. Validates file type, size, MIME, and pixel dimensions before attachment. Requires a vision-capable model — `/attach` is rejected before any file read when the active model's `image_input` capability is `Unknown` or `Unsupported`. Use `/attachments` to list queued images and `/detach <index\|all>` to remove one |
| `/attachments` (`/imgs`) | List pending image attachments with their index, byte size, and MIME type. Attachments are queued for the next user submit |
| `/detach <index\|all>` | Remove a pending image attachment by 1-based index, or clear all pending attachments with `all`. The status line reflects the new count immediately |

In the TUI, command completion closes when you start typing arguments. You can type
`/detach all` or `/detach 1` directly and press Enter; Tab completion is optional.
Enter and Tab never activate a hidden item when the menu has no matching results.

## Skills

Talos discovers `SKILL.md` files at session startup and injects Level 0 metadata
(skill name, description, and triggers) into the system prompt before the first
model turn.

In YAML frontmatter, `name` and `description` are required. `triggers` is optional: omitting it has
the same result as `triggers: []`. Explicit empty and non-empty lists retain their existing
behavior, and malformed scalar, mapping, or mapping-entry shapes are rejected as YAML parse errors.
Skill authors should write trigger entries as strings; Talos preserves the YAML scalar coercion
behavior accepted by earlier releases.

Skill search paths, in priority order:

- `.talos/skills/` in the active workspace
- `~/.talos/skills/`
- parent `.talos/skills/` directories up to the Git root
- `~/.agents/skills/` (shared, enabled by default; set `[skills] discover_shared = false` to disable)

Talos application configuration defaults to shared discovery. Low-level `SkillLoader`
constructors do not implicitly opt embedders into HOME-based shared discovery unless the
caller passes the application configuration. Symbolic-link following remains disabled by
default; linked targets are controlled separately by `SkillDiscoveryPolicy`.

Use `/skills` in the TUI or inline mode to list runtime-discovered skills. Use
`/skills activate <name>` to explicitly load one Skill body into provider
context for subsequent turns. After a Skill is active, use
`/skills reference <relative-path>` to load a bounded reference file from that
Skill directory.

Activated Skill bodies and references are added to provider context only. Talos
does not print the full content into scrollback command output or transcript
history, and reference paths must stay inside the active Skill directory.

### Skills in embedded runtimes

`RuntimeBuilder::skill_index` injects **Level 0 only** (name and description); the model does not
see `SKILL.md` bodies or reference files from it. Embedders have two ways to deliver more:

- **Host activation**: build bounded content with `RuntimeSkillActivation` (same format and budgets
  as `/skills activate` and `/skills reference`) and call `RuntimeHandle::set_skill_context` before
  `submit`; `clear_skill_context` removes it. Changes are rejected with a `SessionEvent::Error`
  while a turn is active, and the context is not stored in durable sessions.
- **Model-initiated reads (opt-in)**: `RuntimeBuilder::skill_read_tool(skills)` registers a
  read-only `skill_read` tool for one or more bound skills. It returns the `SKILL.md` body and file
  list, or a skill-relative `reference` file, in 48 KiB chunks with `offset` continuation. Reads
  reject absolute paths, `..`, symbolic links leaving the skill directory, non-UTF-8 files and
  files over 2 MiB. Results are normal tool results (kept in history) and do not change the system
  prompt. A caller-registered tool named `skill_read` takes precedence, so a custom implementation
  can be removed after switching to the built-in one.

`SkillManager::load_reference` applies the same confinement and size checks.

## MCP Tools

Configure MCP servers in `~/.talos/config.toml`. Talos supports four transport types: `stdio`
(local process), `sse` (legacy HTTP/SSE), `streamable_http` (Streamable HTTP), and `http` (alias
for `streamable_http`).

Local stdio:

```toml
[[mcp.servers]]
name = "filesystem"
transport = "stdio"
command = "/path/to/mcp-server"
args = ["/path/to/workspace"]
env = {}
```

Embedding hosts can opt into supervised stdio with
`talos_mcp::client::transport::McpTransport::connect_supervised_stdio`. Start the service under
a host supervisor, then pass its async stdout and stdin and an owned cleanup guard to the
constructor. Talos initializes MCP and returns a transport for use with `McpDispatcher`.
Failed, timed-out and cancelled initialization release the guard. After connection, the last
transport or dispatcher reference releases it.

The guard must request cleanup without blocking or panicking. The host observes service exit and
starts the same cleanup even when a caller retains the connection. The host defines the cleanup
deadline, reports failures and confirms completion if the application needs to wait for it.
On macOS, a cooperative service and its helpers can each enroll in a private host lifetime channel
and exit when that channel closes, including helpers in other process groups. Use a supervisor with
verified ownership over all required descendants when a service or helper cannot cooperate.
Configured `stdio` launches supervise only the direct child.

Streamable HTTP (recommended for remote servers):

```toml
[[mcp.servers]]
name = "remote-streamable"
transport = "streamable_http"
url = "https://mcp.example.com/mcp"
auth_token_env = "REMOTE_MCP_TOKEN"   # sends Authorization: Bearer $REMOTE_MCP_TOKEN
```

Legacy SSE:

```toml
[[mcp.servers]]
name = "remote-sse"
transport = "sse"
url = "https://mcp.example.com/sse"
# sse_post_url is optional; auto-discovered from the endpoint event when omitted
auth_token_env = "REMOTE_MCP_TOKEN"
```

Auth examples prefer `auth_token_env` or `authorization_env` over inline secrets. `auth_token_env`
sends `Authorization: Bearer <token>`; `authorization_env` sends the full `Authorization` header
value. The `headers` field accepts non-secret HTTP headers.

Talos starts configured servers and discovers their tools before the first model turn in TUI,
print, inline, interactive, and RPC modes. Tool names use the
`mcp:<server>:<tool>` form. Read-only annotations are honored; other MCP tools use the normal
approval path and are denied when interactive approval is unavailable. Startup failures are
reported without aborting the session, and each MCP request has a bounded timeout. Per-server
remote startup failures do not affect other servers. Use `/mcp`
in the TUI to inspect the startup connection snapshot and observed tool provenance.

The MCP tool set is fixed for the lifetime of a session so the model-visible tool definitions and
prompt cache prefix remain stable. Restart the session after changing MCP configuration.
Streamable HTTP resumable sessions and long-lived server-to-client notification channels are not
yet supported.

For source builds, use an MCP server that supports the `initialize` handshake through
`2025-11-25`. Earlier supported versions can still be negotiated. A peer that requires
the `2026-07-28` lifecycle needs a separate protocol migration. If a server returns malformed
HTTP data, Talos reports a transport failure or HTTP status without copying the body into
the diagnostic.

## Embedding Talos In Rust

Version 0.10.1 adds a single-direct-Talos-dependency SDK: custom providers,
tools, permission rules, sandbox adapters and typed events can import their canonical
types from `talos_runtime`. These additive paths first ship in `0.10.1`.
The source `quickstart` example implements a local provider using only the facade;
other examples may use optional `talos-provider` mock conveniences. Existing origin-crate
imports remain compatible. See [I280 migration](docs/reference/I280-RUNTIME-FACADE-MIGRATION.md).

Rust applications can depend on the `talos-runtime` crate to embed the core agent loop without
linking Talos CLI or TUI crates. The initial pre-1.0 facade exposes `RuntimeBuilder` and
`RuntimeHandle` for provider/tool injection, typed event streaming, interruption, shutdown, and
explicit request previews. Embedders can also provide approval handlers and customize or append the
runtime system prompt through `RuntimeBuilder`.

`RuntimeBuilder::session_todo_tools(sessions_dir, session_id)` constructs the native Todo group
for an explicit session while retaining its built-in identity. It grants no permissions;
registering a replacement through `.tool()` never transfers built-in identity to that replacement.

Runtime shutdown is bounded and shareable. `RuntimeHandle::shutdown_controller()` returns a
cloneable shutdown-only controller; `ShutdownOptions` selects `FinishCurrent` or `Interrupt` under
one total monotonic deadline, and every caller receives the same redacted `ShutdownReport`. Once the
shutdown fence closes, new SDK submissions return typed `RuntimeClosing` without enqueueing. The
existing consuming `RuntimeHandle::shutdown()` remains available and returns
`ShutdownIncomplete` instead of reporting incomplete cleanup as success.

A durable Session remains exclusive through turn finalization and ordered cleanup.
After successful shutdown you can immediately try to reopen it. Another process may win
that race. A cancelled turn alone does not release the Session. If a worker still holds
the lease or the runtime cannot verify unlock, `ShutdownReport::actor()` returns
`ShutdownActorOutcome::LeaseReleaseFailed` and `is_complete()` is false. After a crash,
OS cleanup may wait for inherited file handles to close.

When the pending journal is genuinely absent, pausing unstarted work during shutdown returns zero
without initializing SQLite or creating its parent directories. This is an operation snapshot; later
admission by another store instance remains durable, and Running records keep their existing state.

After actor-owned durable reconciliation, shutdown runs a build-time frozen set of Talos-owned
resource finalizers once in fixed order under the same total deadline. `ShutdownReport::finalizers()`
contains only fixed identifiers and typed outcomes; arbitrary embedder callbacks and caller-provided
report text are not supported. The default composition includes background job cleanup.

Registered tools are permission-wrapped by default. In headless embedding, unresolved `Ask`
decisions are denied unless the embedder supplies policy or an approval handler. `AlwaysApprove`
from an SDK handler installs only an in-memory grant owned by that `RuntimeHandle`; each new runtime
starts with an empty grant store, and current policy denies are rechecked before every admission.

Source consumers implementing an opt-in prepared network tool must use the complete scoped
approval callback; the legacy argument-only SDK default denies this new scope. The
[network carrier migration](docs/reference/SEARCH-001-C-NETWORK-CARRIER-MIGRATION.md) documents
the additive API, exact endpoint binding and wrapper obligations. The staged
[controlled direct transport](docs/reference/SEARCH-001-C-CONTROLLED-TRANSPORT.md) has local
HTTP/TLS/SNI, limited CONNECT and bounded form POST evidence; broader proxy, ambient configuration and protocol
gates remain before default search activation.
This SEARCH-001-C infrastructure stage does not activate a new default search transport or release.

This is not a stable 1.0 SDK guarantee yet. The public embedding surface is `talos-runtime`
plus the protocol and trait types it re-exports from `talos-core`; lower-level `talos-agent`
constructors remain implementation surface unless documented otherwise.

`talos-runtime` is available on crates.io, including version `0.10.1`. Check
`cargo info talos-runtime` for available versions before updating an SDK dependency.
New registry versions follow GitHub release publication. See
[RUNTIME-SDK-CONTRACT](docs/reference/RUNTIME-SDK-CONTRACT.md) and the
[historical publish gate packet](docs/reference/PUBLISH-GATE-PACKET-2026-07-02.md).

Direct source consumers of `talos-tools` get local `file-read` and `search` capabilities by
default. Enable individual Cargo features for write, document, shell, Git, network, image, or code
intelligence support. The Talos CLI explicitly enables `coding`, so the normal workspace
`cargo build` and `cargo run -p talos-cli` product tool inventory remains unchanged.

## Safety Model

- Read-only workspace tools can run without approval.
- File writes, deletes, Git writes, and shell execution are routed through permissions.
- External file paths require an exact interactive authorization; unresolved headless requests are denied.
- Tool display focuses on key arguments instead of raw JSON where the tool definition provides summary fields.
- Local secrets should live in environment variables or private config files, never in source.
- Talos does not auto-commit changes. Git commits happen only through explicit tool/user action.

## Troubleshooting And Bug Reports

### Reporting Issues

File bugs and feature requests on [GitHub Issues](https://github.com/wjhuang88/talos/issues).

Include the following diagnostic information in your bug report:

```bash
talos --version                    # version and build info
talos config list                  # redacted config (secrets masked as ***)
talos storage status               # local data directory sizes and session counts
talos diagnostics status --json    # JSON diagnostics (iterations, gates, trust, redacted)
talos --governance-status          # governance manifest and board disposition
```

All diagnostic commands mask secrets. `config list` replaces `api_key` values with `***` while
preserving `api_key_env` variable names so you can share output safely. `diagnostics status --json`
emits valid JSON via `serde_json` with dynamic iteration state from `docs/iterations/README.md`,
typed residual gates, and bounded `unavailable` diagnostics when governance sources are missing or
malformed.

### Debug Logging

Talos writes logs to `~/.talos/logs/talos.log`. Check the log directory size with:

```bash
talos storage status
```

Increase log verbosity by setting the `RUST_LOG` environment variable:

```bash
RUST_LOG=talos=debug talos
```

### Common Issues

- **Provider connection fails**: verify `api_key` or `api_key_env` is set. Use `talos config list`
  to confirm the credential source. Standard providers (Anthropic, OpenAI, DeepSeek, etc.) have
  built-in endpoints; custom providers require an explicit `base_url`.
- **Permission prompts repeat**: use `always` scope when approving repeated low-risk operations.
  Deny rules always take precedence over `always` rules.
- **Session not resuming**: ensure the session UUID exists with `talos storage status`. Use
  `talos --continue` to resume the most recent workspace session.
- **Older history missing after archival (unreleased diagnostics)**: preserve the TLOG and sibling
  archives, then run `talos storage inspect-recovery --transcript /path/to/UUID.tlog` on an idle
  session or isolated copy. It reports exact-overlap candidates, original record counts and source
  hashes without rewriting history. `EvidenceOnly` does not mean history was installed or complete;
  ambiguous branches, conflicting records and corrupt sources are refused. The unreleased startup
  path restores uniquely proven original messages without rewriting those files; normal context
  limits still apply: existing source-bound checkpoint folding reduces eligible history before
  continuation; failed summaries or irreducible context pause submission. Startup, TUI and REPL forks use a receipt to preserve the verified
  archive prefix in an independent child. Direct `Session::fork` refuses legacy count placeholders.
  See [archived fork compatibility](docs/decisions/105-selected-session-history-recovery.md#archived-fork-compatibility-and-receipt-migration).
- **Model picker is empty**: unauthenticated providers are omitted from `/model`. Use `/connect`
  to set up credentials first.

### Known Limitations

- Pre-1.0: APIs, command surfaces, and storage formats may change.
- No remote multi-user service, marketplace, or browser automation.
- No remote plugin marketplace or PDF/Office document extraction; explicitly loaded local read-only WASM plugins are supported.
- Self-bootstrap qualification (REL-002) is not yet met; `v1.0` is not claimable.
- Scheduled follow-ups (`delay`, `schedule`, `list_scheduled_tasks`, `cancel_scheduled_task`) are
  session-scoped only: tasks die when the process exits, are never persisted, and cannot survive a
  restart. No cron, calendar, or background daemon is planned for v1.

## Contributing And Local Checks

For governed implementation started after the adoption of PR `#83`, follow
[Agent Collaboration And Task Claiming](docs/sop/AGENT-COLLABORATION.md): finalize the
owner-document claim with the actual claim PR number, merge it through an authorized path, and
create the implementation branch from that target-branch claim. An open claim PR does not reserve
work.

Existing pre-adoption work is grandfathered. Wording-only documentation fixes, broken links,
formatting, reviewer follow-ups within the same scope, and mechanically bounded CI/fixture
maintenance may use one PR when they do not change behavior, API, security, dependencies, release
authorization, persistent data, or owner status. Time-critical incident and security response may
use the documented emergency override, with governance reconciled within two business days.

Common checks:

```bash
cargo check --workspace
cargo test --workspace
cargo clippy --workspace -- -D warnings
cargo fmt --all
```

Release tags drive the GitHub release workflow:

- Stable release: `v0.1.0`
- Pre-release: `v0.1.0-alpha.1`, `v0.1.0-beta.1`, `v0.1.0-rc.1`, `v0.1.0-pre.1`, `v0.1.0-dev.1`

Before creating a tag, run the same preflight used by CI and the release workflow:

```bash
./scripts/release_preflight.sh v0.12.0-preview.5
```

The repository pins the Rust/Clippy toolchain in `rust-toolchain.toml`; do not tag a release from
a different toolchain.

The release workflow uses native Linux, macOS and Windows runners.

The post-v0.2.0 hardening notes that fed the pre-0.3 release line are collected in
[RELEASE-NOTES-DRAFT-2026-07-02](docs/reference/RELEASE-NOTES-DRAFT-2026-07-02.md). GitHub Releases
lists the available downloads. See the [preview notes](docs/releases/v0.12.0-preview.5.md) for compatibility details.

## Project Status

Talos is moving from core runtime implementation toward product hardening and differentiated
developer experience. The next research priorities are:

- `AGENT-002-B`: broader dotagents compatibility beyond the shipped shared Skills directory.
- `TOOL-004`: search engine direction before broader tool-set redesign.
- `TOOL-007`: holistic tool-set audit, including WEBFETCH Phase 2+ planning.
- `WEB-001`: local loopback web surface expansion beyond the read-only dashboard MVP.

For current engineering status, use the project governance docs instead of this README:

- [Board](docs/BOARD.md): active, review, and next work
- [Implementation Roadmap](docs/roadmap/IMPLEMENTATION-ROADMAP.md): planned phases
- [Product Backlog](docs/backlog/PRODUCT-BACKLOG.md): story inventory
- [Iterations](docs/iterations/): iteration records and completion evidence

## Documentation

| Topic | Document |
| --- | --- |
| Architecture | [docs/reference/ARCHITECTURE.md](docs/reference/ARCHITECTURE.md) |
| Reference projects | [docs/reference/REFERENCE-PROJECTS.md](docs/reference/REFERENCE-PROJECTS.md) |
| Decisions | [docs/decisions/](docs/decisions/) |
| Local development | [docs/sop/LOCAL-DEV.md](docs/sop/LOCAL-DEV.md) |
| Testing | [docs/sop/TESTING.md](docs/sop/TESTING.md) |
| Agent collaboration and task claiming | [docs/sop/AGENT-COLLABORATION.md](docs/sop/AGENT-COLLABORATION.md) |
| Git workflow | [docs/sop/GIT-WORKFLOW.md](docs/sop/GIT-WORKFLOW.md) |
| Public product site | [https://talos.hwj.zone](https://talos.hwj.zone) &mdash; static GitHub Pages site (source under [`site/`](site/)) |

## License

Talos is licensed under the [Apache License 2.0](LICENSE).

### Clipboard images in the CLI TUI

With an image-capable model selected, press **Ctrl+V** or **Alt+V**, or run
`/paste-image`, to add a clipboard image to the pending attachments. Wait for the
attachment confirmation before sending. `/attachments` lists images and `/detach`
removes them. Existing image count, byte and pixel limits apply. Clipboard file
paths use the same authorization as `/attach`.

On Wayland, Talos reads the native clipboard with arboard's data-control support;
`wl-paste` is not required. Ghostty's default **Ctrl+Shift+V** invokes terminal text
paste and does not forward image data to terminal programs. Use Ctrl+V/Alt+V for
images. Ctrl+Shift+V also works if your terminal forwards that key. A standalone
image path in a terminal paste uses [inline images](#inline-images-in-the-tui).
SSH/headless sessions need a graphical clipboard on the host running Talos for
native clipboard images. You can also use `/attach <path>` there.

Clipboard PNGs are staged privately under `~/.talos/clipboard`. Unsubmitted staged
files are removed when detached or when the composer closes. Files retained for
submitted messages must remain available for session recovery; they are not
currently removed by session deletion. Delete them manually only when their
messages no longer need image recovery.


### Background completion behavior

A live session automatically resumes when its background job succeeds, fails or times out. The runtime reports the job ID and terminal state. Use the process tool to inspect output under the usual permissions.
