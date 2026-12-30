# TOOL-035 Native text without an encoding option

Status: Review

Product Story · No parent · [I440](../../iterations/I440-native-text-defaults.md)

A Windows user wants readable text even when the model supplies only
the PowerShell command. The maintainer requested this after
[#1557](https://github.com/wjhuang88/talos/issues/1557) closed.
[TOOL-034](TOOL-034-powershell-native-pipeline.md#verified-merge)
delivered an explicit option. Preserve its historical scope and evidence.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | Automatic text handling for a single recognized native producer in foreground Windows PowerShell |
| Claimed At | 2026-12-30 |
| Source Issue | None |
| Governance Claim PR | #1602 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer delegation for the #1557 follow-up. Require independent Agent reviews, passing CI and a separate merge decision on each candidate. No second human maintainer available. |
| Implementation PR | Not started |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Confirm Windows evidence, reviewed implementation and closure on main. No release. |

## Acceptance

1. Given the [original Python example](https://github.com/wjhuang88/talos/issues/1557)
   or ordinary Python 3 text with no encoding settings, when the model omits
   `native_output_encoding`, show the expected Chinese text without requiring
   a user setting. Check stdout alone and both streams, direct execution,
   `2>&1`, filtering and both together, with native exits 0 and 7.
2. Given a supported Python stream declaration, honor the actual declaration
   in the command or inherited environment. Cover UTF-8 and GBK, including
   forwarded bytes that bypass PowerShell's object reader. Preserve the
   final UTF-8 writers, complete text at capture boundaries, byte loss
   accounting and separately authorized continuation. Verify an additional
   common UTF-8 text producer without a Python setting.
3. Given an unrelated, ambiguous or mixed script, retain ordinary PowerShell
   behavior. Do not infer a code page from a substring, first word or
   plausible-looking bytes. Never try to reverse decoded text. Verify
   negative cases including quoted examples, conflicting producers,
   dynamic invocation and Python options that ignore the environment.
   Preserve the explicit UTF-8 override and its validation.
4. Given a recognized call, retain the original permission check and
   require exact approval for the effective private policy. Run the same
   source once. Preserve parent console and environment, finite input,
   deadline, cancellation, Job cleanup, explicit exits and the shell's
   own result. An unattributable native exit remains unknown. Check the
   actual CLI with an omitted field and a side-effect marker.

## Scope and constraints

Limit changes to the Windows foreground shell in `talos-tools`, its
approval and display path, tests and affected documentation. Keep Unix,
background, direct `exec`, Git worktree creation, public Rust inputs,
language mode and shell selection unchanged. No new native code, runtime
installation, user settings, script rewriting or retry. A producer can
change its own text streams or write arbitrary bytes. The same bytes can
mean different text in different encodings. Do not promise detection of
arbitrary data.

Document the supported defaults, exclusions and override in
[English](../../../README.md) and [Chinese](../../../README.zh-CN.md).
Record verification and any unresolved items here and in I440.

## Required reads

Read [I434](../../iterations/I434-powershell-native-pipeline.md#verified-merge),
[the capture boundary](TOOL-033-utf8-capture-boundaries.md),
[ADR-057](../../decisions/057-windows-powershell-process-boundary.md),
[ADR-068](../../decisions/068-windows-job-object-process-ownership.md),
[ADR-132](../../decisions/132-tool-output-continuation.md) and
[ADR-134](../../decisions/134-windows-command-console.md).

## Implementation candidate

The [foreground policy](../../../crates/talos-tools/src/bash_tool/native_text.rs)
recognizes one ordinary Python 3 or Node.js text command. See the
[supported subset and assumptions](../../decisions/057-windows-powershell-process-boundary.md#i440-automatic-native-text)
and [console isolation](../../decisions/134-windows-command-console.md#i440-automatic-console-selection).
For such calls the user and model can omit all encoding settings.
An existing Python declaration in UTF-8 or GBK is honored. Private
defaults require exact approval and affect only this child environment
and its descendants. Programs can still replace their own streams.

The [detached tests](../../../crates/talos-tools/src/process_boundary/native_defaults.rs)
exercise 48 Python cases plus Node, inherited settings, a missing program,
byte cuts, environment checks and timeout. [Attached hosts](../../../crates/talos-tools/src/process_boundary/native_pipeline.rs)
sample the parent during the child. The [CLI test](../../../crates/talos-cli/tests/responses_agent.rs)
sends the original example without the field, then tests a plain Python
script, denial, GBK preview and a separately authorized read. A marker
detects re-execution. Interpreter availability is a test prerequisite.
The product does not install, probe or run either program on its own.

Keep this in Review until native Windows verification, independent
reviews, passing CI, merge and [owner closeout](../../iterations/I440-native-text-defaults.md)
on main. Keep #1557 closed. No version release.
