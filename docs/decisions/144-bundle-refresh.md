# ADR-144 Explicit signed metadata refresh

Status: Accepted for [PLUGIN-002-V](../backlog/active/PLUGIN-002-V-refresh.md) / [I395](../iterations/I395-bundle-refresh.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189). Effective at [`c0970429`](https://github.com/wjhuang88/talos/commit/c0970429b75ba0769b7d6ec63660859e47275100) through [#1417](https://github.com/wjhuang88/talos/pull/1417).

## Why an operator needs this

[GitHub retrieval](138-github-bundle-delivery.md) ties the tag to a requested install version. A signed release can keep an older payload or withdraw every payload. The [offline experiment](https://github.com/wjhuang88/talos-plugins/blob/12cf990164737da4ea01908e2768f3ae07cac30f/docs/tasks/github-releases.md#renewable-asset-acceptance-on-2026-12-18) showed that a failed install can advance trust. That outcome is hard to distinguish from a failed update. A background check would introduce a new network and consent policy.

## Decision

Add `talos bundle refresh rust --source github --release X.Y.Z --root-sha256 PIN --root STORE` with the corresponding Python choice. The operator supplies the exact release containing the signed snapshot. Treat its canonical three-part version as a locator. Authenticate the repository independently. Keep all existing install and rollback semantics.

1. Restrict the operation to one existing selected language and its known initial root. Check the local evidence and release syntax before network access. Use [ADR-138](138-github-bundle-delivery.md) for the immutable URL, redirects, time and byte limits. Read numbered roots, timestamp, snapshot and targets only. Use the verified [ADR-117](117-signed-offline-bundle-installation.md) history, signature, expiry and replay rules. Require a complete authenticated index. A signed empty index is valid.
2. Give this action its own consent digest. Bind the store, ID, release, stable source, initial fingerprint, prior trust and selection, verified metadata including role versions and hashes, earliest expiry and expected effect on the selected release. Never include temporary URLs. Return a read-only preview. A matching version string alone does not establish eligibility.
3. Recompute before writing and bind the reviewed input to current state under the installation lock. Refuse stale or crossed approvals. On explicit approval preserve monotonic trust progress using the current interruption protocol. No selection, policy, session authority or payload write. A successful withdrawal reports its effect even when no release remains eligible. Local exclusions and session checks still apply. Renewal can restore eligibility under existing policy. Show this consequence before consent.
4. Keep the existing public operation enum and request shapes intact. Add a separate API for refresh. A client using older APIs reads the same persisted trust format. Use no new runtime dependencies.

## Failure and recovery

Reject missing evidence, incompatible roots, expired remote metadata, malformed signatures and redirects outside policy. Before commit, cancellation or failure leaves prior evidence intact. Interruption during approved writes may leave a verified prefix. Inspect status and repeat with a fresh preview. Never roll back the stored trust floor. On regression disable the entry point and preserve local records. Real publisher admission and distribution remain separate decisions.
