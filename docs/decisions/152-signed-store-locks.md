# ADR-152 Release signed store locks when their local owners finish

Status: Accepted for [I404](../iterations/I404-signed-store-locks.md) in [#1444](https://github.com/wjhuang88/talos/pull/1444) at [287fde69](https://github.com/wjhuang88/talos/commit/287fde6970686a4eeb80f052f7631abde9c69bc9). Implementation paused in [draft #1445](https://github.com/wjhuang88/talos/pull/1445) under [#1447](../backlog/active/PLUGIN-003-publisher-trust.md) on 2026-12-21.

## Evidence

On [Rust 1.99.0](https://doc.rust-lang.org/1.99.0/std/fs/struct.File.html#method.try_lock) the Unix implementation uses `flock`. [Apple's manual](https://github.com/apple-oss-distributions/xnu/blob/f6217f891ac0bb64f3d375211650a4c1ff8ca1ea/bsd/man/man2/flock.2) describes how `dup` and `fork` retain the same lock. Explicitly unlocking in a child can release the parent's lock. Closing only the parent's descriptor can instead leave a completed operation blocking an independent caller. [I404](../iterations/I404-signed-store-locks.md#evidence-before-activation) records a controlled reproduction. [I377](../iterations/I377-session-lease-release.md) addressed a similar lifetime problem in a different crate.

## Decision

Keep the existing nonblocking shared and exclusive acquisitions and permanent files. Return a private, non-clonable guard only after acquisition succeeds. Tie each guard to one independent open file description and keep it alive for the entire original operation. A receipt lease travels with the actual language provider through its final retained reference. A stop, cancellation or failed competing acquisition alone cannot release an active owner's lock.

On Unix record the acquiring process. At final guard drop only that process may attempt an explicit [File::unlock](https://doc.rust-lang.org/1.99.0/std/fs/struct.File.html#method.unlock), once, before closing its file. A child inheriting a guard must never unlock through that copy. The host assumes cooperative processes. This decision does not support using a live Talos runtime after fork. Keep normal close on other platforms and verify Windows behavior natively. Avoid waiting, sleeping, retrying, opening another descriptor to unlock or deleting lock files.

Contain cleanup panics. If release fails, close the owned descriptor and let the OS finish cleanup. Do not promise that another caller can acquire the lock after a failed unlock or crash, or if another owner intervenes. Changing a successful durable commit into an apparent failure would invite an unsafe replay. Preserve the existing mutation and interruption results. Reinspect status before a new decision.

## Boundaries

Apply the lifetime rule to [local acquisitions](../../crates/talos-plugin/src/signed/local.rs), including installation, selection, discovery, refresh, receipt protection and the optional [review journal](150-preview-publisher-review.md). Use synthetic review data only. No change to file formats, authorization, signature verification, startup, native execution, sandbox, Session locks, public API, dependencies or the plugin repository. On regression stop the affected operations and revert the guard through review. Keep all anchors and recover from a fresh inspection.
