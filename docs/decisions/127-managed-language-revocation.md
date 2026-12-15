# ADR-127 Remember local revocation for managed languages

Status: Effective under [PLUGIN-002-M](../backlog/active/PLUGIN-002-M-managed-language-revocation.md) upon review and merge of [#1333](https://github.com/wjhuang88/talos/pull/1333).

## Reason

[ADR-125](125-managed-language-session.md#lifetime-and-local-revocation) retires a managed provider when it observes an exclusion. A disable followed by a clear between observations leaves the same effective policy and the same approval. A watcher can miss both edits. A hash of the whole document also changes when the operator edits an unrelated ID. Use an independent revision for each language that can receive session approval.

## Decision

Extend the [local policy](124-bundle-policy.md) for the exact Rust and Python Bundle IDs supported by [session selection](125-managed-language-session.md). No network check, new file, user database, watcher, dependency, approval service or change to distributed archives. Permission policy, signed release eligibility, version leases and explicit activation remain separate.

### Persist choices together

Treat an absent policy or valid schema 1 document as revision zero for both languages. Keep their existing read behavior. On the first approved change of a supported language exclusion, publish schema 2 in the same atomic replacement as the exclusion. Require exactly the existing bounded exclusions map and a closed revisions object with both exact IDs and unsigned 32-bit counters, in addition to the schema number. For example, after disabling and then clearing Rust from an empty store, the file contains the following data.

```json
{"schema_version":2,"exclusions":{},"revisions":{"talos-language-python":0,"talos-language-rust":2}}
```

- Advance only the affected revision on every change among absent, disabled and removed, including a clear of a schema 1 entry. Preserve counters after clearing the last choice. Never downgrade, wrap or reset them. Reject an edit that would overflow. An unchanged choice keeps the original bytes or absence. An unrelated edit preserves both revisions and does not force migration. Keep the existing 16 KiB and 64-exclusion limits. Validate schema, duplicate keys, ranges and unknown fields before use.
- Use the same plan for policy editing and [approved removal](126-managed-bundle-uninstall.md). Show any format change and affected revision in the explicit preview before writing. Bind approval to the exact prior and proposed bytes. Keep exclusive pending-file creation, cancellation, comparison under ownership, durable file write and atomic rename. A failed comparison or interrupted write grants no authority. Readers never promote pending bytes.
- Inspection, session preview, installation, rollback and startup cannot migrate the policy. A clear never activates a guest. No other ID gains a managed session path. Any future expansion needs its own compatibility decision.

### Bind consent and dispatch

Include the language's own revision in a versioned session preview and approval. Preserve the existing preview and digest at revision zero, including for the other language after migration. For a nonzero revision identify the new preview schema and require new consent. Serialize the revision exactly. Reuse the current private root, source, version, expiry and identity checks. A changed approval invalidates the initial batch before any guest executes. Server and SDK defaults stay unchanged.

Retain the admitted revision with each guarded binding. When admitting work after waiting for a provider, check current policy, revision equality, authority and eligibility through the existing serialized check. Compare against the originally approved revision on every changed policy, including the first check and any transition to an absent file. Never skip the first check because two optional byte caches both look empty. Deny a mismatched revision even when no exclusion remains. Retire the binding through the existing owner so clones, queued requests and later diagnostics cannot revive it. Do not send source to the denied guest or retry on another provider. Keep the control language usable. A call admitted before publication may finish within its existing limits. This does not promise instant cancellation or knowledge of remote events.

### Compatibility and recovery

Use the [private local store assumptions](117-signed-offline-bundle-installation.md#authority-and-threats). All writers must cooperate. A writer that can delete or restore older valid policy bytes can also erase the evidence. After migration use the approved editor. Stop all clients before maintenance or recovery. Preserve the latest complete policy and its counters. Do not lower counters, recreate the file from the exclusion list, delete it to clear choices or share the store with older writers. Retain manual schema 1 compatibility before migration. Explain that manual edits cannot provide this guarantee.

Earlier hosts reject the new document. Require an explicit warning on first migration, including uninstall, and advise upgrading all consumers before approving it. Prove old-reader rejection with an earlier executable. If the new writer regresses, stop using it and retain a compatible reader and the latest policy. Inspect abandoned writes after every writer exits. If the latest valid record is unknown, withhold managed execution and restore independently verified state before obtaining new approvals. Never weaken trust or remove installed files to recover a policy.

See [I376](../iterations/I376-managed-language-revocation.md) for executable checks and release limits. Automated startup, online revocation, general plugin history, deletion of old versions and producer changes remain separate.
