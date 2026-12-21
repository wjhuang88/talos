# I404 Release signed store locks at the end of local ownership

Status: Review

[PLUGIN-002-AD](../backlog/active/PLUGIN-002-AD-signed-store-locks.md) / [#1189](https://github.com/wjhuang88/talos/issues/1189). Under [ADR-152](../decisions/152-signed-store-locks.md), an installer or uninstaller on Unix should be able to acquire a completed operation's lock while a passive child still holds a duplicate. The claim and activation took effect in [#1444](https://github.com/wjhuang88/talos/pull/1444) at [287fde69](https://github.com/wjhuang88/talos/commit/287fde6970686a4eeb80f052f7631abde9c69bc9).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-AD release signed store locks after the final local owner finishes |
| Claimed At | 2026-12-21 |
| Source Issue | #1189 |
| Governance Claim PR | #1444 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer authorized reviewed merges after verification. Require independent security, API and technical review for [#1444](https://github.com/wjhuang88/talos/pull/1444) and its implementation. Record the maintainer decision separately. |
| Implementation PR | #1445 |
| Last Updated | 2026-12-21 |
| Handoff / Release Condition | Prove immediate lock reuse with a passive duplicate, continued exclusion with a real owner and safe failure recovery. Keep user storage, releases and policy unchanged. |

## Inventory and scope

At [321c7f78](https://github.com/wjhuang88/talos/commit/321c7f78d88a162d47eea3e2b06039ec830afc2b) the 395 numbered iterations retain I164 paused and I249 planned and deferred. Keep I277, I302 and I318 in Review for visual, Windows and keyboard evidence. I324 remains active with its Git decision blocked. Retain I334 for SDK parity (#1381), I340 for provider authorization (#1089), I359, I360 and I362 for Computer and I363 for Git. No separate Blocked header. I403 closes here using [#1443](https://github.com/wjhuang88/talos/pull/1443) as pre-existing evidence. I402 is complete. We checked the [roadmap](../roadmap/IMPLEMENTATION-ROADMAP.md), the [handoff](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7903842027), current owners, branches and open PRs. The existing installer, lease, policy, review and removal contracts are in place. No overlapping claim covers the lifetime of these locks. Keep [LANG-004](../backlog/active/LANG-004-language-provider-composition-migration-closure.md) responsible for capture normalization.

Use Standard mode and the normal local and hosted CI limits. No deferred validation tracker. Start the implementation on a fresh branch from this claim merge or later only after checking both owners. Use disposable local stores and synthetic fixtures. For end-to-end CLI checks allow only the two read-only [I403 inputs](I403-released-language-check.md#candidate-checks-on-2026-12-21) after the documented review, while both remain eligible. Do not touch the operator's actual stores, signing material or journal. The only external writes are reviewed PR work and progress records for #1189.

## Evidence before activation

The [macOS baseline](https://github.com/wjhuang88/talos/actions/runs/50733011445/job/156552406669) failed at [the stale confirmation assertion](https://github.com/wjhuang88/talos/blob/a9d09cd4d975e80adcf2142ff4cf6fe16f97d8bc/crates/talos-plugin/src/signed/tests/uninstall_tests.rs#L189). That assertion did not report the actual result. The [same-commit retry](https://github.com/wjhuang88/talos/actions/runs/50733011445/job/156565438566) passed that same test and the full preflight. Three isolated Linux runs and three four-thread runs of all 14 uninstall tests passed. Do not attribute the historical failure to a particular process or error.

A separate Linux x86_64 test with Rust 1.99.0 and a retained child descriptor kept an independent writer out after the parent closed its file in 20/20 shared and 20/20 exclusive cases. Unlocking explicitly in the owning process admitted the next writer in all 40 controls. A temporary test of the original signed store at `a9d09cd4` passed a duplicate as a child stream and checked file identity. Both shared and exclusive installation guards still produced Busy on a stale uninstall immediately after parent drop. Both receipt modes blocked current removal. After the child exited, stale approval returned Consent and current approval succeeded. These controlled observations establish a reproducible availability problem. They do not show a permission bypass.

## Verification and recovery

1. Use the [story matrix](../backlog/active/PLUGIN-002-AD-signed-store-locks.md#acceptance). First reproduce the retained descriptor failure, then check immediate reuse without sleeps, retries or relaxed assertions. Use bounded synchronization and clean up the child on all paths. Separate a passive duplicate, independent readers, a live writer, retained provider contexts, a foreign process dropping a guard, cancellation and unlock failure. Keep permanent file identity and stale consent checks. When the cancellation test gets a result other than Consent for a stale approval, report the result category without logging sensitive values.
2. Verify a real CLI uninstall and independent SDK or host lifetime behavior in a disposable store. Check optional publisher review against private test fixtures. Run locked focused tests, strict Clippy, the [MSVC test check](../sop/LOCAL-DEV.md), both governance validators, `./scripts/release_preflight.sh`, native CI and the five Test Kit builds and downloads. Require independent technical, security and API review and final base, claim, feedback and merge-tree checks.
3. Update [uninstall recovery](../reference/LOCAL-BUNDLES.md#recover-an-interrupted-uninstall), the story, this iteration, indexes, Board and #1189 with exact commits, commands, results and residuals. Preserve failure evidence. If exclusion or recovery changes, stop and revert through review. Never remove anchors to restore availability. Resume with a fresh inspection after competing processes exit.

## Candidate checks on 2026-12-21

The [new macOS baseline](https://github.com/wjhuang88/talos/actions/runs/50745421812/job/156591620101) at `287fde69` returned `Busy` in `noncanonical_or_insufficient_signatures_cannot_consume_the_challenge`. It did not identify a lock holder. The earlier stale approval assertion was a different failure. Neither job identifies its cause.

On Linux x86_64 with Rust 1.99.0 we ran these checks in the implementation worktree.

```sh
cargo test --locked --offline -p talos-plugin --features publisher-review,wasm,code-intelligence --lib -- --test-threads=2
cargo clippy --locked --offline -p talos-plugin --features publisher-review,wasm,code-intelligence --all-targets -- -D warnings
cargo check --locked --offline -p talos-plugin --no-default-features --features signed-bundles
cargo check --locked --offline -p talos-plugin --no-default-features --features publisher-review --example review_language_publisher
cargo xwin check --locked --offline -p talos-plugin --features publisher-review,wasm,code-intelligence --target x86_64-pc-windows-msvc --tests --examples
cargo build --locked --offline -p talos-cli
```

- On the original implementation the two installation cases returned Busy on the stale decision. The two receipt cases returned Busy on authorized removal. All four passed after the change, with the child still holding the same file. The child also dropped a guard carrying the parent's PID. The parent continued to exclude a competitor. Independent readers, a live writer and an unrelated failed acquisition kept their original protections.
- All 265 library tests and the build checks passed. Five four-thread runs of 12 focused tests each included both previously failing assertions, a synthetic review journal, queued calls, process exit and cancellation. An isolated child injected an unlock error and a panic. Each cleanup attempted release once and preserved the committed file. Closing the final duplicate then admitted an independent writer. The MSVC check verifies compilation only.
- For each [public preview](I403-released-language-check.md#candidate-checks-on-2026-12-21) order we rechecked both decisions separately from the candidate, the applications, withdrawals, annotated tags and all ten immutable attachment identities and digests. The candidate CLI and a separate locked Rust consumer with only `talos-runtime/managed-languages` as its Talos dependency ran offline with an empty PATH, a fixture model and a private temporary home. Neither process had access to operator data. The CLI installed both languages inactive and confirmed the two saved choices separately. Ordinary SDK startup selected neither. Explicit choices loaded the real modules on demand.
- The CLI refused removal while the SDK used the language. Disable and clear retired that choice while the peer still served queries. A stale batch failed and a fresh choice worked. After both runtimes shut down, we held the SDK process open on a pipe. The CLI rejected the stale removal without changing the store. A new preview and approval removed only the intended payload, leaving the lock and receipt identities, trust bytes and peer files intact. The SDK then exited successfully. Both Rust and Python passed as the first language.

Resume with the locked workspace preflight, independent review, native CI and the five downloads. Record the implementation merge before closure. Keep #1189 open. On regression use the [recovery procedure](../reference/LOCAL-BUNDLES.md#recover-an-interrupted-uninstall).

### Native validation follow-up on 2026-12-21

At [2d220467](https://github.com/wjhuang88/talos/commit/2d220467527fe40fc44ff1dc9575766282d398ab) the Windows workspace passed. The Windows Desktop job ran 122 tests three times. The [first](https://github.com/wjhuang88/talos/actions/runs/50755446942/job/156623239963) and [second](https://github.com/wjhuang88/talos/actions/runs/50755446942/job/156646689857) runs timed out on transcript persistence and Auto. The [third](https://github.com/wjhuang88/talos/actions/runs/50755446942/job/156661624856) timed out on durable todo dispatch and Auto. All three Auto logs reached process start. These results show overlapping failures and do not identify the cause. The [base run](https://github.com/wjhuang88/talos/actions/runs/50745421812/job/156591620154) passed.

For this job only, use the Rust [test harness option](https://doc.rust-lang.org/book/ch11-02-running-tests.html#running-tests-in-parallel-or-consecutively) `--test-threads=1` to run independent fixtures consecutively. Preserve the complete test list, concurrency within each test, deadlines, Clippy and job limits. Keep the other native jobs unchanged. Check all 122 names against the baseline before accepting the result. Keep #1445 in review if any required check fails.
