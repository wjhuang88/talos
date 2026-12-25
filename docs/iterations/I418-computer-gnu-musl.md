# I418 Select a static musl Computer helper from an embedded GNU host

> Document status: Complete
> Published plan date: 2026-12-25
> Planned objective: Let an embedding application select a compatible local helper without replacing its GNU host.
> MVP deliverable: A Linux GNU Rust consumer that selects and supervises a same-architecture static musl Computer package.

Completion Commit: 79d2f0c41cf97472ebf52dccbd87dd838ba854a3

[COMPUTER-005](../backlog/active/COMPUTER-005-gnu-musl-helper.md) · [#1512](https://github.com/wjhuang88/talos/issues/1512) · [ADR-159](../decisions/159-computer-gnu-musl.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I418 explicitly select a same-architecture static musl Computer helper from an embedded Linux GNU host |
| Claimed At | 2026-12-25 |
| Source Issue | #1512 |
| Governance Claim PR | #1513 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Independent technical, security and API reviews](https://github.com/wjhuang88/talos/pull/1515#issuecomment-8061122905) approved `4dd8690db`. The [delegated maintainer decision](https://github.com/wjhuang88/talos/pull/1515#issuecomment-8061600568) is separate under the shared account. |
| Implementation PR | #1515 |
| Last Updated | 2026-12-25 |
| Handoff / Release Condition | Verify explicit selection, default refusal and supervised local sessions on both Linux architectures. Retain exact-target defaults and recovery. |

[#1513](https://github.com/wjhuang88/talos/pull/1513) established ownership and activation on main at `efc4b3c90`.

## Selection on 2026-12-25

At `f000996a7`, the 409 numbered iteration files retain I164 and I404
paused, I249 planned and deferred, and I277, I302 and I318 in Review for
their existing evidence. I324 stays decision-blocked on Git. No separate
Blocked header. Retain the independent I340, I363 and I417 assignments.
Open #1089, #1445, #1473 and #1510 own no part of this selection. Reconcile
shared CI and index files without changing those projects. The maintainer
requested #1512 alongside that work. The [I415](I415-computer-musl.md)
download policy is complete. This is a new SDK objective.

Select the ready COMPUTER-005 Story with no parent. The verified local
session from [I411](I411-computer-session.md), Linux packages from I415
and the [producer source](https://github.com/wjhuang88/talos-plugins/commit/ae68a51c2d2ead362f6be0d9b8b3b11dab55cda1)
are available. Keep the producer, published versions and operator defaults
unchanged. No TUI fallback or native library loading.

## Execution and validation

1. Confirm the effective claim on main before branching for code. Add
   failing tests for [the Story criteria](../backlog/active/COMPUTER-005-gnu-musl-helper.md#acceptance).
   Implement the archive checks, then pass the explicit choice through the
   existing local application selection path. Update the SDK and Computer
   guides, owners, indexes, Board and Issue.
2. Run locked Rust 1.99.0 focused tests, both governance validators and
   `./scripts/release_preflight.sh`. Cover both CPU mappings, mismatches,
   static PIE, dynamic dependencies, invalid package identity, digest,
   protocol and cancellation. Preserve exact host, CLI and TUI behavior.
3. Exercise a GNU consumer on native x86_64 and aarch64 with trusted local
   musl builds. Use a test PID and private profile. Observe denial, a
   grant for each allowed request, handshake, capabilities, open, close
   and confirmed shutdown. Never operate a user desktop or run downloaded
   files. Obtain independent security, API and technical reviews, applicable
   CI, remote reconciliation and final head, base, feedback and tree checks.

Work mode: Standard. No deferred tracker. Use an isolated worktree and bounded
local builds. Only normal PR, CI and Issue synchronization under the existing
delegation. No release or repository settings changes. Local Linux session
services remain necessary for actual desktop operations. If unavailable,
refuse selection or the affected operation. Do not introduce a fallback.
Checkpoint evidence here. On interruption verify main and ownership before
resuming at the first incomplete step. Keep gaps on #1512. On failure
withhold the opt-in or revert by reviewed PR, preserving recovery state.

## Local validation

- The new reader and selection tests first failed to compile against the
  old APIs. A pre-submission review also found a malformed ELF layout
  accepted by the initial implementation. A regression test reproduced
  this. Static selection now checks ordered, non-overlapping load ranges
  and the file and memory bounds of a self-relocation table. Exact mode
  and general inspection retain their previous checks.
- On x86_64 GNU, Rust 1.99.0 passed 12 native archive tests, 27 focused
  host and process tests, and 191 plugin library tests with signed bundles
  enabled. An external Rust consumer built the SDK example with only
  `talos-tools/computer-helper` and `talos-plugin/archive`. Strict
  selection refused the musl file. Explicit selection returned the
  expected targets and 4,832,384 checked image bytes.
- The [session test](../../crates/talos-tools/tests/computer_musl.rs)
  used the local musl build from the pinned producer, a private bus, its
  own process as target and temporary profile data. A pending record
  blocked selection and remained intact. Replacing the selected package
  on disk did not change the launched image. The test observed no child
  on denial, one after granting capabilities and none after close and
  shutdown. It required separate grants to open and close. No desktop
  query, real write or execution of a downloaded package.
- A separate x86_64 GNU Rust consumer exercised the same selection in
  three disposable GTK sessions. Each used the local rebuild of the
  0.1.0 musl package, an isolated display, a private accessibility bus
  and no network. Five grants covered open, list, semantic observation,
  one replacement and close. An additional denied replacement had no
  effect. In each run the GTK application independently reported the
  intended Unicode text and an unchanged second field. The bus recorded
  exactly one write. No child, run directory or pending write remained.
  These were local tests with the [producer fixture](https://github.com/wjhuang88/talos-plugins/blob/ae68a51c2d2ead362f6be0d9b8b3b11dab55cda1/computer/qualification/linux/atspi/same-app.py).
- Both crates passed the locked test compilation checks for Linux x86_64
  musl and Windows x64 MSVC. The SDK example and API links were checked
  independently. The CLI and Kit produced matching static reports for
  five targets and rejected 70 incompatible or damaged inputs in total.
- The [Linux CI jobs](../../.github/workflows/ci.yml) build the peer from
  the pinned source on each CPU and check the resulting file against
  the independent digest before launch. The release download stays on
  the separate inspection path. Both native receipts and the merged
  implementation are required for completion.

## Native validation follow-up

At `51720e57e`, [x86_64](https://github.com/wjhuang88/talos/actions/runs/51745986090/job/159969072871)
and [aarch64](https://github.com/wjhuang88/talos/actions/runs/51745986090/job/159969073013)
each reproduced the pinned archive and passed all 12 native reader tests.
Both stopped at the private descriptor check on the first authorized
request. An inheritable descriptor for `/dev/null` in the local launcher
reproduced the same refusal. The runner logs do not identify the descriptor.

The job now selects the one test executable from
[Cargo compiler messages](https://doc.rust-lang.org/cargo/reference/external-tools.html#compiler-messages)
and uses [Python 3.14 in CI](https://docs.python.org/3.14/library/subprocess.html#subprocess.Popen)
to close extra descriptors when launching that test. With the same parent
descriptor open, the isolated x86_64 test passed. No runtime, grant,
descriptor or cleanup check changed.

The [Windows Desktop job](https://github.com/wjhuang88/talos/actions/runs/51745986090/job/159969072943)
also reported three timeouts in the existing runtime host tests. Keep
all three tests and their deadlines. Require the full matrix on the
revised candidate.

## Verified merge

[#1515](https://github.com/wjhuang88/talos/pull/1515) merged `4dd8690db77663f8b8038b236bf5e1da1f370a5e`
onto `efc4b3c90affbf8a334ba5fe2dbb6462988f066d` at
[`79d2f0c41`](https://github.com/wjhuang88/talos/commit/79d2f0c41cf97472ebf52dccbd87dd838ba854a3).
Both parents and tree `28ac46bde014259e7806b1c3bc5055fa09c73b95`
matched the reviewed result. The [17 CI checks](https://github.com/wjhuang88/talos/actions/runs/51751349773/attempts/2)
and [five standalone Kits](https://github.com/wjhuang88/talos/actions/runs/51751349718) passed.
The Windows Auto allow-once test timed out after process startup on
the [first attempt](https://github.com/wjhuang88/talos/actions/runs/51751349773/job/159986476123).
On the same head, [all 127 Desktop tests](https://github.com/wjhuang88/talos/actions/runs/51751349773/job/160001414621)
passed with the original deadlines. The cause of that timeout is unknown.

The [Linux jobs](../../.github/workflows/ci.yml) ran the actual GNU
consumer on each CPU. The table gives the SHA-256 of each local TBND
rebuilt from the pinned producer. The public attachment was inspected
separately. Neither job ran downloaded code from a Computer package.

| GNU host | Selected package | Local TBND SHA-256 |
|---|---|---|
| [x86_64-unknown-linux-gnu](https://github.com/wjhuang88/talos/actions/runs/51751349773/job/159986476177) | x86_64-unknown-linux-musl | `e4d28c5166ae1f2d69b3524f372c0b010b2e53fe54726f654a4d8ca56fe59a10` |
| [aarch64-unknown-linux-gnu](https://github.com/wjhuang88/talos/actions/runs/51751349773/job/159986476113) | aarch64-unknown-linux-musl | `df370273d25a224475efe922c54a0c6be764c829284e871ee2a38a5d4f01a943` |

Both jobs passed 12 archive tests and the supervised session test.
They refused the default selection, an incorrect digest and an unresolved
write. The first denial left no child. Separate grants covered capabilities,
open and close. Both hosts retained the selected bytes across file
replacement and confirmed cleanup. The target was the test process.
ARM64 had no desktop interaction. Windows and both Mac hosts passed
their existing installed CLI and TUI checks without querying the desktop.

Rust 1.99.0 passed the locked local preflight with 6,357 unfiltered
passes and no failures. Both governance validators passed with two
unrelated Search claim warnings. All five Kit downloads matched their
commit and artifact records. The x86_64 musl Kit passed offline
qualification and agreed with the CLI on 10 accepts and 70 refusals.
The separate x86_64 SDK probe read 4,832,384 executable bytes from
the public package only with explicit selection. Changing just the
bundle or component target caused refusal even with an updated digest.

The merged x86_64 consumer and a locally rebuilt helper passed again
with a private D-Bus session, no network and an empty PATH. An inherited
test descriptor was refused when passed to the consumer. Restricting it
to the CI launcher's parent left the independent session clean.
No production policy or release changed.
