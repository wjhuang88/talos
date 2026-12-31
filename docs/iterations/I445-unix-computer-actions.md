# I445 Semantic Computer actions on Linux and macOS

> Document status: Review
> Published plan date: 2026-12-31
> Planned objective: Let a chat task use a named control without sharing pixels.
> MVP deliverable: Invoke a button or replace an edit value and verify the result in the TUI and an external Rust host.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I445 COMPUTER-009 A through D, opt-in Linux and macOS semantic actions in TUI and SDK chat |
| Claimed At | 2026-12-31 |
| Source Issue | #1629 |
| Governance Claim PR | #1630 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer delegation for unattended host work. Require independent technical, API, permission and security reviews and a separate merge decision per candidate. |
| Implementation PR | Not started |
| Last Updated | 2026-12-31 |
| Handoff / Release Condition | Verify both host clients and record platform evidence and limits. Keep device qualification and release with talos-plugins#210. |

## Selection and dependencies

Select [COMPUTER-009 A through D](../backlog/active/COMPUTER-009-unix-actions.md#acceptance)
under [#1629](https://github.com/wjhuang88/talos/issues/1629). I427, I430 and I436 provide selection, task approval and
action handling. [ADR-176](../decisions/176-unix-computer-actions.md)
extends only explicit action setup. Approval and activation take effect
together on main after independent review of [#1630](https://github.com/wjhuang88/talos/pull/1630).

At `e577ffb6e`, checked 436 numbered iterations and the historical
index. Keep I164 and I404 paused, I249 deferred in Planned and I277,
I302 and I318 in Review. Keep I324 active with its Git decision blocked,
I363 in progress and I424 and I441 active under their owners. No separate
Blocked header. I444 is complete. No overlap with #1445, #1541,
#1625, #1626 or the [macOS image lifetime](../tasks/computer-macos-image-lifetime.md)
review. Preserve its cleanup contract.

## Unattended execution

Work mode: Standard. Deferred validation tracker: None.

The maintainer requested coordinated unattended delivery.
Limit local work, commits, pushes, Issues, CI and separately reviewed
merges to this host slice. Use an isolated worktree and branch from
the effective claim or later main, Rust 1.99.0, disposable apps, local
model fixtures and existing CI within this session. No paid services,
real user desktop interaction, destructive operations, release, tags,
deployment, plugin changes, new native dependencies or root guide changes.

1. A. Verify package identity, static linkage, architecture, SDK setup
   and TUI selection in talos-plugin, talos-tools and talos-cli.
2. B. Exercise the private launcher, per-task capability filter, model
   tools and actual dispatch. Check single-use controls, approval,
   protected fields, failure handling and cleanup. Preserve the manual
   route, Windows visuals and all default behavior.
3. C. Use the [Linux handoff](https://github.com/wjhuang88/talos-plugins/tree/0fea3fd340deeb5b03c8b487fb64145a5c85a4ce/computer/qualification/linux/actions)
   and a source-built helper on private X11 and Wayland with a test
   login service. Check both clients against the application's counters,
   including refusal and a positive effect. Check process and file cleanup.
4. D. Run native macOS and Windows host tests and distinguish automated
   host coverage from a live accessibility demonstration. Record any
   producer interoperability evidence separately. Native device and
   real login testing remain with [plugin #210](https://github.com/wjhuang88/talos-plugins/issues/210).
5. Update [Computer](../reference/COMPUTER.md), the
   [SDK contract](../reference/RUNTIME-SDK-CONTRACT.md) and
   [architecture](../reference/ARCHITECTURE.md). Run focused locked
   tests, platform checks, both governance validators and
   `./scripts/release_preflight.sh` including locked workspace tests.
   Require current ownership, exact candidate CI, separate independent
   technical/API and permission/security reviews, a separate delegated
   decision and verified main before closing on a prior code SHA.

Checkpoint evidence and next actions here at phase boundaries. Update
the Story before indexes, Board, Issue matrix and Issue. Retry transient
infrastructure failures with unchanged inputs. Never retry an effect.
Stop the affected path on identity, consent, recovery or cleanup doubt.
Resume from the recorded commit and first outstanding check. Keep
unresolved host criteria open in COMPUTER-009. Return one final receipt
to the plugin owner.

## Host verification

On 2026-12-31 the [claim](https://github.com/wjhuang88/talos/pull/1630) reached main at
`6d2e727279a20136476c9d1d2f11b92ecc93d891`. Implementation started there
on `feat/i445-unix-computer-actions`. The unmodified pre-claim
baseline at `e577ffb6e` passed locked workspace check, Clippy and
tests (6,621 passes and one existing child-process fixture).

### A and B · Selection and consent

[Host changes](https://github.com/wjhuang88/talos/commit/198c73e5bf58b84a38e0a9ca7cafdda3906f3d43)
add `UnixActions` to the non-exhaustive target enum and expose the
verified helper target before app access. Neither the manual entry
point nor ordinary setup selects the action profile. Only the approved
task path uses `--actions PID`. Linux passes one local session bus
address after clearing the environment. macOS retains its private image
until exit. The source inventory changes only for the launcher
file and still requires independent review. No new unsafe block, runtime
dependency or lock change.

The [operator steps](../reference/COMPUTER.md#semantic-actions-on-linux-and-macos)
and [external SDK example](../reference/RUNTIME-SDK-CONTRACT.md#window-actions-for-a-task)
use a trusted local path and an independent digest. Review the process
and scope first, then the exact effect. Unix requires all seven ordered
operations in [ADR-176](../decisions/176-unix-computer-actions.md).
Tests cover target and archive mismatches, incompatible capabilities,
model schema and direct requests, refusal, stale authority and cleanup.
Windows keeps its separate visual profile. To roll back, disable the
tool, inspect any uncertain effect and resolve it independently before
selecting a previous build.

### C · Installed clients on isolated Linux

The [#219 handoff](https://github.com/wjhuang88/talos-plugins/commit/0fea3fd340deeb5b03c8b487fb64145a5c85a4ce)
had a checksum list with SHA-256
`3984af236d7346cdebf7d557da24e88fa52537564f8042fea1a42a223decf35d`.
The x86_64 local build
`adcb71d233a109f49eb53bcede7610bf5f460a39c3cfb5103e34e9829e08ea1c`
worked with both clients on both display systems under GNU and musl.
Two early harness problems were a missing public CA bundle and a
check that required the first automatic observation to show the new
button label. Mount the CA bundle read-only. GTK can finish its
callback later. Wait for independent state and request a fresh read.
Never repeat the effect.

We repeated the matrix with the
[superseding candidate](https://github.com/wjhuang88/talos-plugins/blob/f2025b7961374c9bd2f7a883ad4247377199cdaf/docs/tasks/computer-actions.md#five-target-action-candidates)
from [#221](https://github.com/wjhuang88/talos-plugins/pull/221).
In a clean plugin checkout at `f2025b7961374c9bd2f7a883ad4247377199cdaf`
with Rust 1.99.0, run the following offline. The producer builds twice
and compares bytes. Run only the locally built helper.

```sh
export CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never
python3 -B scripts/test_computer_fixture.py x86_64-unknown-linux-musl --actions --output target/actions445
cc -std=c17 -O2 -Wall -Wextra -Werror computer/qualification/linux/actions/actions-app.c \
  -o target/actions-app $(pkg-config --cflags --libs gtk4)
env -i target/actions-app --check
```

Compare the package with the table below. The extracted helper had
SHA-256 `f73023e88084d1b2a49450e8ec2cd31054fb7a21cb596f675c9e24814041c107`.
For each host, use a fresh installation root and a separate locked
SDK consumer with local Runtime, Core, Provider and Tools
(`default-features = false`, `computer-helper` on Tools). Run
`cargo install --offline --debug --locked --path crates/talos-cli --root "$root" --bin talos`
and `cargo build --offline --locked --manifest-path "$consumer/Cargo.toml"`.
For musl append `--target x86_64-unknown-linux-musl` to both.
The following hashes identify local runs with debug information disabled.

| Local input | SHA-256 |
|---|---|
| GTK actions-app | `a8280e50535ce5cfd93bd9ee3a0f4ccfb2f60aba5c9168fa9c5fe3731ef74a59` |
| GNU CLI | `ac43faae5453a1995110ac88eca360fbf0f24eed5613d8991170c88247e99a9b` |
| GNU SDK client | `1a197a163b8c9ed0e7294171141f9b4791da6407ae06651a8fe6ea15bf38556f` |
| musl CLI | `9f2b3c65f6376c169c0fdc31cbffa820e76a7d4c594dcec10ebe394606cc66a1` |
| musl SDK client | `e942cfa68c68ceda85d9e1c986257034ede52286d4f3b3661d962bc837ea8ae5` |

1. Use a fresh Bubblewrap environment per run. Use private PID, network
   and mount namespaces with private home, runtime directory, procfs, system
   and session buses, AT-SPI and simulated login1. Use Xvfb for X11.
   For Wayland start nested niri, then unset DISPLAY for the clients.
   This run used GTK 4.24.2, AT-SPI 2.62.2, niri 26.04 and Python 3.14.10.
   No access to the user's desktop or external model service.
2. Use a loopback model fixture with one call per response. Drive
   `talos --tui` through a PTY or register `ComputerTasks` with an
   image-capable runtime and service private decisions independently.
   Test a bad digest, a wrong profile and correct action setup. Check
   both targets. After app approval list windows, observe, review the
   operation, verify fresh state and close. Inspect the child command
   and environment. Check for leftover helpers, pending records and
   staging directories after each task.
3. Follow the [native GTK procedure](https://github.com/wjhuang88/talos-plugins/blob/f2025b7961374c9bd2f7a883ad4247377199cdaf/computer/qualification/linux/actions/README.md#native-target-for-an-installed-host)
   with `actions-app --isolated` and its private control pipe. In all
   eight host, display and client combinations, the button changed
   from 待办 to 已选择. A separate approved task replaced the entire
   text with 目标✓. All eight final readbacks were `READBACK 1 1 0`.
   Use a fresh process for each refusal. Denial, rename, duplicate,
   simulated lock, read-only, focus change and disabled control gave
   `READBACK 0 0 0` in all 56 cases. The app checked the text itself.
4. In eight more runs a disposable GTK app exposed counters over a
   private pipe. Check app and operation refusal, scope, visual intent
   and requests, protected focus, stale reference reuse and revocation.
   The image-capable client saw no visual schema. The helper received
   only `DBUS_SESSION_BUS_ADDRESS`. Stop the app in its change callback
   after one edit and interrupt while the receipt is missing. Confirm
   cleanup and the one-byte pending record across client exit. Resume
   the app, check one correct edit with no adjacent effect, decline
   recovery once, then approve reconciliation. All eight runs retained
   the marker on refusal, cleared it on approval and never replayed.

### D · Native host coverage

[Host tests](https://github.com/wjhuang88/talos/commit/7fd3c263151d44c12b5f923504a25dbe3abdfa20)
keep the 0.1.0 checks and add a passive action task on each Unix
runner. The [producer PR](https://github.com/wjhuang88/talos-plugins/actions/runs/52864065115)
and [producer main](https://github.com/wjhuang88/talos-plugins/actions/runs/52866448129)
artifacts matched by target. Checked the run, source, attempt, archive,
both handshake records, size and hashes. Both installed CLIs accepted
the main packages as data with `talos bundle inspect-native --target TARGET PATH`.
No CI download was executed during host verification.

| 0.2.0 target | Bytes | Whole TBND SHA-256 |
|---|---:|---|
| x86_64-unknown-linux-musl | 1,580,401 | `f9020b4816ee2b42c85356d1d1ce25f1d53e532bf74370232b92ecb2dc7c36ea` |
| aarch64-unknown-linux-musl | 1,560,909 | `ddf6288f92cc3d1069a92f712cf19663072eba40f0147064745fbda429b76ada` |
| aarch64-apple-darwin | 406,005 | `78e97f621fbf7678964627b4692639ac1a81008733639713c601157664d96e99` |
| x86_64-apple-darwin | 419,858 | `54489c56670523016f22ca6ac62de87f5b38027b8458f85cc240ecdba813a39e` |

The two Linux runners use GNU callers with matching static musl
helpers. The two macOS runners use native callers. On disposable
GitHub hosts [the acceptance driver](../../scripts/accept_computer_host.py)
requires the pinned producer, an empty build directory, the current
run and attempt, both passive exchanges and a local package.
`--actions` builds the [opt-in test](../../crates/talos-tools/tests/computer_actions.rs)
with `--no-default-features --features computer-helper,plugin-acceptance`.
It sets `TALOS_I445_PACKAGE` for that test alone and executes the test
binary with closed inherited descriptors. Use a private session bus
on Linux. The test checks its own child PID, approval, capabilities,
open, close and cleanup without enumerating windows. The separate
0.1.0 job steps retain their original sources and checks.

### Review checkpoint

- Completed locally on 2026-12-31 at `7fd3c263151d44c12b5f923504a25dbe3abdfa20`
  with the two commits above. Keep the plan and claim in place until
  the verified merge.
- On this x86_64 Linux host, targeted locked tests passed for the
  archive, Computer helper and protected inventory, CLI and entry
  point (84 GNU, 69 musl). Rechecked all 16 native source fingerprints.
  Only `peer.rs` changed from `0xac8c9829c71c59fe` to
  `0x3a6fa4cd18dd1d2a`. Clippy with warnings denied and the new
  passive SDK test passed against the local helper under
  `dbus-run-session`. The SDK snippet compiled in an independent project.
  The same worktree passed `cargo test --locked -p talos-runtime --test i427_computer_tasks`.
- `cargo xwin check --locked --offline --tests --target x86_64-pc-windows-msvc`
  passed for Plugin with archive, Tools with just computer-helper
  and CLI. An additional cross-check for Apple Silicon stopped at
  wasmtime 48.0.1 because the Linux C compiler rejected Darwin flags.
  Native jobs must verify macOS and Windows. Test-only packages
  remain local. Real login, interactive ARM Linux and macOS device
  behavior remain with [plugin #210](https://github.com/wjhuang88/talos-plugins/issues/210).
- `./scripts/release_preflight.sh` passed offline with locked workspace
  check, Clippy, 6,627 unfiltered passes and one existing Git
  child fixture run by its isolated parent. All six runtime SDK
  configurations and the SQLite consumer passed. Actionlint 1.7.12,
  52 CI script tests and both governance checks passed, with two
  existing Search claim warnings. Installation still warns about
  the locked, yanked async-executor 1.14.0.
- Resume from the candidate branch above. Check the exact PR head
  against the effective claim, require all selected CI and independent
  technical/API and security/permission reviews including the protected
  launcher, then make the separate merge decision. Verify main before
  recording completion. Preserve #1629 if any host criterion remains.
