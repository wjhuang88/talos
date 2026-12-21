# ADR-153 Use GitHub Releases directly for plugin migration

Status: Proposed for [I406](../iterations/I406-direct-releases.md). Effective upon independent review and merge of [#1448](https://github.com/wjhuang88/talos/pull/1448).

## Decision on 2026-12-21

The maintainer wants [#1189](https://github.com/wjhuang88/talos/issues/1189) to deliver usable plugins now. The two existing [public previews](https://github.com/wjhuang88/talos-plugins/blob/5cb96f91d93e603fd84ef476d44d6262049ab121/docs/releases/language-0.3.0.md) already contain standalone TBND files. Use versioned GitHub Release URLs for explicit on-demand installation. Fetch only the requested portable archive, with the existing system HTTPS redirect, time and size limits. No external downloader or interpreter. Do not resolve a moving latest release, request separate metadata or require keys, signatures, publisher recognition or a new trust mechanism.

Keep the [TBND format checks](118-tbnd.md), exact bundle, language, version, target and ABI checks, resource bounds, permissions and WASM isolation. Internal consistency cannot authenticate a publisher. The direct path relies on GitHub delivery and the user's local profile. A compromised source can supply a different valid guest. There is no signed freshness, withdrawal or automatic update guarantee. Do not run downloaded native executables. Report the source and this limitation to users.

Persist each explicit choice independently of the signed store. Validate before switching, preserve the previous usable choice on failure, and recheck local files on offline restart. Defer guest initialization until use. Explicit session selections and the saved-language opt-out skip automatic loading. On ordinary startup a direct selection takes precedence over a saved signed choice of the same language. Report a broken direct file without silently trying the other source. Removing a direct selection leaves independent saved choices in place. A signed command never retries via direct download. Do not import old grants, resurrect a disabled package on startup, convert a direct package to a trusted one or change existing signed clients.

## Scope and recovery

For this migration the [current owner](../backlog/active/PLUGIN-002-official-bundle-delivery.md#current-migration-scope) supersedes earlier requirements for signed releases, a second public release and platform qualification. Use ordinary packages for replacement and rollback evidence. Keep the [signed work](../backlog/active/PLUGIN-003-publisher-trust.md) and [other channels](https://github.com/wjhuang88/talos-plugins/issues/81) deferred. No tag, publication, service change or key access. Revert a failed cutover through review and preserve user data.
