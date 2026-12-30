# I440 Native text without an encoding option

> Document status: Active
> Published plan date: 2026-12-30
> Planned objective: Read supported native text through Windows PowerShell without user or model configuration.
> MVP deliverable: Run the #1557 Python pipeline in the real Talos CLI using only the original command and see readable text and the shell result.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I440 verify automatic native text handling from foreground Windows PowerShell through the CLI |
| Claimed At | 2026-12-30 |
| Source Issue | None |
| Governance Claim PR | #1602 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer delegation for the #1557 follow-up. Require independent Agent reviews, passing CI and a separate merge decision on each candidate. No second human maintainer available. |
| Implementation PR | Not started |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Confirm Windows evidence, reviewed implementation and closure on main. No release. |

Activation and ownership take effect together only after the finalized
claim merges into main.

## Selection

The maintainer requested a new default after [I434](I434-powershell-native-pipeline.md#verified-merge)
completed. Select [TOOL-035](../backlog/active/TOOL-035-native-text-defaults.md)
as a new acceptance target. Preserve I434, its explicit option and the
closed records for #1557 and #1516. I419 supplies redirected writers,
I383 supplies continuation and I384 supplies console fixtures.

At `1f770720b`, checked 431 numbered iteration files and the
[historical index](ITERATIONS-INDEX-pre-I170-closeout-2026-08-01.md).
Leave I164 and I404 paused. Defer I249. Retain I277, I302 and I318 in
Review. Preserve I324 with its blocked Git decision, and I363, I424,
I435, I436 and I439 with their owners. No other Blocked header.
No overlap with #1445, #1541 or #1596. I437 and I438 have closed.
The draft used the same number. The final proposal uses I440 to avoid
reusing I438. Recheck shared files and concurrent claims before merge.

## Decision and risks

The [Windows evidence](../backlog/active/TOOL-034-powershell-native-pipeline.md#verified-merge)
shows that native bytes can follow two paths in one call. A valid final
UTF-8 stream cannot prove that a pipeline decoded the input correctly.
Use an explicit, conservative set of supported text invocations. Check
the whole command before choosing a policy. Treat the program's text
contract as an assumption and verify it on the native runner. Leave
unsupported forms alone. Keep the explicit override.

[Python standard streams](https://docs.python.org/3.13/library/sys.html#sys.stdout)
on Windows pipes can differ from the console page. For ordinary Python
text with no stream declaration, allow a private child-only
[PYTHONIOENCODING](https://docs.python.org/3.13/using/cmdline.html#envvar-PYTHONIOENCODING)
default. It also affects stdin and descendants. Limit this to a single
producer without upstream input, keep EOF and honor supported declarations.
Do not set `PYTHONUTF8` or replace the parent's environment. Prefer
existing managed readers and the locked Rust text codec for any necessary
display conversion. No additional executable in the product.

## Execution plan

Work mode: Standard. Deferred validation tracker: None.

The maintainer authorized parallel work, local changes, branch pushes,
PRs, comments, independent Agent reviews and delegated merges after
review and CI for this follow-up to #1557. Keep other work and releases
out of scope. Use one isolated worktree with up to three local build jobs.
No paid services, deployment, destructive operations or credential changes.

1. Verify the claim on main, then branch from that merge or later. Compare
   omitted and explicit calls using [all acceptance rows](../backlog/active/TOOL-035-native-text-defaults.md#acceptance).
   Keep the unmodified invocation separate from diagnostic probes.
   Use controlled CP437, CP936 and CP65001 environments. Exercise attached
   and detached Windows hosts and genuine Windows PowerShell 5.1.
2. Implement the smallest supported policy with exact permissions and
   isolated launch. Verify denial, malformed input, mixed scripts,
   timeouts, cleanup, both streams and the real CLI. Amend ADR-057 and
   ADR-134, both READMEs and the owner records. Require independent
   protected source review before refreshing native inventory.
3. Use the pinned toolchain, locked focused tests, MSVC `cargo xwin check`
   with tests, both governance validators and `./scripts/release_preflight.sh`.
   Require independent technical, API, permission and security reviews,
   native Windows CI and a separate merge decision on the verified head.
   Recheck target, claims, feedback, CI, review and merged tree.
4. Append evidence to the owners, then synchronize indexes, Board and a
   follow-up on [#1557](https://github.com/wjhuang88/talos/issues/1557).
   Keep it closed. Record each phase here. Resume at the first unmet
   check, rerun transient failures unchanged and review any corrections
   on the same PR. Keep unresolved acceptance in Review. Roll back the
   automatic policy through review if approval, output or isolation regresses.
