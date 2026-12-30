# 175 Retain unfinished command output

Status: Accepted on merge of [#1618](https://github.com/wjhuang88/talos/pull/1618) for [I444](../iterations/I444-command-output-retention.md).

## Context

In [#1614](https://github.com/wjhuang88/talos/issues/1614), another command can evict the next page of an already
captured report. Repeating the original command can repeat a write.
This decision supersedes only the FIFO retention and built-in-only
continuation policy in [ADR-132](132-tool-output-continuation.md).
Capture loss is irreversible.

## Decision

- Keep each reference private to one turn. Account for byte ranges
  actually returned by authorized reads. Unread reports and reports
  with gaps remain protected. Repeated or overlapping ranges count
  once. Allow explicit authorized release. Recover capacity from
  completed records first and refuse new retention if necessary.
  A larger FIFO would move the failure to a later request.
- Bound the retained memory payload, including serialized permission
  inputs, to 4 MiB per turn. Keep at most eight in-memory reports.
  Bound reference, coverage and file metadata separately. Under an
  explicit host policy, allow up to eight additional reports and
  16 MiB of projected UTF-8 on temporary disk. Keep permission inputs
  in memory. Keep references stable across storage decisions. Return
  distinct capacity, offset and unavailable errors with advice to
  avoid repeating commands.
- Default to memory only. Use OS-managed anonymous or exclusive
  delete-on-close files. On Unix verify unlink before writing.
  On Windows require exclusive sharing and delete on close. Decline
  spill if protection or I/O fails. Release on removal, turn exit and
  cancellation. Kernel handle cleanup also covers process termination.
  This assumes a trusted local temporary filesystem. It offers no
  secure erase or protection against a privileged local administrator.
- Expose an additive Rust SDK opt-in for a particular host registration.
  Preserve caller identity and the original normalized permission scope.
  Authorize each read or release afresh. A matching name, replacement
  or model argument grants no authority. Share the built-in preview,
  post-hook checks and page path. Retain only the permitted redacted
  model report. Never persist or display references or file paths.
  Hosts remain responsible for their tools' safe projections.

## Consequences

Quotas and the choice of local storage are tunable. Authorization,
turn isolation, bounded resources and no automatic replay are hard
constraints. Storage exhaustion can leave only the original preview
for a new command. A reader may need to release unwanted output.
Existing callers keep their registration, page offsets and disk-free
default. Validate [the counted cases](../backlog/active/TOOL-036-command-output-retention.md#acceptance)
on both paths, including failures and cancellation. Disable spill or
revert the change on regression. There is no durable migration.
