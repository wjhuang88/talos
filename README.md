# Talos

[![Latest Release](https://img.shields.io/github/v/release/wjhuang88/talos)](https://github.com/wjhuang88/talos/releases)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)

[简体中文](README.zh-CN.md) · [User guide](https://talos.hwj.zone/docs.html) · [Releases](https://github.com/wjhuang88/talos/releases)

Talos is an open-source coding agent written in Rust. It works in your terminal, in the directory you open. Ask it to trace a function across files, reproduce a failing test, or review a Git diff. You choose the model and review requests to change files or run commands.

[Quick start](#quick-start) · [Models](#models) · [Sessions](#sessions) · [Extensions](#extensions) · [Permissions](#permissions) · [Troubleshooting](#troubleshooting)

## What you can do

| Task | Try asking Talos |
|---|---|
| Explore a repository | “Find the CLI entry point. Follow the configuration value from the argument parser to the code that uses it.” |
| Assess a change | “Find the callers of this function and the tests that depend on its return type.” |
| Fix a bug | “Reproduce the failure with a test, make the smallest fix, then run that test again.” |
| Review a patch | “Compare staged and unstaged changes. Flag behavior changes that have no regression test.” |

Talos combines text and file search with symbol, reference, and import lookups for supported languages. It can edit files, run project tools, and inspect Git history in the same conversation. Command-line tools such as test runners need to be installed in your environment.

> This README describes the current `main` branch (workspace version `0.12.0-preview.5`). A tagged preview is a snapshot. For the default stable download, consult the [stable release notes](https://github.com/wjhuang88/talos/releases/latest).

## Quick start

You need a terminal and access to a model provider. The installers download a prebuilt stable release by default. You can also [download an archive](https://github.com/wjhuang88/talos/releases/latest) and install it manually.

### 1. Install Talos

**Run this branch.** With Git and [rustup](https://rustup.rs/) installed, build the CLI using the [pinned toolchain](rust-toolchain.toml). If you already have a checkout, run the build command from its root.

```bash
git clone --branch main https://github.com/wjhuang88/talos.git
cd talos
cargo build --locked --release -p talos-cli
```

Use the absolute path to `target/release/talos` (Windows: `target\release\talos.exe`) in place of `talos` below, or add the release directory to your `PATH`.

**Install the stable release**

**macOS and Linux**

```bash
curl -fsSL https://raw.githubusercontent.com/wjhuang88/talos/main/install/install.sh | sh
```

**Windows x86_64 (PowerShell)**

```powershell
iex (irm https://raw.githubusercontent.com/wjhuang88/talos/main/install/install.ps1)
```

Run `talos --version` to verify the installation. If your shell can't find Talos, add `~/.talos/bin` (Windows: `%USERPROFILE%\.talos\bin`) to your `PATH` and reopen the terminal.

<details>
<summary>Manual downloads and specific versions</summary>

Download and extract the archive for your platform from [GitHub Releases](https://github.com/wjhuang88/talos/releases).

| Platform | Archive |
|---|---|
| Linux x86_64 | `talos-x86_64-linux.tar.gz` |
| Linux ARM64 | `talos-aarch64-linux.tar.gz` |
| macOS Intel | `talos-x86_64-darwin.tar.gz` |
| macOS Apple Silicon | `talos-aarch64-darwin.tar.gz` |
| Windows x86_64 | `talos-x86_64-windows.zip` |

To pin a version, first confirm that the tag and archive are available. This example uses a preview. Back up `~/.talos` and any separate bundle store before switching versions.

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

To return to stable, unset `TALOS_VERSION` and rerun the default installer. This replaces the executable and does not roll back configuration or session data. Older versions may be unable to read newer data.

</details>

If you already use Rust, you can install the CLI from [crates.io](https://crates.io/crates/talos-cli) instead.

```bash
cargo install talos-cli --bin talos --locked
```

### 2. Open a project

In your terminal, change to the root directory of a project you trust and run the following commands.

```bash
talos --version
talos
```

If no model is configured, Talos opens the model picker. Choose a model your account can access and follow the credential prompts. Run `talos init` to reopen setup.

**Before sending code**, check your project's data policy. Talos runs locally, but a remote model provider can receive your prompts, file contents, and tool results.

### 3. Try a first task

Start by asking Talos to find the project's own instructions.

> Read the README and build files. Pick one small test, show me its file path, and explain how to run it. Don't change files or run commands yet.

Check the path and command, then continue in the same conversation.

> Run just that test. Report the exact command and result. If it fails, explain the failure before editing anything.

When an approval appears, check the command and its working directory. If the test runner is missing, ask Talos to find the setup instructions before installing anything.

The default guidance asks Talos to verify claims, flag uncertainty and follow a correction or stop request immediately. A status question keeps the original task active. Use `--append-system-prompt` to add instructions. `--system-prompt` replaces the default identity and task guidance while keeping the tool rules and runtime context.

## Working in the terminal

Run these commands from your shell. Use `talos --help` to see the options in your installed version.

| Command | When to use it |
|---|---|
| `talos` | Start an interactive conversation |
| `talos "Explain the latest commit"` | Open a conversation with an initial question |
| `talos --inline` | Keep the conversation in the terminal's scrollback |
| `talos -p "Summarize the staged diff"` | Stream one answer to standard output and exit |
| `talos --continue` | Reopen the most recent conversation in this workspace |
| `talos --resume` | Choose a previous conversation |

For scripts, configure the model and credentials first. `--no-init` skips the setup wizard. Print mode still uses the configured model and can incur provider charges.

```bash
talos --no-init -p "Summarize the staged changes in three bullets. Mention any test gaps."
```

## Models

In an interactive session, type `/connect` to add a provider or configure an endpoint. Then type `/model` to select a model. Both commands open menus and take no arguments. Use `/status` to check the active model and token usage.

To browse the built-in catalog from your shell, try these commands. The catalog lists known models. Your provider determines which ones your account can use.

```bash
talos --available-models
talos --available-models --available-models-filter anthropic
```

| Service | Credential or setting |
|---|---|
| OpenAI | `OPENAI_API_KEY` |
| Anthropic | `ANTHROPIC_API_KEY` |
| OpenAI-compatible gateway | Set `base_url`, the model ID, and the protocol supported by the endpoint |

For GitHub Copilot, Gemini, Azure OpenAI, and Amazon Bedrock, check the [provider guide](docs/reference/PROVIDER-PROTOCOLS.md) for the authentication method, supported endpoints, and limitations of each integration on `main`.

### Configure a gateway

Edit `~/.talos/config.toml`. Replace the example endpoint and both occurrences of `your-model`. Set `MY_GATEWAY_API_KEY` in the environment that launches Talos. The config stores the variable name.

```toml
provider = "my-gateway"
model = "your-model"

[providers.my-gateway]
protocol = "openai-chat"
base_url = "https://gateway.example.com/v1"
api_key_env = "MY_GATEWAY_API_KEY"

[providers.my-gateway.models."your-model"]
context_limit = 32768
output_limit = 4096
```

Use your provider's actual token limits. The example uses Chat Completions. For a Responses endpoint, use `openai-responses`. For an Anthropic Messages endpoint, use `anthropic-messages`. See the [configuration reference](docs/reference/config.reference.toml) for more examples.

## Sessions

Use `/fork` when you want to try a different approach without losing the discussion that led to it. A fork copies the conversation history. It shares the working directory, so edits made in either conversation affect the same files.

| In Talos | Action |
|---|---|
| `/new` | Start fresh and keep the previous session |
| `/resume` | List other saved sessions in this workspace |
| `/compact` | Condense the model context while retaining the original history |
| `/todo` | Check tasks in the active session |
| `/copy last` | Copy the last assistant response |
| `/export notes.md` | Save the transcript to a file after permission checks |
| `/help` | Show available commands |
| `/quit` | Exit Talos |

During a long tool run, Talos can summarize older completed calls and continue
the same turn automatically. It keeps your instructions, follow-up constraints
and the latest tool results. Automatic compaction starts at 95% of the estimated
request budget. You can request it with `/compact` from 80%. A summary that skips
over your instructions stays in memory and can be rebuilt when you resume.
If the required content still exceeds the window, reduce attachments or output
reserve, or select a model with a larger context window.

### Remember a preference across sessions

The optional notebook starts off. Stop older Talos processes before enabling it for the first time.

```sh
talos memory status
talos memory enable
talos memory list
```

Open a new session and ask Talos to remember “I prefer short reports”. Ask about that preference in a second session. The active model chooses when to use the tool and may need your approval. Global pages follow your local profile. Session pages stay with one durable session, including after resume and compaction.

When you ask Talos to continue, the default guidance tells the model to use the conversation first. If a decision is missing, it can consult the session book. It can check open work with Todo tools when available. A saved status can be stale, so the model should verify current files, checks or job results before reporting success. You can resume without either tool. If evidence is missing or access is denied, the model should say what it cannot verify.

Use `/memory status` or `/memory list session` in the terminal or Desktop to inspect pages locally. Use `talos memory disable` to revoke model access. Disabling keeps your pages. Deleting a page leaves the conversation, old database and backups intact. See [editing, forgetting and upgrading](docs/reference/NOTEBOOK.md) before changing an existing installation.

SDK hosts can [supply their own notebook store](docs/reference/RUNTIME-SDK-CONTRACT.md#replace-the-notebook-store-in-an-sdk-host) with the `notebook` feature and `RuntimeBuilder::notebook_store`. The local adapter uses SQLite.

### Ask about a screenshot

Select a model with image input, then enter `/attach screenshot.png`. Use `/attachments` to check the queue or `/detach 1` to remove the first image. The queued images go with your next message. Crop out private details before attaching.

> Compare this screenshot with the settings page component. Which layout rule could explain the clipped label?

In the interactive terminal, `/paste-image`, **Ctrl+V**, or **Alt+V** can attach an image from the local clipboard. Wait for confirmation before sending. If your terminal intercepts the shortcut, use the slash command.

You can also drag a local image into the terminal draft between words. Check its position before sending.

### Work with a local application

[Computer](docs/reference/COMPUTER.md) is off by default. Run `talos diagnostics computer` to check your platform. Windows and macOS require a trusted local helper build.

In a [source build with task access](docs/reference/COMPUTER.md#ask-in-ordinary-chat), use `/computer setup` once in the TUI conversation. Then ask “Replace the only text field in the open TestPad app with Meeting at 3.” Check the application locally and confirm the complete replacement separately. Use `/computer stop` to take over. This workflow has been verified on Linux x86_64 GNU.

Linux GNU applications on x86_64 and aarch64 can use the [Rust task API](docs/reference/RUNTIME-SDK-CONTRACT.md#computer-access-for-a-task) to select a trusted static musl helper for the same CPU. The default SDK setup and TUI still require an exact target match.

On Windows x64 MSVC, [source builds with task actions](docs/reference/COMPUTER.md#window-actions-on-windows) can use `/computer actions SHA256 PATH` with a trusted local 0.2.0 helper. Try “Select To-do in the test app and check the status.” Each action needs your approval. Capturing a window and sending it to the model require separate decisions. Use an isolated test window and an independent terminal for review.

For manual selection and approval of every step, use `/computer enable`. Check the current mode with `/computer status` and turn it off with `/computer disable`.

## Extensions

| If you want to… | Use |
|---|---|
| Reuse instructions across tasks | A Skill written in Markdown |
| Call tools provided by another application | A local or remote MCP server |
| Add syntax highlighting and symbol support | A language bundle |
| Load a local WebAssembly tool package for one launch | `talos --plugin /path/to/package` |

### Skills

Create `.talos/skills/review-tests/SKILL.md` in a project to share a review checklist. Use `~/.talos/skills/` for personal skills across projects.

```markdown
---
name: review-tests
description: Check whether a change is covered by regression tests.
---

1. Identify the behavior changed by the diff.
2. Match each behavior to a test and cite its file path.
3. Suggest one missing edge case. Do not edit files.
```

Start a new session. Enter `/skills` to check discovery, then `/skills activate review-tests` and ask for a review. Activation adds the instructions to subsequent model requests. Review shared skills before using them.

### MCP

Talos can connect to Model Context Protocol servers over local stdio, Streamable HTTP, or legacy SSE. To connect an existing remote service, append a server entry to `~/.talos/config.toml`.

```toml
[[mcp.servers]]
name = "team-docs"
transport = "streamable_http"
url = "https://mcp.example.com/mcp"
auth_token_env = "TEAM_DOCS_TOKEN"
```

Replace the example URL, set `TEAM_DOCS_TOKEN` for the server's bearer token, and restart Talos. Use `/mcp` to inspect startup status and tool origins. The server receives the arguments passed to its tools. Only connect services you trust.

Use the final endpoint URL. Talos does not follow redirects, and an SSE server must announce a POST URL on the same origin. After a remote session closes or expires, a new call can reconnect and check the server identity and tool definition. Talos withholds the arguments if either has changed or cannot be verified. This includes legacy SSE servers that reject initialization. Review the change and restart Talos to discover the tools again.

**Outcome unknown** means the server may have run the tool. Talos does not automatically resend that call. Check the server before asking again. **Call not sent** means the tool request stayed local, although setup requests may have reached the server.

### Language bundles and plugins

Run `talos diagnostics languages` offline to check which grammars are available. To add Rust or Python support, run the corresponding command below. You can use both together.

```bash
talos bundle add rust
talos bundle add python
talos bundle list
```

The two `add` commands download optional WebAssembly packages from GitHub Releases. Direct downloads check package structure and compatibility **without authenticating the publisher**. Language packages can process matching source files.

Restart Talos to use the selected languages. Run `talos --no-saved-languages` to skip them once, or `talos bundle remove python` to remove a direct Python download. Use `/language rust` to check the active Rust provider and `/plugins` to inspect loaded plugins. See [language downloads](docs/reference/LANGUAGE-DOWNLOAD.md) and [local bundles](docs/reference/LOCAL-BUNDLES.md).

## Permissions

- **Workspace access.** Reads inside the workspace can proceed without a prompt. File writes and deletes, Git changes, and shell execution go through the permission policy. A prior grant can cover later requests.
- **Outside the workspace.** External file paths require explicit approval for the path. If a non-interactive run cannot obtain required approval, the request is denied.
- **Credentials.** Prefer environment variables. Inline API keys are stored in the configuration file even when commands mask them. Keep credentials out of repositories, screenshots, and exported conversations.
- **Review and interrupt.** Press **Esc** to interrupt a running turn. Completed actions remain in effect. Check `git status` and `git diff` before committing.

You can preview the permission scope of a proposed operation without executing it or granting access. For example, in a Rust project using a POSIX shell, run the following command.

```bash
talos permissions preflight --operation 'bash={"command":"cargo test"}'
```

## Troubleshooting

**Why is a command missing?**

Compare `talos --version` and `talos --help` with the version you intended to run. Use `command -v talos` on macOS or Linux, or `where.exe talos` on Windows, to find other installations. A local build and the stable installer can coexist.

**Why is command output truncated or garbled?**

For long shell and `exec` results, Talos counts omitted source bytes, including any partial UTF-8 character at a cut. When a continuation is available, ask Talos to read more in the same turn. Each read checks permissions again and uses the retained report without rerunning the command. It cannot recover discarded bytes.

Talos protects unfinished reports until the turn ends or you release them. The default limit is eight reports and 4 MiB in memory. If a new report cannot fit, Talos says so and keeps the earlier cursors valid. Use a returned byte offset for `read_command_output`. To discard a report, ask Talos to release it. Avoid repeating a command to recover output. [SDK hosts](docs/reference/RUNTIME-SDK-CONTRACT.md#paging-a-foreground-command-report) can opt into bounded temporary storage and register their own command wrappers.

On Windows, a simple foreground `powershell` call such as `python report.py 2>&1 | Select-Object -Last 6` needs **no encoding setting**. Talos recognizes one ordinary Python 3 or Node.js text command, including common inline calls. The approval shows the private console policy. If Python has no `PYTHONIOENCODING`, Talos supplies `utf-8` in the child environment only. This also affects standard input and descendants. A supported UTF-8 or GBK declaration in the command takes precedence over an inherited declaration. Node.js text defaults to UTF-8.

PowerShell can decode native text before it reaches a filter. Talos keeps both final PowerShell writers in UTF-8. If a GBK program and PowerShell can share stderr, the report may also show a short UTF-8 reading of those same bytes so you can see startup errors. It does not count the output twice.

Mixed scripts, dynamic calls, other encodings, and Python options such as `-E` or `-I` keep ordinary PowerShell behavior. Use `"native_output_encoding": "utf-8"` only to override the decoder for a whole foreground command known to emit UTF-8. Private console setup failure stops the call before execution. Programs that change encoding, wrappers and arbitrary bytes can still give unreadable results. See [supported command forms](docs/decisions/057-windows-powershell-process-boundary.md#i440-automatic-native-text).

`PowerShell (native exit: unknown) [exit 1]` means the shell failed. A merged error stream can affect shell status even when the program succeeded. A later command can leave a stale `$LASTEXITCODE`. For the program's own `exit_code`, choose `exec` with the executable and literal arguments up front. Configure the program to emit UTF-8 if possible. For a long result, use `read_command_output` when offered. Avoid repeating commands with side effects.

**Why does the provider reject my request?**

Check `talos config get model` and compare it with the active model in `/status`. Verify that the launching shell has the credential, that the account has model access, and that the gateway URL matches the protocol. Avoid posting your full config in a bug report.

**Why can't I find a previous conversation?**

Reopen the original project directory and run `talos --resume`. In the interactive picker, `/resume` lists other non-empty sessions in this workspace and omits the current one.

**Still stuck?** [Open an issue](https://github.com/wjhuang88/talos/issues) with your operating system, `talos --version`, steps to reproduce, and redacted error output.

## Further reading

- [Provider protocols](docs/reference/PROVIDER-PROTOCOLS.md) — endpoint selection, model overrides, and provider-specific authentication.
- [Computer](docs/reference/COMPUTER.md) — platform requirements and consent for controlling a selected local application.
- [Browser plugin](docs/reference/I295-BROWSER-HOST-MIGRATION.md#isolated-browser-session) — run the Linux x86_64 demo on isolated local pages.
- [Plugin Test Kit](crates/talos-plugin-testkit/README.md) — validate and test a language package before loading it.
- [Release notes](https://github.com/wjhuang88/talos/releases) — published builds and upgrade guidance.

[Apache License 2.0](LICENSE)
