# PLUGIN-002-W Download a language from a renewed GitHub snapshot

Status: Complete

Completion Commit: 4862e234e67c4d01938b4e3e43d5fabf6cf12089

[Official delivery](PLUGIN-002-official-bundle-delivery.md#official-installation-and-language-demand) under [#1189](https://github.com/wjhuang88/talos/issues/1189) needs a first installation after the original release metadata expires. A publisher can renew the index without changing the eligible package version. [I395](../../iterations/I395-bundle-refresh.md) requires an installed selection. Use a separate download option for this case.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-W select a signed GitHub snapshot independently of the requested language version |
| Claimed At | 2026-12-18 |
| Source Issue | #1189 |
| Governance Claim PR | #1419 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1419](https://github.com/wjhuang88/talos/pull/1419) established the claim at `c06713bd`. [#1420](https://github.com/wjhuang88/talos/pull/1420) records independent technical, security and API review of `1f5b2a43` and the separate maintainer decision after all 12 checks passed. |
| Implementation PR | #1420 |
| Last Updated | 2026-12-18 |
| Handoff / Release Condition | Verify both languages against renewed snapshots in empty stores and preserve original download behavior. Production trust and publication remain under #1189. |

## Deliverable

Run `talos bundle download rust --source github --release 0.3.1 --version 0.3.0 --root-sha256 PIN --root STORE` against a test snapshot containing the exact reviewed 0.3.0 archive. Review the authenticated preview and approve that one installation. Use the same procedure independently for Python. See [ADR-145](../../decisions/145-snapshot-download.md). This change belongs to `talos-cli`. Reuse the published signed package contract and installer in `talos-plugin`.

## Acceptance

| Given | When | Required result |
|---|---|---|
| An empty store and a newer signed snapshot retaining one older language version | Review the explicit tag and version | Contact only the specified GitHub tag and approved asset host. Show the stable source and exact requested target. Write nothing and fetch no payload. |
| An unchanged approved preview | Install and restart | Verify the signed target and store the requested version inactive. The receipt records the supplying release URL. Check offline status. Retain any other language. |
| A different tag serving identical bytes, a changed target, trust state or destination | Reuse the original approval | Refuse without fetching a new archive or applying an unreviewed change. |
| An invalid locator, conflicting source, mirror or invalid version | Ask for a preview | Reject before contact. Keep the existing same-version behavior for omitted locators and strict validation of direct URLs. |
| Withdrawn, expired, stale or invalid evidence | Try to retrieve a version | Keep existing verification and trust progress rules. Never fetch a withdrawn payload or silently pick another version. |

## Verification and handoff

Read [I396](../../iterations/I396-snapshot-download.md), [ADR-138](../../decisions/138-github-bundle-delivery.md), [ADR-119](../../decisions/119-language-download.md), [ADR-144](../../decisions/144-bundle-refresh.md), [the transport harness](../../../crates/talos-cli/src/bundle/transport/tests/github.rs) and [the operator procedure](../../reference/LANGUAGE-DOWNLOAD.md). Verify both languages in isolated stores over controlled HTTPS. Update CLI help, both READMEs and the operator reference. Keep the published host API, receipt format, trust policy, TUI configuration, first setup and automatic activation out of scope. The [plugin release owner](https://github.com/wjhuang88/talos-plugins/issues/80) owns signed public files. Real publication and removal of the old producer remain with #1189.

## Candidate verification

The [CLI rehearsal](../../iterations/I396-snapshot-download.md#local-rehearsal) exercised the explicit release with pinned Rust and Python artifacts. The new option selects the index only. A signed index with a different target or no targets cannot supply the requested version. The published preview still needs a matching tag or [offline installation](../../reference/OFFLINE-BUNDLES.md#verify-and-install).

## Delivery evidence

The [implementation](https://github.com/wjhuang88/talos/commit/1f5b2a430d04eaf57cbd77ef0caeb46be894d13f) merged in [#1420](https://github.com/wjhuang88/talos/pull/1420) at [`4862e234`](https://github.com/wjhuang88/talos/commit/4862e234e67c4d01938b4e3e43d5fabf6cf12089). [I396](../../iterations/I396-snapshot-download.md#acceptance-on-2026-12-18) records the two-language rehearsal and the installed CLI limits. Keep [#1189](https://github.com/wjhuang88/talos/issues/1189) open for released-host acceptance with [plugin #80](https://github.com/wjhuang88/talos-plugins/issues/80).
