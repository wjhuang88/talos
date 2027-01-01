# Talos Architecture Reference

Talos is a safety-first agent runtime built in Rust. It prioritizes minimal core logic, strict permission gating, and high extensibility through hooks and plugins.

## Design Principle: Simple Core, Flexible Extensions

> **Current-state note (2026-08-07).** The workspace and composition statements in this
> reference were checked against the root `Cargo.toml` and the current source tree for I180.
> Iteration labels in the tables below record when a capability first entered the plan; they are
> provenance, not a claim that the capability is still in that iteration's implementation shape.

Talos follows the Pi-inspired principle of building the simplest possible core and extending it incrementally:

1. **Core is minimal**: Turn loop + tools + provider. Nothing else.
2. **Complexity is introduced on demand**: Each iteration adds only what its features require.
3. **Abstractions emerge from implementation**: Traits are extracted when a second implementation appears, not designed upfront for hypothetical future needs.
4. **File-based by default**: Everything human-editable stays as files (TOML, Markdown, JSONL). Databases only when queries demand it.

## Allocator Neutrality and Memory Ownership

Allocator selection belongs to the final executable or embedding host, not reusable
libraries or protocol contracts. Independently linked native modules may have distinct
allocation domains; allocation and release must remain paired, including layout and alignment.
Native ABI contracts use caller-owned buffers or opaque handles with owner-provided release
operations, never Rust-owned containers across an unstable ABI. Process and Wasm plugins retain
their existing transport and guest-memory contracts (ADR-072 and ADR-079). This constraint
applies to #1189 without authorizing native execution or changing existing plugin protocols.
See AGENTS.md Hard Constraint 11.

## System Overview

The system operates as a stateful turn loop. It processes user input by orchestrating LLM calls, tool executions, and context management. Safety is enforced at every layer, from permission checks to sandboxed execution.

## Cargo Workspace Structure

### Optional Plugin Source Boundary (I278 / ADR-072 / ADR-079)

The [plugin repository](https://github.com/wjhuang88/talos-plugins/blob/90697170abd34de8a2866a201301fe59e409de86/README.md#build-the-language-guests) owns the Rust and Python WASM sources, shared guest transport, symbol queries for the guests, packaging, locks and producer CI. It also owns the [Computer helper and platform probes](https://github.com/wjhuang88/talos-plugins/blob/90697170abd34de8a2866a201301fe59e409de86/computer/README.md).

For the [isolated Browser session](I295-BROWSER-HOST-MIGRATION.md#isolated-browser-session),
Talos verifies the local package, supervises the helper, authorizes each
operation and filters its result. The [Browser plugin](https://github.com/wjhuang88/talos-plugins/tree/5be6af5e235949418ea185c3d0fba86751eaca17/browser)
manages Chromium and performs the actions on isolated test pages.

Talos owns the SDK, permission checks, sandbox, lifecycle, Test Kit and consumer tests. [ADR-153](../decisions/153-direct-releases.md) defines the explicit direct GitHub Release path. It stores a portable archive per language under the user profile and prepares CLI and TUI routes offline. A guest is initialized on first use. Existing signed commands, explicit development directories and host WAT fixtures stay separate. There is no runtime dependency on the producer checkout or its build tools.

[ADR-163](../decisions/163-go-language-distribution.md),
[ADR-165](../decisions/165-compiled-languages.md),
[ADR-166](../decisions/166-script-languages.md),
[ADR-168](../decisions/168-data-markup-languages.md) and
[ADR-170](../decisions/170-javascript-typescript-languages.md) move the standalone CLI and TUI to
[pinned, optional packages](LANGUAGE-DOWNLOAD.md#add-a-github-release) for Go,
C, C++, Java, Kotlin, C#, Dart, Swift, Bash, PowerShell, Lua, PHP, Ruby, JSON,
TOML, SQL, HTML, CSS, Markdown, JavaScript and TypeScript from the
[plugin repository](https://github.com/wjhuang88/talos-plugins/blob/b81af3dbbcce7f91bb842a6152cbb1a33c065913/docs/releases/languages-0.1.0.md#packages).
[ADR-171](../decisions/171-rust-python-native-options.md) makes Rust and Python optional as well.
The standalone CLI and TUI retain the language registry and routing APIs with
zero native grammars by default. The [Rust and Python direct releases](LANGUAGE-DOWNLOAD.md#update-or-roll-back-rust-and-python)
remain separate from signed selections. Embedded hosts retain their
[existing grammar options](LANGUAGE-PROVIDER-DISTRIBUTION.md#native-compatibility).

The root `Cargo.toml` is the source of truth for workspace membership.
The tables describe each member's current responsibility. The origin column preserves the
historical iteration or decision that introduced the boundary.

### Foundation And Product Composition Crates

| Crate | Origin | Current responsibility |
|-------|--------|----------------------|
| `talos-core` | I001 | Dependency-free protocol types, tool/provider/session contracts, and core errors. |
| `talos-config` | I001 | Configuration schema, validation, credential loading, and environment substitution. |
| `talos-provider` | I001 | LLM client abstractions and provider-specific implementations. |
| `talos-agent` | I001 | Agent orchestration, turn loop, session actor, and runtime scheduler. |
| `talos-cli` | I001 | Product composition root, command-line modes, permission wrappers, and terminal workflows. |

### Capability And Extension Crates

| Crate | Iteration | Responsibility |
|-------|-----------|----------------|
| `talos-tools` | I003 | Built-in shell, file, workspace, network, image, git, and symbol tools plus crate-owned contributions. |
| `talos-session` | I003 | JSONL transcript source of truth, session indexes, runtime state, and session-bound Todo tools. |
| `talos-sandbox` | I004 | Process execution abstraction and OS hardening controls. |
| `talos-permission` | I004 | Permission policy evaluation, resource matching, and approval decisions. |
| `talos-tui` | I005 | Terminal rendering, input, scrollback, and UI state for the CLI TUI. |
| `talos-skill` | I007 | SKILL.md discovery, parsing, indexing, and progressive-disclosure loading. |
| `talos-evolution` | I008 | Hook-driven observation, pattern extraction, storage, and prompt adaptation (ADR-001). |
| `talos-plugin` | I009 / ADR-027 | Hook registry/handlers, manifest validation, and explicit local WASM tool adapters. Native dynamic loading is not supported. |
| `talos-plugin-testkit` | PLUGIN-002 / ADR-116 | Standalone offline checks of explicit language directories and portable archives. Uses host libraries and has no production dependents. |
| `talos-mcp` | I009 | MCP transport, DTOs, server dispatch, and client-side remote tool adapters. |
| `talos-rpc` | I009 | RPC protocol and runtime adapter boundary for remote interaction. |
| `talos-conversation` | I023 / ADR-052 | Agent/TUI conversation projection and typed `UiOutput` events; experimental product-oriented crate. |
| `talos-runtime` | RUNTIME-001 | Embeddable SDK facade with safe runtime construction and typed session handles; no CLI/TUI dependency. |
| `talos-memory` | I421 | Notebook domain contracts and an optional SQLite implementation with revocable consent and isolated legacy review. |
| `talos-exploration` | I054 | Research-library ingestion and SQLite/FTS-backed search over local sources. |
| `talos-dashboard` | WEB-001 / ADR-031 | Product-only loopback control/dashboard library; not wired into the SDK. |
| `talos-models` | MC-002 (quarantined) | Historical/non-runtime SQLite catalog crate; runtime uses packaged `models.toml` and must not wire this member into CLI/TUI/runtime paths. |

### Crate Distribution Boundary (ADR-052)

The full workspace membership is defined by root `Cargo.toml` (source of truth). Per
[ADR-052](../decisions/052-sdk-publication-and-composition-boundary.md) the current distribution
boundary is:

- `talos-runtime` — supported SDK facade (embedders use `RuntimeBuilder` / `RuntimeHandle`).
- `talos-agent` — implementation dependency; published only to satisfy the runtime closure, NOT a
  supported SDK entrypoint.
- `talos-conversation` — experimental, product-oriented; published but NOT a general-purpose UI SDK.
- `talos-cli` and `talos-runtime` — share the internal contribution selection module in
  `talos-runtime` behind the explicit `shared-composition` feature; public CLI and SDK entrypoints
  remain separate, and no new composition crate was added.
- Product-only (`talos-cli`, `talos-tui`, `talos-evolution`, `talos-dashboard`) and quarantined
  (`talos-models`) crates carry `publish = false`.

See `CRATE-PUBLICATION-MATRIX.md` for per-crate publication/readiness state.

### Capability Provider Governance Boundary

ADR-072 and I253/CAP-001-G define the staged governance boundary for future capability
providers, Plugins, Bundles, Language Providers and Browser connectors. I254/CAP-001-B provides
a library-only `talos-core::CapabilityRegistry`: hosts register validated descriptors and resolve
already-available capabilities offline, selecting the first compatible provider by sorted ID.
Compatibility uses the capability's major version, independently of the provider's version.
Valid same-ID registration replaces a descriptor; invalid replacement preserves the prior record.
Registration does not expose tools/schemas, attest trust, grant permission or install content.
Cancellation/deadlines are cooperative; promptly returning host callback panics fail closed.
I255 connects explicit CLI Plugin loading to this same registry through `PluginLifecycle`.
Owned registration rejects collisions atomically and opaque leases prevent old cleanup from
removing another owner's replacement. Legacy host `register` remains a replacement API.
There is no Bundle installer, dynamic Language Provider or Browser connector from this work.
Child owners and their Issues are tracked separately:
CAP-001-G #519, CAP-001-B #512, CAP-001-C #513, TEXT-001 #511, LANG-001 #510, LANG-002 #516,
LANG-003 #517, BUNDLE-001 #514, DIST-001-A #509, DIST-001-B #515 and BROWSER-001 #508. Their creation is
governance decomposition only; each requires its own selected iteration and effective claim.

### Shared Text Semantics

Shared text semantics live in `talos-text`, not the TUI: `stream::StreamBlockClassifier` accepts
complete UTF-8 lines and emits original source plus code/table/list/quote boundary decisions.
The TUI adapter owns chunk assembly, CRLF handling, progress wording and rendering; it feeds
the actual final partial line before flushing held blocks. Held complete-line blocks exceeding
200 lines or 16 KiB (excluding delimiters) fall back to plain source; this is not a bound on
the adapter's unfinished input line. `HighlightResult::validated_spans` accepts only ordered, nonoverlapping,
in-range UTF-8 boundaries; absent or malformed results use plain text without mutating old public
types or serialized forms. No Ratatui, GPUI, Arborium or tree-sitter types cross this contract.
Existing optional built-in parser adapters and language aliases remain compatible. LanguageProvider
dispatch/consumer migration (LANG-001), dynamic providers and distribution are separate slices.

### Session Persistence Boundary

TLOG entries record durable conversation facts. For each model dispatch,
`talos-agent` seals the messages and tool definitions in a `ProviderRequestPlan`.
The plan associates request messages with verified history entries when available
and tracks checkpoint summaries, host additions, transformed tools, removed
reasoning and omissions. Its opaque snapshot UUID identifies the sealed request.
The actor generation fences execution, submission receipts track caller intent
and custody, and the durable turn outcome records settlement.

`talos-session` is the persistence boundary for local conversation history and session indexes. Its
public API is intentionally re-exported from `lib.rs`, while implementation details live in focused
modules:

| Module | Responsibility |
|--------|----------------|
| `types.rs` | Public session data types and in-memory branch helpers. |
| `jsonl.rs` | Append-only JSONL source-of-truth persistence, replay, preview scanning, and compatibility reads for old JSONL lines. |
| `topology.rs` | Workspace directory identity helpers for workspace-scoped session layout. |
| `disclosure.rs` | Public confined Level 1/2 reads, bounded listings, UTF-8 chunking and activation-context rendering shared by CLI and runtime (ADR-092). |
| `manager.rs` | `SessionManager` disk scanning, resume/list/search coordination, and lazy SQLite index access. |
| `sqlite.rs` | SQLite FTS/session index implementation. |
| `error.rs` | Session error surface. |

The session actor (`AppServerSession`) is part of `talos-agent`; queue protocol types (`SessionOp`,
`SessionEvent`, `SessionHandle`, `SessionConfig`) live in `talos-core::session`.

### Skill Loading Boundary

`talos-skill` owns SKILL.md parsing and progressive-disclosure loading. The CLI discovers Level 0
metadata at session startup and injects it into the Agent's stable prompt prefix; this crate
provides the parsed and indexed skill data while explicit Level 1/2 activation remains separate.

| Module | Responsibility |
|--------|----------------|
| `types.rs` | Public skill data types and disclosure-level enum. |
| `parser.rs` | Frontmatter splitting and validation for SKILL.md files. |
| `loader.rs` | Filesystem discovery, SKILL.md parsing, default search-path construction, and Level 0 index generation. |
| `manager.rs` | Progressive-disclosure cache: Level 0 index, Level 1 skill loading, Level 2 reference loading, trigger matching. |
| `token.rs` | Lightweight token estimation for skill index budgeting. |
| `error.rs` | Skill error surface. |

### CLI Runtime Boundary

`talos-cli` remains the product composition root. It keeps argument parsing and top-level dispatch
in `main.rs`, while mode runners assemble Agent/session/provider/tool state from explicit runtime
inputs. Shared built-in contribution selection is supplied by the internal
`talos-runtime::composition` bridge; CLI-specific wrappers, scheduler/todo/plugin/status additions,
and lifecycle behavior remain in the CLI.

| Module | Responsibility |
|--------|----------------|
| `main.rs` | `Cli`, `Mode`, logging setup, mode selection, and hook registry construction. |
| `mode_runners.rs` | Shared orchestration for TUI, legacy interactive, RPC, and MCP modes; re-exports print and inline entrypoints. |
| `mode_print.rs` / `mode_inline.rs` / `mode_interactive.rs` | Mode-specific execution bodies. |
| `registry.rs` | Explicit print/TUI/MCP/interactive tool profiles, contribution collision checks, plugin loading, and permission-aware wrappers. |
| `mode_runtime.rs` | Shared session metadata, model/runtime identity, prompt context, notebook registration and Todo prompt setup. |
| `tui_runtime_builder.rs` | Single TUI Agent/session construction boundary, including provider, MCP, scheduler, plugins, skills, and prompt policy. |
| `session_setup.rs` | Workspace/session resolution and session utility modes (`--search`, `--list`, `--learned`). |
| `provider_setup.rs` | Provider parsing and provider/client config construction. |
| `mcp_runtime.rs` | Session-scoped MCP startup, cached discovery results, child-process lifetime, and status projection. |
| `session_handlers.rs` / `model_lifecycle.rs` / `session_transition.rs` | Session command workflows, model activation transactions, and generation-fenced runtime replacement. |
| `runtime_adapter.rs` | RPC adapter over the canonical session SQ/EQ protocol. |
| `tui_bridge.rs` / `event_loop.rs` | TUI and legacy interactive event-loop bridges. |

### Computer task access

[ADR-164](../decisions/164-computer-task-access.md) adds an opt-in
alternative to manual selection. Core parses the original name and intent
at the host boundary. Only strict executor v1 operations reach a helper.
Providers keep original arguments separate from projected tool calls.
Agent pins the tool to the running session and gives each live user
submission a revocable task. It gates mixed batches, preserves refusals
and withdraws authority on accepted corrections, interruption and turn end.

Tools owns matching, private decisions, the current inventory and fresh
one-use grants. The local backend checks identity and supervises the
helper with the existing profile lock and pending-write journal. The CLI
adapts the same [SDK events](RUNTIME-SDK-CONTRACT.md#computer-access-for-a-task)
to private TUI screens and a stop control. Neither durable history nor
ordinary tool events can recreate a grant. See the [operator guide](COMPUTER.md#ask-in-ordinary-chat).

[ADR-169](../decisions/169-computer-actions.md) adds an explicit Windows
x64 action profile. The package selector binds the local 0.2.0 image
to the separate action handshake. Only the approved process can receive
executor requests. Tools intersects negotiated capabilities, task
scope, the current observation and model support for both the live tool
schema and dispatch. It consumes observations before effects, journals
each effect and requests fresh state on completion. A visual observation
can carry a bounded PNG outside the JSON frame. Agent moves a separately
approved image through the next request only. The provider checks its
revocable authority after encoding and suppresses automatic retries.
The [SDK](RUNTIME-SDK-CONTRACT.md#window-actions-for-a-task) and TUI
share the same private decisions and cleanup owner.

[ADR-176](../decisions/176-unix-computer-actions.md) extends the same
task path to [Linux and macOS](COMPUTER.md#semantic-actions-on-linux-and-macos).
The explicit Unix action selector requires a same-CPU static musl
executable on Linux or a matching native macOS build. After approval
the supervised helper receives `--actions PID` and must return the
seven semantic capabilities in order. The package profile restricts
both access requests and negotiation, so image support cannot enable
visual tools. Manual selection and 0.1.0 keep `--session PID`.

[ADR-178](../decisions/178-computer-visual.md) adds explicit full routes
to this same task pipeline. After the seven ordered operations require
`observe`, `click`, `scroll`, `type_text` and `press_key` in order.
Linux passes the local session bus and session type plus either a local
display number or a private runtime directory and two same-user socket
names. Recheck endpoints at launch. The trusted helper verifies peers,
login and live window ownership. macOS inherits no environment.
Only separately approved observations enable visual input.

### MCP Session Boundary

`talos-mcp` owns transport, dispatch, Talos-owned MCP DTOs, startup discovery, and remote tool
adapters. `talos-cli::mcp_runtime` is the composition boundary: it starts configured local stdio
servers once per session, retains their process lifetime, registers cached tool adapters through
the mode's existing permission wrapper, and projects startup status into conversation diagnostics.
The discovered tool set is session-stable; Talos does not mutate model-visible tools mid-session.
Unavailable servers are reported and skipped, while request timeouts and process drop cleanup keep
dependency failures bounded.

## Dependency Graph

The graph is acyclic, but it is not a single chain and not every workspace member directly depends
on `talos-core`. The following is the current composition shape derived from crate manifests:

```text
talos-cli (product root)
├── talos-agent ──┬── talos-core
│                 ├── talos-tools ── talos-core + talos-sandbox
│                 ├── talos-permission ── talos-core
│                 ├── talos-sandbox ── talos-core
│                 ├── talos-skill
│                 ├── talos-plugin ── talos-core + talos-permission
│                 └── talos-session ── talos-core
├── talos-runtime ── notebook ── talos-memory (local-storage adds its sqlite feature)
├── talos-provider ── talos-config ── talos-core
├── talos-conversation ── talos-core + talos-plugin
├── talos-tui ── talos-core + talos-permission + talos-conversation
├── talos-mcp ── talos-core + talos-plugin + talos-permission
└── talos-rpc ── talos-core + talos-plugin

talos-runtime (independent SDK root) composes agent/provider/tools/session/permission/
sandbox/skill/plugin without depending on talos-cli or talos-tui. Its optional
`shared-composition` feature provides the same explicit built-in contribution selection used by
the CLI; `RuntimeBuilder::new()` remains minimal unless `.shared_tools()` is selected.
talos-dashboard, talos-exploration, talos-memory, and talos-skill have no internal workspace
dependencies, although product/orchestrator crates consume them; `talos-models` is quarantined and
has no runtime consumer.
```

The TUI information flow remains `AppServerSession → ConversationEngine → UiOutput → Tui`, with
user input returning over the corresponding command channel.

## Core Data Flow

Data flows through a structured pipeline to ensure consistency and safety.

```text
User Input -> Session (History) -> Agent Loop -> LLM Provider
                                                     |
                                                     v
Response <- Session (Update) <- Tool Execution <- LLM Output
```

1. **User Input**: Received via CLI or RPC.
2. **Session**: Input is appended to history. Context is prepared for the LLM.
3. **Agent Loop**: Coordinates the turn.
4. **LLM Provider**: Generates text or tool calls.
5. **Tool Execution**: Tool calls are validated, approved, and run in sandboxes.
6. **Response**: Final results are stored and returned to the user.

## Key Traits

Talos uses traits to decouple logic and allow for alternative implementations.

*   `AgentTool`: Interface for defining tool behavior, metadata, and input schemas.
*   `LanguageModel`: Abstraction for LLM providers to handle completion and streaming.
*   `SandboxProvider`: Defines how to spawn and manage isolated execution environments.
*   `HookHandler`: Interface for lifecycle hook handlers managed by `talos-plugin::HookRegistry`.
*   `Runtime`: RPC runtime contract implemented by the CLI adapter.

`PermissionEngine` is a concrete policy evaluator rather than a trait. Its rules are encapsulated
so the engine can retain truthful engine-local provenance for built-in defaults, serialized
configuration, runtime grants, and explicit Rust API rules. Embedders construct it through
`new`, `empty`, or `from_rules`, mutate it through the matching insertion method, and inspect the
ordered policy through `rules()`. This is the ADR-065 migration from v0.8.x public struct literals;
serialized `PermissionRule` and `PermissionDecision` formats remain unchanged. Skill loading is
provided by concrete `talos-skill` loaders/managers, and plugin execution is exposed through
explicit `HookRegistry` and WASM adapter types; there are no `SkillProvider` or `PluginHost` traits
in the current source.

## Tool Presentation

`ToolRegistry` is the executable source of truth. Model-visible tools are selected by
`ToolPresentationPolicy`, which filters registered tools by explicit `ToolFamily` metadata plus an
always-on baseline for common file/search/edit workflows. The Agent derives both prompt tool
descriptions and native provider `ToolDefinition`s from the same selected set. If a model requests
a registered tool that was not presented, Talos returns a recoverable tool error and does not
execute the tool.

Tool prompt content is grouped into stable family sections. Adding or removing one family should
not rewrite unchanged family blocks, preserving provider cache friendliness.

### Tool Contribution And Profile Composition

Concrete tools are declared by the crate that implements them and selected explicitly by the
product composition root. `talos-core` owns only `AgentTool`, `ToolContribution`, source identity,
collision diagnostics, presentation policy, and `ToolRegistry`; it does not depend on concrete
tool crates.

| Owner | Contribution boundary | Composition verdict |
|---|---|---|
| `talos-tools` | Shell, file, workspace, network, image, git, and symbol contribution functions | Authoritative built-in declarations |
| `talos-session` | Session-bound Todo contributions | Authoritative session-tool declarations |
| `talos-runtime::composition` | Shared shell/file/workspace/network/image/symbol/Git contribution-group selection | Internal shared owner; no wrappers or product lifecycle policy |
| `talos-cli` | Print/TUI/MCP/interactive profile adapters, permission wrappers, and product additions | Outer product composition root |
| `talos-agent` scheduler | Runtime-created tools passed into print/TUI construction | Explicit runtime-injection exception; no static contribution can own the live scheduler handle |
| CLI MCP `status` | Product-local diagnostic tool | Explicit CLI product exception; not a reusable capability crate |
| Explicit WASM plugins | `ToolContribution` wrappers sourced as `plugin:<name>@<version>` | Local package selection is explicit; checked registration rejects duplicate names with both sources |
| MCP adapters | Session-discovered `AgentTool` values registered by the CLI's MCP profile | Process-isolated runtime extension; current adapter path preserves legacy unchecked registration and stable-per-session discovery |

Adding a reusable built-in starts in its implementing crate's contribution module, then adds an
explicit capability/profile selection at the applicable composition root. Do not duplicate the
constructor across every registry builder, hide registration in global initialization, or move
runtime/product-specific dependencies into `talos-core`.

## Crate Distribution

Talos has three distribution layers:

1. Binary/product distribution through the `talos` CLI release artifacts and installers.
2. The embeddable SDK facade through `talos-runtime`.
3. Standalone capability crates such as `talos-core`, `talos-config`, `talos-permission`,
   `talos-skill`, `talos-session`, and later provider/tool/storage crates.

The crate publication model follows the ripgrep-style boundary: product crates aggregate reusable
library crates, while reusable crates must not depend on CLI/TUI/product assumptions. Publication
readiness is tracked in `docs/reference/CRATE-PUBLICATION-MATRIX.md`. Real crates.io publication or
placeholder name reservation remains a separate maintainer-approved release action.

## TUI Event-Driven Architecture (I023, corrected by I115)

The TUI follows a single-directional information flow:
`AppServerSession → ConversationEngine → UI`.

### ConversationEngine (`talos-conversation`)

Projects ordered session events into conversation-visible messages, status, and model information.
The session actor owns authoritative user-turn lifecycle, Agent history, and successful turn-message
persistence. The TUI holds only rendering/input state.

```text
┌─────────────────────┐     UiOutput (mpsc)     ┌──────────────┐
│  ConversationEngine │ ──────────────────────> │     Tui      │
│  (ordered projection)│                        │  (UI state)  │
│                     │ <────────────────────── │              │
└─────────────────────┘     UserInput (mpsc)    └──────────────┘
```

State-critical events arrive as `SessionEvent::TurnEvent { session_id, turn_id, sequence, payload }` through a
non-lossy queue. `TurnEventPayload::Started` and `Completed` are the only authoritative user-turn
lifecycle. Provider `AgentEvent::TurnStart`/`TurnEnd` delimit provider responses inside a turn and
must not complete a user turn or drain steering.

Cancellation is part of the same contract. When TUI input produces
`UserInput::Cancel`, the integration layer must send `SessionOp::Interrupt` to
the session actor and let `ConversationEngine` update its own processing state
through an explicit cancellation method. UI-only cancellation hints are not a
valid backend interrupt.

### UiOutput Event Types

| Variant | Purpose |
|---------|---------|
| `Content(ContentOutput)` | Canonical FIFO content path: `Start`, `Delta`, `End`, or atomic `Block`. |
| `Stream { stream, source }` | Legacy public compatibility input only; in-tree runtime producers do not use it. |
| `Status { snapshot }` | Status update (model name, token usage, processing state). |
| `Tip { text, kind }` | Transient tip message with TTL auto-expiry. |
| `ToolCallStarted { name }` | Lightweight tool-start marker for paths that do not yet have full display metadata. |
| `ToolCall(ToolCallDisplay)` | Full tool call display event with tool name, arguments, provenance, and summary fields. |
| `ToolResult(ToolResultDisplay)` | Tool result display event with tool name, error flag, and content or summary policy. |
| `ToolApprovalRequest` | Inline approval request flowing through the same `UiOutput` channel; TUI returns the user's decision through a oneshot response. |
| `Exit` | Signal to terminate the UI loop. |

### Ordered Content Consumption

Live content shares the same FIFO `UiOutput` queue as tool, reasoning, status, and lifecycle
projections:

1. `Content::Start` opens one logical message block.
2. `Content::Delta` passes text to `consume_stream_chunk`, which splits complete lines and updates
   the preview.
3. `Content::End` finalizes the same block before any later FIFO tool/status output is handled.
4. `Content::Block` renders a complete user/system/reasoning message atomically.
5. `flush_pending_scrollback` writes styled lines to terminal scrollback.

There is no nested live-text receiver competing with `UiOutput` in `select!`; this prevents a later
tool boundary from closing a receiver that still contains earlier text.

### Line Padding System

Each scrollback line carries a three-column prefix aligned with the input box prefix (` > `):

| Source | First Line | Continuation |
|--------|-----------|--------------|
| User | ` > ` | `   ` |
| Assistant | ` ● ` | `   ` |
| System | ` # ` | `   ` |
| Error | ` ! ` | `   ` |
| Tool | ` ● ` | `   ` |

### Styled Scrollback

`ScrollbackLine` carries plain text, styled `HistorySegment`s, optional background color, and an
optional fill segment for full-row elements such as Markdown horizontal rules. User message lines
receive the Nord Polar Night background (`#3B4252`) via `crossterm::style::SetBackgroundColor`.
Empty padding lines fill the full terminal width with spaces so the background color covers the
entire row.

User messages are visually grouped with top/bottom padding rows (same background
color), creating a block effect. Each stream after the first is preceded by a
blank separator line when that stream's first non-empty chunk arrives.

Multiline user input is one stream block. Bracketed paste appends the pasted text
to the input buffer, including newlines; Enter submits the whole buffer. When the
user block is flushed to scrollback, only the first line receives the ` > `
prompt marker. Continuation lines retain the three-column alignment with spaces.

The same prefix rule applies to every `ContentOutput` source. Content blocks are
logical message blocks, but the TUI writes complete lines to terminal history as
soon as they arrive. The source prefix is rendered only for stream-local line 0;
all later lines use the blank three-column prefix. Incomplete trailing text stays
in the live preview until the next newline or stream completion.

`talos-tui` keeps this state in a private stream-render helper rather than in
the terminal writer. That helper owns the active source, stream-local line
counter, incomplete line buffer, preview text, source prefix rendering, and
source-specific scrollback rows such as the user block background padding.
`InlineTerminal` remains a single-line history writer; it does not parse message
blocks, markdown, or table layout.

The stream-render helper may hold complete stream-local lines internally for
future block renderers, but the default runtime mode is immediate line emission.
Hold mode is a private preparation boundary: it changes when `ScrollbackLine`s
are emitted from the helper, not how terminal history is written.

### Markdown And Block Rendering Direction

Markdown rendering must preserve the inline-terminal stability contract. The
live preview remains exactly one row. Markdown that can be represented as a
single streaming line may render in preview and flush complete lines to history
immediately. Markdown that requires block context, such as tables or fenced code
blocks, is held locally by the stream-render helper; while held, preview shows a
single-row animation/status such as `rendering table...` or `receiving code
block...`. When the block boundary is reached, the helper renders the block to
history rows and `InlineTerminal::insert_history` writes those rows one at a
time.

Block detection belongs to a deterministic TUI-side classifier, not to
`InlineTerminal` and not to `talos-conversation`. The classifier must expose
the block kind, held line/byte counts, and boundary hint so preview status can
explain why raw content is hidden. It must also have visible fallback behavior:
malformed, oversized, or unterminated blocks are flushed as plain rows rather
than dropped.

The detailed target design and test matrix are tracked as a proposal in
[`docs/proposals/tui-stream-markdown-rendering.md`](../proposals/tui-stream-markdown-rendering.md).

### Native Cursor Sync

After each `draw_frame` render, the native terminal cursor is repositioned to the input box position using `MoveTo(col, row)` + `Show`. The column is calculated as 3 (prefix width) + Unicode display width of text before the cursor. This ensures IME input, text selection, and other cursor-dependent features work correctly.

### Inline Terminal Rendering

The inline-by-default TUI (I022) uses a fixed viewport within the terminal. History content is written above the viewport using `insert_history(line, bg)`:

- **Non-bottom**: `\x1bM` pushes viewport down one row, history line written at the vacated position.
- **Bottom**: Scroll region `[1, viewport_top]` + `\r\n` scrolls history up, history line written at the bottom of the history area.
- When `bg` is set, the line is wrapped with `SetBackgroundColor` / `Reset` and padded to full terminal width with trailing spaces so the background color covers the entire row.
- Both branches set `needs_clear = true` so the next `draw_frame` performs a force-clear + full diff redraw of the viewport.

On exit, `restore()` clears the viewport area (`MoveTo` + `Clear(ClearType::FromCursorDown)`) before disabling raw mode and restoring the cursor.

### Preview Component

Always occupies exactly 1 row in the viewport. Shows `streaming_preview` content (partial stream content not yet terminated by `\n`). User messages have no trailing `\n` so they stay in preview until the AI stream arrives. The preview padding shows an animated 2-char braille spinner with Nord color gradient when `is_processing` is true, or 3 spaces when idle.

### Queued User Input

When a user submits normal text while a turn is already processing, the
conversation engine stores it in the steering queue and emits a queue status
update. The queued text is not rendered as a user message yet. After the active
turn ends successfully or is cancelled, the bridge drains one queued message, calls `start_user_message` for
that drained text, emits the resulting user stream/status to the TUI, and only
then submits it to the session actor. This keeps scrollback, transcript state,
queue counters, and the actual session submission in the same order.

## Async Pattern (SQ/EQ)

Talos uses a dual-channel architecture for asynchronous communication.

*   **Submission Queue (SQ)**: A bounded channel for sending commands to the agent loop. This prevents the system from being overwhelmed by requests.
*   **Event Queue (EQ)**: An unbounded channel for streaming status updates, logs, and partial results back to the UI.

This separation ensures that the core agent loop remains responsive while providing real-time feedback.

## Turn Loop Lifecycle

Each turn in the agent loop follows a deterministic lifecycle.

1. **Prepare**: Fetch session history and compact context.
2. **Predict**: Send the prompt to the LLM.
3. **Analyze**: Parse the LLM response for content or tool calls.
4. **Execute**: If tool calls exist, route them through the tool pipeline.
5. **Observe**: Capture tool output and append it to the session.
6. **Finish**: Determine if the task is complete or if another turn is needed.

## Self-Evolution Engine (I008)

The evolution engine implements a 4-phase learning loop per ADR-001.

### Learning Loop

```text
Observe -> Extract -> Store -> Apply
   ^                           |
   |___________________________|
```

1. **Observe**: `TurnObserver` captures signals (error, correction, satisfaction, inefficiency) with intensity scores.
2. **Extract**: `PatternExtractor` identifies patterns from observations using rule-based logic with contradiction detection.
3. **Store**: `KnowledgeStore` persists patterns in SQLite with confidence scores and evidence counts.
4. **Apply**: `BehaviorAdapter` injects high-confidence patterns into the system prompt.

### Cognitive Feedback

Patterns use evidence-based confidence scoring with 70-day half-life time decay:

- **Confidence**: Increases with supporting evidence, decreases with contradictions
- **Time Decay**: Older evidence has less weight (half-life: 70 days)
- **Minimum Threshold**: Only patterns with confidence ≥ 0.7 and evidence ≥ 3 are injected

### Integration Points

- **TUI Evolution Panel**: Visual display of learned patterns (Ctrl+E to toggle)
- **`--learned` Command**: CLI command to inspect evolution data
- **System Prompt Assembly**: High-confidence patterns are injected as natural language instructions

## Tool Execution Pipeline

Tools never run with direct system access. They follow a four-stage pipeline.

```text
LLM Request -> [ Approval ] -> [ Sandbox ] -> [ Execute ] -> [ Retry ]
```

1. **Approval**: The `PermissionEngine` checks if the tool call matches allowed patterns. If not, it prompts the user.
2. **Sandbox**: The `SandboxProvider` creates an isolated environment (e.g., a restricted directory or container).
3. **Execute**: The tool runs inside the sandbox.
4. **Retry**: If the tool fails with a transient error, the pipeline can attempt a recovery or ask the LLM to fix the input.

For the three built-in [ordinary HTTP tools](../decisions/139-tool-redirect-confirmation.md),
the tool retains each prepared redirect request in memory. The agent rechecks the
destination against the live permission session and hooks. Each 302 requires a
fresh human decision through the host's one-use channel. Auto delegates this decision
directly. The transport drops caller headers on an origin change and refuses unsafe
replay. All hops share the request deadline. The save tool rechecks the original target
and authority before writing. Recoverable writes still require a separate admission.
System-managed GitHub package delivery follows [ADR-138](../decisions/138-github-bundle-delivery.md).

Permission checks use invocation-specific profiles. A simple tool exposes one facet derived from
`ToolNature`; a hybrid tool exposes every risk surface through `ToolPermissionFacet` plus a
resource kind such as path, domain, command, or remote. The permission engine evaluates all facets
conservatively: any denied facet denies the call, otherwise any ask facet requires approval, and
only an all-allow profile executes. Agent, CLI/TUI, MCP, and `talos-runtime` use the same profile
evaluation path. `PermissionRequest` plus diagnostic-only `PermissionContext` enter the structured
evaluator, which returns a `PermissionDecisionReport` containing every per-facet outcome and a
closed redaction-safe reason/source pair. Legacy `evaluate`, `evaluate_with_nature`,
`evaluate_profile`, and `evaluate_facet` delegate to that evaluator and project the unchanged
`PermissionDecision`.
Serialized/Debug report surfaces omit raw input, resource and description values, provenance names,
and free-form denial text. Runtime mode and interaction capability are recorded but do not resolve
`Ask`; composition roots retain their existing behavior until PERM-006-C.

## Context Compaction Pipeline

Unreleased I312 / ADR-096 uses one structured checkpoint pipeline for automatic
and manual compaction. The admission estimate includes the assembled prompt,
tool schemas, image reserve, safety margin and configured output/reasoning reserve.
Resolved model limits drive the policy: automatic checkpointing starts at 95%
pressure; manual `/compact` becomes eligible at 80%. Fixed overhead that cannot
fit is refused. These are local estimates, not provider billing usage.

[I426](../iterations/I426-single-turn-compaction.md) lets automatic and manual
folds recover space within one tool loop. An older prefix remains the first
choice. Within the recent window the planner can additionally select earlier
complete tool batches in order, targeting 80% with room for the rendered
checkpoint. It keeps user input and steering, system instructions, incomplete
calls, protected reasoning replay, the latest batch and pending images. Exact
source identities and bytes, complete pairing, safe projection, validation,
net savings and final whole-request admission precede atomic installation.

A failed replacement keeps the verified view. If necessary the request can
omit at most 64 eligible batches, preferring greater token savings and breaking
ties by age. The planner counts the omission notice and reserves before
dispatch. If the request still exceeds capacity it stops. The turn ledger
rejects known resends before prompting again and still reserves execution
atomically after authorization.

Raw Actor history remains authoritative. Durable Runtime sources use
storage-issued identities. CLI Session recovery can bind sources to content.
Cooperative scans renew the 2 MiB byte budget between batches under one
deadline. Oversized individual records fail the binding. Only authenticated
contiguous history prefixes can use Session archival. Interior checkpoints
stay in memory and are rebuilt from original records as needed. Summarizer
input excludes private arguments, reasoning, images, UI-only output and
unverified recovered tool payloads. Transient status carries numeric estimates
and bounded reasons.

Manual work queues at a complete tool-batch boundary or turn completion. At turn
return, advisory pressure based on the last request plus finalized output can mark
future need; it makes no model call and does not bypass the next request's budget
check. Cancellation before installation preserves the prior projection.
The deprecated bare-history `Compactor` model methods fail closed; they are not a
second summarization path. See [SDK migration](RUNTIME-SDK-CONTRACT.md#unreleased-i312-manual-compaction-migration).

The [model checkpoint tools](RUNTIME-SDK-CONTRACT.md#model-checkpoint-tool-registration-i313-next-minor)
retain their separate older-prefix authority. The additional ranges selected
by the host grant no model history access.

## Storage Architecture

Talos uses a progressive storage strategy (ADR-002). The phase headings below are a **historical
rollout record**, retained to preserve the original iteration evidence; they are not an exhaustive
current inventory. The current boundary is JSONL for transcript source-of-truth data, SQLite
indexes/structured stores where queryability requires them, and TOML/JSON/Markdown for user-editable
configuration and instructions.

### Phase 1: Pure Files (I001–I005)

No database dependency. All data is file-based:

*   **Sessions**: JSONL append-only logs (`~/.talos/sessions/<project>/<id>.jsonl`). One JSON object
    per line. Crash-safe (only the last line can be corrupted).
*   **Configuration**: TOML files with `${ENV_VAR}` substitution and layered merging
    (`~/.talos/config.toml` + `.talos/config.toml`).
*   **Permission rules**: Inline in configuration (no separate rule files yet).

### Phase 2: SQLite Introduction (I006)

Session metadata indexing and full-text search require a database:

*   **SQLite** (via `rusqlite/bundled`, ADR-008): `~/.talos/sessions/index.db`.
*   **Session messages** remain as JSONL files (source of truth). SQLite stores metadata only.
*   **FTS5** virtual table for full-text search across session content.
*   Storage is implemented directly with rusqlite calls; trait extraction is deferred until a
    second storage engine is real.

### Phase 3: SQLite Extension (I008)

Evolution engine requires structured queries for observations and patterns:

*   Bundled SQLite is also used by `talos-evolution` for `observations`, `patterns`, and
    `pattern_conflicts` tables.
*   Patterns include cognitive feedback fields: confidence, evidence counts, time decay (ADR-001).
*   Evolution storage is implemented directly with rusqlite calls under the same ADR-008 exception.

### Current File-Based Boundaries

These user-editable domains currently remain file-based:

*   **Configuration**: `~/.talos/config.toml`, with environment substitution and the separate
    `~/.talos/credentials.toml` snapshot merged when present.
*   **Skills**: Markdown files with YAML frontmatter under workspace/global `.talos/skills/` roots
    and the optional shared `~/.agents/skills/` root.
*   **Permission rules**: JSON configuration files (`.talos/permissions.json` in the project and
    `~/.talos/permissions.json` when present).
*   **Agent context**: Markdown files (`AGENTS.md` at project root and `~/.talos/AGENTS.md`).

### Model-managed notebook

[ADR-161](../decisions/161-model-managed-notebook.md) assigns one optional
`memory` tool to the active model. The CLI and TUI use the same Runtime
registration as the SDK and Desktop. The host selects a private profile and
the current durable identity. New runtimes discover a static policy only when
the built-in tool is present. No background worker or prompt preview reads pages.

[STORE-002](../backlog/active/STORE-002-storage-capability-contracts.md)
keeps each operational contract in its domain. In `talos-memory`,
`NotebookStore` binds a private profile and retires durable sessions.
`NotebookPersistence` applies validated page operations through that binding.
The [SDK](RUNTIME-SDK-CONTRACT.md#replace-the-notebook-store-in-an-sdk-host)
accepts a host implementation with `RuntimeBuilder::notebook_store`.
`notebook_profile` selects the bundled SQLite adapter. The capability registry
remains descriptive. Neither the model nor Agent chooses the storage engine.

Agent supplies the current user text to trusted preparation. Permission checks
bind a one-use operation to the selected implementation. Runtime presents separate
model and observer projections. The model receives untrusted tool data, while
tool summaries enter display and durable replay. Ordinary user messages and
model responses may still quote a page. The notebook transaction checks the
consent epoch, book, replay receipt, revision, source and size limits. Session
retirement fences previous handles before removing the transcript. TLOG,
checkpoint and compaction continue to own conversation continuity.

The [notebook guide](NOTEBOOK.md) explains local controls, migration, error
recovery and erasure. Legacy data is available only through the isolated owner
review path. The model never queries it.

### Current SQLite Boundaries

SQLite is used directly via `rusqlite/bundled` in `talos-session`, `talos-evolution`,
`talos-memory`, and `talos-exploration`; `talos-models` also contains a non-runtime catalog store.
This exact 4+1 allowlist is governed by ADR-008 and mechanically checked from locked Cargo metadata;
see the [SQLite consumer inventory](SQLITE-CONSUMER-INVENTORY.md) for ownership, schemas, migration
and existing failure evidence. Workspace-only transitive reachability is layering, while a new
workspace-to-non-workspace edge reaching `libsqlite3-sys` requires an ADR update before merge.
Domain-owned traits cover operational behavior. SQLite connections, schema changes and file management stay inside their implementing domains.

`rusqlite/bundled` is an explicit ADR-008 exception to the general no-C/C++-bindings rule. SQLite is
compiled into the Talos binary, so users do not need a system SQLite installation. The final binary
is still platform-linked (for example, macOS system frameworks), so this is "SQLite self-contained",
not "fully static binary".

## Plugin System

The current extension boundary is explicit and layered, as constrained by ADR-027:

1. **Hooks**: `talos-plugin` provides `HookRegistry`, `HookHandler`, and built-in handlers for
   lifecycle events. This is an in-process product capability, not a dynamic library loader.
2. **WASM packages**: the CLI loads local packages selected by explicit paths, validates a
   `PluginManifest` whose executable carrier is currently `wasm`, and adapts read-only WASM tools
   through the existing `AgentTool`/`ToolRegistry` and permission path. Traps, timeouts, malformed
   modules, and bounded-output failures are reported as tool/plugin errors.
3. **MCP**: process-isolated external tools and resources use the separate `talos-mcp` client/server
   boundary and session-scoped startup described above.

The CLI can install one signed language package over HTTPS after explicit approval. Automatic
plugin discovery, native library loading and alternative carriers such as Lua remain outside
this installation path. Plugin manifests may describe skills, tools and hooks. Executable
registration remains explicit at the product composition root.

[ADR-123](../decisions/123-language-capabilities.md) separates build facts from installation and
session state. `talos-text::KNOWN_LANGUAGES` supplies the exact file extensions and neutral aliases.
Each entry's `builtin_support()` uses the same guarded grammar lookup as the built-in provider.
Without `code-intelligence`, identity remains available and the operation lists are empty.
The [CLI inventory](LANGUAGE-PROVIDER-DISTRIBUTION.md#inspect-this-build) pairs those facts with
the exact name lookup in `talos-plugin` before model or project startup. The installer retains
the package checks. No source or installed provider participates in that diagnostic.

[ADR-121](../decisions/121-explicit-language-routing.md) and
[ADR-122](../decisions/122-cli-language-routing.md) define one explicit language selection
per runtime. The CLI obtains each canonical declaration and provider from the same admitted
instance and retains the lifecycle controller. Print, piped input, inline, RPC and the TUI
compose the four built-in symbol tools with that selection before registering plugin tools.
They preserve tool identity, workspace paths, search configuration and permission checks.
Only the assigned provider receives admitted source. Unassigned languages use the grammars in
this build. Without one, the renderer keeps plain text and directory queries
[report omissions](LANGUAGE-PROVIDER-DISTRIBUTION.md#partial-directory-results).

In the TUI the renderer follows the published command sender used by `/plugins`. Other CLI
consumers publish after registration succeeds and keep the selection across turns.
Retirement revokes retained handles, including tools from mixed packages. A turn interrupt
alone leaves unrelated providers available. The legacy REPL has no symbol tools. See
[language selection](LANGUAGE-PROVIDER-DISTRIBUTION.md) for failure and recovery behavior.

[ADR-140](../decisions/140-saved-languages.md) adds a separate operator decision for future
CLI and TUI use of installed Rust and Python packages. Each schema 6 selection binds one
choice to the exact receipt pair, generation, trust, language revision and verified payload.
Any explicit input or invocation opt-out skips the whole saved set. A blocking worker checks
the inventory offline and pins eligible versions before runtime publication. Each provider
serializes first use, checks authority before the ABI probe and source delivery, and discards
late results. The TUI queues at most four background highlights and checks the original
block and live provider before updating its colors. See [operator recovery](OFFLINE-BUNDLES.md#recover-a-language-choice).

The optional `talos-plugin/archive` feature exposes the [ADR-118](../decisions/118-tbnd.md)
offline reader. `PortableArchive::read` checks a TBND v1 header, one schema 3 manifest and one
Zstandard frame in memory. The Rust decoder limits its window to 8 MiB before allocation and
checks the exact output, per-file SHA-256 and end of input. The reader lends immutable
component and asset bytes. The [Test Kit](../../crates/talos-plugin-testkit/README.md) uses this same
reader for static validation. Its explicit dynamic checks use the existing bounded WASM
admission and execution path against those bytes. The reader does not confer publisher trust,
extract files, register components or run code. Directory installation and explicit activation
retain their existing behavior.

For [ADR-136](../decisions/136-native-tbnd-inspection.md), the CLI and Kit call
`talos_plugin::archive::inspect_native` on an explicit file and expected target. It shares the
TBND v1 framing, payload checks, limits and target list. A separate closed schema 4 describes
native helpers and their resources. The Rust `object` reader checks executable headers and load
tables in memory. Only the complete static report leaves this path. The inspection target
cannot change host selection.

[ADR-137](../decisions/137-native-offline.md) adds `signed::native` for the local `--native`
profile. The shared verifier selects the running build's exact OS, CPU and ABI from the signed
index. It checks the whole-file digest and runs the same schema 4 validator before storing an
intact archive. Native consent, receipts and selections use schema 5. The ID keeps its target
across upgrades, interrupted publication, rollback and removal. Discovery checks component
conflicts and keeps helpers out of language binding. Existing portable entry points and HTTPS
still require a schema 3 language package. No path here extracts or starts a native program.

The CLI enables `talos-plugin/signed-bundles` for [offline administration](OFFLINE-BUNDLES.md)
before model setup. [ADR-117](../decisions/117-signed-offline-bundle-installation.md) restricts
the transport-free TUF verifier to a closed Ed25519 profile. Talos authenticates the operator's
initial pin, verifies target selection and binds consent to the complete preview. The per-ID
writer persists verified trust progress separately from immutable version directories and the
atomic current/previous selection. Target custom schema 2 binds the whole `.tbnd` file.
The shared reader inspects the exact signed bytes before storage as `bundle.tbnd`. Offline
operations do no networking. Neither path activates a guest or grants any permission.

[ADR-119](../decisions/119-language-download.md) adds an explicit [single-language request](LANGUAGE-DOWNLOAD.md).
Only the CLI implements HTTPS. A blocking worker drives the common trust and storage engine
and supplies a bounded fetch callback for host-derived names. Each contacted TLS origin gets its own checked
public DNS answer. Signed metadata precedes consent. An approved request
checks the offer twice. If the per-ID lock exists, the second check holds it. Otherwise the host
creates the lock only after both offers match the approval, then rechecks local trust, selection
and the initial directory contents under the lock before committing the change.
The host rechecks the single ABI 2 guest and both required assets even for cached files.
Trust stays at schema 2. HTTPS receipts and mixed selections use schema 3. The separate
[Test Kit](../../crates/talos-plugin-testkit/README.md) build omits the signing and network paths.
No ordinary startup, SDK, model or workspace input can initiate this command.

[ADR-138](../decisions/138-github-bundle-delivery.md) maps the requested language and version
to one [GitHub Release](LANGUAGE-DOWNLOAD.md#use-github-releases). The CLI translates host-derived
names into flat attachment names. The private TUI can use the same transport with an approved
record via `signed::demand::Offer::version`. The shipping table remains empty.
Only this repository and tag may return one validated 302 to GitHub's release asset service.
Each origin has its own TLS client and frozen addresses. Both share the original deadline.
The verifier sees the stable base throughout. The temporary URL never enters consent or storage.
Ordinary HTTPS directories, mirrors and tool requests retain their own policies.

[ADR-129](../decisions/129-language-mirror.md) extends this command with one optional alternate.
The CLI owns address resolution, TLS and shared time, byte and request limits.
The `signed::download::mirror` API binds both addresses in order, cached availability and
possible receipts in a distinct approval domain. Its callback receives the base, relative path
and response limit. Only `signed::Error::Unavailable` permits one switch. The library
checks completed metadata against the alternate before continuing and verifies the
actual supplier of a new target in the selection. Reusing a file keeps its source.
The single-source API, approval and on-disk schemas stay compatible.

[ADR-120](../decisions/120-local-bundle-discovery.md) adds [read-only discovery](LOCAL-BUNDLES.md)
inside `talos-plugin/signed-bundles`. The inspector tries existing shared locks and reuses the
signed store and static TBND validators. It keeps local evidence, exclusions, conflicts and actual
session observations separate. The CLI owns `bundle list` and local TUI scheduling. Desktop
schedules a separate live Settings check. Only the opt-in runtime SDK accepts an embedding
host's private root. No discovery result enters model context, session persistence or activation.

[ADR-141](../decisions/141-sdk-languages.md) adds [one-session SDK admission](RUNTIME-SDK-CONTRACT.md#installed-languages-in-one-runtime)
behind `talos-runtime/managed-languages`. The host presents private evidence and supplies
one consumed choice per language. The builder checks the final registry after preset
composition. Only existing built-in symbol registrations can receive `talos_text::LanguageRoutes`,
also used by the CLI. The signed store verifier pins a complete batch on a worker.
A matching permitted operation initializes the guest and rechecks local authority.
Under Tokio, provider-backed symbol tools run on blocking workers. Shutdown retires
language routes even during a graceful turn, discards late results and bounds the wait
for retained tool contexts. Observations and control handles keep no version lease after
the last operation. The embedding application owns the consent UI and session identity.

[ADR-142](../decisions/142-desktop-languages.md) applies this path to new and resumed
[Desktop tasks](../../crates/talos-desktop/README.md#choose-installed-languages-for-a-task).
The live host uses its Tokio executor and the default private user store. GPUI presents a
private request per package with a single-use reply channel. The current host generation
must return the verified batch before the window releases the initial prompt. Resuming
restores durable conversation history with fresh choices. Settings inspection, tool
approval and language selection have separate lifetimes.

[ADR-131](../decisions/131-installed-publisher.md) adds [offline publisher inspection](LOCAL-BUNDLES.md#check-the-publisher-offline)
in `talos_plugin::signed::publisher`. It shares the locked inventory and single-language profile
with session admission. It rechecks the selected receipt and TBND, inventory, policy and expiry
under the same budgets. It works with `signed-bundles` alone. Only the host distribution can
supply records for the initial root and exact release. This build ships an empty table.
The comparison reads the trusted local history after rotation and never executes a guest.
Session consent, current metadata and action permissions remain separate checks.

[ADR-124](../decisions/124-bundle-policy.md) adds explicit [operator edits](LOCAL-BUNDLES.md#record-exclusions)
through `talos_plugin::signed::policy` and `talos bundle policy`. The signed feature shares the
policy reader and bounded root enumeration with discovery. The caller obtains consent to
the exact preview. One exclusively created `discovery.pending` serializes edits across IDs.
The editor rechecks the prior policy, syncs and verifies the new bytes, rechecks the prior
policy again and publishes by same-directory rename. The CLI runs this before model setup.
The runtime SDK, Desktop and installer keep read-only access to this policy.
The interactive host can confirm a disable through the same editor. No edit
changes a trust record, selected release, grant or producer artifact.

[ADR-133](../decisions/133-language-request.md) adds a [private language panel](LANGUAGE-DOWNLOAD.md#ask-in-the-tui).
The TUI handles its own input and one-shot replies outside the conversation channel.
The CLI resolves the sender, language binding and private store. A blocking worker uses
`signed::demand` for bounded inventory, the immutable publisher table and separate
metadata and installation choices. The shipping table is empty. The CLI supplies HTTPS.
The first installation owns a new ID directory and the installation lock. At publication
the installer reserves the policy writer name and checks the language revision and local
inventory. It holds the session guard through the selection rename. A confirmed disable
uses the same guard at policy rename. Session replacement and cancellation invalidate
outstanding choices. Installation leaves the guest inactive.

[ADR-125](../decisions/125-managed-language-session.md) adds [session approval](LOCAL-BUNDLES.md#choose-an-installed-language).
With `signed-bundles`, `wasm` and `code-intelligence`, `talos_plugin::signed::session` captures
checked single-language bytes during the bounded inventory. Only `bind` can compile and probe
these bytes after checking all choices, local eligibility and host conflicts. It returns
runtime owners with guarded contexts and no raw guest access. The CLI prepares a private
batch on a blocking worker. The existing symbol and highlight routes publish together.
Only the CLI and TUI opt in. The producer owns guest build, notices, signing and publication.

On every operation the managed wrapper checks the exact language, live owner, local policy,
private paths, receipt, retained TBND digest and trust under a shared nonblocking installation
lock. An updated trust record must authenticate the pinned target and respect the previously
observed role versions. An unobserved intermediate root requires fresh approval. The wrapper
releases the lock before executing WASM. Retirement withdraws the registration, rejects new
calls and discards late results. The receipt lease lasts until the final provider reference drops. The TUI
checks the binding during local diagnostics and displays its version separately from the disk
selection. Neither approval material nor paths enter the model or transcript.

[ADR-126](../decisions/126-managed-bundle-uninstall.md) adds [offline uninstall](LOCAL-BUNDLES.md#uninstall-one-bundle)
through `talos_plugin::signed::uninstall` and the CLI. Binding acquires a shared lock on the
immutable version receipt under the installation lock. Uninstall rechecks consent under the
exclusive installation lock, then takes all receipt locks exclusively in numeric version order.
Every lock is nonblocking. The policy writer compares the previous document and records
removal before a schema 4 record atomically deselects the ID. Only verified TBND files in
the approved inventory are unlinked. Active selection schemas 2 and 3 remain unchanged.

Trust keeps the initial pin, latest root and history commitment. Receipts cannot cite a future
root. The host checks the initial fingerprint for version 1 and the current fingerprint and
authorized target signer IDs for the current root. It does not retain intermediate key sets
for historical revalidation. The retained identity constrains reinstall. A receipt alone
never grants selection, execution or permission. The producer and Test Kit require no access
to the private installation store.

[ADR-127](../decisions/127-managed-language-revocation.md) records independent Rust and Python
revisions in schema 2 of `discovery.json`. An absent file or valid schema 1 policy gives both
languages revision zero. The editor and uninstaller advance only the affected counter on an
approved exclusion change and publish it atomically with the new policy. Revision zero keeps
the original session preview. A nonzero revision enters the session digest and remains with
the binding. Diagnostics and dispatch compare the current revision after waiting, including
on first use of a prepared runtime. A mismatch retires the binding even after a clear.
Older clients reject the whole document. Follow the [recovery guide](LOCAL-BUNDLES.md#recover-an-interrupted-edit)
and preserve the latest counters.

For TUI `/plugins`, the CLI pairs the explicit package summary and source observations with
the current session command channel. `signed::discovery::is_display_label` checks the display
syntax for both sections. `ConversationEngine::plugin_diagnostics` renders the supplied explicit
packages for this request only. An empty slice means no packages loaded. Missing evidence means
unknown. The existing `handle_slash_command` path keeps its configured package list. Neither
the engine snapshot nor the managed store receives a copy of the local inspection report.

`PluginLifecycle` separates Unloaded, Loaded, Initialized, Active and Stopped. A companion
`capability_provider` table (schema version 1) leaves public legacy manifest constructors and
persisted files unchanged. Tool bindings are checked against actual WASM imports and `run` export
types before activation; initialization never instantiates guest start functions. Legacy arbitrary
names/versions remain in metadata/provenance, with hex-encoded internal IDs and version-1 adapter
contracts rather than imposing new descriptor syntax on old packages.

Provider publication and tool admission use the controller's shared lifecycle gate. Stop takes
that gate, transitions to Stopped and withdraws its registry lease. An execution admitted before
the fence may finish, even if scheduled afterward; subsequent admissions fail closed. Guest code
does not hold the gate. Failure or cancellation stops the affected Plugin; a retained tool handle
keeps the same fence, not an independent executable lifetime. Host tool entries are not removed
by provider withdrawal, so unrelated contributions are never deleted. CLI print/TUI share this
implementation and retain existing contribution collision, permission and disclosure behavior.

## Channel Topology Audit (ARCH-032, 2026-07-09)

An audit of all producer/consumer channels across the workspace verified continued compliance
with ADR-006 (no global event bus, no uncontrolled broadcast, no multi-consumer side channel).
The audit covered all src/ files in `talos-agent`, `talos-cli`, `talos-conversation`,
`talos-core`, `talos-evolution`, `talos-mcp`, `talos-memory`, `talos-permission`, `talos-plugin`,
`talos-runtime`, `talos-session`, and `talos-tui`.

### Channel Classification

Every channel in the workspace falls into one of these categories:

| Category | Pattern | ADR-006 Status | Count |
|---|---|---|---|
| SQ/EQ session seam | `mpsc::channel<SessionOp>` (bounded 512) + `mpsc::unbounded_channel<SessionEvent>` | Adopted (A+B) | 2 |
| Per-turn agent event channel | `mpsc::unbounded_channel<AgentEvent>` scoped to one turn | Compliant (A) | 1 |
| Per-turn result oneshot | `oneshot::channel<TurnRecord>` scoped to one turn | Compliant | 1 |
| L1 UI event loop | `mpsc::unbounded_channel<AppEvent>` single consumer | Adopted (A) | 1 |
| Conversation bridge | `mpsc::unbounded_channel<UiOutput/UserInput/AgentEvent>` | Compliant (A) | 5 |
| Session lifecycle | `mpsc::unbounded_channel<SessionLifecycleRequest>` | Compliant (A) | 1 |
| Watch state distribution | `watch::channel<Session/Sender<SessionOp>/ModelInfo>` | Compliant — state cache, not event broadcast | 3 |
| MCP request/response | `oneshot::channel` for JSON-RPC correlation | Compliant — bounded request/response | 5 |
| WASM watchdog | `std::sync::mpsc::channel<()>` scoped to one `execute_inner` call | Compliant — single-consumer, function-local | 1 |
| Per-turn stream | `mpsc::unbounded_channel<String>` for text stream to TUI | Compliant (A) | 1 |
| Sync crates (no channels) | `talos-session`, `talos-permission`, `talos-memory` | N/A — pure sync | 0 |
| Dashboard (no channels) | Pre-computed `DashboardSnapshot` served via HTTP | N/A — no channels | 0 |

**Zero `broadcast::channel` usages across the entire workspace.**

### Watch Channel Analysis

Three `watch::channel` instances exist in `run_tui_mode` (`talos-cli/src/mode_runners.rs:702-704`).
They distribute **state snapshots** (current `Session`, current `mpsc::Sender<SessionOp>`, current
`ModelInfo`) across session switches — not event streams. Each has exactly one sender (the session
handler task) and typed, named receivers. This is the "deterministic fan-out from a single consumer"
pattern that ADR-006 §73-75 explicitly endorses as the correct alternative to pub/sub.

### Hook Dispatch (Not a Channel)

The hook system (`HookRegistry` in `talos-plugin/src/registry.rs`) uses **sequential trait-method
dispatch**, not channels. `HookRegistry::dispatch()` iterates `HashMap<HookEventKind,
Vec<Arc<dyn HookHandler>>>` and calls `handler.on_event()` synchronously. `EvolutionHookHandler`
and `LoggingHandler` are registered per-Agent — there is no global event bus and no per-path
evolution observer channel (ADR-006 §117-129).

### Channel Topology Diagram

```text
┌─────────────┐     SessionOp (SQ)     ┌──────────────────┐
│  CLI / TUI  │ ──────────────────────► │ AppServerSession │
│  (producer) │                         │     (actor)      │
└─────────────┘                         └────────┬─────────┘
       ▲                                         │
       │                                         │ SessionEvent (EQ)
       │                                         ▼
       │                                  ┌──────────────┐
       │         UiOutput                 │   Bridge     │
       │ ◄─────────────────────────────── │ (conversation│
       │                                  │    loop)     │
       │         UserInput                └──────┬───────┘
       └──────────────────────────────►          │
                                                 │ SessionLifecycleRequest
                                                 ▼
                                          ┌──────────────┐
                                          │ Mode Runner  │
                                          │ (session mgmt)│
                                          └──────────────┘
```

All arrows are single-consumer mpsc. Watch channels (state distribution) are not shown — they
carry last-value state snapshots, not events.

### Compliance Verdict

**Fully compliant with ADR-006.** No deviations found. No remediation required. All channels
trace to concrete single-producer/single-consumer pairs or bounded request/response patterns. The
hook system uses trait-method dispatch (not channels), with per-Agent `HookRegistry` instances.

### Semantic Follow-Up (ARCH-033 / I115, 2026-07-11)

The topology verdict above remains historically accurate for ADR-006's narrow question: there was
no global broadcast bus and every channel had an explicit consumer. Its final “no remediation” claim
did not cover semantic ordering or state ownership. A follow-up audit found that nested
`StreamMessage` receivers created a second ordering domain, provider-response `TurnEnd` competed
with session `TurnCompleted`, CLI modes persisted/reconstructed turns differently, and RPC bypassed
the session seam.

I115 corrects those findings under ADR-039:

- canonical EQ events are `TurnEvent { session_id, turn_id, sequence, payload }`;
- one FIFO `UiOutput::Content` path carries live text with tool/reasoning/status projections;
- steering drains only on authoritative session completion;
- `AppServerSession` owns successful turn-message persistence;
- TUI, interactive, inline, print, embedded runtime, and RPC use the session protocol.


### Model wire-protocol construction (PROVIDER-008-A)

`talos-config` resolves model-explicit, provider-explicit, reviewed catalog-model and confirmed
provider signals in that order, with conservative Chat fallback and visible provenance.
`talos_provider::openai_responses::factory::build_configured_provider` is the shared adapter construction boundary used by
hosts. Dedicated Chat, Responses and Messages module groups map wire requests/streams to existing
`LanguageModel` events; hosts retain credential lookup and model/variant materialization.
Responses is stateless (`store: false`, no `previous_response_id`); an error never triggers a
cross-protocol retry. Reviewed model endpoints are paired with their wire protocol and suppressed
for changed gateways or incompatible explicit wire overrides. Public Copilot uses a narrowly
origin-checked static Bearer transport profile; no OAuth or enterprise routing is implied.
See [protocol and migration reference](PROVIDER-PROTOCOLS.md),
[ADR-093](../decisions/093-openai-responses-protocol-boundary.md) and the
[reviewed catalog ledger](PROVIDER-008-A-CATALOG-PROTOCOLS.md).
The unreleased Gemini candidate (I310 / #838) adds stateless `streamGenerateContent` encoding
with distinct AI Studio key and Vertex project/location OAuth transports. Vertex credentials are
loaded lazily; request previews do not read ADC. Credential destinations and redirects are bounded
by ADR-094. Native, Compat and TalosStrict browser turns retain signed originals in nonserializable
live Actor custody, while durable messages contain only privacy projections and opaque markers.
The sealed request binds those markers before provider encoding restores the signed content.
Reopen, fork or generation replacement cannot reconstruct custody. When history still contains
private replay markers, continuation fails before model dispatch.
Only the two exact Flash catalog/profile pairs documented in PROVIDER-PROTOCOLS infer Gemini;
explicit protocol overrides and replaced endpoints retain resolver precedence. Full candidate
acceptance is pending. Azure and Bedrock remain separately governed sibling work.

### Azure transport boundary (I323 implementation candidate)

An explicit Azure profile composes the existing Chat or stateless Responses adapter with validated
resource origin, deployment mapping, API mode and exclusive authentication headers. Logical model
identity remains available for capability decisions; only the wire model uses the deployment alias.
The transport disables redirects and rejects endpoint overrides before dispatch. Responses opaque
reasoning is bound to the full Azure destination/deployment identity before persistence and is
removed when that identity changes. API keys and supplied Entra tokens never share a request;
credential acquisition and automatic refresh beyond supplied tokens remain #132. See ADR-103 and
PROVIDER-PROTOCOLS for configuration and acceptance boundaries. No new parser or cloud SDK is added.
