# ADR-145 Select an immutable GitHub snapshot for a language download

Status: Accepted for [PLUGIN-002-W](../backlog/active/PLUGIN-002-W-snapshot-download.md) / [I396](../iterations/I396-snapshot-download.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189). Effective at `c06713bd` on merge of [#1419](https://github.com/wjhuang88/talos/pull/1419).

## Problem

A [publisher](https://github.com/wjhuang88/talos-plugins/blob/8ed4f6087627e4bf57ad996809bb92d5a633b4d2/docs/decisions/008-github-releases.md#file-mapping) can renew metadata in a new GitHub Release while serving the same TBND. An existing installation can [refresh](144-bundle-refresh.md). For a new installation, [ADR-138](138-github-bundle-delivery.md) couples the requested version to the tag. A release labeled 0.3.1 that retains only package 0.3.0 cannot satisfy either spelling after the original index expires.

On Linux with isolated stores, the I395 CLI at `4019cf7f` accepted 0.3.0 from each renewed local Rust and Python repository. The signed targets did not include 0.3.1. The same client rejected the exact GitHub URL ending in v0.3.1 with `--version 0.3.0` before transport. The CLI had no separate release option. The [I395 fixture](../iterations/I395-bundle-refresh.md#local-rehearsal) used disposable roots.

## Decision

Extend the explicit CLI `bundle download` command with optional `--release X.Y.Z` when `--source github` is supplied. The release locates a snapshot for one selected language. The required `--version` names the exact target within it. Validate both as canonical unsigned decimal triplets before network access. Without `--release` preserve the existing same-version rule. Continue to require that rule for directly entered GitHub URLs. Reject other sources and mirrors when a locator is explicit.

Construct one [stable base](../../crates/talos-plugin/src/signed/download.rs) from the language and release. Use the [existing transport](../../crates/talos-cli/src/bundle/transport.rs) for that precise tag and asset hop. Pass the stable base and the requested package version to the existing [ADR-119](119-language-download.md) verifier. Keep its preview and receipt format. The source already binds the tag and the requested action binds the version. Changing either invalidates the previous approval. Preserve the actual origin in the receipt under the existing cache rules.

No tag lookup, version inference, automatic update, activation, publisher enrollment, alternate routing, TUI offer or installer API change. Keep [ADR-117](117-signed-offline-bundle-installation.md) freshness, rollback and immutable identity checks. Older clients can still install from a verified restored repository offline. This choice adds no runtime dependencies.

## Recovery

An index can withdraw an older target, including all targets. Preserve existing blocked-download semantics and never fetch an absent payload. For withdrawal on an installed language use `bundle refresh`. A new store has no local history to rule out an older unexpired signed index. Obtain the current locator independently. If the new option regresses, suspend its use and retain trust progress. Do not restore old metadata or overwrite a published tag.
