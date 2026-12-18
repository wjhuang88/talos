# I396 Install a language from an exact GitHub snapshot

Status: Active on merge of #1419

[PLUGIN-002-W](../backlog/active/PLUGIN-002-W-snapshot-download.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) covers [ADR-145](../decisions/145-snapshot-download.md). Claim, activation and decision become effective together on the reviewed merge.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-W select a signed GitHub snapshot independently of the requested language version |
| Claimed At | 2026-12-18 |
| Source Issue | #1189 |
| Governance Claim PR | #1419 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Require independent technical, security and API review of the final commit, both validators, applicable CI and a separate maintainer decision for each PR. |
| Implementation PR | Not started |
| Last Updated | 2026-12-18 |
| Handoff / Release Condition | Verify both languages against renewed snapshots in empty stores and preserve original download behavior. Production trust and publication remain under #1189. |

## Inventory and dependencies

At `46ee39e0`, the inventory covers 387 numbered iterations. Retain I164 paused and defer Planned I249. Keep I277, I302 and I318 in Review for visual, Windows and physical keyboard evidence. Keep I324 active with the Git decision blocked. No other Blocked header surfaced. Keep I334 under #1381 for SDK parity and I340 under #1089 for provider authorization. Computer work stays with I359, I360 and I362. I363 retains Git approval. [I395](I395-bundle-refresh.md) delivered installed metadata refresh and closes here against prior implementation evidence. No existing owner covers a separate GitHub Release locator on first download.

Follow the [roadmap](../roadmap/IMPLEMENTATION-ROADMAP.md) and [the release mapping](https://github.com/wjhuang88/talos-plugins/blob/8ed4f6087627e4bf57ad996809bb92d5a633b4d2/docs/decisions/008-github-releases.md). Depend on the verified [GitHub transport](I389-github-releases.md) and the shared GitHub base constructor in I395. Recheck the current target and open PRs before implementation.

## Deliverable and validation

1. Extend only the explicit CLI download path. Add the optional GitHub locator in [the Story](../backlog/active/PLUGIN-002-W-snapshot-download.md#deliverable). Verify both versions before any request. Preserve direct URL checks, alternate site policy, the release asset redirect and existing approval and installation semantics. Document the command in CLI help, both READMEs and [the download guide](../reference/LANGUAGE-DOWNLOAD.md).
2. Run the locked CLI tests. Exercise preview, inactive installation, receipt, offline status, retry, stale or crossed approval, invalid inputs and withdrawal for independent Rust and Python test repositories. Check the requested names and absence of unintended payloads through the existing two-origin TLS harness. Compare selected bytes with a pinned producer record.
3. Run pinned format, strict Clippy, both governance checks, `./scripts/release_preflight.sh`, applicable CI and independent technical, security and API review. Verify the merge tree and report release limits. On regression use restored signed repositories offline, retain exclusions and trust history, and withdraw the option. Keep [production delivery](https://github.com/wjhuang88/talos-plugins/issues/80) separate.
