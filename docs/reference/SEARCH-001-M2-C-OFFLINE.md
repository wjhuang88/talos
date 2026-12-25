# I417 independent offline Search WASM observation

**Live delegation remains NO-GO.** This is evidence tooling for the fixed synthetic [I416 fixtures](SEARCH-001-M2-B-OFFLINE.md), not a production parser sandbox or a new provider. The [I417 claim](../iterations/I417-search-offline-observation.md) is effective on main. No live body, credential, DNS, external socket connection, package installation, real provider request or receiving-repository assignment is involved in the observation.

## Replay and controls

Run the receipt parser regressions independently:

```sh
python3 scripts/test_observe_search_wasm.py
cargo test --locked --offline -p talos-plugin --features wasm,archive --lib --no-run --message-format=json
```

Use the one plugin library test executable from the Cargo compiler-artifact JSON (target `talos_plugin`, test profile). Do not invoke an arbitrary downloaded executable. The [dedicated Linux workflow](../../.github/workflows/search-offline-observation.yml) builds the locked binary with Rust 1.99.0, replays the two I414 consumers and runs the library lint separately from the existing test-target diagnostic. Its observation step invokes [the driver](../../scripts/observe_search_wasm.py) under a new loopback-only network namespace. It creates the namespace using a fixed OS tool, then drops root, supplementary groups and capabilities, disables new privileges and clears environmental credentials before invoking any repository code. No privilege is given to the guest or observer. The driver refuses an unchanged namespace, extra routed interfaces, root, effective capabilities, inherited socket stdio, missing tracer, failed positive/negative controls or a changed test inventory. Child descriptors other than explicitly arranged stdio are closed. No live test starts if these guards fail.

The driver copies the test executable into disposable scratch storage and traces a separate process for each of the seven fixed named cases, serially, with `strace -ff -s 0 -yy -e trace=all --kill-on-exit`. A 40-second bound per trace, 8 MiB cap per trace/output file, at most 128 tracees per receipt, and an outer 360-second watchdog constrain the run; nonzero exit, incomplete trace, zero/changed inventory or unexpected external effect invalidates the result. Raw traces and captured process output are not uploaded. The observer gives the tracee only designated capped output descriptors and no other inherited descriptors. Only sanitized counts by category, syscall name, control detection, exit status outcome, test name, commit, binary SHA-256 and version metadata are emitted. A normal trace exit marker is required from each traced task. The observer verifies the exact named test pass and one passed / no failed or ignored per invocation.

| Control / observation | Expected disposition |
|---|---|
| Positive scratch file creation/deletion and one AF_UNIX socket without connect/send | Detect both filesystem operations and the socket. No other mutation or network operation. |
| Inert /usr/bin/true negative control | No unclassified, mutation, network or unexpected process operation. |
| Synthetic receipt regressions | Reject missing trace, abnormal/truncated receipt, unrecognized event, malformed test count, failed observer; count denied operations as attempts. |
| Fixed I416 inventory | Exactly the seven named probes including two shared contract controls. |
| Seven individually traced cases | Each must pass its existing assertions and have a complete receipt without unexpected events. |
| Host process activity | Count executable and allowed runtime/library/CPU reads separately from designated capped test-output files and process-local calls. An unexpected path or syscall fails the case; do not treat allowed startup reads as absence of filesystem reads. |

Allowlist categories are narrow, explicit and inspectable in the driver. They classify ordinary host library, dynamic loader, CPU discovery and selected process metadata accesses; they are not access privileges or a platform-independent security policy. File mutation including failed write-open, sockets including failed calls, unexpected process launches and unclassified operations are rejected in the fixture phase. The positive control is intentionally a different executable with its own observed startup reads; it does not prove guest isolation on its own.

## Evidence status and limitations

Local receipt parser regressions passed eleven tests; a benign invocation with the current namespace supplied as its parent was rejected before the executable was copied or run. No local guest ran: this environment lacks Cargo and the preceding I417 preflight denied ptrace. Remote Linux observation and exact-head CI are pending. The prior I416 strict test-target Clippy diagnostic on the Computer assertion was recorded on the unmodified activation baseline; the supplemental workflow runs that diagnostic again, reports the known failure as failure (not pass), and fails for additional errors. It leaves existing mandatory CI unchanged.

A successful observation would apply only to these fixed Linux cases and this build/observer/runner combination. Tracing perturbs timing. It cannot establish comprehensive confinement, generic hostile code safety, other platforms, actual egress/proxy revocation, installed-host withdrawal or safe processing of live data. Unknown or incomplete observations stay inconclusive; do not weaken controls or expand an allowlist without reviewing concrete reasons. Preserve existing built-ins, Auto, ADR-157, M2, #1392 and #624. No M3 or production activation follows.
