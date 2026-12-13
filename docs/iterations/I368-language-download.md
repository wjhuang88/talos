# I368 On-demand language package download

Status: Complete

Completion Commit: 1bc2de4309d5f2ab6fa6b70bade4847ed37c637f

The [PLUGIN-002-F owner](../backlog/active/PLUGIN-002-F-language-download.md) holds this assignment. The table mirrors the owner. The reviewed merge of #1300 established this iteration and [ADR-119](../decisions/119-language-download.md).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | PLUGIN-002-F operator-requested HTTPS retrieval and consented inactive installation of one Rust or Python TBND |
| Claimed At | 2026-12-13 |
| Source Issue | #1189 |
| Governance Claim PR | #1300 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested separate language packages on demand. Require independent security and API review, exact-head CI and a separate maintainer decision. No release or automatic activation. |
| Implementation PR | #1302 |
| Last Updated | 2026-12-13 |
| Handoff / Release Condition | Record the single-language wire, user approval and install evidence. Leave official bootstrap, discovery and same-session composition with the named owners. |

## Published baseline

On 2026-12-13 the maintainer requested separate language packages downloaded on demand. Choose the explicit one-language download first. Its observable result is a command that retrieves authenticated metadata, accepts one exact operator decision, downloads only the requested TBND and installs it inactive without model setup. Preserve offline verification and rollback.

At main `21ef9304e264d05707fab87457b591627952f66e`, close I367 against its implementation in #1299. PLUGIN-002-B stays in Review for publication. I249 stays deferred. I277, I302 and I318 retain pending human or platform review. I324 retains its production decision blocker. I334 and I340 keep their runtime and provider assignments. I359, I360 and I362 retain Computer platform and integration acceptance. I363 continues Git approval and I364 retains hosted search contracts. No separate Blocked iteration header or overlapping open implementation was found. Retain #616 for language composition. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) owns independent producer validation.

## Ordered acceptance

1. Test a request for `rust` or `python` with an explicit version, HTTPS source and trusted root. Reuse the host verification and storage code. Add transport only at the application boundary. Check the offline API and persisted data before and after. Document any new public API or persistent format before implementation.
2. Verify one-language payload admission, zero target requests before consent, no reuse across operations or origins, failure on changed local or signed state, correct role rotation, expiry, withdrawal, target and complete-file binding. Reject invalid HTTPS endpoints, disallowed addresses, redirects, partial responses, content encoding, timeout, cancellation, failed certificate validation and oversized data. Check error redaction and bounded request totals.
3. Exercise cold and warm requests, both installation orders, competing operations, interrupted transfer and recovery, retry, upgrade and offline rollback. Record separate request logs and installed file hashes. Ensure the other ID is unchanged. Check unaltered default startup, opt-out and no guest calls. Qualify independently built signed files when available. Keep this slice in Review if those cross-repository checks remain open.
4. Update README, README.zh-CN, operator and installation guides, architecture, related owner documents and derived views. Use the pinned toolchain and locked affected unit, integration, protocol property and CLI tests. Run formatting, strict Clippy, feature and Kit isolation checks, MSVC test compilation following LOCAL-DEV, both governance validators and `./scripts/release_preflight.sh`. Require native CI and independent API and security review of the submitted commit, plus a separate maintainer decision before merge.

## Recovery and exclusions

Disable the explicit online entry point on regression. Preserve offline tools, trust floors, selection records, old stores and immutable TBND bytes. Temporary HTTPS fixtures use disposable authority only. No production keys, automatic startup or activation, language dispatch, new permission, public endpoint, tag, release or source retirement. [The parent](../backlog/active/PLUGIN-002-official-bundle-delivery.md#official-installation-and-language-demand) owns subsequent discovery, first use and first-run delivery. Keep local validation and decisions in the owner before index changes.

## Execution

[The owner](../backlog/active/PLUGIN-002-F-language-download.md#candidate-qualification-on-2026-12-13) records the API, persistence and downgrade plan, exact independent plugin inputs, TLS request counts, file hashes, recovery and local checks. Exercise `talos bundle download --help` and follow the [operator procedure](../reference/LANGUAGE-DOWNLOAD.md). [The first native Windows run](../backlog/active/PLUGIN-002-F-language-download.md#windows-contention-and-independent-versions) failed the competing installation test. The corrected candidate required fresh CI, independent review and a separate maintainer decision. Retain discovery and bootstrap with [the parent](../backlog/active/PLUGIN-002-official-bundle-delivery.md#official-installation-and-language-demand).

## Acceptance and follow-up

[Implementation #1302](https://github.com/wjhuang88/talos/pull/1302) passed all twelve host and five Kit checks on the corrected commit, including native Windows workspace validation. The [owner](../backlog/active/PLUGIN-002-F-language-download.md#acceptance-on-2026-12-13) records local preflight, independent review, the separate maintainer decision, final branch checks and acceptance using both real producer packages. The [operator guide](../reference/LANGUAGE-DOWNLOAD.md) describes the explicit, inactive installation. The published recovery and exclusion rules remain in force. Continue discovery under [PLUGIN-002-G](../backlog/active/PLUGIN-002-G-local-discovery.md) only when its claim is effective.
