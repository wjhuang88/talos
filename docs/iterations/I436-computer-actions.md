# I436 Computer task actions in chat

> Document status: Review
> Published plan date: 2026-12-29
> Planned objective: Act on current controls and window observations in an approved application.
> MVP deliverable: Use ordinary TUI chat and an external Rust application to choose To-do, scroll to Sample B, open its details and verify its status.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I436 COMPUTER-008 A through D, Windows task actions and observation in ordinary TUI and SDK chat |
| Claimed At | 2026-12-29 |
| Source Issue | #1583 |
| Governance Claim PR | #1590 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | On 2026-12-29 the sole maintainer authorized parallel work on #1583 and delegated merges only after independent Agent technical, security, permission and API reviews, CI and separate merge decisions. |
| Implementation PR | Not started |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Keep open through the installed Windows checks and verified merge. Plugin work remains with talos-plugins#210. |

## Selection and dependencies

Select [COMPUTER-008-A through D](../backlog/active/COMPUTER-008-task-observation.md#child-stories-for-i436)
under [#1583](https://github.com/wjhuang88/talos/issues/1583). Preserve
I427 and I430. [ADR-169](../decisions/169-computer-actions.md) requires
independent permission, security, API and technical review before
activation. Both the claim and activation become effective only on main
after that review. The host can use a strict protocol fixture during
development. Installed acceptance requires matching producer evidence
from [plugin #210](https://github.com/wjhuang88/talos-plugins/issues/210).

At `91ca8cba4`, checked 427 numbered iterations and the historical
index. Keep I164 and I404 paused. Defer Planned I249. Retain I277,
I302 and I318 in Review. Preserve active I324 with its blocked decision,
I363, I424, I433, I434 and I435 under their owners. No other Blocked header.
No overlap with #1445, #1541, #1586, #1588 or the native work claimed
in [plugin #211](https://github.com/wjhuang88/talos-plugins/pull/211).
The maintainer authorized parallel execution, independent Agent reviews
and separate delegated merge decisions on 2026-12-29.

## Execution contract

Work mode: Standard. Deferred validation tracker: None.

Use an isolated worktree, pinned Rust 1.99.0, a local test model and an
isolated Windows x64 test app. Limit commits, pushes, CI, reviews and
merges to this host work. Synchronize both Issues. No release, deployment,
paid service, destructive operation, plugin edits or new native dependency.
Use local resources within the session budget. Retry transient failures
with unchanged inputs. Stop the affected route if identity, consent or
cleanup cannot be verified. Keep failed gates in this owner. Resume at
the first unverified step from the recorded branch and commit.

1. A introduces explicit selection and capability negotiation in
   talos-plugin and talos-tools, scoped semantic operations and private
   review in the shared task API and CLI. Check the legacy route,
   multi-control selection and status readback without capture.
2. B adds bounded image intake and separate grants. Check agent tool
   presentation, model support, expiry and one-use provider delivery
   with no image in saved history or diagnostics.
3. C adds observation-bound gestures and input with per-effect review.
   Prove invalidation and recovery before treating an action as
   successful. Exercise all [child acceptance cases](../backlog/active/COMPUTER-008-task-observation.md#child-stories-for-i436).
4. D runs both installed clients with the same verified helper. Check
   the app and a guard window independently, record counts, refusals
   and cleanup. Block native acceptance on missing or incompatible
   producer evidence. Keep the action path opt-in and retain manual
   recovery. No drag, chords, global input or cross-app navigation.
5. Update [English](../../README.md) and [Chinese](../../README.zh-CN.md)
   READMEs, [Computer](../reference/COMPUTER.md),
   [SDK](../reference/RUNTIME-SDK-CONTRACT.md) and
   [architecture](../reference/ARCHITECTURE.md). Run focused locked
   tests, native Windows checks, both governance validators and
   `./scripts/release_preflight.sh` including locked workspace check,
   Clippy and tests. Require independent technical, security, permission
   and API review, exact-head CI, current ownership and a separate
   decision before merge. Append phase evidence and resume instructions
   here. Update the Story first, then indexes, Board, matrix and Issue.
   Verify main before closing against a pre-existing implementation SHA.

## Implementation and validation

On 2026-12-30, verified the [claim](https://github.com/wjhuang88/talos/pull/1590)
at `0e9a66ce41357aafa1196a99b9975a37425b5bc1`. The implementation on
`feat/i436-computer-actions` is `468a0756f122f427442314c7c57350cdb95df28b`.
Its tree is `4a001673dbe0b3f1a4a85c75af892a2cebeb4dbd`. Integrating
[#1604](https://github.com/wjhuang88/talos/pull/1604) kept both development
dependencies and both sets of native inventory changes. The reviewed
Computer changes touch only the helper selector and the private peer
reader in that inventory.

### A. Semantic control

The [action profile](../../crates/talos-tools/src/computer_host/local/actions.rs)
negotiates capabilities after application approval. The agent refreshes
its tool schema for each request. An actionable reference must belong to
the current scope, window and eligible control. Duplicate labels, stale
targets and model-selected packages fail closed. In both clients, a task
without vision invoked 待办 once and read 已选择 without capture. Separate
replacement tasks on 0.1.0 and 0.2.0 each produced one overwrite. The
[property and fixture tests](../../crates/talos-tools/src/computer_host/local/actions/tests.rs)
cover malformed receipts, role and scope restrictions and coordinates.

### B. Window disclosure

The [review path](../../crates/talos-tools/src/computer_host/local/task/review.rs)
asks for local capture and model disclosure separately. Refusing either
left semantic invocation available. A text-only model saw no visual
intent or image. Each request carried at most one window image. The
fixture rejected repeated images, stale references and disclosure of
the hidden edit value. The terminal stream and serialized SDK result
contained no base64 PNG prefix. A scan of profile files up to 30 MB
found no raw or base64 PNG signatures.

Local review found that a model downgrade could miss a locked binding
and that decoding a custom executor's PNG could discard its withdrawal
guard. Added regressions for both. A busy downgrade revokes outstanding
work. An idle downgrade removes visual authority and keeps semantics.
Validation preserves the producer's restriction and deadline.
[Provider tests](../../crates/talos-provider/src/ephemeral_deadline_tests.rs)
cover withdrawal after encoding and prevention of automatic retries.
The installed test used a loopback OpenAI Chat stream with scripted
tool calls. No external provider or provider-side retention test.

### C. Consecutive operations and recovery

Both clients observed the 400 × 260 client area at 144 DPI
(`scale_milli = 1500`). At original pixel (81, 140) a vertical step
of −1 changed blue to yellow for Sample B. One click opened green
details. A fresh semantic read returned 已完成. The independent fixture
reported `1 1 1 1 0 0 0 0 0` in the order button, wheel, mouse down,
click, key down, key up, insert, other control and guard. A second task
also pressed Right and inserted 中文✓ between L and R. Both clients
returned `1 1 1 1 1 1 1 0 0` with a new observation after each effect.
An application receipt alone does not establish the intended result.

Both clients withheld input on denied application access. Denied scroll,
a moved window, a foreground guard and a 31-second delay each left
the approved button at one and all other counters at zero. SDK focus
and named-surface changes gave the same result. At a pending scroll
review, SDK takeover stopped dispatch. A tracked correction and an
interrupt each retired the pending approval before a late answer.
The correction received no old image or action authority. Esc in the TUI
stopped the helper while the model held the scroll response. I427 tests
cover a new session and shutdown with an outstanding review.

Delaying the test application's scroll receipt by 2400 ms produced one
wheel event and no click. The SDK reported an indeterminate write,
required independent inspection and blocked setup. The pending marker
contained one zero byte. Declining `talos computer recover` preserved it.
Confirming after independent readback and helper exit cleared it. No
replay or new helper was observed.

### D. Installed clients

Use Rust 1.99.0 MSVC and a clean checkout of
[plugin #215](https://github.com/wjhuang88/talos-plugins/tree/bda5389b4fc6ffa1c76cbfdfa97edad3b6ebedcf/computer).
Run `python -B scripts/test_computer_fixture.py x86_64-pc-windows-msvc --actions --output target/computer-actions`
in the producer repository. Use `--session` in place of `--actions`
and select another output directory for 0.1.0. Each package and its
helper reproduced byte for byte in a second build.
[Producer checks](https://github.com/wjhuang88/talos-plugins/actions/runs/52545358866/job/162573563307)
and [cross-repository evidence](https://github.com/wjhuang88/talos-plugins/issues/210#issuecomment-8191433806)
identify the source. No downloaded helper was executed.

| Local x64 package | TBND SHA-256 | Helper SHA-256 |
|---|---|---|
| 0.2.0 | `1917eb3f82a06c60deaf775339925b3a73e7e4d900f7825267bfc54fea987f1f` | `ebc0c1c214075d1c72dd683c30ac92c3aaf8aa0ae66eba3080124f327c3f57ce` |
| 0.1.0 | `af83d56c0591ef7ecb9eea145530fe39bfd08a037cea9f93b599df2e2f4cf6ee` | `b46a9065e63689307f7f85b6863d4dc48dd680e27e1352d9adeab8df7751ca79` |

Run the producer's `visual-app.cs` and `actions-app.cs` fixtures with
synthetic data in Windows Sandbox 10.0.26100 AMD64. Use the same
non-administrator, medium-integrity session for the application and
clients. Disable network, clipboard and device redirection. Keep the
application in front. Drive [ordinary TUI chat](../reference/COMPUTER.md#window-actions-on-windows)
through a separate ConPTY and compile the [SDK example](../reference/RUNTIME-SDK-CONTRACT.md#window-actions-for-a-task)
in an independent Cargo project. Verify the PID, executable and exact
request before replying on the private channel. Compare the pixel
sequence in memory and the application's final counters independently.
The legacy edit fixture hides the guard to match the single-window rule.
Only the delayed receipt fixture adds a wait.

On 2026-12-30 run `62cad4e50d614a319faeeacda7ca04e0` passed all 33
cases with the implementation above (19 SDK and 14 TUI). The TUI also verified the
Windows action hint in `/computer status`. Every case passed its
independent application readback and helper and staging cleanup checks.
The final profile scan covered 67 files. The identified guest was
closed with no remaining Sandbox instance. An earlier 33-case run before
the #1604 integration gave the same action counts and image sequences.

| Local binary | SHA-256 for this run |
|---|---|
| `talos.exe` | `82ccb1cc90a0881df5daafbcd28d9dbd0e6824873db675685b07c8064d1b8040` |
| External Rust client | `d65910b0a4045702632909d11ce8fb963c7315e27ff847ff5ed6a6ad51c47eee` |
| Visual test app | `7441f153a324ffa0bc71fbe8a945b514044cf5b5aa22fbb28e8db0d8dd7d5bba` |

### Local checks and retries

- Native Windows x64 MSVC, pinned toolchain, incremental compilation
  disabled. Locked tests for Agent, CLI, Core, Plugin, Provider, Tools
  and TUI passed 104 focused cases including all three native inventory
  checks. CLI `computer_entry` passed two. Runtime `i362_computer_composition`
  and `i427_computer_tasks` passed five. Both client builds used locked
  resolution. The independent SDK project resolved against the local
  cache before its locked build. Compiling the example verbatim as
  a library reported only that its private entry point was unused.
- The first observation with [plugin #213](https://github.com/wjhuang88/talos-plugins/pull/213)
  failed to yield an image. Input stopped.
  Retested from the corrected producer source. An earlier TUI expiry
  driver read a prior prompt twice. Waiting for the explicit expiry
  message fixed the harness. The independent counters stayed at zero
  for the refused scroll.
- The original native inventory rejected the two changed files. Independent
  review recomputed all 16 source fingerprints before the two Computer
  entries were updated. No change to the checks or native call inventory.
- WSL2 reported an invalid terminal size to `ps`. Two Git lifecycle
  tests passed with `COLUMNS=4096 LINES=40` and unchanged assertions.
  The Agent prefix refresh and mutation/restore tests and Session raw
  copy test each passed and failed on unchanged binaries. Rapid same-size
  rewrites sometimes retained both file timestamps on this 6.6.87.2
  kernel. This is consistent with [coarse inode time](https://docs.kernel.org/filesystems/multigrain-ts.html).
  It does not establish the cause of every failure. Kept these tests
  and the unrelated history code unchanged.
- One concurrent plugin run returned `Busy` from
  `withdrawn_and_expired_evidence_allows_only_offline_removal`.
  The unchanged test passed alone. [I404](I404-signed-store-locks.md)
  records a related symptom. No connection was established, and this
  iteration made no change to the signed store.
- Rust 1.99.0 on x86_64 Arch Linux under WSL2. The unmodified
  `./scripts/release_preflight.sh` passed on the implementation tree.
  It included formatting, locked workspace check, Clippy with warnings
  denied, `cargo test --locked --workspace`, the external runtime SDK
  and the SQLite consumer. Used a disk-backed temporary directory,
  two CPUs, two build jobs and three test threads. The plugin removal
  and three file-change cases passed together in that run. Unfiltered
  harness summaries reported 6,562 passes and one existing ignored Git
  fixture. Its isolated parent ran it and passed. All six runtime SDK
  configurations and the SQLite consumer ran successfully.
- Reran project governance and Collaboration Claim validation after
  updating evidence and indexes. Both passed. Claim validation retained
  the two existing unrelated SEARCH-001 documentation warnings.

### Limits and resumption

The device evidence covers the stated fixtures and scale. No claims
for 200% scaling, multiple monitors, lock transitions, arbitrary surface
repaints, physical input or other action platforms. No release. Native
distribution and further platform qualification stay with
[plugin #210](https://github.com/wjhuang88/talos-plugins/issues/210).
Resume with the first unverified gate on the implementation PR. Check
the current owners, review the exact head and base independently,
verify all required CI jobs, record the delegated decision separately
and verify main before closing the Story and Issue.
