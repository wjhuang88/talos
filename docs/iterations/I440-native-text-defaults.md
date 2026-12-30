# I440 Native text without an encoding option

> Document status: Complete
> Published plan date: 2026-12-30
> Planned objective: Read supported native text through Windows PowerShell without user or model configuration.
> MVP deliverable: Run the #1557 Python pipeline in the real Talos CLI using only the original command and see readable text and the shell result.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I440 verify automatic native text handling from foreground Windows PowerShell through the CLI |
| Claimed At | 2026-12-30 |
| Source Issue | None |
| Governance Claim PR | #1602 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Independent reviews](https://github.com/wjhuang88/talos/pull/1604#issuecomment-8206847473), [final base review](https://github.com/wjhuang88/talos/pull/1604#issuecomment-8208390379) and [delegated maintainer decision](https://github.com/wjhuang88/talos/pull/1604#issuecomment-8208392823) cover `a23963e5f` against `2f77c10da`. All 22 applicable checks passed. |
| Implementation PR | #1604 |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Report the verified defaults on the closed #1557 after owner closeout. No release. |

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

## Claim checkpoint

Claim [#1602](https://github.com/wjhuang88/talos/pull/1602) merged at
`34cb45f6ac1285fe308329ce773ea6233996ff82`. Verified the parents,
tree, both owners and [six applicable checks](https://github.com/wjhuang88/talos/actions/runs/52649253831).
The synchronized Linux preflight passed 6,539 unfiltered tests and
the external consumers. Continue on `fix/i440-native-text-defaults`
from this commit. Keep the Windows and CLI acceptance open.

A Linux x86_64 PowerShell 7.7.1 experiment compared 48 unconfigured
controls with 84 selected-policy cases for Python 3.14.10 and Node
26.15.1. With both streams and exit 0, 3/16 controls at CP437, 4/16
at CP936 and 12/16 at CP65001 showed both expected strings. The 84
selected cases, including single-stream and exit 7 controls, matched
the expected text and outer status. These were synthetic comparisons
with display conversion in the fixture. Windows 5.1 remains authoritative.
Discarded a PowerShell class decoder after a timeout and concurrent
stream loss. Microsoft documents [class runspace affinity](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_classes#norunspaceaffinity-attribute).

## Implementation checkpoint

- At `34cb45f6a`, the two positive selection tests first failed with a
  system-only default. Seven focused Rust tests now pass. They include
  GBK lead/trail cuts at every limit and read size for a mixed fixture,
  independent UTF-8 diagnostic excerpts and unique loss accounting.
- Repeated the Linux PowerShell 7.7.1 comparisons with the candidate
  bootstrap, passing the fixture's selected code page and environment.
  All 84 policy samples matched the expected pipe bytes and outer exit.
  Kept 48 system controls. In particular, 7.7.1 can format merged stderr
  into stdout. Windows PowerShell 5.1 has its own stream assertions.
- Independent draft reviews identified startup diagnostics on raw
  stderr, overly broad assignments, selectors and launchers, and an
  incomplete environment description. Narrowed the grammar, clarified
  the approval context and kept both interpretations of ambiguous
  stderr. A labeled excerpt cannot prove the writer.
- The independent protected source review approved
  `windows_foreground.rs` blob `edf476d1d89291ee0b69f8362879169bb158c0ff`
  and `foreground.ps1` blob `a23ab5a83a208c8e471c9d5462d9124e00d13bc8`
  before updating inventory entries 4 and 5. It covered all three
  unsafe sites, handle ownership, supervision, Job cleanup, finite input,
  private settings and approval. No new native sites. The two expected
  inventory failures cleared after refreshing those entries.
- Rust 1.99.0 locked Linux shell checks passed 160 tests plus the CLI
  continuation test. MSVC `cargo xwin check --tests` passed for shell,
  all tools features and CLI. Strict MSVC Clippy passed for the tools
  library with all features and for `responses_agent`. An extra test-wide
  strict shell lint found 13 existing `unwrap` calls in the unchanged
  `i423_search_dispatch.rs`. A complete test lint reported no warnings
  in the changed code. Leave the Search tests with their owner.

Continue with both validators, locked preflight and staged review.
Before completion require the exact implementation head, independent
technical, API and security review, CI including the real Windows CLI,
a separate merge decision, verified main tree and owner closeout.
Resume at the first unverified step. No release.

## Verified merge

Completion Commit: 3ae628a9b641b7f44be00ce84410ab93fb123dd6

[PR #1604](https://github.com/wjhuang88/talos/pull/1604) passed [22 checks](https://github.com/wjhuang88/talos/actions/runs/52658861884)
on `a23963e5fa419f899dd10b8896080aab6a264c73`. The [initial macOS job](https://github.com/wjhuang88/talos/actions/runs/52658861884/job/162962905518)
returned `Busy` in `withdrawn_and_expired_evidence_allows_only_offline_removal`.
It [passed on the same commit](https://github.com/wjhuang88/talos/actions/runs/52658861884/job/162978204268).
The cause is unconfirmed. No plugin or test policy changes.

The [independent reviews](https://github.com/wjhuang88/talos/pull/1604#issuecomment-8206847473), [Windows evidence](https://github.com/wjhuang88/talos/pull/1604#issuecomment-8207518249),
[final base review](https://github.com/wjhuang88/talos/pull/1604#issuecomment-8208390379) and [delegated decision](https://github.com/wjhuang88/talos/pull/1604#issuecomment-8208392823)
cover the merged implementation. Both reviewers shared the GitHub
account and had no separate human identity or merge authority.
The target advanced from `34cb45f6a` through #1603 and #1596.
Verified both parents, `2f77c10da5b08ee02f1e82f2f0e355ae7ee5b278`
and the candidate, and tree `8d73c2b45062629d9a4ff02d97ffa7fe67daccc0`.
The original candidate and the trial merge with #1603 passed the pinned
Linux preflight with 6,546 unfiltered tests and external consumers.
Only eight Search documents changed after that trial. Both validators
passed on the final combined tree with two existing Search warnings.

The [48 Python cases](../backlog/active/TOOL-035-native-text-defaults.md#verified-merge)
ran on a detached Windows host. With CP437, CP936 and CP65001 on
separate attached hosts, fresh shells confirmed the same page before,
during and after each automatic UTF-8 and GBK call. Timeout, cancellation,
Job cleanup and the explicit I434 regressions passed.

The [real CLI](../../crates/talos-cli/tests/responses_agent.rs) used a
loopback model. Each PowerShell request in the second turn contained only `command`.
The prompt showed each private policy. Denial left no file. The two
approved marker scripts wrote `ob` exactly once, including after
separate approval to read the retained GBK report. The 4,000-byte
preview kept both stderr interpretations. The direct capture test
retained 262,143 whole Chinese characters and one ASCII byte at each end
of each 1,200,002-byte stream, counting 151,428 lost bytes per stream.

No outstanding scope, deferred manual check or release. Preserve I434
and #1557 as closed. For a regression, keep the failing fixture and
review the [rollback](../decisions/057-windows-powershell-process-boundary.md#i440-automatic-native-text)
of the private policy and renderer together.
