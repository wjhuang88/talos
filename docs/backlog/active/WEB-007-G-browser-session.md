# WEB-007-G Local Browser package session

Status: Complete

Product and API Story · [#452](https://github.com/wjhuang88/talos/issues/452)
· Parent [WEB-007](WEB-007-optional-managed-browser-tool-core.md)
· [I420](../../iterations/I420-browser-session.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | WEB-007-G select a local Linux x86_64 Browser helper and supervise the five isolated v2 operations behind exact grants |
| Claimed At | 2026-12-26 |
| Source Issue | #452 |
| Governance Claim PR | #1523 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The [independent technical, API and safety reviews](https://github.com/wjhuang88/talos/pull/1526#issuecomment-8099711456) and [delegated merge decision](https://github.com/wjhuang88/talos/pull/1526#issuecomment-8101268088) cover `9a6f767ac` on `3d9d7ffc5` under the shared maintainer account. |
| Implementation PR | #1526 |
| Last Updated | 2026-12-27 |
| Handoff / Release Condition | Require a verified local package, real browser effects with exact grants, independent readback, refusal and cleanup evidence. |

[Claim #1523](https://github.com/wjhuang88/talos/pull/1523) activated this work on main at `6e26c9214370f602351a81ccf82480dbf876e22e`.

## Goal and boundary

An operator can install an explicitly selected local Browser package
for one terminal session, inspect its synthetic frame tree, approve a
click and read the selected counter. A host developer can use the same
adapter behind the existing v2 admission and permission boundary.
[ADR-160](../../decisions/160-browser-session.md) specifies the local
trust assumptions, package, framing, authority and failure behavior.

Use `talos-plugin` for verification and framing, `talos-tools` for
the optional `browser-helper` feature and process lifetime, and `talos-cli` for
operator setup and exact confirmation. No new third-party crate.
The [plugin team](https://github.com/wjhuang88/talos-plugins/issues/9)
owns Chromium, the isolated test site, the CDP adapter, request and
effect counts, package construction, licensing and release decisions.
The [B1–B3 experiment](https://github.com/wjhuang88/talos-plugins/pull/185)
establishes no installed-host acceptance. Require the five-operation
B5 build and integrated B6 evidence before closure.

Keep the [I295 contract](../../iterations/I295-web007f-frame-aware-browser-contract.md),
independent consumer and [read-only connector](../../../crates/talos-tools/src/browser_page.rs)
intact. No new default tools, v1 compatibility, signed store, download,
credential handling, real sites, remote debugging endpoint, screenshot,
arbitrary navigation, persistent profile, TUI or release work. The
other 16 v2 operations remain unavailable through this adapter. Track
the broader requirements and any unresolved host acceptance on #452.

## Acceptance

1. Given a trusted Linux x86_64 installation, a regular local TBND and
   a separately checked digest, when the operator confirms setup, then
   only the checked static helper runs for this session. Decline, bad
   path, wrong package, unsupported platform, digest or image mismatch
   must not launch it. Removing the package prevents a new session.
   Restoring it requires fresh consent.
2. Given the resulting host, when a caller sends original v2 JSON,
   then malformed, duplicate, unavailable, known stale and cross-frame
   inputs produce zero approval prompts and zero dispatches. Check the existing
   default denial and one-shot evaluator. Setup confers no operation
   approval. Require a fresh exact grant for each valid dispatch. Test
   ticket expiry, disconnect during approval and the 32-call limit.
3. Given approved discovery, when the operator takes a fresh snapshot
   and clicks the button, then only that frame's counter advances by
   one. Check top, same-origin and cross-origin frames. Reject another
   frame's tuple, the old tuple after a new snapshot, a repeated click
   with the same tuple and any attempt to confuse equal frame names.
   Verify that the new tuple works and other frames retain theirs.
   Check denials by independent reads and correlate with producer-side
   guard, actual click and request counts.
4. Given a live exchange, when the document changes, the channel fails,
   a message is malformed or the operator interrupts a request, then
   verify zero clicks on the replacement document. A change after the
   host check may reach the helper. Require its check before any effect.
   Never repeat an uncertain click. Verify bounded teardown after
   normal exit, zero requests, refusal, cancellation, dropped futures,
   lost reply and process failure. Check the process group, browser
   namespace and private staging path. Distinguish parent death and
   unconfirmed cleanup. Reject oversized, mismatched and late responses.
   Keep private references, diagnostics, page data and credentials out
   of display and persistence. The explicit local view may show only
   the fixed fixture vocabulary, origins, host references and counters.
5. Exercise the real binary, both governance validators and locked
   workspace checks as specified in [I420](../../iterations/I420-browser-session.md).
   Update the English and Chinese README and the Browser host guide.
   Record both revisions, package digest, native environment, commands,
   observations, cleanup and limits here and in #452. Leave this Story
   in Review while the installed evidence or review is outstanding.

## Required reads

- [Frame-aware admission](../../decisions/086-frame-aware-browser-invocation-boundary.md),
  [contract](../../proposals/WEB-007-F-frame-aware-browser-contract.md)
  and [external consumer](../../reference/I295-BROWSER-HOST-MIGRATION.md).
- [Session decision](../../decisions/160-browser-session.md),
  [recorded protocol](../../decisions/146-helper-protocol.md),
  [static ELF](../../decisions/159-computer-gnu-musl.md)
  and [process ownership](../../decisions/155-computer-session.md).
- [Host trust research](HOST-TRUST-001-external-native-program-trust.md),
  [WEB-005](WEB-005-browser-session-continuity-research.md),
  [TOOL-014](TOOL-014-conditional-tool-backends.md) and
  [producer B1–B6](https://github.com/wjhuang88/talos-plugins/blob/28dd973b32b965fa3e15c9c3b8abd99fc5e0a7d7/docs/backlog/active/browser.md).

## Installed candidate on 2026-12-26

[Host verification](../../../crates/talos-plugin/src/archive/native.rs) at
`8916c8ff3`, the [adapter](../../../crates/talos-tools/src/browser_executor/local.rs)
at `0768f6a02` and the [CLI](../../../crates/talos-cli/src/browser/session.rs)
at `4c64e865319ad130322d2b19d2503f45991f95db` implement the opt-in route.
The [producer](https://github.com/wjhuang88/talos-plugins/commit/a6564cfe1b9aa87a63021e5eb7950aa9cee9db9a)
supplied the backend. The regular TBND SHA-256 is
`3acdfc651254bed054868e5444893be3ca4b8c434533ccd2e1ea27d38dc637a7`.
See [I420 installed evidence](../../iterations/I420-browser-session.md#installed-evidence)
for the four digests, exact host commands, versions, checks and limitations.

Using the [terminal sequence](../../reference/I295-BROWSER-HOST-MIGRATION.md#click-and-verify)
on Linux x86_64 GNU with Chrome 159.0.8154.112, refusal left every counter at
zero. Approving the cross-origin child, its sibling and the root in that order
advanced only the selected counter each time. Wrong-frame and consumed
references produced no request. The three fault builds distinguished a
replaced or changed-origin document from a lost click reply. Termination
and staging cleanup were observed on controlled paths. After abrupt CLI
death only a verified empty staging directory needed removal. The
[producer checks](../../iterations/I420-browser-session.md#independent-installed-checks)
covered the running image, private pipes, namespaces and profile unmount.
Local workspace preflight passed. Keep this Story in Review for exact
candidate CI, independent reviews and integration. Keep broader browser use
under #452.

## Review corrections and repeated acceptance

[PR #1526](https://github.com/wjhuang88/talos/pull/1526) supersedes
the original installation with CLI source
`0ec1b09d7822952020fe3f46109e904df66c7959`. The [revised evidence](../../iterations/I420-browser-session.md#revised-installed-candidate)
records the two changed process blobs, protected review, both installation
digests from the producer, local CLI and Test Kit, commands and limits.
The [plugin #191 driver](https://github.com/wjhuang88/talos-plugins/pull/191)
checked the original four B5 images. The producer repeated acceptance on
GNU and musl. Talos repeated the PTY with both real timeouts and all nine
producer scenarios, including zero pipe activity for 16 unsupported
operations.

Decimal versions close to 2 receive no approval. A single `browser`
prompt keeps its original meaning. Dropping an invocation at the first
scheduler yield now ends the helper. Losing child ownership disables
numeric signals and returns an unconfirmed cleanup result. Keep the
[embedding requirements](../../reference/I295-BROWSER-HOST-MIGRATION.md#embed-the-isolated-session)
in force. The revised Linux workspace preflight passed with 6,396 tests.
Remain in Review until the corrected revision passes independent review,
all applicable CI and integration. The parent remains open.

## Deadline corrections on 2026-12-27

The [second review](https://github.com/wjhuang88/talos/pull/1526#issuecomment-8097360045)
found that the earlier cleanup check included explicit shutdown.
The [new checks](../../iterations/I420-browser-session.md#deadline-and-cleanup-verification)
on `e8293fff5` and `03766930e` distinguish refusal from cleanup.
When admission and operation time both expire, the helper stops and
staging disappears before explicit shutdown, without dispatch. Setup,
idle input and operation approval all expire even if a valid line is
queued while the CLI is suspended. The same four packages passed the
installed host checks on Linux x86_64 GNU and the producer reported
independent GNU and musl results. The Linux workspace preflight passed
with 6,397 tests. Retain the producer's one terminal test failure before
dispatch for comparison if it recurs. Keep the child in Review pending
fresh review, CI and integration of these changes.

## Verified merge

Completion Commit: 51195ea103af256e6b84666fc7c092d7ce2449b5

[#1526](https://github.com/wjhuang88/talos/pull/1526) delivered the
five-operation Linux x86_64 session. The [final I420 checks](../../iterations/I420-browser-session.md#verified-merge)
record the tested merge tree, installed GNU CLI, commands, workspace
results and CI. With the regular package each approved click advanced
only the selected counter. Refusal, replay, changed documents and
expired prompts caused no additional click. The host reported a lost
reply as unknown and never retried the click. The [producer](https://github.com/wjhuang88/talos-plugins/blob/54862d8c0e6f6b4cdf78254b631fe05aa8731422/docs/tasks/browser-extraction.md#mainline-handoff)
verified both GNU and musl installations of the merge and confirmed
cleanup before explicit shutdown on the delayed GNU call.

Use the [isolated walkthrough](../../reference/I295-BROWSER-HOST-MIGRATION.md#isolated-browser-session)
with a trusted local package. Publisher identity remains unverified.
Retain the earlier missing prompt and the abrupt-exit cleanup limit
on [#452](https://github.com/wjhuang88/talos/issues/452#issuecomment-8101295580).
The parent stays open for broader use. No default tool or release.
