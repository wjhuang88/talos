# 057: Windows PowerShell Process Boundary

## Status

Accepted on 2026-08-01 for TOOL-023-C and I170.

Acceptance evidence:

- exact implementation Head `8cfe8edb2dbda581244f583fb809591391a54298`;
- exact-head CI run `30705366763` (`CI` run 718), all macOS/Windows/governance jobs successful;
- Windows walkthrough artifact `8820174164`;
- merged PR #126 at `592254d73a98166df48da0139a02df67e9cd2cd6`;
- final review closed the computed-expression permission blocker;
- the repository owner explicitly authorized readiness and merge after reviewing the final evidence.

The accepted residual is direct-child-only timeout cleanup. This decision does not authorize or claim full descendant process-tree supervision.

## Context

The authoritative shell contribution historically constructed `BashTool`, invoked `sh -c` on every platform and exposed the name `bash`. Stock Windows does not provide that process contract. The recovered I170 evidence preserved a Windows-native PowerShell design, but recovery PR #121 is archival and does not establish current-main architecture or validation.

Current architecture moves built-in tool construction into `talos-tools` contributions with outer composition roots responsible for selection and permission wrapping. The Windows fix therefore changes the single contributed tool's platform identity and process construction rather than adding a second registry path.

## Constraint Decomposition

| Constraint | Type | Source | Can Change? |
|---|---|---|---|
| Shell execution remains permission-gated Execute/Shell behavior | Hard | `AGENTS.md`; ADR-012 | No |
| Exactly one authoritative shell contribution exists per product profile | Hard | ADR-053; current contribution architecture | No |
| Unix `bash` name, `sh -c`, rlimits and approved `pre_exec` unsafe remain unchanged | Hard | ADR-007; compatibility | No |
| External process failures degrade to bounded returned errors | Hard | repository error policy | No |
| Windows has no POSIX rlimit contract | Platform fact | ADR-007 | No |
| Child environment cleanup must not mutate the parent process | Hard | concurrency and credential safety | No |
| One configured timeout is an absolute deadline, not an inactivity timer | Hard | TOOL-023-A | No |
| PowerShell is the Windows-native presented shell | Product decision | TOOL-023-C | Yes, through a superseding ADR |
| Arbitrary POSIX source can be translated safely | Assumption | historical cross-platform tests | Rejected |

## Decision

### Platform process and tool identity

- Unix/non-Windows presents `bash` and invokes `sh -c <command>`.
- Windows presents `powershell` and invokes:

```text
powershell.exe -NoLogo -NoProfile -NonInteractive -Command <command>
```

- Talos does not translate command text between POSIX shell and PowerShell. Prompts instruct the model to use the exact shell tool present in the active tool definitions.
- The existing `BashTool` Rust type remains an internal compatibility name; public tool identity comes from `AgentTool::name()`.

### Contribution and permission boundary

- `talos-tools::bash_tool_contribution` remains the one authoritative shell escape-hatch contribution.
- No Windows-specific duplicate contribution or CLI registry construction is added.
- Outer print/TUI/MCP composition continues to select and permission-wrap the contribution.
- Tool nature/family remain `Execute` / `Shell`.
- Permission resource prefixes and descriptions use the actual platform tool name. Unknown or complex commands remain exact resources.
- On Windows, reusable cwd-scoped parameter templates accept only inert ASCII alphanumeric path/option tokens plus `-`, `_`, `.`, `/`, and `=`.
- PowerShell grouping, call operators, script blocks, arrays, variables, member/index expressions, quoting, provider/drive syntax, home expansion, wildcard syntax, backslashes, splatting, comma lists and stop-parsing forms fail closed to exact resources until a reviewed PowerShell lexer/parser exists.
- Parent and absolute paths remain ineligible for cwd-scoped reusable grants after token validation.

### Child hardening

- Before spawning, the command removes every name returned by `ProcessHardening::dangerous_env_var_names()` with child-local `Command::env_remove` on every platform.
- Unix additionally retains the existing ADR-007 `pre_exec` cleanup and rlimits. The duplication is deliberate defense in depth and preserves the reviewed post-fork boundary.
- Windows adds no rlimit, Job Object or parent-environment mutation and introduces no new `unsafe`.

### Timeout and output

- A single Tokio sleep future is created and pinned before stdout/stderr/wait arbitration.
- Reading output cannot recreate or extend the deadline.
- The same deadline covers direct-child completion and stdout/stderr closure.
- Talos completes normally only after the direct child and both pipes finish; otherwise it kills and waits for the direct child when still running, preserves output already received, appends `[timeout]`, and returns without waiting for descendant-held pipe EOF.
- This is a direct-child guarantee only. It does not claim termination of every descendant process created by a shell command.

### Portable presentation and fixtures

- Workspace-relative protocol-visible file/search paths use `/` on every host.
- Windows long-list output starts with one file-type character and nine conservative permission characters. It does not invent Unix uid, gid, nlink or executable bits.
- Unix-only symlink and `pre_exec` fixtures are target-gated rather than deleted or weakened.
- CRLF comparisons and temporary-directory fixtures normalize only the platform representation while preserving semantic assertions.

## Security Review

Accepted review evidence is recorded in:

- `docs/reference/I170-WINDOWS-SHELL-SECURITY-REVIEW-2026-08-01.md`.

The original high-severity reusable-template finding was corrected with the explicit Windows inert-token allowlist and exact-resource regressions. No unresolved high-severity finding remains in the I170 scope.

## Rejected Alternatives

- **Use `cmd.exe`.** It provides a different scripting/error contract and does not match TOOL-023-C.
- **Search for Git-for-Windows `sh.exe`.** This preserves an undeclared optional dependency and presents POSIX semantics on a native Windows product surface.
- **Register both `bash` and `powershell` on Windows.** This creates ambiguous duplicate authority and inconsistent permission/prompt behavior.
- **Translate POSIX commands.** Translation is not semantics-preserving and can change permission meaning.
- **Maintain an expanding PowerShell syntax denylist for reusable templates.** PowerShell has too many expression and invocation forms for a denylist to establish a conservative cwd boundary; an explicit inert-token allowlist fails closed.
- **Mutate the parent environment before spawn.** Process-wide mutation races with concurrent tool execution and can leak or remove credentials from unrelated work.
- **Reset timeout whenever output arrives.** That changes an absolute operation budget into an unbounded inactivity timer.
- **Claim Job Object/process-tree supervision now.** That requires a separate process lifecycle and security design.

## Validation Evidence

- Unix focused tests prove `bash`, `sh -c`, existing hardening and timeout behavior remain intact.
- Windows focused tests prove the `powershell` identity, native commands, child env removal, stdout/stderr/exit status, working directory and continuous-output deadline.
- Windows permission regressions prove ordinary safe relative path/options may retain reviewed templates while `cat (Join-Path (Get-Item ..).FullName secret.txt)` and adjacent grouping, call, array, variable and member-expression forms receive exact resources.
- Current contribution inventories prove exactly one platform shell contribution and no duplicate registry path.
- Permission, MCP, prompt and Agent output surfaces use the actual platform identity.
- Full locked workspace format/check/Clippy/tests passed on Windows and macOS/Unix.
- Governance, collaboration-claim, diff and release-preflight gates passed on the exact Head.
- The rebuilt Windows CLI and direct PowerShell walkthrough were recorded in artifact `8820174164`.

## Residual And Reversal Triggers

- Descendant process-tree supervision remains a separate TOOL-024/process-runtime concern.
- Revisit if PowerShell 7 becomes bundled or required, Windows Job Object hardening is accepted, the permission pipeline gains a reviewed PowerShell parser, or supported Windows images no longer provide Windows PowerShell.
- A future shell-selection setting requires a new decision because it changes presented tool identity, permission resources and reproducibility.

## I419 amendment for redirected text on 2026-12-26

Accepted for [#1516](https://github.com/wjhuang88/talos/issues/1516) in [#1522](https://github.com/wjhuang88/talos/pull/1522) at `af1c393f6`.
See the [I419 native checks](../iterations/I419-command-utf8.md#verified-merge).
The original process decision above records the I170 invocation.

Keep one Windows PowerShell 5.1 process with the same four options. In the
foreground tool only, `-Command` receives a [fixed bootstrap](../../crates/talos-tools/src/process_boundary/foreground.ps1)
with the expected UTF-16 unit count. Validate the original command line first.
Deliver the approved source separately through the existing finite input pipe.
Read through EOF as strict UTF-8 and require the exact length. The command
receives no further input. Use the original source for approval, history and
the displayed report. Process argument inspection now shows the bootstrap.

Set the child's redirected text writers to BOM-free UTF-8 with automatic
flushing. The [Framework implementation](https://github.com/microsoft/referencesource/blob/main/mscorlib/system/console.cs)
can change a shared console code page when setting `Console.OutputEncoding`.
[`$OutputEncoding`](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_character_encoding?view=powershell-5.1)
governs data sent to native programs. Leave both alone. A program writing bytes
directly or taking over the writers controls its own encoding.

Require FullLanguage and the same language mode in a separate runspace on
the same host. This keeps setup variables out of the command. A nested script
block can report success after a failing native program. Use a top-level
pipeline with history enabled to retain the command's final `$?`, stream
through `Out-Default` and preserve explicit host exits. Compare the adjacent
PowerShell 6 [ConsoleHost](https://github.com/PowerShell/PowerShell/blob/v6.0.0/src/Microsoft.PowerShell.ConsoleHost/host/msh/Executor.cs)
and [pipeline implementation](https://github.com/PowerShell/PowerShell/blob/v6.0.0/src/System.Management.Automation/engine/hostifaces/LocalPipeline.cs).
The [Windows test](../../crates/talos-tools/src/process_boundary/windows_launch_command_tests.rs)
checks the actual 5.1 behavior. Preparation failures stop before execution.
No retry, language policy change, new executable, background change or
relaxation of the supervised Job, deadline or permission rules. Revert the
foreground adapter through review if compatible execution cannot be maintained.

## I434 native pipeline decoding and status

Accepted for [#1557](https://github.com/wjhuang88/talos/issues/1557) in [#1591](https://github.com/wjhuang88/talos/pull/1591).
See [I434 verification](../iterations/I434-powershell-native-pipeline.md#verified-merge).
I419 controls the final writers. The .NET Framework
[redirected readers](https://github.com/microsoft/referencesource/blob/main/System/services/monitoring/system/diagnosticts/Process.cs#L2158-L2162)
can use `Console.OutputEncoding` earlier, when PowerShell turns native
bytes into strings or error records. Valid UTF-8 at the final writers
cannot establish that this conversion was correct.

Offer the additive JSON field `native_output_encoding` with one value,
`"utf-8"`, on foreground Windows PowerShell calls only. The caller must
know the producers' encoding. Reject null, unknown values, unsupported
hosts, background use and direct Session worktree creation. Preserve the
public Rust `BashInput` fields, original command facet and approval input.
Require an additional exact command resource scoped to the working
directory for this option. A normal command template alone cannot grant it.

Keep the default I419 behavior. For the explicit option only, pair a
fixed bootstrap choice with [private console creation](134-windows-command-console.md#i434-private-console-for-native-utf-8).
After strict EOF and length validation, set the child's output encoding
and check code page 65001 on the console and both writers. Stop on error.
Keep `$OutputEncoding`, the approved script, runspace and Job lifetime.
Programs that bypass these readers, replace the writers or change the
encoding still control their own bytes. Never guess GBK, reverse decoded
text, inject a status probe or retry the source.

Report the supervised PowerShell exit and mark native exit unknown,
including in the [bounded preview](132-tool-output-continuation.md).
Preserve explicit exits, final pipeline success, timeouts and output ranges.
A merged native error record can make the shell fail, and a script can
leave or overwrite `$LASTEXITCODE`. Different failures can collapse to
[the same shell status](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_powershell_exe?view=powershell-5.1#-command).
Keep [TOOL-019](../backlog/active/TOOL-019-bash-exit-code-classification.md)
negative-result classification for Unix. On Windows even `diff` can be a
cmdlet alias. Treat a nonzero PowerShell status as failure regardless of
the first word. Direct `exec` reports each supervised program's exit code.

See [I434](../iterations/I434-powershell-native-pipeline.md) for the
[Windows matrix](../../crates/talos-tools/src/process_boundary/native_pipeline.rs)
and [CLI proof](../../crates/talos-cli/tests/responses_agent.rs).
Withdraw the option and restore the reviewed I419 launcher if isolation,
source identity, status or cleanup regresses.

## I440 automatic native text

[I440](../iterations/I440-native-text-defaults.md) amends I434 for a
foreground Windows request that omits `native_output_encoding`. Preserve
the explicit option and its validation. A reader forced to UTF-8 for
every program would damage [declared GBK output](../backlog/active/TOOL-034-powershell-native-pipeline.md#verified-merge).

The [recognizer](../../crates/talos-tools/src/bash_tool/native_text.rs)
consumes the whole source before approval. It only chooses text handling.
It never parses code to grant permission, runs a detection command or
changes the approved source. The supported subset includes the following.

- A single `python` or `python3` call with `-c`, a simple `-m` module,
  a `.py` or `.pyz` file and literal arguments. Common options include
  `-B`, `-S`, `-u` and `-X utf8`. The `py` launcher requires an explicit
  Python 3 version and `-c`. A literal `$code` assignment can supply
  `-c $code` as in [#1557](https://github.com/wjhuang88/talos/issues/1557).
- One `node` call with `-e`, `--eval`, `-p`, `--print`, `.js`, `.cjs`
  or `.mjs`. Assume normal [console](https://nodejs.org/api/console.html#console)
  and [stream](https://nodejs.org/api/stream.html#writablewritechunk-encoding-callback)
  text. No Python defaults are injected for Node.
- Bare program names or explicit `.exe` names, including a literal path
  with the call operator. Resolution still belongs to PowerShell. The
  name assumes the expected interpreter and cannot authenticate a file,
  a wrapper or a script's behavior.
- Optional `2>&1`, then an optional `Select-Object` or `select` with at
  most one `-Last`, `-First` or `-Skip` and a nonnegative Int32 count.
  Unrecognized syntax, input pipelines, substitutions, mixed statements,
  multiple producers and options such as `-E` and `-I` use the system path.

A literal `$env:PYTHONIOENCODING` assignment wins over inheritance.
Recognize `utf-8`, `utf8`, `utf_8`, `cp65001`, `gbk`, `cp936`, `ms936`
and `936`, including an optional error handler. Other declarations retain
system behavior. Without a declaration, set only `PYTHONIOENCODING=utf-8`
on the private child. This changes [Python standard streams](https://docs.python.org/3/using/cmdline.html#envvar-PYTHONIOENCODING)
including stdin and can affect descendants. Input remains at EOF.
Keep `PYTHONUTF8`, `$OutputEncoding` and the parent environment unchanged.

Preserve the original Execute facet. Require another exact resource
bound to the source, working directory and effective policy. Separate
the original explicit option, private UTF-8 with or without the child
default, and private GBK. Recheck the private policy against the filtered
child environment before launch. Reject a change of policy. This checks
the encoding category, without freezing or disclosing inherited values
or error handlers. A system call never upgrades to a private policy.
Preserve this approval context for every continuation.

Use the [private console](134-windows-command-console.md#i440-automatic-console-selection)
with CP65001 or CP936 before invoking the runspace. Both final writers
still emit UTF-8. In Windows PowerShell 5.1 a native stdout without
filtering and stderr without merging can pass directly to the handles.
For declared GBK only, [track character cuts](../../crates/talos-tools/src/bash_tool/native_text/gbk.rs)
on those routes while reading. At most 64 KiB of alignment bits per
1 MiB stream preserve GBK lead and trail positions across reads. Decode
retained halves separately with the locked Rust `encoding_rs` dependency.
Count lost source bytes once, including partial characters at the gap.

A startup error and a native command can write to the same stderr handle.
For example `C2 A9` means `漏` in GBK and `©` in UTF-8. Keep the declared
view and include up to 640 bytes of labeled non-ASCII UTF-8 excerpts
from that same unmerged stderr, with separate UTF-8 cuts. These excerpts
cannot identify a writer or recover arbitrary interleaving. Never infer
exit status from output, retry a command or reverse decoded text.
Keep I434 shell status, deadlines and cleanup. No new public input,
native dependency or interpreter installation. Revert automatic
selection, its exact resources and display conversion together on
an isolation, authorization or text regression.
