# I420 Confirm one local Browser action in Talos

> Document status: Review
> Published plan date: 2026-12-26
> Planned objective: Connect an explicitly selected native Browser to the existing v2 permission path.
> MVP deliverable: A real terminal session with one approved frame-local click, independent readback and supervised shutdown.

[WEB-007-G](../backlog/active/WEB-007-G-browser-session.md) ·
[#452](https://github.com/wjhuang88/talos/issues/452) ·
[ADR-160](../decisions/160-browser-session.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I420 verify the explicit Browser terminal session and host integration with the isolated producer fixture |
| Claimed At | 2026-12-26 |
| Source Issue | #452 |
| Governance Claim PR | #1523 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer delegated the Talos side of the Browser handoff and verified merges. Require independent technical, security and API review and record the merge decision separately under the shared account. |
| Implementation PR | Not started |
| Last Updated | 2026-12-26 |
| Handoff / Release Condition | Require a verified local package, real browser effects with exact grants, independent readback, refusal and cleanup evidence. |

[Claim #1523](https://github.com/wjhuang88/talos/pull/1523) activated this work on main at `6e26c9214370f602351a81ccf82480dbf876e22e`.

## Selection and change control

At `af1c393f6` the 411 numbered iterations retain I164 and I404
paused, I249 planned and deferred, I277, I302 and I318 in Review for
their existing evidence, and I324 decision-blocked on Git. No separate
Blocked header. Preserve the other actors on I340, I363 and I417 and
the separate work in #1089, #1445, #1473 and #1510. The preceding
record reconciles I419 with its implementation in #1522. No open PR
or effective assignment covered this Browser consumer at selection.

The maintainer requested the real Browser path across both projects.
The [existing handoff](../backlog/active/WEB-007-optional-managed-browser-tool-core.md#interactive-executor-handoff)
retains host integration here. Use the completed [I295](I295-web007f-frame-aware-browser-contract.md)
contract and [external example](../backlog/active/WEB-007-F1-browser-host-lock.md).
This new deliverable leaves v1 and the wider parent open. It does not
extend the read-only connector or the command, Computer or Search work.

## Working agreement

Use Standard mode with no deferred tracker. The maintainer delegated
the host work, coordination and verified merges. Use a separate
worktree and an implementation branch from the reviewed claim merge.
Keep the numbered stages below in order. Record commands, failures,
results and the next step here before moving on. Each stage depends
on the preceding one. On failure stop dependent work, preserve the
case and correct it locally or record the missing prerequisite here.
Use normal local build limits, existing CI and the explicit protocol
deadlines. No paid resources, release, production credentials, personal
browser state, external web action or destructive migration. Use
GitHub for the existing Issue and reviewed PRs. Keep other checkouts
untouched and coordinate the package through the producer session.

## Execution and gates

1. After the claim reaches main, test closed package identity and
   framing in `talos-plugin`. Preserve the recorded protocol and
   Computer checks. Test original ingress, fresh host references,
   trusted topology, operation scope and cancellation in `talos-tools`.
   Exercise malformed, stale, cross-frame and oversized cases before
   and after dispatch. Include property tests and bounded fault cases.
2. Add the terminal entry to `talos-cli`. Reuse the browser-specific
   prepared invocation and one-shot grant. No default registration or
   changes to ordinary prompts. Test via a PTY with private directories.
   Run the [external consumer](../reference/I295-BROWSER-HOST-MIGRATION.md#runnable-local-example)
   and current Runtime tests. Preserve the embedded API and its default
   denial. Check the isolated adapter feature and the CLI build.
3. Obtain the [plugin team's](https://github.com/wjhuang88/talos-plugins/issues/9)
   pinned, independently built B5 package and evidence before installed
   acceptance. Never execute an arbitrary download. Use an operator-
   supplied root-owned browser, sandbox enabled, private local test
   pages and a disposable user environment. Run the actual
   `talos browser session` command and apply the
   [Story checks](../backlog/active/WEB-007-G-browser-session.md#acceptance).
   Compare frame reads with the producer's independent observations.
   Use three test builds with separate digests. In each PTY run list
   tabs, discover frames, take a snapshot of the third frame and approve
   its click. Replacement and changed origin must report no execution.
   A lost reply after a click must report an unknown outcome. Check
   the producer’s independent action counts for these cases. Never add hidden fault switches to
   the regular package. Confirm process and filesystem cleanup. Record
   revisions, tool and package digests, browser version, platform,
   commands, refusal and recovery evidence.
4. Update [README](../../README.md), [中文说明](../../README.zh-CN.md),
   [host guide](../reference/I295-BROWSER-HOST-MIGRATION.md), owners,
   decision index, backlog, iteration list, Board, issue matrix and
   #452. Use pinned Rust, locked tests and Clippy, both governance
   validators and `./scripts/release_preflight.sh`. Check the changed
   process sources independently before updating any protected inventory.
   Require independent technical, security and API reviews, applicable
   CI, separate delegated decision and final ownership, feedback and
   merge-tree verification.

## Recovery

Stop the session on loss of identity or control. Do not infer an effect
from a missing reply. Verify cleanup before another explicit selection.
Withdraw the optional path on regression. Keep incomplete integrated
evidence here and on #452, with backend gaps on plugin #9. Resume at the
first unmet gate after rechecking main, the claim and producer revision.
No ordinary browser session, external site, signing or release.

## Execution log

### 2026-12-26 • Stage 1 recovery

Confirmed the claim on main at `6e26c9214`, the original worktree and
plugin #188 at `a6564cfe1`. The first local commit `8916c8ff3` adds
the Browser package and live framing checks. The locked archive tests
(76) and Clippy passed. Two builds of each of the four B5 images
matched the producer digests. The interrupted session left failing
fixture tests in place. The missing host adapter is the next step.
Keep #452 open and repeat the protocol and integration checks on the
combined candidate. No installed acceptance yet.

### 2026-12-26 • Stage 1 adapter checks

With Rust 1.99.0, `cargo test --locked -p talos-plugin --features archive`
passed 76 tests. The first projection tests showed that schemars 1.2.2
removed the null branch from required parent fields. A schema regression
now checks both explicit null and an absent key. After correction,
`cargo test --locked -p talos-tools --no-default-features --features browser-helper --lib browser_executor::`
passed 85 tests and Clippy with `--tests -- -D warnings` passed.
With `browser-helper,computer-helper`, all 24 Computer host tests
passed. The standalone Computer feature still builds. These runs
include private identity replacement, denial, duplicate keys, live
framing, cancellation, process limits, loss of approval and shutdown
with synthetic children. The protected source review remains separate.
Next check the terminal and existing consumers, then run B6.

### 2026-12-26 • Stage 2 local integration

All four commands in the I295 runnable example passed with the pinned
toolchain and locked dependencies. The standalone example checked stale
rejection. Both Runtime tests passed, including in-flight shutdown. The
independent offline consumer reported explicit authorization and default
denial. The first terminal refusal test with `RUST_BACKTRACE=1` exposed an
internal backtrace. The CLI now keeps Browser errors bounded. Both
Browser entry tests, both Computer entry tests, CLI Clippy and the locked
CLI build passed. A private PTY declined setup and rejected a withdrawn
file without creating any state in the temporary home.

### 2026-12-26 • Process ownership and compatibility

Read-only independent review requested earlier child ownership, abort
before leader reaping, supervised staging and removal, both-pipe
disconnect detection, a final cancellation check and one live approval.
A follow-up caught a possible panic when acquiring a blocking worker in
a destructor. The peer now reserves a cleanup worker before staging and
reports missing confirmation. See the [regressions](../../crates/talos-tools/src/browser_executor/local/peer/tests.rs).
Independent static re-review approved the inventory update for these
four Git blobs before refreshing the fingerprints in `0768f6a02`.

| Source in `crates/talos-tools/src` | Reviewed blob |
|---|---|
| `process_boundary.rs` | `de5bf086fb618e0000e342fb61db5526fa8ba6c2` |
| `computer_host/local/peer.rs` | `002f782e798b9cf3b1cad847b0efa48f62b6e315` |
| `browser_executor/local/peer.rs` | `a1da49d859ec7daecd2c6e72fa235388d1ae5b01` |
| `browser_executor/local.rs` | `f9b8170ec4a22df72173cea953afde2aa872cb37` |

All three protected inventory tests passed, including CRLF. Repeated
locked checks passed for 76 archive tests, 88 Browser tests, 24 Computer
tests, both CLI entry suites and all four I295 example commands. Clippy
with warnings denied passed for the archive and isolated adapter including
tests and for the CLI binary and affected integration tests. Expanding
Clippy to all CLI test targets separately hit an existing `unwrap_err()`
at [github.rs:790](../../crates/talos-cli/src/bundle/transport/tests/github.rs#L790)
from `653b6351b`. Keep that unrelated test lint separate. No lint suppression.
The cleanup test simulates a disconnected receiver. It does not exhaust
system threads. A failed handoff may leave resources for manual verification.

## Installed evidence

The Stage 3 candidate is `4c64e865319ad130322d2b19d2503f45991f95db`.
The clean [#188 producer](https://github.com/wjhuang88/talos-plugins/pull/188)
at `a6564cfe1b9aa87a63021e5eb7950aa9cee9db9a` built each image twice.
[Plugin #189](https://github.com/wjhuang88/talos-plugins/pull/189) also
reported matching package bytes. The local run used Rust 1.99.0, Linux
7.3.10-arch1-1 x86_64 GNU, Google Chrome 159.0.8154.112 and bubblewrap
0.13.1 under a non-root test account. Talos and the Test Kit reported
0.12.0-preview.5. These were local debug builds with debug info disabled.

| Input | SHA-256 |
|---|---|
| Installed CLI | `7e99b8c5f2936df2a051b04420028895e18eb99ae7b23d8ee2c6bf21e4a350fd` |
| Installed Test Kit | `ed86fcc0a07e69a46afa768f916b09028bf1d088124cc8bd16463796a49a73a9` |
| Regular TBND | `3acdfc651254bed054868e5444893be3ca4b8c434533ccd2e1ea27d38dc637a7` |
| Replacement TBND | `1134d3722cb051a222eea987f418d253aefb1e610c0f6e81a2bfea3e3334ef45` |
| Changed-origin TBND | `a2e9316f97806619d70453d43574fd9924cc02793f4a8be58f93f7af9dac8937` |
| Lost-reply TBND | `e8bbf003fe0a5efab7a77c3121cd8013bfb1584a4c1ba993977907ef14d189d8` |

For a repeat, set `PRODUCER` to the clean pinned plugin checkout with the
producer build prerequisites and locked dependencies cached, `B5` to a
new absolute output path and `BIN` to a private installation directory.
Use an absolute `CARGO_TARGET_DIR`. Run from the Talos root.

```sh
python3 -B "$PRODUCER/scripts/build_browser.py" "$B5" --with-qualification
cargo build --locked -p talos-cli -p talos-plugin-testkit
install -m 700 "$CARGO_TARGET_DIR/debug/talos" "$CARGO_TARGET_DIR/debug/talos-plugin-testkit" "$BIN/"
for package in "$B5"/*.tbnd "$B5"/qualification/*/*.tbnd
do
    "$BIN/talos" bundle inspect-native --target x86_64-unknown-linux-musl "$package"
    "$BIN/talos-plugin-testkit" inspect-native --target x86_64-unknown-linux-musl "$package"
done
python3 -B scripts/accept_browser_host.py "$BIN/talos" "$B5" /opt/google/chrome/chrome --check-timeouts
```

Both static reports matched for each package, including the license
and third-party notices. Publisher identity remains unverified. The
[PTY driver](../../scripts/accept_browser_host.py) invoked
`talos browser session --bundle ABS.tbnd --sha256 HEX --chromium /opt/google/chrome/chrome`
in fresh temporary homes. The regular image had SHA-256
`85014aa7bf5c7eae84216b988db9db9c46d1f7a631b86dd7ee7fa263e5d07a23`.

- Decline, mismatch, removal, symlink and unsupported browser selection
  prevented setup. Restoring the file required new consent. Setup alone
  started no Chromium. Shutdown with no requests succeeded.
- Raw invalid and duplicate requests, denial, wrong frame, stale snapshot,
  replay and request 33 produced no increase in helper `rchar`. Three
  independent reads after refusal showed 0/0/0. Clicks on the third,
  second and first frames yielded 0/0/1, 0/1/1 and 1/1/1. The session
  admitted exactly 32 approved requests.
- The three fault builds each ran tab list, frame tree, third-frame
  snapshot and click. Replacement and changed origin returned
  `ContextUnavailable/notExecuted`. Lost reply returned
  `IndeterminateExecution/unknown`. The [producer checks](https://github.com/wjhuang88/talos-plugins/blob/a6564cfe1b9aa87a63021e5eb7950aa9cee9db9a/browser/src/qualification.rs)
  observe DOM counts of 0/0/0, 0/0/0 and 0/0/1 respectively, zero guard
  effects and 4, 4 and 3 local document responses.
- Disconnect before approval refused the click. Ctrl+C after dispatch
  to a stopped test helper yielded an unknown result without retry.
  Both 120-second timeouts were exercised. The helper and private
  staging directory disappeared and the temporary home remained empty.

The regular fixture has no test fault switches. The follow-up
`19e0a30ee` tested abrupt host loss with the same installed CLI. After
frame discovery, killing only the test CLI left no sampled helper or
browser descendant. An empty staging directory remained. The harness
checked ownership, device and inode and removed only that empty directory.
In contrast, a missing or negative cleanup receipt is an explicit
`SessionError::Cleanup` on the controlled path.

### Independent installed checks

The producer reported nine passing scenarios on independently installed
GNU and musl hosts from `4c64e8653`, with the same four static inspection
reports. On the receiving side the GNU installation above also passed
the producer's nine cases using the separately authored driver from
`talos-plugins@6649ef3e8ec117efc0bd5c5a6ca8e00751f5a9dc`.
With `WITNESS` set to that checkout, repeat with

```sh
python3 -B "$WITNESS/browser/qualification/installed.py" "$B5" \
  --talos "$BIN/talos" --chromium /opt/google/chrome/chrome \
  --talos-sha256 7e99b8c5f2936df2a051b04420028895e18eb99ae7b23d8ee2c6bf21e4a350fd
```

Use the verified digest of the actual installed CLI for any independent
rebuild. The driver compared the running helper with its manifest entry,
checked the prompt and result fields, and observed both private pipe
directions without reading application payloads. Declines and known
invalid targets produced no pipe events. The lost-reply image wrote its
terminal response and the CLI read it. The interrupted case had a request
and no response after the browser was paused. The Chrome disconnect case
returned a confirmed refusal. The driver observed separate PID, mount
and network namespaces, a private profile, no TCP listener or inherited
host pipe in Chromium, profile unmount, exit of sampled processes and
staging cleanup. No personal profile, external site or published build.

### 2026-12-26 • Stage 4 local checks

The repository validators and installed governance skill validator
passed. Two pre-existing Search claim warnings remain outside this slice.
`./scripts/release_preflight.sh` passed on Linux, including locked workspace
check, Clippy with warnings denied and tests. The 178 unfiltered summaries
totalled 6,387 passes and one existing I324 child fixture marked ignored.
Its [parent test](../../crates/talos-tools/src/git_write/gix_preflight_candidate_tests.rs#L1402)
ran it explicitly and passed. Runtime SDK and SQLite external checks passed.
The build ran with two jobs, one test thread, C locale, 350% CPU quota,
8 GiB memory high, 11 GiB maximum and no swap. The run took 20m47s and
recorded 14,329 high events without OOM. These timings are diagnostic only.
`cargo xwin check --locked --target x86_64-pc-windows-msvc -p talos-tools -p talos-cli -p talos-plugin --tests`
passed for compilation. Native Browser use remains Linux x86_64 only.

At main `b02d3bb3e` the #1524 documentation claim preserved both owner
blobs. Keep the notebook claim and other actors separate. Next obtain
independent technical, security and API reviews and CI for the exact
candidate before a separate merge decision. Keep #452 open.
