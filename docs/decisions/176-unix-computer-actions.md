# ADR-176 Explicit semantic action packages on Linux and macOS

Status: Accepted on merge of [#1630](https://github.com/wjhuang88/talos/pull/1630) for [I445](../iterations/I445-unix-computer-actions.md).

## Decision

[I436](../iterations/I436-computer-actions.md) makes action setup depend
on a Windows package. Extend [ADR-169](169-computer-actions.md) to two
more host platforms for semantic controls only. Selecting an action
package is a separate user decision. Keep 0.1.0, manual sessions,
ordinary setup, the Windows selector and default downloads unchanged.

Use the existing TUI action command and Rust `setup_actions` with a
trusted local path and independent SHA-256. Provide explicit target
selection for `setup_for` without changing existing variants. On Linux
GNU and musl require the same CPU's static musl executable even when
the host uses GNU. Say which artifact will run. On macOS require the
matching native target. Limit both to x86_64 and aarch64. Require
schema 4, talos-computer 0.2.0, computer 1.0.0, ABI 1 and protocol 1.
No automatic retry, download or choice based on package contents.

## Authority and supervision

Preserve [ADR-158](158-computer-platforms.md) and
[ADR-164](164-computer-task-access.md). A digest identifies bytes.
The trusted native helper runs as the user. Keep the private verified
copy, same-user live PID checks, descriptor rules, process supervision,
deadlines, cancellation and cleanup. Use `--actions PID` only for
this approved task mode. Keep `--session PID` and six operations for
legacy access. Clear inherited environment. On Linux allow only the
reviewed local session bus address. No display or input authority is
added. On macOS retain console checks and the executable through exit.

After app approval require exactly `capabilities`, `open_session`,
`list_windows`, `observe_semantic`, `invoke_element`, `set_value`,
`close_session` in this order. Refuse extended or partial sets.
Constrain both model presentation and dispatch before and after
negotiation. No capture, image transfer, visual requests, gestures,
typing, clipboard or global injection on these paths. Treat labels as
untrusted. Exclude protected controls and editable values. Require
private review of the exact effect, fresh eligible references, one
use and fresh verification. Keep the pending marker and independent
reconciliation for uncertain delivery. Never replay an effect.

## Platform limits and rollback

The existing local Linux D-Bus and macOS console checks are soft
platform dependencies. They bind selection to the operator's session
without new runtimes or shell commands. The chosen helper independently
checks desktop access and identity. Refuse unavailable facilities.
Revisit if the producer contract changes. Verify with isolated apps,
platform host tests and [producer evidence](https://github.com/wjhuang88/talos-plugins/issues/210).
No device certification or publication follows from host tests.
Disable action setup and resolve any pending effect before explicitly
reselecting an older helper.
