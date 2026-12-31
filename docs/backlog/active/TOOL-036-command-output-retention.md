# TOOL-036 Retain command output while a caller reads it

Status: Complete / Closed

[I444](../../iterations/I444-command-output-retention.md) applies
[ADR-175](../../decisions/175-command-output-retention.md) under the claim in [#1618](https://github.com/wjhuang88/talos/pull/1618).

Source: [GitHub Issue #1614](https://github.com/wjhuang88/talos/issues/1614)

The report concerns captured foreground output with an issued reference.
The old FIFO could evict that reference under entry or byte pressure
before the caller finished reading. Repeating the command can repeat its
effects. Bytes lost at capture are outside this report.

The request covers bounded retention through repeated and out-of-order
reads, explicit capacity errors, optional protected temporary storage
and cleanup, and equivalent SDK support for host wrappers. Preserve
the original permission scope on each read, turn isolation and
redaction. The Issue holds the proposed acceptance cases.

## Acceptance

Use synthetic commands and the existing capture limits. Verify both
built-in shell and exec tools and opt-in SDK wrappers.

1. Read the first page of multi-page UTF-8 report A. Keep its returned
   byte cursor while producing eight other pageable reports below 4 MiB.
   Repeat with few reports totalling over 4 MiB. Reassemble A byte for
   byte from the original cursors. Count exactly one execution of A.
2. Protect unread and partially read reports. Test gaps, duplicates, a
   last page read first, explicit release, and reads racing admission.
   Reclaim finished records first. Distinguish invalid offsets, expired
   references and capacity failures. Advise against repeating the command.
3. Bound memory, disk, handles and tracking data. Keep disk disabled by
   default. Exercise protected spill, disabled and exhausted storage,
   failed I/O, normal return, cancellation and process termination.
4. Retain only the permitted model projection. Recheck the original
   scope on every page or release. Check denial, replacement, session
   and turn isolation, cancellation and both history formats. Keep
   references and temporary paths out of UI, history and ordinary logs.
   Registration must preserve the caller's tool identity.

Preserve [TOOL-028](TOOL-028-tool-output-continuation.md) capture and
preview limits. Exclude background jobs, command replay, durable output
stores, migration and changes to permission defaults.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | TOOL-036 protect unfinished foreground command output and offer authorized paging to SDK wrappers |
| Claimed At | 2026-12-30 |
| Source Issue | #1614 |
| Governance Claim PR | #1618 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer delegated #1614. Independent Agent reviews of #1621 covered [technical and API changes](https://github.com/wjhuang88/talos/pull/1621#issuecomment-8228864773) and [security and permissions](https://github.com/wjhuang88/talos/pull/1621#issuecomment-8228866947). The [merge decision](https://github.com/wjhuang88/talos/pull/1621#issuecomment-8231053111) followed verification. |
| Implementation PR | #1621 |
| Last Updated | 2026-12-31 |
| Handoff / Release Condition | Verified #1621 on main. Close #1614 after the separately reviewed completion records and their checks pass on main. |

## Verified implementation

Completion Commit: 1c99a66f57842a1473b78497a0f3524dd15e3cd0

The [turn store](../../../crates/talos-agent/src/command_output/storage.rs)
protects unread and incomplete reports. The [Agent](../../../crates/talos-agent/src/tool_execution.rs)
uses the normalized source scope and checks delivery after the result
hooks. [SDK hosts](../../reference/RUNTIME-SDK-CONTRACT.md#paging-a-foreground-command-report)
can register individual wrappers and explicitly allow temporary files.
Both root READMEs describe the default limits and recovery options.

[I444](../../iterations/I444-command-output-retention.md#verified-merge)
verified [#1621](https://github.com/wjhuang88/talos/pull/1621) on main.
All 16 combinations recovered every captured byte from the original
cursors with one execution each. Reads and releases recheck the
original permission scope. A pending file operation interrupted by
timeout or cancellation disables new spills for the rest of the turn.
Other reports and available memory remain usable.

Memory holds up to eight reports and 4 MiB per turn. A host can opt
into up to eight additional files and 16 MiB on trusted local storage.
When space runs out, a new command may have only its preview. Expired
references and bytes lost at capture cannot be recovered. Never repeat
a command solely to reconstruct a report.

## Required reads

Read the [report](https://github.com/wjhuang88/talos/issues/1614),
[turn cache](../../../crates/talos-agent/src/command_output.rs) and
[continuation decision](../../decisions/132-tool-output-continuation.md).
