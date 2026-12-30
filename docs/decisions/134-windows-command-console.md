# 134 Windows console allocation for non-interactive tool commands

Status: Proposed for [I384](../iterations/I384-windows-console-visibility.md) under [#1367](https://github.com/wjhuang88/talos/pull/1367). Independent process review and Windows evidence pending.

## Context

A GUI process without a console can cause a console application to open a new window. The owner of the window reported in [#1363](https://github.com/wjhuang88/talos/issues/1363) is unknown. A redirected stream can also belong to a process with an attached console. Testing stdin, looking for a particular executable name or checking the approval mode would misclassify some launches.

## Decision

Only non-interactive PowerShell and exec tool requests opt in, including finite pipeline input and supervised background jobs. Check the host immediately before creating the process. With no attached console, add [CREATE_NO_WINDOW](https://learn.microsoft.com/en-us/windows/win32/procthread/process-creation-flags) to the existing creation flags. Leave the default for callers such as Git and validation and for any attached console, including a pseudoconsole. Do not request a new console or detach the production child. The flag has no effect on GUI executables or windows opened explicitly by descendants.

Enable the console module of the existing `windows-sys` 0.61.2 binding. The only new production OS call is [GetConsoleWindow](https://learn.microsoft.com/en-us/windows/console/getconsolewindow) inside the existing guarded launch. It has no arguments and returns a borrowed window handle or null. Test for null immediately. Never close, store or pass the handle to the child. A pseudoconsole can return a message-only window handle. An isolated native test may query the same borrowed handle and use [IsWindowVisible](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-iswindowvisible) on it to check the child's visibility style. Neither observation proves focus on an interactive desktop.

Keep [ADR-057](057-windows-powershell-process-boundary.md) command identity and permissions and [ADR-068](068-windows-job-object-process-ownership.md) handle lists, suspended creation, Job assignment before resume and cleanup. A creation error follows normal cleanup with no fallback launch. No public API or migration change.

## Verification and reversal

Compare foreground and background commands from an isolated host, attached-console behavior, streams, status, cancellation, denial and lifecycle tests. Require independent review of the changed native inventory. Follow the [desktop procedure](../backlog/active/TOOL-030-windows-console-visibility.md#windows-evidence) for attribution and focus. Revert the flag selection and binding feature if console inheritance, I/O or ownership regresses. Reassess the scope if a different launcher owns the reported window.

## I434 private console for native UTF-8

Accepted for [#1557](https://github.com/wjhuang88/talos/issues/1557) in [#1591](https://github.com/wjhuang88/talos/pull/1591).
See [I434 verification](../iterations/I434-powershell-native-pipeline.md#verified-merge).
The [explicit foreground decoder](057-windows-powershell-process-boundary.md#i434-native-pipeline-decoding-and-status)
is the exception to attached console inheritance. The Framework
[setter](https://github.com/microsoft/referencesource/blob/main/mscorlib/system/console.cs#L638-L647)
can change the shared console's output code page. Force `CREATE_NO_WINDOW`
on the same suspended launch for the explicit option even if the parent
has a console. Microsoft's [allocation policy](https://github.com/microsoft/terminal/blob/main/doc/specs/%237335%20-%20Console%20Allocation%20Policy.md#L104-L110)
describes a separate invisible console with no inheritance. Do not combine
this with `DETACHED_PROCESS` or `CREATE_NEW_CONSOLE`. Preserve the existing
three-handle list, Job and no-retry behavior. No new native call.

Keep default PowerShell, direct exec, Git, validation, private peers and
background selection unchanged. Test a detached host and a separately
provisioned CP936 parent before, during and after the UTF-8 child. Revert
the option and its bootstrap selection together if isolation fails.

## I440 automatic console selection

Extend the I434 private console exception to the [recognized foreground
text calls](057-windows-powershell-process-boundary.md#i440-automatic-native-text).
Pair CP65001 or CP936 with `CREATE_NO_WINDOW` even for an attached
parent. Reuse suspended creation, the same three handles, Job, finite
input and cleanup. A mismatch in the approved private policy, console
page, output writers or language mode stops execution. Keep all other
console selection unchanged. No new native call or handle transfer.

Check [detached calls](../../crates/talos-tools/src/process_boundary/native_defaults.rs)
and [attached hosts](../../crates/talos-tools/src/process_boundary/native_pipeline.rs)
at CP437, CP936 and CP65001 before, during and after the automatic child.
Only the fixture changes the test host's initial page. Withdraw the
automatic policy if isolation or cleanup regresses.
