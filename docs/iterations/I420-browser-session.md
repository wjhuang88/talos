# I420 Confirm one local Browser action in Talos

> Document status: Complete
> Published plan date: 2026-12-26
> Planned objective: Connect an explicitly selected native Browser to the existing v2 permission path.
> MVP deliverable: A real terminal session with one approved frame-local click, independent readback and supervised shutdown.

[WEB-007-G](../backlog/active/WEB-007-G-browser-session.md) ·
[#452](https://github.com/wjhuang88/talos/issues/452) ·
[ADR-160](../decisions/160-browser-session.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I420 verify the explicit Browser terminal session and host integration with the isolated producer fixture |
| Claimed At | 2026-12-26 |
| Source Issue | #452 |
| Governance Claim PR | #1523 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The [independent technical, API and safety reviews](https://github.com/wjhuang88/talos/pull/1526#issuecomment-8099711456) and [delegated merge decision](https://github.com/wjhuang88/talos/pull/1526#issuecomment-8101268088) cover `9a6f767ac` on `3d9d7ffc5` under the shared maintainer account. |
| Implementation PR | #1526 |
| Last Updated | 2026-12-27 |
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

### Revised installed candidate

The [first reviews](https://github.com/wjhuang88/talos/pull/1526#issuecomment-8093001859)
requested changes at `e09a9e490`. The first [macOS run](https://github.com/wjhuang88/talos/actions/runs/51935467647/job/160575119757)
also reported `Busy` in the existing signed uninstall test. The log
does not identify a lock holder. [#1445](https://github.com/wjhuang88/talos/pull/1445)
owns the separate signed store work. Keep the initial results above as
historical evidence. The following verification uses the revision in
[#1526](https://github.com/wjhuang88/talos/pull/1526).

- The original host accepted `2.0000000000000001` as v2. With
  `69bd20320`, the [original carrier](../../crates/talos-core/src/tool/browser_arguments.rs)
  records exact unsigned integer evidence using the existing serde_json
  1.0.151 raw value feature. The syntax and replay views stay separate
  from semantic checks. Two raw ingress, nine request and admission,
  and 20 provider tests passed. Valid `2.0` and `2e0` are accepted.
- The first CLI rejected `--mock -p browser`. With `f6eff9954`, a
  single word remains a positional prompt even with following flags.
  Only the explicit session command enters the fixture. The parser
  regression, three Browser and two Computer entry tests passed.
- The original PTY accepted an inherited ignored SIGCHLD and a dropped
  call at an exhausted Tokio budget left the helper live. The revised
  [session](../../crates/talos-tools/src/browser_executor/local.rs)
  refuses automatic reaping via SIG_IGN before staging and drops the
  peer on interruption from the first poll. The [host](../../crates/talos-tools/src/browser_executor/host.rs)
  consumes at delegation. The [peer](../../crates/talos-tools/src/browser_executor/local/peer.rs)
  checks expiry immediately before a single nonblocking write.
  A test that reaps its own synthetic child first confirms that the
  signal callback never runs and cleanup reports failure.

Before updating the inventory, independent read-only review at
`f6eff9954` plus the working tree approved the new Browser blobs
`7464e7682ca4c5abb9c1c994bcb180ee3e028b6f` (peer) and
`6d540a549e52fc53e4139d43bbd0294bf46a4901` (session).
All 16 fingerprints were recomputed, including the unchanged Computer
and shared sources. Only those two entries changed. The inventory tests
passed, as did 94 isolated Browser tests and strict Clippy. All four
I295 commands passed including the external host and the Runtime tests.

The revised CLI source is `0ec1b09d7822952020fe3f46109e904df66c7959`.
Use the [same commands and four inputs](#installed-evidence) and a
fresh installation directory. The same Linux x86_64 host, Rust 1.99.0,
Chrome 159.0.8154.112 and bubblewrap 0.13.1 were used.

| Revised installation | SHA-256 |
|---|---|
| Talos GNU CLI | `3ae1a1abf9c771a67392094b19795b632d96bf8b12b5bf871769f402bbfa4089` |
| Talos Test Kit | `c778c3f45da378bc5138ef22392942a8fe2e58e095f9ba6c91af4d133d37bd59` |
| Independent plugin team GNU CLI | `73c7650b769fe2f6ceac3399f7fcf3a515218afe4d1a201a004e5b4d8a7a8304` |
| Independent plugin team musl CLI | `8929ef79d2308812536d146c0906cbc400b1b35af2d9bc638c2bf83e06f7412e` |

The two local inspectors matched for every archive. The PTY with
`--check-timeouts` passed both 120-second limits, the new SIGCHLD
and fractional version cases, all 32 approved calls, refusals and
cleanup checks. The frame counts again went from 0/0/0 to 0/0/1,
0/1/1 and 1/1/1. Replacement and changed origin returned confirmed
refusal. Lost reply and interruption after dispatch stayed unknown.
The original independent driver passed all nine cases on the GNU CLI.

[Plugin #191](https://github.com/wjhuang88/talos-plugins/pull/191)
merged the [extended driver](https://github.com/wjhuang88/talos-plugins/blob/422e3e48d95651f0abab91f56bbb434b309bad69/browser/qualification/installed.py).
Its [build instructions](https://github.com/wjhuang88/talos-plugins/blob/422e3e48d95651f0abab91f56bbb434b309bad69/docs/tasks/browser-extraction.md#b6-first-installed-run-on-2026-12-26)
describe the first installation. For this revision the producer
separately reported fresh GNU and musl installations of `0ec1b09d7`
passing all nine scenarios, 19 numeric cases, ten additional cases,
two forced exits and the host PTY with timeouts. Their external Rust
caller also checked revocation, wrong authorization, dropping calls and
120-second expiry. An abrupt exit can still leave an empty staging
directory. Verify its identity and the exit of the associated processes
before removal. No general Browser activation or distribution.

The Talos GNU installation also passed all nine cases with a clean
checkout of plugin `422e3e48d95651f0abab91f56bbb434b309bad69`.
In particular, all 16 other v2 operations received
`UnsupportedOperation` without a prompt or pipe activity. Both private
pipe directions, running images, separate namespaces, profile unmount
and sampled process exit passed. Use the same `B5` and `BIN` variables
with `WITNESS` at that revision and the actual CLI digest.

```sh
python3 -B "$WITNESS/browser/qualification/installed.py" "$B5" \
  --talos "$BIN/talos" --chromium /opt/google/chrome/chrome \
  --talos-sha256 3ae1a1abf9c771a67392094b19795b632d96bf8b12b5bf871769f402bbfa4089
```

Repeated locked checks passed for 76 archive tests, 94 Browser tests,
24 Computer tests, the standalone Computer feature, all five CLI entry
tests, the parser regression and the signed uninstall test on Linux.
Strict Clippy passed for the archive, isolated Browser adapter, CLI
binary and affected entry tests. Retain the earlier CLI test lint
and Search claim warnings separately. Recheck macOS in candidate CI.

The producer also verified the Talos installation above. Their external
Rust caller exhausted the Tokio scheduling budget before the first
delegation. Pipe observations recorded a write on normal resumption and
no request write after drop, cancellation or resumption after 121 seconds.
They confirmed cleanup in each case. Both rebuilt hosts and our GNU
installation refused an inherited ignored SIGCHLD.

The Windows MSVC cross-check above passed again with tests included.
This verifies compilation only. On Linux, `./scripts/release_preflight.sh`
passed in 23m06s with the same caps, 25,601 memory high events and no OOM.
The 178 unfiltered summaries totalled 6,396 passes and the same one
I324 child fixture exercised by its parent. Workspace check, strict
Clippy, the Runtime SDK fixtures and external SQLite check passed.
Next require fresh reviews, CI and a separate integration decision
for this revision. Keep #452 open.

## Deadline and cleanup verification

On 2026-12-27 the [second review](https://github.com/wjhuang88/talos/pull/1526#issuecomment-8097360045)
qualified the earlier cleanup result. On `0b4dbfff0` a delayed call wrote
no request, but the helper was still running five seconds after expiry.
Explicit shutdown in the original test masked that distinction. The
previous [CI](https://github.com/wjhuang88/talos/actions/runs/51967936436)
and [Test Kit](https://github.com/wjhuang88/talos/actions/runs/51967936338)
passed on that head. They do not cover the following corrections.

- In `e8293fff5`, [the session](../../crates/talos-tools/src/browser_executor/local.rs)
  ends on operation timeout even if the host has already rejected the
  call. The [regression](../../crates/talos-tools/src/browser_executor/local/peer/tests.rs)
  starts a 30-second call with 20 seconds left on the ticket and delays
  the first delegation by 31 seconds. It checks `AdmissionExpired`, zero
  requests, no live helper, removal of staging and refusal of further
  use **before** calling `shutdown`. The old code failed the live-helper
  assertion. An independent read-only review approved the session blob
  `9de62a5089f85f9990c8234ee31c4ca8564eee9b` before its sole inventory
  update. All 16 fingerprints matched and the three inventory tests passed.
- In `03766930e`, [terminal input](../../crates/talos-cli/src/browser/session.rs)
  must arrive and be accepted before the same monotonic deadline.
  [Tokio 1.53.1](https://docs.rs/tokio/1.53.1/src/tokio/time/timeout.rs.html#207-225)
  can return ready input first on a late poll. The previous setup prompt
  missed the expected expiry on resumption. The [PTY test](../../scripts/accept_browser_host.py)
  now queues valid input while three test CLIs are suspended. After
  120 seconds all three refuse the delayed input. Setup never reaches
  ready, the idle command produces no challenge and approval returns
  `AdmissionExpired/notExecuted`. An inherited descriptor also prevents
  startup.

Use source `03766930e50794390fd42015d494ce637a9952ac`, Rust 1.99.0,
the [same host and four archives](#installed-evidence) and
`CARGO_PROFILE_DEV_DEBUG=0`. Install immediately after the locked build.

| Installation | SHA-256 |
|---|---|
| Talos GNU CLI | `03c9ac730d9a0967e62a5c050f9db911adbcdb7033484b53de51c44f9ae5373b` |
| Talos Test Kit | `c778c3f45da378bc5138ef22392942a8fe2e58e095f9ba6c91af4d133d37bd59` |
| Producer GNU CLI | `58f535af8bd7a0af13264f6978089b0b0e08bbc8cd2908fbf2bc5f0904d82cc6` |
| Producer musl CLI | `1cbf905af6b25bc082acb27d011b181b90ebc88431e0ba2c13bd10d1e471ab8d` |

The initial comparison failed because the CLI entry tests had replaced
the debug binary. The test installation matched Cargo's other binary
at SHA-256 `cc9653973ed82242c528abf89ed57666029935510f8f8f2fb87a0461d170b8e9`.
Cargo fingerprints showed the [test dependency](../../crates/talos-cli/Cargo.toml)
`tokio-rustls` 0.26.4 with extra `default` and `logging` features.
The table uses the subsequent standard build. Both inspectors matched
on all four packages. The complete host PTY with `--check-timeouts`
passed again, including both unanswered prompts, all three suspended
prompts, the 32-call limit and cleanup. All nine [#191](https://github.com/wjhuang88/talos-plugins/pull/191)
scenarios passed on that same installation. Use absolute paths and
`WITNESS` at `422e3e48d95651f0abab91f56bbb434b309bad69`.

```sh
python3 -B "$WITNESS/browser/qualification/installed.py" "$B5" \
  --talos "$BIN/talos" --chromium /opt/google/chrome/chrome \
  --talos-sha256 03c9ac730d9a0967e62a5c050f9db911adbcdb7033484b53de51c44f9ae5373b
```

The producer used the [#192 installation commands](https://github.com/wjhuang88/talos-plugins/blob/8918df43e484b3a1f9187bd2421e4f68e19ea300/docs/tasks/browser-extraction.md#independent-cli-installation)
on the corrected Talos source. The driver and Browser sources were
unchanged from #191. The producer reported nine scenarios, 19 numeric
and ten additional cases, forced exits, descriptor refusal and the
host PTY passing on both builds. After 121 seconds, setup did not open
the package. Their external GNU Rust caller observed no request write,
automatic cleanup before shutdown and no further use after expiry.
The abrupt-exit and unconfirmed-cleanup limits still apply.

The producer also tested copies of the standard GNU CLI and Kit above.
In one run the [original driver](https://github.com/wjhuang88/talos/blob/03766930e50794390fd42015d494ce637a9952ac/scripts/accept_browser_host.py#L118-L121)
reported an unexpected terminal end after setup confirmation while
waiting for the first prompt in an interruption case. No operation had
been sent in that session. The message covered a read error, EOF or a
buffer limit. The log contained no CLI exit status, so the cause is
unknown. The producer reported 400 successful zero-operation setup and
exit cycles and a passing rerun of the unchanged suite. On the Talos side
both full `--check-timeouts` runs and five further runs without the
optional wait passed. Retain the observation on #452 and
[plugin #9](https://github.com/wjhuang88/talos-plugins/issues/9).

In `1b597db2a` the host PTY reports each cause separately and observes
the CLI exit status when available. Local checks simulated all three
errors, checked the absence of buffer contents and confirmed that the
test could still reap its child after inspecting the status. With that
driver, the standard GNU installation passed the full timeout run again.
The four static comparisons and nine producer scenarios also passed.
The runtime, lockfile and acceptance conditions were unchanged.

Locked local checks passed for 95 Browser tests, the five Browser and
Computer entry tests, the positional prompt regression, focused strict
Clippy and the I295 examples and Runtime tests. The Windows MSVC check
with tests passed again. It checks compilation only.

Linux `./scripts/release_preflight.sh` passed in 18m06s under the
same limits with no OOM. The 178 unfiltered summaries contained
6,397 passes, zero failures and the existing I324 child run separately
by its parent. Workspace check, strict Clippy, the external Runtime
fixtures and SQLite consumer passed. The two existing Search claim
warnings remain. Next check this candidate against main, obtain fresh
independent technical, API and safety reviews and CI, and record the
integration decision separately. Keep #452 open.

## Verified merge

Completion Commit: 51195ea103af256e6b84666fc7c092d7ce2449b5

On 2026-12-27 [#1526](https://github.com/wjhuang88/talos/pull/1526)
merged with the expected parents, base
`3d9d7ffc5fb830d3ec0d264d32ff7e3a3c0a8477` and head
`9a6f767ac86e579c56b5122e0ba237a5bd44fa8f`. The local integration,
installed test, GitHub preview and [actual merge](https://github.com/wjhuang88/talos/commit/51195ea103af256e6b84666fc7c092d7ce2449b5)
all had tree `4c078d72308ff7f42eb5caa424f33e68c88d2fc1`.
Integrating [#1473](https://github.com/wjhuang88/talos/pull/1473) preserved
the 43-file Browser patch byte for byte. The final head passed all
17 [CI jobs](https://github.com/wjhuang88/talos/actions/runs/51986512146)
and all five [standalone Test Kit jobs](https://github.com/wjhuang88/talos/actions/runs/51986512116)
on the first attempt. The [main run](https://github.com/wjhuang88/talos/actions/runs/51996468106)
passed six jobs and skipped eight.

On Linux x86_64 GNU with Rust 1.99.0, `./scripts/release_preflight.sh`
passed on that tree. The 178 unfiltered summaries counted 6,399 passes,
zero failures and the existing I324 child exercised by its parent.
Both governance validators passed with the two existing Search warnings.
Separate locked checks passed for two HumanOnce tests, 95 Browser tests,
three process inventory tests, five CLI entry tests, the I295 example,
Runtime and external consumer. The MSVC cross-check included tests and
verified compilation only.

With the [four B5 inputs](#installed-evidence), Chrome 159.0.8154.112,
bubblewrap 0.13.1 and a new private `BIN`, install the CLI immediately
after the build. The tested GNU file had SHA-256
`6499efc1d633325080d1006cb3b6ab8e7404f5681b1a839e42f289b5b9be349a`.

```sh
CARGO_PROFILE_DEV_DEBUG=0 cargo build --locked -p talos-cli
install -m 700 "$CARGO_TARGET_DIR/debug/talos" "$BIN/talos"
python3 -B scripts/accept_browser_host.py "$BIN/talos" "$B5" /opt/google/chrome/chrome --check-timeouts
```

The automated terminal run read `0/0/0` after refusal and then `0/0/1`,
`0/1/1` and `1/1/1` after separate grants. Request 33, replay, stale and
cross-frame references were refused. Replacement and origin changes
prevented the click. A lost reply and interruption after dispatch left
the outcome unknown without retry. Both 120-second waits, all three
delayed prompts and controlled cleanup passed.

The [plugin team's mainline check](https://github.com/wjhuang88/talos-plugins/blob/54862d8c0e6f6b4cdf78254b631fe05aa8731422/docs/tasks/browser-extraction.md#mainline-handoff)
used clean GNU and musl installations from `51195ea10` with the four
[plugin #195 packages](https://github.com/wjhuang88/talos-plugins/blob/5be6af5e235949418ea185c3d0fba86751eaca17/docs/tasks/browser-extraction.md#deadline-and-cleanup-checks-on-2026-12-27).
Both passed the nine installed scenarios and the terminal checks.
After 121 seconds the external GNU caller observed no request write
and confirmed cleanup before explicit shutdown. The producer owns
package qualification, Chromium and DOM evidence. Talos maintains the
standalone Test Kit and verifies the host.

The [#452 handoff](https://github.com/wjhuang88/talos/issues/452#issuecomment-8101295580)
retains the unexplained failure before the first prompt on the earlier
installation. Its exit status and cleanup remain unknown. Abrupt host
death can leave an empty staging directory. Follow the [operator guide](../reference/I295-BROWSER-HOST-MIGRATION.md#isolated-browser-session)
before reuse. The [English](../../README.md#further-reading) and
[Chinese](../../README.zh-CN.md#更多资料) guides link to the demo under
Further reading. Keep wider browsing on #452.
