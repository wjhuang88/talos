# SEARCH-001-M2-C Independent external-effect observation

Status: In Progress

Infrastructure Story under [SEARCH-001-M](SEARCH-001-M-provider-plugins.md) / [#1392](https://github.com/wjhuang88/talos/issues/1392).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Dot / GPT-6 |
| Work Slice | SEARCH-001-M2-C independently observe external effects of bounded offline Search WASM probes |
| Claimed At | 2026-12-25 |
| Source Issue | #1392 |
| Governance Claim PR | #1509 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer, no second human approver. On 2026-12-25 at 10:16 UTC+08 the maintainer authorized #1509, claim-document and necessary review corrections, and parallel activation with I324, I340 and I363, conditional on exact-head CI, independent technical, API and security review and final ownership and head verification. Implementation merge requires a separate decision. |
| Implementation PR | #1510 |
| Last Updated | 2026-12-25 |
| Handoff / Release Condition | Reproducible observation receipts, positive and negative controls, explicit limits and a disposition. Keep live delegation NO-GO. |

Ownership and activation take effect only on merge of [#1509](https://github.com/wjhuang88/talos/pull/1509) to main. See [I417](../../iterations/I417-search-offline-observation.md).

## Outcome

An independent observer can distinguish an actual attempted filesystem or network operation from the synthetic counters in the existing [I416 probes](../../reference/SEARCH-001-M2-B-OFFLINE.md). Close only the reproducible observation gap for the bounded fixture on Linux x86_64; do not infer general confinement or authorize live delegation.

## Acceptance

1. Reuse the existing I416 test binary and fixed repository-authored fixtures. Build with Rust 1.99.0, locked dependencies, existing `wasm,archive` features and no new Rust dependency. Separate normal CI dependency preparation from the observation phase; compile before tracing. Run in an isolated, disposable Linux environment, with no routed interfaces or inherited network-capable descriptors, a clean environment without credentials or proxy settings, only synthetic inputs, and an outer timeout/watchdog. Verify the isolation and observer preconditions before invoking a guest. If unavailable, record the exact failed precondition and do not run the guest there.
2. Independently observe the test process, threads and descendants using a syscall observer (e.g. strace on a suitable Linux CI runner), with explicit coverage for attempted network socket/connect/send and file open/create/write/rename/delete, process lifetime and descriptor-based operations. Capture denied calls too. Distinguish process startup, runtime/library reads, test-output descriptors and observer artifacts from unexpected accesses; record the allowlist and rationale, never infer absence from a filtered summary. Use bounded, sanitized receipts; no raw sensitive paths, environment or payloads.
3. Prove observer sensitivity with a separate bounded control that creates and deletes a synthetic scratch file and creates a local socket without connecting or sending; verify the observer records both. Include an inert negative control, and a deliberate failed observation/control to prove the gate rejects missing traces, missing test counts and observer failures. No DNS, external connect, vendor traffic or public peers, including in the controls. Failure to establish safety is an inconclusive/NO-GO result, not a pass.
4. Execute all seven I416 focused tests (including the existing drift and malformed terminal controls), using the reviewed test filters, serial execution and bounded outer duration. Record exact commit, runner/observer/toolchain versions, case inventory, process exits, observed events and any unclassified effects. Verify no expected test is skipped and the prior I414 consumers still pass. Unexpected effects, incomplete tracing, timeout, runaway process or lost cleanup invalidate the result. Preserve independent library and test-target lint outcomes including the pre-existing Computer diagnostic; no waived CI.
5. Publish a replay command/script and sanitized evidence matrix that clearly separates directly observed events, untested paths, host startup behavior, fixture behavior, platform limitations and remaining requirements. Require independent technical/API/security review and exact-head CI. Even successful Linux evidence does not qualify a carrier, production dispatch, a real body, proxy revocation, installed-host withdrawal, another platform, or M3.

## Required reads

[Parent references](SEARCH-001-M-provider-plugins.md#required-reads), [ADR-157](../../decisions/157-search-provider-boundary.md), [I414 evidence](../../reference/SEARCH-001-M2-A-OFFLINE.md), [I416 evidence](../../reference/SEARCH-001-M2-B-OFFLINE.md), [existing probes](../../../crates/talos-plugin/src/wasm/search_offline.rs), [invocation](../../../crates/talos-plugin/src/wasm/language_execution.rs), and [claim procedure](../../sop/AGENT-COLLABORATION.md). Recheck both repositories, CI runner and current claims before execution.

## Limits and recovery

Test/evidence tooling only. A narrowly scoped separate CI job is permitted if required to reproduce the isolated offline observation; no broad CI gate changes, native helper, new loader, production or public ABI changes, real provider, network request, plugin install, receiving claim, or M3 activation. Do not modify the earlier owners or their accepted evidence. On failure stop safely, record the evidence gap, and revert only the isolated test tooling through review if necessary. Keep #1392, #624 and M2 open and the existing Auto and live-delegation NO-GO decisions unchanged.

## Implementation candidate on 2026-12-25

[Claim #1509](https://github.com/wjhuang88/talos/pull/1509) merged at `85a6944d`. The [observation replay](../../reference/SEARCH-001-M2-C-OFFLINE.md) records the candidate tooling, eleven passing local receipt parser regressions, rejected shared-namespace preflight and local observer limitation. Remote observation and independent review are required; no real Provider, Auto change or M3.

## First independent review correction on 2026-12-25

[Copilot review](https://github.com/wjhuang88/talos/pull/1510#pullrequestreview-6503398467) on 35c50095 identified four receipt-gate gaps. Corrected explicit safe descriptor operations, path traversal and resolved descriptor checks, process-local PR_SET_NAME, and complete successful clone receipt accounting. Sixteen local receipt tests passed. [Observation #3](https://github.com/wjhuang88/talos/actions/runs/51710875516) stopped at the lint diagnostic before guest execution. [CI #6222](https://github.com/wjhuang88/talos/actions/runs/51710875506) rejected the extra workflow and Windows Desktop timed out. Move the job into existing CI with scope checks and no existing gate changes; no Windows source/threshold changes. Final exact-head normal CI, actual independently observed fixtures, review and CAS remain required. Maintainer authorized #1510 and scope-contained corrections at 10:39 UTC+08, conditional on all gates; no new live traffic or M3.

## Second independent review correction on 2026-12-25

[Copilot rereview](https://github.com/wjhuang88/talos/pull/1510#pullrequestreview-6503655214) confirmed four prior findings resolved and requested three further corrections: reject file-shared mapping write-enable paths, reject other-process limit changes, and cover direct build inputs in the scoped job. The candidate rejects all file-backed shared mapping attempts (even read-only or denied), permits only self-query prlimit64, and includes plugin/tool/Kit direct source trees and Cargo configuration. Nineteen parser regressions pass. [CI #6223 observation](https://github.com/wjhuang88/talos/actions/runs/51714644990/job/159868010901) matched the pre-existing lint error exactly, then stopped before guests at route preflight. A benign isolated local namespace exhibited a zero-byte IPv4 route table; accept only the empty/header-only zero-entry forms, reject rows and malformed headers. Do not infer the remote runner had no routes. Sync main release base `bcc02b95` (#1505 changes relevant Cargo inputs), preserve its content without claim overlap, require fresh exact-head CI, actual independent receipts and rereview. No Windows source/threshold change; #6223 Windows Desktop passed. NO-GO unchanged.

## Third independent review correction on 2026-12-25

[CI #6225 observation](https://github.com/wjhuang88/talos/actions/runs/51717136239/job/159876642937) passed actual isolation and privilege preflight. Positive control counted the three expected effects but failed closed for unexpected descriptor/path calls (fcntl 1, ioctl 2, newfstatat 63, openat 27). No guest ran. [Third Copilot review](https://github.com/wjhuang88/talos/pull/1510#discussion_r5052260300) confirmed the prior three fixes and identified two more: nested strace character-device annotations and additional denied positive-control mutations. Match full device annotations, require precisely the expected scratch create/unlink and socket attempts and success with resolved scratch descriptor, reduce positive-control Python imports, and report rejection shapes without raw paths. Twenty-two local receipt tests passed; benign local ptrace remains unavailable. Windows Desktop #6225 reported two timeout failures; no Windows source or threshold change. Require fresh exact-head CI, actual controlled observation and independent review. No guest pass or live delegation inferred.


## Redacted provenance diagnostic design gate on 2026-12-25

[CI #6226](https://github.com/wjhuang88/talos/actions/runs/51719648600/job/159884572417) passed preflight, both controls and exact inventory; first named assertion passed but 17 file-read-related events remained unclassified, so independent observation failed and the remaining six cases did not run. All 17 other applicable CI jobs passed. Copilot found no remaining inline issues but did not approve containment/security or runtime evidence. The maintainer authorized the redacted evidence route at 13:50 UTC+08: review the [proposed diagnostic design](../../reference/SEARCH-001-M2-C-OFFLINE.md#proposed-redacted-provenance-diagnostic-design-review-before-implementation-2026-12-25) independently before implementing/retesting. Pinned dependency sources identify Rust cgroup CPU-quota reads as a hypothesis only. Diagnostic side table will use fixed candidate labels, exact own-cgroup-derived path/FD matching and no raw paths, hashes or payload; it must not change the classifier or acceptance. A source match does not establish actual host attribution; any classifier correction needs separate reviewed evidence. This commit is design-only; no new diagnostic execution. Retain existing authorization gates and NO-GO, no real Provider, M3, receiving assignment or Auto change.


## Design review prerequisite correction on 2026-12-25

[Copilot design review](https://github.com/wjhuang88/talos/pull/1510#discussion_r5052995238) identified a blocking contradiction between the existing observer and the proposed unknown-flag rule. Correct the existing open/openat/openat2 flag parser only; exact reviewed symbolic read/resolve fields, known 24-byte open_how, explicit mutating attempt classification and denied/unrecognized rejection in both fixture and control. No provenance diagnostic implemented or run yet; 24 local tests pass. [CI #6227](https://github.com/wjhuang88/talos/actions/runs/51735150229/job/159934235432) automatic plan-only replay of the unchanged driver reproduced 17 unclassified events, not new diagnostics. Require fresh independent design and prerequisite review before proceeding; actual all-seven qualifying observation, normal CI and merge gates remain mandatory. NO-GO unchanged.


## Design review second prerequisite correction on 2026-12-25

[Copilot rereview](https://github.com/wjhuang88/talos/pull/1510#discussion_r5053080103) confirmed unknown-flag correction resolved and demonstrated denied dirfd-rooted resolution can be misattributed. Reject RESOLVE_IN_ROOT and RESOLVE_BENEATH in fixed absolute-path receipts, including denied or returned-allowlisted descriptor cases; 25 local tests pass. No path allowlist expansion or provenance diagnostic implementation. CI #6229 stopped at global issue owner reconciliation for new unrelated #1512, already owned by separate #1513 registration; observer skipped, no gate waived or cross-claim edit. Main release closeout f000996a is documentation only; recheck base and applicable CI. Require independent design review before testing the new diagnostic; NO-GO unchanged.


## Design review thread-placement prerequisite and main reconciliation on 2026-12-25

[Copilot rereview](https://github.com/wjhuang88/talos/pull/1510#discussion_r5053178470) confirmed prior resolution and found denied clone3 cgroup-placement misclassification. Exact reviewed ordinary pthread flags/known structures only; unknown, cgroup, namespace, PID selection, tracing changes, nonzero exit signal and unreviewed fields/sizes rejected in both fixture/control; 27 local tests pass. No new provenance diagnostic or allowlist change. #6232 skipped observation after global reconciliation failure. #1513 registration now merged, current main efc4b3c9 integrated as second parent preserving release and other owner docs; require fresh gate proof. Independent design review still required before new diagnostic; live delegation NO-GO unchanged.


## Design review pathname/descriptor prerequisite on 2026-12-25

[Copilot rereview](https://github.com/wjhuang88/talos/pull/1510#discussion_r5053428923) confirmed the ordinary-thread correction resolved and reproduced a denied relative filename `pipe:[123]` misclassified as a test-pipe descriptor. Reject all nonempty relative read pathnames before applying path categories, with a fixed relative-path rejection label; genuine annotated descriptors (including an empty-path descriptor operation) retain the existing categorization. Do not infer effective relative destinations. The exact positive-control create/unlink exemptions are unchanged. Twenty-eight local receipt regressions pass, including denied and successful pipe-shaped relative pathnames with open/openat/openat2/statx, ordinary relative paths, and genuine annotated pipe operations in both fixture and control receipts. No diagnostic side table, allowlist expansion, workflow, fixture or production changes. [CI #6236](https://github.com/wjhuang88/talos/actions/runs/51745630975/job/159967897326) on `dee4964c` passed remote issue/owner reconciliation and project governance, actual preflight, both controls, seven-case inventory and the first named assertion; six traced tasks, 17 unclassified events (openat 4, statx 4, read 6, lseek 3) still made the observation inconclusive. The remaining six named cases were not observed. No actual provenance established. Fresh independent prerequisite/design review is required before implementing the proposed redacted diagnostic; all qualification and merge gates remain intact, live delegation NO-GO unchanged.


## Design review memory-advice prerequisite on 2026-12-25

[Copilot rereview](https://github.com/wjhuang88/talos/pull/1510#discussion_r5053540793) confirmed the relative pathname correction and reproduced a denied MADV_REMOVE after a private library mapping being misclassified as local. [Linux madvise(2)](https://man7.org/linux/man-pages/man2/madvise.2.html) and [kernel implementation](https://github.com/torvalds/linux/blob/v6.8/mm/madvise.c) describe MADV_REMOVE as a backing-store hole-punch operation. Treat every exact MADV_REMOVE as a filesystem mutation irrespective of result; accept only reviewed ordinary non-mutating advice, leave unknown/malformed/other advice unclassified, including denied attempts. No mapping provenance inference or new allowlist destinations. Both fixture and control receipts reject these effects; 29/29 local regression tests pass, including successful/denied remove, unreviewed/numeric/combined advice and normal advice. [CI #6238](https://github.com/wjhuang88/talos/actions/runs/51748569936/job/159977480984) on 1a4e2723 passed governance/owner reconciliation, privilege/network preflight, both controls, exact inventory and first named assertion with six traced tasks; the same 17 unclassified file-read events (openat 4, statx 4, read 6, lseek 3) still stopped the run before the remaining six cases. No new attribution, diagnostic code, workflow, fixtures or production changes. Fresh prerequisite and explicit design-specific independent review still required; live delegation NO-GO.
