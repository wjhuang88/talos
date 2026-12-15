# I377 Session lease release after SDK interruption

Status: Active upon merge of #1335

[ARCH-035-A](../backlog/active/ARCH-035-A-sdk-interrupt-lease-retention.md) owns #1305. Deliver immediate exclusive Session reacquisition after successful shutdown in talos-runtime. Update SDK shutdown rustdoc and README.md with lifecycle and error behavior. Keep #897 and I334 under #995 for parent parity and independent review.

## Selection and boundaries

Selection on `ae4ef683c32f91c874183fe913de171f70c40c7d` retains I164 Paused, I249 Planned and deferred, I277 and I318 in Review for visual and physical acceptance, and I324 Active with its production decision blocked. I306, I308 and I329 have completed their published work.

- Keep [I302](I302-windows-owned-handle-evidence.md) in Review under #718. TEST-003 owns Windows self-process PSS handle evidence and cleanup. I377 verifies exclusion through the Session API and leaves native handle diagnostics to I302.
- Keep [I363](I363-legacy-git-command-approval.md) In Progress under #1269. It owns native Git eligibility, one-use approvals and command supervision. I377 uses child processes as lease test fixtures and excludes Git dispatch, permission policy, process hardening and sandbox changes.
- Retain I334 Active / Review under #995 for CLI and SDK parity. Coordinate shared test files before submission. I377 owns final Session lease release, excluding host composition and lock format migration.
- Retain I340 provider authorization, I359/I360/I362 Computer, I364 hosted MCP and I376 language revocation with their active owners. Open browser, search, plugin and provider PRs have separate deliverables. The prior docs/i334-register-1305 branch registered the defect. Recheck overlaps at CAS.

## Evidence and decision gate

[Native record](https://github.com/wjhuang88/talos/issues/1305#issuecomment-7723412867) on macOS 26.5.2 arm64 with Rust 1.99.0. Isolated and paired runs each passed 50/50. Two full runs stopped on non-UTF8 mkdir EPERM and interrupt-mode WouldBlock respectively. Early spawn pressure passed 50/50 without measured overlap. Starting three threads of 20 hardened true commands each before shutdown gave direct 14/14 and custom 13/14. In the failing custom case two spawn calls spanned Drop entry and first WouldBlock, final actor Arc count was one and inode stayed stable. The independent fork control blocked 20/20 with the inherited descriptor retained and succeeded 20/20 with it closed. Actual SDK child FD identity remains unobserved. Historical causation remains open.

## Release contract and options

Acquisition linearizes at successful exclusive OS lock on the permanent anchor. The actor and all legitimate worker, agent and forwarder shares must fence competing processes through terminal persistence and cleanup. Completed alone cannot transfer ownership. Require quiescence and unique ownership before releasing. A count snapshot alone cannot establish uniqueness. Release linearizes at successful OS unlock or equivalent proven final close. A competing legitimate acquirer may win after that point.

Evaluate consuming unique ownership and checked File::unlock before successful shutdown. An unlock on a shared open description affects every duplicate, so an early call or inherited child destructor can violate custody. Require owner-process provenance and tests. Drop alone cannot propagate errors. Surface failed release or remaining owners through existing shutdown failure reporting and preserve exclusion while work survives. Bound abnormal teardown, retain OS last-close recovery on crash and test inherited handles separately. Compare close-only behavior under fork, spawn serialization coverage for third-party spawners and the cross-platform compatibility cost of changing lock primitives. Record the decision before implementation.

## Acceptance

- Establish deterministic Red then Green with a bounded child handshake retaining the same open description through first reacquisition. Include child-close control, a held legitimate share, independent process exclusion, final transfer, unlock failure, cancellation and crash recovery. Preserve permanent anchor identity. No sleeps, retries or weakened assertions.
- Run cargo test --locked -p talos-runtime --features local-storage --lib --test vector_source and locked Session tests. Exercise standalone and interrupt-mode shutdown with direct and explicit custom binding. Repeat native macOS focused pressure with measured overlap and preserve first failures.
- Run repository preflight and locked workspace tests. Require native Linux, macOS and Windows CI, Copilot disposition, independent I334 technical and security review, maintainer authorization and exact-head CAS. Record merged implementation SHA before owner-first closure of #1305.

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
| Authorization Evidence | #1335 requires independent technical and security review, exact-head CI and maintainer authorization before merge |
| Implementation PR | Not started |
| Last Updated | 2026-12-15 |
| Handoff / Release Condition | Reviewed implementation on main with native three-platform evidence, owner closure and I334 handoff |
