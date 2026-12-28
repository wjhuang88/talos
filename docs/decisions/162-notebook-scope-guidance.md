# ADR-162 Notebook scope in the tool description

Accepted on merge of [#1548](https://github.com/wjhuang88/talos/pull/1548). See
[I422 verification](../iterations/I422-system-prompt.md#verified-merge) and
[#1536](https://github.com/wjhuang88/talos/issues/1536).

## Decision

An enabled notebook may have only a global book. The Runtime tool receives
an opaque grant. It cannot infer the session binding from a page count,
and trying an operation would violate [ADR-161](161-model-managed-notebook.md).

Add `talos_memory::notebook::session_bound(&Access) -> bool`. It reads
only the immutable binding. It cannot identify a session, test consent,
inspect a page or authorize an action. Keep it outside the Runtime SDK
exports. Runtime uses this bit to select a static description for both
the native tool definition and the prompt. A transient host must never
direct task state to the global book.

## Compatibility and verification

This is a source-compatible addition to the memory crate. Existing callers
need no migration. There is no change to tool parameters, grants, storage
or the provider protocol. Execution still checks scope and consent on every
operation. Verify both bindings, a rejected session call without a binding,
scope-aware previews and dispatch, and the existing external SDK clients.
