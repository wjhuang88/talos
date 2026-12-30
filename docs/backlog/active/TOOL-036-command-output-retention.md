# TOOL-036 Retain command output while a caller reads it

Status: Review / Handoff Pending

[I444](../../iterations/I444-command-output-retention.md) applies
[ADR-175](../../decisions/175-command-output-retention.md) on merge of [#1618](https://github.com/wjhuang88/talos/pull/1618).

Source: [GitHub Issue #1614](https://github.com/wjhuang88/talos/issues/1614)

The report concerns captured foreground output with an issued reference.
The current turn can lose that reference under entry or byte pressure
before the caller finishes reading. Repeating the command can repeat its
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
| Claim State | Handoff Pending |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | TOOL-036 protect unfinished foreground command output and offer authorized paging to SDK wrappers |
| Claimed At | 2026-12-30 |
| Source Issue | #1614 |
| Governance Claim PR | #1618 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer authorized #1614. Require independent technical, API and security Agent reviews, passing checks and a separate delegated decision for each merge. |
| Implementation PR | #1621 |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | @wjhuang88 remains responsible until a successor claim reaches main. Resume at the I444 handoff checkpoint in #1621. |

## Implementation under review

The [turn store](../../../crates/talos-agent/src/command_output/storage.rs)
protects unread and incomplete reports. The [Agent](../../../crates/talos-agent/src/tool_execution.rs)
uses the normalized source scope and checks delivery after the result
hooks. [SDK hosts](../../reference/RUNTIME-SDK-CONTRACT.md#paging-a-foreground-command-report)
can register individual wrappers and explicitly allow temporary files.
Both root READMEs describe the default limits and recovery options.

See [I444 validation](../../iterations/I444-command-output-retention.md#implementation-and-validation)
for the counted cases. Keep #1614 open pending exact revision review,
CI and verification on main. Resume from the [handoff checkpoint](../../iterations/I444-command-output-retention.md#handoff-checkpoint)
on `feat/i444-command-output` in [#1621](https://github.com/wjhuang88/talos/pull/1621).
Record the implementation merge commit in the closeout.

## Required reads

Read the [report](https://github.com/wjhuang88/talos/issues/1614),
[turn cache](../../../crates/talos-agent/src/command_output.rs) and
[continuation decision](../../decisions/132-tool-output-continuation.md).
