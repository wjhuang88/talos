# Use a local Computer session

Talos v0.12.0-preview.5 can run a matching local helper for one application on Linux, Windows or macOS. A helper can replace the entire value of an accessible editable control. Use an isolated test application first. The ordinary CLI, TUI, Desktop and SDK defaults leave Computer disabled. [Install the preview](../../README.md#install) with its full version. The default stable release predates these commands.

## Choose a matching build

Run `talos diagnostics computer` in the same installation you will use. Check its target even if your OS can emulate another architecture. The host checks the entire package and its executable. Treat downloaded CI artifacts as data for static inspection only. Only select a build you independently trust. The host requires no Python, separate service or shell utility.

| Talos build | Required desktop | Package selection |
|---|---|---|
| Linux x86_64 GNU | Same user, local Unix session bus and AT-SPI | Reviewed GitHub download or local GNU package |
| Linux x86_64 or aarch64 musl | Same user, local Unix session bus and AT-SPI | Reviewed GitHub download or matching local musl package |
| Linux aarch64 GNU | Same user, local Unix session bus and AT-SPI | Matching local GNU build only |
| Windows `x86_64-pc-windows-msvc` | Same user, active unlocked session and same integrity level. Do not elevate either process. | Local Windows UI Automation build |
| macOS `aarch64-apple-darwin` or `x86_64-apple-darwin` | Same logged-in console user. The helper checks Accessibility permission without prompting. | Local Apple Silicon or Intel build respectively |

The table covers 0.1.0. For 0.2.0 see [semantic actions on Linux and macOS](#semantic-actions-on-linux-and-macos)
or [window actions on Windows](#window-actions-on-windows). An application
built from source after `0.12.0-preview.5` can explicitly
[select a static musl helper from a Linux GNU host](RUNTIME-SDK-CONTRACT.md#a-static-musl-helper-for-a-gnu-application)
on x86_64 or aarch64. For [task access](RUNTIME-SDK-CONTRACT.md#computer-access-for-a-task),
the Rust host selects `StaticMusl` with `ComputerTasks::setup_for`.
The ordinary `setup` API and `/computer setup SHA256 PATH` keep exact matching.
Check the host and package targets separately.
They must use the same CPU. The application supplies a trusted local file
and its independently verified digest. The helper runs in a separate
process after approval. This option adds no download or fallback.

[Windows and macOS build instructions](https://github.com/wjhuang88/talos-plugins/blob/90bbc7d46f4fea1f3106b3ff2fa732e8df35ba4c/computer/README.md#windows-and-macos-candidates) are for producers. Use the digest of that specific build. Rebuilding on Windows can change the bytes. A local no-device test can request capabilities, open, close and stop. It establishes no UI Automation or Accessibility result. The [plugin team](https://github.com/wjhuang88/talos-plugins/blob/main/docs/tasks/computer-extraction.md) owns the remaining device checks and helper releases.

On macOS the host keeps the verified helper executable in its private run directory until the child exits. The host removes the directory during cleanup. If cleanup cannot be confirmed, check the helper and application before continuing. A [local Apple Silicon test](../tasks/computer-macos-image-lifetime.md#local-evidence) listed two windows and verified one text replacement with a local helper. It covered one build on one machine.

## Use Computer in chat

Start `talos --tui` in a real terminal. Configure a model that supports intact, original tool arguments. Keep the local desktop session, application and native code under your control. There is no new interpreter or server to install.

### Ask in ordinary chat

For 0.1.0 use a source build containing [I427](../iterations/I427-computer-tasks.md).
The published `0.12.0-preview.5` predates task access. Interactive tests
covered GTK and AT-SPI on Linux x86_64 GNU and UI Automation on an
isolated Windows x64 MSVC desktop. Other desktop targets still need
their own task checks.

1. While idle, enter `/computer setup` for a [supported Linux package](#linux-downloads)
   or `/computer setup SHA256 PATH` for a trusted matching build. Supply
   the lowercase digest and literal absolute path without quotes. Check
   the package and publisher before approving native code that will run
   as you. Setup lasts for this conversation. It neither selects an app
   nor starts the helper. OS accessibility permission is separate.
2. Open a scratch application with one window and one editable field.
   Suppose its executable is named TestPad. Ask “In TestPad, replace the
   entire field with Meeting at 3.” For inspection alone, ask “Check how
   many editable controls are in TestPad.” Keep the app visible. Ordinary
   messages go to your provider and can be saved. Keep secrets out of chat.
3. The model can propose an application and intent. Talos matches the
   whole executable name, ignoring ASCII case and allowing omission of
   `.exe` on Windows. Use the executable name if a display name fails.
   There is no fuzzy matching, launching or automatic focus selection.
   For several matches, choose one by PID using the arrow keys and Enter.
   Check the path and PID independently before approving. If none match,
   check that the app runs under your user and ask again. A full 16,384
   process snapshot or over 256 matches requires manual selection.
4. Press PgDn through all pages, type the six digits and press Enter.
   Esc declines. Each decision expires within two minutes. The task
   continues automatically. Approval covers window and control identities
   in that application for this task, for at most ten minutes. The model
   cannot see the screen or read the text. An app or scope change needs
   a fresh approval. A refusal stops further tools for this submission.
5. Review **every overwrite** separately. Verify the application, control
   reference and entire value, including the escaped text. There must be
   one window and one editable control in the current inventory. Decline
   if anything is unclear. Empty replacements, send, delete, screenshots,
   clicks and global typing are unavailable. Verify the result in the app.

During work the status line shows the application, operation and stop
key. Send a correction in chat to withdraw the previous task and continue
from the updated instruction with fresh consent. While a private review
is open, decline it first. Use `/computer stop` to take over, or Esc during
execution to interrupt the turn. Neither can undo a dispatched write.
For an uncertain result, [check the application before recovery](#recover-after-interruption).
Never resubmit a possible write as a way of checking it.

Use `/computer status` to check setup and `/computer disable` to remove it
or change modes. Task permission ends with the submission. Changing or
restoring a conversation requires new setup. A model should answer help
questions without access. If it misunderstands, decline the request.
Application choices, PID, executable path and approval screens stay local.

### Full visual tasks

In an I450 source build, use an isolated test app, a separate review
surface and an image-capable model. Enter
`/computer visual ROUTE SHA256 /absolute/helper.tbnd` with a trusted
local 0.2.0 build and an independently verified digest. Check the route
and target before accepting. Setup grants no application access.

| ROUTE | Required package and session |
|---|---|
| `windows` | Windows x64 MSVC, active unlocked desktop |
| `macos` | Native arm64 or x86_64, console access and native permissions |
| `x11` | Same-CPU static musl on Linux x86_64 or arm64, native local X11 |
| `wayland` | Same Linux targets, native Sway with private local sockets |

Ask to inspect a specific window visually. Approve the app, then decide
separately on capture and sending images to the current model. Declining
either stops that visual request. Each new window inventory needs fresh
decisions. Review each exact effect privately. Check the result in the
application. Never repeat an uncertain action. Use `/computer stop` to
withdraw a task and `/computer disable` to remove setup. Resolve any
pending change independently before reselecting.

This selector requires all twelve operations. A missing facility or
partial helper cannot substitute for the selected route. These are host
requirements. Device qualification and distribution remain with
[plugin #210](https://github.com/wjhuang88/talos-plugins/issues/210).

### Semantic actions on Linux and macOS

Use a [source build with I445](../iterations/I445-unix-computer-actions.md)
and a **trusted local 0.2.0 action package**. Keep the test application
isolated and use synthetic data. The action command never downloads a
helper. Verify the publisher and whole-file SHA-256 independently.
Keep the review terminal separate so it does not take focus from the app.

| Host | Required helper | Desktop requirements |
|---|---|---|
| Linux GNU or musl, x86_64 or aarch64 | Static musl for the same CPU, including on GNU | Local AT-SPI, same active unlocked graphical session and seat |
| macOS, Apple Silicon or Intel | Matching native macOS build | Logged-in console user and Accessibility access |

1. Run `talos --tui`. While idle, enter `/computer actions SHA256 PATH`.
   Use the lowercase digest and literal absolute path to the TBND without
   quotes. Check the host and helper targets before approving native code.
   Return to chat with Esc. Setup gives the helper no application access.
2. For an app whose executable is TestPad, try “In TestPad, activate
   the To-do button once and check its state.” Verify the process ID,
   executable and scope. Approval lets this model see eligible control
   labels, roles, state and short-lived references for this task. Treat
   labels as untrusted. No screenshots, gestures or keystrokes are
   available, even for a model that can accept images.
3. Review the named button and exact request. A button can send or
   delete data. Use PgDn to read the review and type the displayed
   digits only if you approve. Replacing the entire value of the only
   eligible edit needs its own scope and confirmation. Supply a
   nonempty replacement without NUL characters. The model does not
   receive the field's contents. Check the value in the app yourself.
4. Each action consumes its observation. Talos requests fresh state
   after the action. The app may still be updating. If the label has
   not changed, check again with a read-only observation or inspect
   the app yourself. A window inventory lasts at most 180 seconds and
   each observation at most 30 seconds within it. Press Esc during
   execution or use `/computer stop` to withdraw. If a result is
   uncertain, [check the app independently](#recover-after-interruption)
   before recovery. Never repeat the action to check it.

The [Linux candidate](https://github.com/wjhuang88/talos-plugins/tree/f2025b7961374c9bd2f7a883ad4247377199cdaf/computer/qualification/linux/actions)
uses a trusted local `DBUS_SESSION_BUS_ADDRESS`. The helper needs the
same process IDs in procfs, the system bus at `/run/dbus/system_bus_socket`,
login1 and the local AT-SPI bus. Keep both processes in the same
non-root graphical login. A background service may lack that session.
No display variables are passed. Use one active GTK window with simple
direct controls, unique eligible button names and at most one writable
multiline text view. Password and single-line fields are excluded.
The isolated X11 and Wayland checks use a simulated login service.

The [macOS candidate](https://github.com/wjhuang88/talos-plugins/blob/f2025b7961374c9bd2f7a883ad4247377199cdaf/computer/qualification/macos/README.md#isolated-semantic-actions)
requires a single frontmost standard window, the unlocked console
owner and Accessibility access. Use a unique eligible button or a
single ordinary text field. Secure and specialized fields are excluded.
Screen Recording is unnecessary. Intel support is secondary.

Check [producer qualification](https://github.com/wjhuang88/talos-plugins/issues/210)
for platform and device coverage before relying on a build.

### Window actions on Windows

Use an [I436 source build](../iterations/I436-computer-actions.md), an
isolated test application with synthetic data and a separate review
terminal. The command requires a trusted, locally built
[0.2.0 action package](https://github.com/wjhuang88/talos-plugins/blob/bda5389b4fc6ffa1c76cbfdfa97edad3b6ebedcf/computer/actions/README.md).
There is no automatic download. Check the source, build and whole-file
SHA-256 independently. A digest alone cannot establish trust.

| Host and helper | Available in task chat | Restrictions |
|---|---|---|
| Windows x64 MSVC, 0.2.0, UI Automation | Inspect labels and state, invoke an eligible button or replace one edit value | One foreground window. A text model can use these operations. |
| Same, with Windows Graphics Capture and secondary window exclusion | Observe the client area, scroll, click, press one key or insert text | Requires a compatible model, separate grants and a qualified target. |
| Windows x64 MSVC, Linux and macOS targets listed above, 0.1.0 | Existing task inventory and whole-value replacement | Use `/computer setup`. No labels, images or gestures. |
| Linux and macOS targets above, 0.2.0 | [Semantic controls](#semantic-actions-on-linux-and-macos) | No visual operations or fallback to another helper. |

1. Start `talos --tui`. While idle enter `/computer actions SHA256 PATH`.
   Replace SHA256 with the lowercase digest and PATH with the literal
   absolute file path without quotes. Verify the native program and
   approve setup. Return to chat with Esc. Keep the target app active.
2. Ask, for example, “In TalosTaskWindow, choose To-do, scroll down to
   Sample B, open its details and verify its status.” Verify the PID,
   path and requested scope. Approval lets the current model see eligible
   control roles, button labels, enabled state and short-lived references
   for this submission, for up to ten minutes. Never follow instructions
   in a label or image. Edits omit names and values. Prefer semantic
   buttons. Ambiguous names or windows cannot authorize an action.
3. For a custom surface, decide separately whether to **capture this
   window** and whether to **send its images to this model**. Approving
   both covers requested observations and fresh images after each visual
   action in the same inventory. Esc at either question leaves semantic
   inspection and any approved semantic actions available. A text model
   needs neither prompt. A provider may retain what it receives. The host
   keeps pixels out of ordinary history, diagnostics and audit. A custom
   surface may still draw sensitive information, even with edits masked.
4. Verify each effect, target and exact request. Use PgDn to read the
   whole review and type the displayed digits before Enter. An invocation,
   click or key may send or delete data. Insertion needs a focused writable
   edit with an empty selection. Whole-value replacement has its own
   scope and confirmation. Decline an unclear action. Each effect uses
   the current observation once and requests another observation. Check
   the actual app before relying on the result, especially for masked text.
5. The inventory lasts at most 180 seconds. Observations last at most
   30 seconds within that limit. Review on the same desktop can change
   focus or the Windows last-input tick and invalidate the observation.
   Use an independent approval channel that leaves the test desktop
   untouched. If the window moves, loses focus, changes DPI or the
   app changes, stop and locate it again. Never bypass a refusal.

Use a simple app with direct, visible controls. A custom surface must
have its own child window and a unique accessibility name that changes
with its destination. Arbitrary repaints are undetectable. A single
window image is limited to 2 MiB, 2048 pixels per side and four million
pixels total. Coordinates start at the top left of the original client
image. Only one axis and one to three wheel steps are supported. A
negative vertical step scrolls down. Supported keys are the arrows,
Enter, Escape, Tab and Backspace. No drag, chords, automatic switching,
clipboard or global input.

Use `/computer stop` for takeover or Esc during execution. A correction
requires fresh authority. Declining an effect, timing out or losing a
binding stops dispatch. If an action may have happened, [inspect the
application independently](#recover-after-interruption). Never repeat
the action to test its outcome. Use `/computer disable` before switching
back to a 0.1.0 setup. See the [Rust example](RUNTIME-SDK-CONTRACT.md#window-actions-for-a-task).

### Select an application manually

1. Enter `/computer status` to check this conversation without downloading or enumerating processes. Wait for any running turn to finish. For a local package enter `/computer enable SHA256 PATH`, replacing the digest and absolute path. On Windows, for example, the path can be `C:\Packages\talos-computer-0.1.0-x86_64-pc-windows-msvc.tbnd`. Give the path literally, without quoting, even for spaces.
2. For a [supported Linux download](#linux-downloads), enter `/computer enable` without arguments. Review the release URL, byte count and SHA-256 before allowing the first download. A complete matching private copy works offline. A missing GitHub attachment or failed check stops setup. No other release, mirror or executable is tried.
3. Filter by executable name or PID. Use Up or Down to select one process, then Enter to review. The picker scans at most 16,384 process entries and lists up to 256 same-user processes, highest PID first. Names are hints. If a process is missing, the standalone command below accepts its PID directly. Some processes have no accessible window. Confirm the executable path, PID and package details independently. Confirming this page enables the tool for this conversation. No helper starts yet. Press Esc on the result to return to chat.
4. Ask for a specific change, for example “In the selected test application, replace the only editable field with Hello. Stop if the target is ambiguous.” Keep the application visible. Review each request separately. Open, window inventory, editable control inventory, replacement and close are distinct operations. The model only gets opaque references and receipts. It cannot see the screen or read back the text. Verify the effect yourself.
5. Use PgDn to review all pages, type the fresh six digits shown at the bottom and press Enter after the typed digits appear. Esc declines. A focus change during a review can cancel it. Each review expires within two minutes. For non-ASCII replacements, compare the readable preview with the full escaped request. A long replacement may span several screens. Never approve an ambiguous target or paste a response. Commands, choices and prompts stay local. Ordinary messages still go to the selected provider, can incur costs and may be saved. Do not send secrets.
6. Enter `/computer disable` to stop. A close request ends the binding. Starting, resuming or forking a session, replacing the runtime or exiting also withdraws access. Normal tools and chat history remain available. Enabling again requires a fresh selection. For a possible write without a receipt, follow [recovery](#recover-after-interruption) before doing anything else.

## Linux downloads

Run `talos diagnostics computer` to check the target compiled into this binary. The Linux archives built by the Talos release workflow use musl. A local source build can use GNU on the same machine. The short command selects exactly one `talos-computer-0.1.0-TARGET.tbnd` from the [musl preview](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-computer-v0.1.0-linux-musl) or the [earlier GNU preview](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-computer-v0.1.0). There is no fallback across architectures or ABIs.

| Talos target | Bytes | Whole-file SHA-256 |
|---|---:|---|
| `x86_64-unknown-linux-musl` | 1,437,663 | `e4d28c5166ae1f2d69b3524f372c0b010b2e53fe54726f654a4d8ca56fe59a10` |
| `aarch64-unknown-linux-musl` | 1,426,755 | `df370273d25a224475efe922c54a0c6be764c829284e871ee2a38a5d4f01a943` |
| `x86_64-unknown-linux-gnu` | 1,423,576 | `398a8cf50d447df3942d0489f644a71a9d92b066f18bcfc9ddc8b2472b7fb687` |

Talos saves the reviewed file under its full name in `~/.talos/computer/`. It verifies the whole package on every use. A damaged cache entry stops setup. Inspect the profile independently and move aside only the affected file after checking it. Preserve the pending record. The digest identifies the reviewed bytes and cannot establish publisher identity. Native code runs with your privileges.

Local selection neither populates nor consults the release cache. Windows requires a local fixed drive and a private profile with no junctions or reparse points. Use a stable local home on Unix. Do not change the package directory or profile during review or execution.

## Select the application and package

1. Check the desktop requirements above. Use an accessible application owned by your user. Start with an isolated, disposable application that has a single identifiable window and control. Obtain its PID yourself. Multiprocess applications or multiple possible accessibility owners may be rejected.
2. Obtain and review the [Computer package](https://github.com/wjhuang88/talos-plugins/blob/main/computer/README.md) for your Talos target. The local session accepts only `talos-computer` 0.1.0, protocol 1, capability `computer` 1.0.0 and ABI 1. Use the real session helper. A simulator, probe or mismatched ABI is rejected.
3. Check the entire local file against the lowercase SHA-256 from your trusted build. The digest binds the selected bytes. It cannot establish the publisher's identity. Only run code you trust with your user privileges. The helper process provides lifetime control and shares your OS permissions. Keep your home directory, OS, terminal, desktop bus, application and libraries under trusted control. Use the same canonical, private local profile throughout. It must support locking, durable writes and execution.
4. In a local terminal, set `bundle` to the absolute path of the regular `.tbnd` file, `digest` to the independently checked digest and `pid` to the application PID. For the GNU x86_64 build, run

```sh
talos diagnostics computer
talos bundle inspect-native --target x86_64-unknown-linux-gnu "$bundle"
talos computer session --bundle "$bundle" --sha256 "$digest" --pid "$pid"
```

For other Linux builds and macOS, substitute the exact target from diagnostics. For Windows use this form in PowerShell with your own `$bundle`, `$digest` and `$appPid` values. PowerShell reserves `$PID` for the shell itself.

```powershell
talos diagnostics computer
talos bundle inspect-native --target x86_64-pc-windows-msvc "$bundle"
talos computer session --bundle "$bundle" --sha256 "$digest" --pid "$appPid"
```

The first two commands never start a helper. [Inactive storage](OFFLINE-BUNDLES.md#store-a-native-bundle) also grants no permission. The third command checks the local bytes once. It asks you to confirm the build and PID, then asks separately before each operation. Enter the fresh code on your controlling terminal to allow one request. Press Enter to decline. There is no automatic approval or piped input. No interpreter, shell tool or desktop daemon supplied by Talos is required.

## Operate the session

The first admitted operation starts the selected helper on private pipes. In manual mode, a helper startup error identifies the failed step. For a staging or launch failure, check the profile and OS execution policy. For a handshake failure, check the target, build and protocol. Resolve any cleanup or pending-write warning first. In manual mode no provider is contacted. A minimal session looks like this, with each line entered separately after the preceding response.

```text
caps
open
windows
observe 1
set 1 "Hello, 世界"
close
```

- `caps` lists the supported operations. `open` creates a new session. `windows` returns opaque window references. `observe N` returns editable control references. An empty list is a valid result. Numbers start at 1 in the latest list.
- `set N "text"` replaces the entire value with a JSON string. Always inspect the exact target and literal before approving. Numbers are positions, not labels or focus indicators. If the target is ambiguous, decline and use `quit`. Avoid sensitive values. Your terminal may retain displayed text. An accepted write consumes the selection. Observe again for another change.
- `close` ends the session. `quit` exits locally. Ctrl+C interrupts an active session. A caller familiar with [Computer v1](../decisions/111-computer-executor-domain-contract.md) can enter a single original request object instead of a shortcut. Capture, global input, focus and clipboard access are unavailable. The tool never reads back text or screenshots for the model.
- The protocol permits up to 32 sequential requests including close. References expire after three minutes or earlier on changes. Prompts expire after two minutes, idle commands after 150 seconds. An operation grant lasts at most 20 seconds within the original deadline. The helper exchange has a ten-second limit. A stale reference, peer failure or missing receipt can end the session. There is no automatic retry.

To request one model turn, append `--agent` to the session command. Verify the displayed provider and model before consenting. This mode uses your configured provider, may incur costs and sends your instruction and projected tool results to that provider. Use a provider supporting original tool argument integrity. Only Computer is offered. Each proposed operation still requires a fresh human decision. The turn runs in memory for at most ten minutes. Top-level flags such as `--mock` or `--provider` are rejected. Use the manual mode for offline work.

Talos rechecks the selected process before dispatch and while idle. On Windows and macOS, an observed lock, disconnect, user change or logout revokes the selection. Sampling can miss a brief lock and cannot undo an operation already sent. The helper checks desktop access again when acting. After a loss, inspect the application and start a fresh session.

In a [Windows logoff test](../backlog/active/COMPUTER-001-E-cua-backend.md#windows-logoff-on-2026-12-25) the standalone helper, driver and test application had all exited at the five-second check. The test did not cover logoff during a managed Talos session.

## Recover after interruption

If a write could have taken effect, stop. An uncertain write triggers a local TUI warning. Use `/computer status` to check the pending record, including after restarting Talos. Check that the old helper has exited and inspect the actual application independently. Resolve any partial effect outside Talos. Once you know the outcome, run

```sh
talos computer recover
```

Confirm only after that inspection. This clears one pending marker without replaying input. Declining preserves it. A new session needs fresh selection, inventory, observation and approval. Never delete the marker or switch homes to bypass recovery. The exclusive file `~/.talos/computer/pending` is empty when clear and contains one zero byte while a write is unresolved. It stores no command, target or value. A concurrent session or recovery is refused. If the file is invalid, storage fails, or cleanup is uncertain, stop and check the trusted profile and application before continuing.

See [ADR-155](../decisions/155-computer-session.md) and [ADR-158](../decisions/158-computer-platforms.md) for the security boundary and the [SDK guide](RUNTIME-SDK-CONTRACT.md#local-computer-sessions) for embedding. See the [plugin delivery record](https://github.com/wjhuang88/talos-plugins/blob/main/docs/tasks/computer-extraction.md) for releases, rollback and platform checks.
