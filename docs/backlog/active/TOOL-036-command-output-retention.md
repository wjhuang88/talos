# TOOL-036 Retain command output while a caller reads it

Status: Intake / Unclaimed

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

Registration only. Keep [TOOL-028](TOOL-028-tool-output-continuation.md)
and [ADR-132](../../decisions/132-tool-output-continuation.md) unchanged.
No selection, storage or API decision.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Intake for command output retention and host continuation under #1614 |
| Claimed At | Not applicable |
| Source Issue | #1614 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Refine the storage, permission and SDK boundaries before selection. |

## Required reads

Read the [report](https://github.com/wjhuang88/talos/issues/1614),
[turn cache](../../../crates/talos-agent/src/command_output.rs) and
[continuation decision](../../decisions/132-tool-output-continuation.md).
