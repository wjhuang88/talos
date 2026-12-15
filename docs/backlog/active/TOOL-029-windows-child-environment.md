# TOOL-029 Launch Windows commands with private environment entries

**Status**: Complete
Completion Commit: c74e40946442a1bab416aeb9acd2d0b15a43af7c

[Issue #1341](https://github.com/wjhuang88/talos/issues/1341) reports that both `exec` and `powershell` on Windows x64 stop before process creation in 0.11.7. An inherited name beginning with `=` reappeared after startup cleanup. The actual name and source are unknown. This standalone defect belongs to [I379](../../iterations/I379-windows-child-environment.md).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | TOOL-029 filter inherited Windows private entries for foreground and background shell tool launches |
| Claimed At | 2026-12-15 |
| Source Issue | #1341 |
| Governance Claim PR | #1343 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1343](https://github.com/wjhuang88/talos/pull/1343) merged at `a2b56f46c56e26fa4801075801f78c14f990d475` after [CI](https://github.com/wjhuang88/talos/actions/runs/49485015999). [#1347](https://github.com/wjhuang88/talos/pull/1347) passed [independent review](https://github.com/wjhuang88/talos/pull/1347#issuecomment-7729198795), [integration review](https://github.com/wjhuang88/talos/pull/1347#issuecomment-7730518351) and [CI](https://github.com/wjhuang88/talos/actions/runs/49501992542). The [maintainer decision](https://github.com/wjhuang88/talos/pull/1347#issuecomment-7730857493) applied to `a161de69`. |
| Implementation PR | #1347 |
| Last Updated | 2026-12-15 |
| Handoff / Release Condition | Both Windows launchers passed native isolation and override tests. |

## Scope and acceptance

1. Given a Windows host with a private entry such as `=ExitCode`, when either tool builds a child environment, skip unsupported inherited names starting with `=` on every launch. Exercise both tools with real commands in an isolated Windows process and check that the parent retains its entries. Cover foreground and background environment construction.
2. Given ordinary names, drive entries such as `=C:` or `=d:`, and values containing `=` or non-Unicode units, preserve their UTF-16 representation, case-insensitive overrides and double NUL termination. Preserve dangerous-variable removal.
3. Given malformed explicit overrides, empty names, embedded equals in ordinary names or embedded NULs, fail before launch. Keep explicit snapshots strict, including callers that intentionally clear inheritance. Do not log environment contents.

Keep the fix inside the Windows child environment path in `talos-tools`. Preserve permission checks, Job Object ownership, Unix behavior, public APIs and dependencies. No parent cleanup, new unsafe code, tool budget change or release.

## Required Reads

Read [ADR-057](../../decisions/057-windows-powershell-process-boundary.md) for child isolation, [ADR-068](../../decisions/068-windows-job-object-process-ownership.md) for background ownership, the [foreground adapter](../../../crates/talos-tools/src/process_boundary/windows_foreground.rs), [background builder](../../../crates/talos-tools/src/process_boundary.rs), [encoder](../../../crates/talos-tools/src/process_boundary/windows_environment.rs) and [I379 validation plan](../../iterations/I379-windows-child-environment.md#delivery-and-verification).

## Delivery on 2026-12-15

Both command launchers filter the parent snapshot before applying overrides. Explicit snapshots retain their strict encoding rules. See [execution evidence](../../iterations/I379-windows-child-environment.md#execution-on-2026-12-15) for the reproduction and native verification.
