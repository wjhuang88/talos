# ADR-160 Run one explicitly selected local Browser fixture

Status: Accepted on merge of [#1523](https://github.com/wjhuang88/talos/pull/1523)
for [I420](../iterations/I420-browser-session.md). The decision applies
only to the isolated host exercise under [#452](https://github.com/wjhuang88/talos/issues/452).

## Why

The [v2 contract](086-frame-aware-browser-invocation-boundary.md) shipped
in [I295](../iterations/I295-web007f-frame-aware-browser-contract.md).
Its external example proves composition and permission handling with a
test executor. It cannot establish which frame a real browser will affect.
[Plugin #9](https://github.com/wjhuang88/talos-plugins/issues/9) owns
the Rust backend, Chromium sandbox, private DevTools pipe, test pages,
native action evidence and package. Talos owns admission, permission,
the local process connection, safe projection and integrated verification.
See the
[corresponding producer decision](https://github.com/wjhuang88/talos-plugins/blob/fbb777652e4e2018686322bfa3e014b7fead5b03/docs/decisions/026-browser-session.md)
in [plugin #186](https://github.com/wjhuang88/talos-plugins/pull/186).
Use the existing SPI in an opt-in adapter. Preserve downstream executors
and the default tool inventories.

## Operator and trust

Add an explicit `talos browser session --bundle /absolute/file.tbnd
--sha256 HEX --chromium /absolute/ELF` on Linux x86_64 GNU or musl.
Only the operator supplies these values. Require a local interactive
terminal for setup and a fresh challenge per operation. No provider,
configuration lookup, model tool registration, persistent installation,
shell, download, publisher trust, fallback or default activation.
Embedders opt in through `talos-tools/browser-helper`, select the package
and call prepare, inspect the exact resource, then discard or execute
once through the existing [BrowserHost](../reference/I295-BROWSER-HOST-MIGRATION.md)
authority. Keep executor internals private and expose the bound session.
The public additions require no migration for existing clients.

Require an independently trusted build and the lowercase SHA-256 of the
whole archive. Read one bounded, stable, regular local file. Verify its
digest and [schema 4](136-native-tbnd-inspection.md) on the same bytes.
Require bundle and only component `talos-browser`, bundle `0.1.0`,
host protocol 1 through 1, `browser` 2.0.0 ABI 1, helper entry
`plugins/talos-browser/helper`, no resources, and exactly two nonempty
assets, `assets/license` and `assets/third-party-notices.txt`. Require
`x86_64-unknown-linux-musl` and the existing [static ELF checks](159-computer-gnu-musl.md)
even on GNU. Reject Computer or another target. The digest binds bytes.
It cannot establish the identity or safety of a publisher.

**Soft constraint.** The fixture needs a system Chromium and
[`/usr/bin/bwrap`](https://github.com/containers/bubblewrap/blob/10041dc38b56305317862a0f69d61f8f2113f774/bwrap.xml)
to isolate a real renderer without shipping either binary. Accept only
`/opt/google/chrome/chrome` or `/usr/lib/chromium/chromium`.
Require native regular executables under root-owned directories with
no links or group/other write access. Refuse missing prerequisites.
A reviewed self-contained renderer would require a separate decision.
Other Talos paths acquire no new runtime requirement.

**Assumptions.** The operator trusts the machine, account, local
filesystem, reviewed helper, system installation and libraries. Reject
inheritable descriptors beyond standard streams. The embedding process
must also prevent concurrent creation of new inheritable descriptors.
Reserve exclusive reaping of the helper and keep the SIGCHLD disposition
stable through shutdown. Exclude SIG_IGN and SA_NOCLDWAIT. Linux can
[preserve ignored signals across exec](https://man7.org/linux/man-pages/man2/execve.2.html).
Before staging, reject ignored SIGCHLD or a missing
[SigIgn mask](https://man7.org/linux/man-pages/man5/proc_pid_status.5.html).
The mask cannot establish the absence of SA_NOCLDWAIT or competing waiters.
Protect against malformed packages, requests, stale references and
protocol failures. A native helper runs with the operator's privileges.
Process supervision cannot confine arbitrary hostile native code. The
[external program study](../backlog/active/HOST-TRUST-001-external-native-program-trust.md)
grants no general launch authority.

## Process and wire

Stage only the checked bytes in a fresh private directory after explicit
selection. Use an absolute image and working directory, closed environment
except HOME and TMPDIR pointing to the same private directory,
isolated session and process group,
dedicated stdin/stdout and discarded stderr. Pass only
`--fixture --chromium /absolute/ELF`. Reuse the existing Unix
session, resource and group termination primitives. Preserve inherited
address-space limits for this fixed renderer path because
[V8 reserves a large virtual address range](https://github.com/v8/v8/blob/f9ea745002cca8c949b7c5ac41de6a05951158b3/src/sandbox/sandbox.h#L29).
In producer tests Chrome 159 could not list tabs with a 2 or 64 GiB
address-space limit. It succeeded at 128 GiB and higher in that setup.
Virtual reservations do not measure resident memory. Neither raise nor
reduce the inherited soft or hard address-space limit for this path.
Keep CPU and core-dump protections. No change to the [command memory
policy](098-model-process-memory-limits.md) or Computer. No new unsafe
site, native binding or in-process loader.

Use [ADR-146](146-helper-protocol.md) private frames with a fresh session
nonce (32 lowercase hexadecimal digits, nonzero) and `browser` 1.0
handshake, 1,024-byte handshake body, exact
16,384-byte negotiated body limit and one outstanding ID from 1 through
32. The nonce correlates frames. The approved image and private pipes
bind the peer. Enforce a three-second handshake and stop, and at most
30 seconds per operation. Use a single monotonic deadline for all
work in each phase, including startup on the first request. Keep
`timeout_ms` in 1 through 30,000. Authorization time is separate. The live Browser session may stop immediately
after ready with zero requests. Keep offline recordings and Computer
unchanged. Require stopped, EOF and successful exit for normal completion.

Each payload is original JSON text. Check the 16 KiB bound on the
unescaped payload and the entire encoded frame body separately. The request is
`{"domain":"talos.browser.executor/v2","command":{"operation":"tab-list"}}`
or the corresponding normalized [command](../../crates/talos-tools/src/browser_executor/command.rs).
Use `output` in place of `command` for the exact
[result or failure](../../crates/talos-tools/src/browser_executor/output.rs).
Require a successful output in `result` and the corresponding operation
Failure in `error`. Reject arrays in place of objects, duplicate keys
including escaped aliases, unknown fields, extra bytes, truncation,
mismatched IDs, operations or scope. Enforce the
smaller transport bound even when v2 permits a larger result.

## Admission and effects

Check original v2 bytes including `protocolVersion: 2`. Reject all
except `tab-list`, `frame-tree`, `snapshot`, `click` and `read` before
asking for an operation grant. Only an affirmative decision for the exact
host-derived resource may authorize one dispatch. Bind tab, top origin,
frame origin, frame, snapshot and element where applicable. Recheck at
dispatch. Preserve exact integer evidence from the original JSON tokens.
Consume the ticket on the first executor poll and check expiry at
the private pipe. The five commands use fixed fields and bounded private
references. Each outbound frame fits one nonblocking
[atomic pipe write](https://man7.org/linux/man-pages/man7/pipe.7.html)
of at most Linux PIPE_BUF bytes. Reject a larger outbound frame or
failed write without retry. A decline, expired 120-second ticket or
known stale target produces no call. A disconnected peer invalidates pending approval.
Refuse request 33 before approval. Generic network permission,
workspace trust, setup and prior decisions grant nothing.

The handshake alone starts no browser. Require `tab-list` first. Its
prompt explains that approval will start one isolated tab. Its synthetic
origin is `http://127.0.0.1:18080`. Register the trusted root before
permitting frame discovery. Require an approved `frame-tree` before
read, snapshot or click. Require three ready documents in order,
root, same-origin child and child at `http://127.0.0.1:18081`, both
children attached directly to the root. The helper serves fixed test
pages privately with independent network and PID namespaces, fresh
profile and browser sandbox. It verifies document identity before each
effect and result. No requests to user services or external sites.
Bind each nonzero, 32-digit lowercase hex private reference
to a fresh host generation. Repeated inventories must retain the same
private identities. Reject changed bindings and reuse across objects. Only disclose frame
references after an approved frame tree. Require untruncated results.
A snapshot contains only the button `Increment`, with no parent or states.
A read contains only the frame's `Counter: N`. Never release
driver IDs, page details, paths or arbitrary text. Replace only the
selected frame’s snapshot and invalidate its previous tuple. Other frames
retain their tuples. Consume a clicked tuple once.
Each counter starts at zero and increments independently. The text must
contain an unpadded decimal from 0 through 32 matching confirmed actions.

Terminate on identity loss, protocol fault, failed exchange, timeout or
cancellation, including a dropped invocation future. Recheck document
identity in the helper immediately before an effect. A replacement
document must receive zero clicks. Report confirmed refusal as
`ContextUnavailable` with `notExecuted` when context has changed.
Suppress late results and report any uncertain click as
`IndeterminateExecution` with `unknown`. Never replay, reopen, retarget or switch executors. The
counter and profile are disposable. There is no durable business action
to recover. Terminate the owned group before reaping its leader on
abort. Use [waitid with WNOWAIT](https://man7.org/linux/man-pages/man2/wait.2.html)
to confirm ownership before signalling, following the
[supervisor pattern](082-sandbox-command-cancellation-ownership.md).
If ownership cannot be confirmed, suppress signals and further waits
on that numeric ID. Bound the wait and report unconfirmed cleanup. The helper must
terminate its isolated subtree on loss of its parent. Check temporary
directory cleanup on controlled exits. An abrupt host death can leave
private staging files for the operator to remove after checking exit. Withdraw the
optional route on regression. Keep wider operation, platform and
publication decisions separate.
