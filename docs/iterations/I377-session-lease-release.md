# I377 Session lease release after SDK interruption

Status: Review

[ARCH-035-A](../backlog/active/ARCH-035-A-sdk-interrupt-lease-retention.md) owns #1305. Deliver immediate exclusive Session reacquisition after successful shutdown in talos-runtime. Update SDK shutdown rustdoc and README.md with lifecycle and error behavior. Keep #897 and I334 under #995 for parent parity and independent review.

## Selection and boundaries

Selection on `ae4ef683c32f91c874183fe913de171f70c40c7d` retains I164 Paused, I249 Planned and deferred, I277 and I318 in Review for visual and physical acceptance, and I324 Active with its production decision blocked. I306, I308 and I329 have completed their published work.

- Keep [I302](I302-windows-owned-handle-evidence.md) in Review under #718. TEST-003 owns Windows self-process PSS handle evidence and cleanup. I377 verifies exclusion through the Session API and leaves native handle diagnostics to I302.
- Keep [I363](I363-legacy-git-command-approval.md) In Progress under #1269. It owns native Git eligibility, one-use approvals and command supervision. I377 uses child processes as lease test fixtures and excludes Git dispatch, permission policy, process hardening and sandbox changes.
- Retain I334 Active / Review under #995 for CLI and SDK parity. Coordinate shared test files before submission. I377 owns final Session lease release, excluding host composition and lock format migration.
- Retain I340 provider authorization, I359/I360/I362 Computer, I364 hosted MCP and I376 language revocation with their active owners. Open browser, search, plugin and provider PRs have separate deliverables. The prior docs/i334-register-1305 branch registered the defect. Recheck overlaps at CAS.

## Evidence and decision gate

[Native record](https://github.com/wjhuang88/talos/issues/1305#issuecomment-7723412867) on macOS 26.5.2 arm64 with Rust 1.99.0. Isolated and paired runs each passed 50/50. Two full runs stopped on non-UTF8 mkdir EPERM and interrupt-mode WouldBlock respectively. Early spawn pressure passed 50/50 without measured overlap. Starting three threads of 20 hardened true commands each before shutdown gave direct 14/14 and custom 13/14. In the failing custom case two spawn calls spanned Drop entry and first WouldBlock, final actor Arc count was one and inode stayed stable. The independent fork control blocked 20/20 with the inherited descriptor retained and succeeded 20/20 with it closed. That pressure run did not observe the descriptor in a child. Historical causation remains open.

## Release contract and options

Acquisition linearizes at successful exclusive OS lock on the permanent anchor. The actor and all legitimate worker, agent and forwarder shares must fence competing processes through terminal persistence and cleanup. Completed alone cannot transfer ownership. Require quiescence and unique ownership before releasing. A count snapshot alone cannot establish uniqueness. Release linearizes at successful OS unlock or equivalent proven final close. A competing legitimate acquirer may win after that point.

Evaluate consuming unique ownership and checked File::unlock before successful shutdown. An unlock on a shared open description affects every duplicate, so an early call or inherited child destructor can violate custody. Require owner-process provenance and tests. Drop alone cannot propagate errors. Surface failed release or remaining owners through existing shutdown failure reporting and preserve exclusion while work survives. Bound abnormal teardown, retain OS last-close recovery on crash and test inherited handles separately. Compare close-only behavior under fork, spawn serialization coverage for third-party spawners and the cross-platform compatibility cost of changing lock primitives. Record the decision before implementation.

## Acceptance

- Establish deterministic Red then Green with a bounded child handshake retaining the same open description through first reacquisition. Include child-close control, a held legitimate share, independent process exclusion, final transfer, unlock failure, cancellation and crash recovery. Preserve permanent anchor identity. No sleeps, retries or weakened assertions.
- Run cargo test --locked -p talos-runtime --features local-storage --lib --test vector_source and locked Session tests. Exercise standalone and interrupt-mode shutdown with direct and explicit custom binding. Repeat native macOS focused pressure with measured overlap and preserve first failures.
- Run repository preflight and locked workspace tests. Require native Linux, macOS and Windows CI, Copilot disposition, independent I334 technical and security review, maintainer authorization and exact-head CAS. Record merged implementation SHA before owner-first closure of #1305.

## Release decision

Claim #1335 took effect at `86897df43bcc06c97c2ba76fe6b9b46b6e3910f1` after [independent review](https://github.com/wjhuang88/talos/pull/1335#issuecomment-7726564951), [authorization](https://github.com/wjhuang88/talos/pull/1335#issuecomment-7724699923) and [CAS](https://github.com/wjhuang88/talos/pull/1335#issuecomment-7726716656). I378 owns turn tool counts and I379 owns Windows child environments. Keep those changes separate.

In the [bounded fork experiment](https://github.com/wjhuang88/talos/issues/1305#issuecomment-7725537983) on `e3b612b094c8d0699b1175fced6f77965fef9a68`, both bindings and both interrupt paths failed while the child was between fork and exec on macOS and Linux. All eight controls with a live child past exec passed. The child's matching anchor was observed after each failure. No explicit descriptor duplication was needed. The experiment deliberately held this window open. The two historical [CI failures](https://github.com/wjhuang88/talos/actions/runs/49103462198/attempts/1) [remain unattributed](https://github.com/wjhuang88/talos/actions/runs/49280020945/job/151622023640). An injected worker share also prevented reacquisition. A separate macOS probe admitted a competitor during registered cleanup in all four cases.

Retain the SDK actor's lease through ordered cleanup in its task result. After join, consume unique ownership in the acquiring process and check the OS unlock before publishing success. This preserves ADR-056 permanent anchors and ADR-063's single deadline and cached report. A surviving share prevents verified transfer. Abort requests alone do not prove exit. Fail closed with a redacted incomplete result for a surviving owner or failed unlock. Keep the underlying OS last-close fallback on death. A child may retain the lock until its inherited descriptor closes. A competitor can win after a successful unlock.

The SDK uses `Arc::try_unwrap` on the joined actor result. A surviving owner keeps custody until its own final Drop. An inherited copy in a different process cannot certify the transcript, perform recovery or unlock the file. The acquiring process disarms the destructor before checked unlock, including on an IO error or unwind. `ShutdownActorOutcome::LeaseReleaseFailed` makes the cached report incomplete. The consuming wrapper returns `ShutdownIncomplete`. Actor join errors and deadline containment retain their own outcomes. An incomplete result does not tell the caller whether the OS still holds the lock.

[Rust Unix locking](https://github.com/rust-lang/rust/blob/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/library/std/src/sys/fs/unix.rs#L1384) uses `flock` and opens with `O_CLOEXEC`. [Rust process creation](https://github.com/rust-lang/rust/blob/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/library/std/src/sys/process/unix/unix.rs#L470) takes the fork path for the hardening hook. [Published XNU 12377.121.6](https://github.com/apple-oss-distributions/xnu/blob/xnu-12377.121.6/bsd/kern/kern_descrip.c#L1006) shares the file reference across fork. The test host ran XNU 12377.121.10, so the experiment supplies the evidence for that build.

Close alone fails the fork control. Close-on-exec cannot close a pre-exec reference. Serializing Talos spawns misses embedding hosts. Replacing anchors or changing lock families risks split ownership with existing writers. [Rust 1.99](https://github.com/rust-lang/rust/blob/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/library/std/src/sys/fs/windows.rs#L458-L514) uses LockFileEx and UnlockFile on Windows, where [automatic unlock can lag](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-unlockfile). Keep the same standard-library primitives.

## Verification

The SDK is the delivery surface. Validate through RuntimeBuilder, both original I334 interrupt tests, Session exclusion tests and the external SDK consumer. CLI host composition stays with I334. Preserve #897 and #995.

On macOS arm64 the first tests against the claim merge failed with exit 101. The live child descriptor blocked the first acquisition after the final logical owner dropped. The child-close control passed. A separate probe acquired during ordered cleanup and failed the SDK test. Both regressions passed after the change. The full locked Session run passed 481 tests. Runtime local-storage passed 113 library tests and one vector source test on macOS and Linux arm64. The initial Linux I300 checkout fixture required a consistent Git installation. Selecting /usr/lib/git-core first resolved the path mismatch. The Linux lease suite passed 14 tests as a non-root user after isolating the injected unlock failure's last-close assertion from concurrent forks.

The final code also passed all 14 macOS lease tests and the MSVC cross-check for Session and Runtime tests with `cargo xwin check --locked --tests -p talos-session -p talos-runtime --features talos-runtime/local-storage --target x86_64-pc-windows-msvc`. The cross-check used LLVM 21.1.8. Native Windows execution remains a separate gate.

On macOS 26.5.2 build 25F84 arm64, the final diagnostic repeated the real fork experiment with the same child handshake and a single acquisition. In each of the four pre-exec cases the first attempt succeeded while `lsof` still showed the child and the new parent owner on the same device and inode. The four post-exec controls also succeeded and only the parent retained the anchor. No historical runner recorded equivalent descriptor evidence.

The final macOS pressure diagnostic used three threads of 20 hardened true commands immediately before each shutdown. Each row ran 50 fresh processes with a 75-second per-run limit and 600 seconds overall. Each process exercised both bindings. The table counts binding observations. Overlap means at least one spawn call intersected the checked unlock. Span means that call also covered the entire interval from unlock entry through first acquisition.

| SDK path | Binding | First success | Overlap | Span |
|---|---|---:|---:|---:|
| Standalone | Direct | 50/50 | 33 | 19 |
| Standalone | Custom | 50/50 | 32 | 19 |
| Shutdown interrupt | Direct | 50/50 | 30 | 20 |
| Shutdown interrupt | Custom | 50/50 | 32 | 28 |

Final local archive `i377-final-native.tgz` SHA256 `ed4de32da6724b008d1705e5a328da335cfa254ece080aa0ab9a43c1b879df5e` contains the overlay patches, per-case logs, diagnostic binary hashes, both pre-fix regression failures and the 200-observation matrix. There were 127 overlaps including 86 full spans. The span ends at the timestamp just after acquisition. Timings alone cannot establish descriptor inheritance.

Earlier pressure archive before the process check was extended to recovery SHA256 `7552d679fb89fe3df7ecee87234875155a84bf73653c86dc76d47f2057c2b8ed`. Pre-fix fork and timing archive SHA256 `25278855fe0c94e07a346f2b3c6f8368523cd49a84337901f6600dbbbf0c70bc`. These timing samples do not identify a historical CI holder. Exact candidate native CI including Windows, Copilot disposition, independent technical/security review, maintainer decision and final CAS remain open.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | ARCH-035-A / I377 final Session runtime lease release and immediate reacquisition across both SDK interrupt paths |
| Claimed At | 2026-12-15 |
| Source Issue | #1305 |
| Governance Claim PR | #1335 |
| Authorization Mode | Independent review |
| Authorization Evidence | #1335 merged 86897df43bcc06c97c2ba76fe6b9b46b6e3910f1 after review 7726564951, CI 49468066905, maintainer decision 7724699923 and CAS 7726716656 |
| Implementation PR | Not started |
| Last Updated | 2026-12-15 |
| Handoff / Release Condition | Reviewed implementation on main with native three-platform evidence, owner closure and I334 handoff |
