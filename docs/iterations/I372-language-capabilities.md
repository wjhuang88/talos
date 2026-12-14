# I372 Inspect local language capabilities

Status: Complete

Completion Commit: 725841d7ad3783e97f44291da6937ae2a99e6461

[LANG-004-C](../backlog/active/LANG-004-C-language-capabilities.md) under #616 owns this work. [Claim #1314](https://github.com/wjhuang88/talos/pull/1314) established this assignment, activation and [ADR-123](../decisions/123-language-capabilities.md) on main at `c6463938`.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | LANG-004-C shared language identities and read-only build capabilities for CLI diagnostics |
| Claimed At | 2026-12-14 |
| Source Issue | #616 |
| Governance Claim PR | #1314 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Claim #1314](https://github.com/wjhuang88/talos/pull/1314) took effect at c6463938. [Implementation #1315](https://github.com/wjhuang88/talos/pull/1315) passed [independent security and API review](https://github.com/wjhuang88/talos/pull/1315#issuecomment-7690315264) and [CI](https://github.com/wjhuang88/talos/actions/runs/49230678960). The [separate maintainer decision](https://github.com/wjhuang88/talos/pull/1315#issuecomment-7690969204) applied only to 9dff1be1. |
| Implementation PR | #1315 |
| Last Updated | 2026-12-14 |
| Handoff / Release Condition | Prove parity of existing language inputs and show local capabilities without executing a guest. Keep first use, managed state and trust with #1189. |

## Selection and dependencies

On main `faa9a16dabd3bf76466dcf1bd426a297ef806369` on 2026-12-14, [I370](I370-explicit-language-routing.md#acceptance-on-2026-12-14) supplies explicit selection. [I371](I371-cli-language-routing.md#acceptance-on-2026-12-14) met its CLI acceptance with #1313. Record that closure before selecting the next child. [CODE-003-A](../backlog/active/CODE-003-A-code-intelligence-contract-characterization.md) stays Ready and unclaimed. Keep its tool characterization distinct from this build inventory.

Retain I164 paused and I249 Planned and deferred. Keep I277, I302 and I318 in Review for visual, Windows and physical evidence. I324 remains decision-blocked. No other Blocked iteration header was found. Retain I334's CLI and SDK work with #1306, I340's provider work with #1089, I359, I360 and I362 with Computer, I363 with Git approvals and I364 with #1293. No open PR or effective assignment covers this language inventory. Keep [PLUGIN-002-B](../backlog/active/PLUGIN-002-B-testkit-distribution.md) in Review for the deferred release. Plugin builds and distribution stay with their receiving owners.

## Ordered delivery

1. Repeat the [baseline and acceptance cases](../backlog/active/LANG-004-C-language-capabilities.md#observed-baseline) in an independent consumer. Confirm the missing diagnostics subcommand on main. Verify the existing file, alias, fence, manifest and package boundaries before consolidating metadata.
2. Use the same `talos-text` facts for existing lookups and the build inventory. Preserve `talos-plugin` ownership of download eligibility. Deliver `talos diagnostics languages` and `talos diagnostics languages --json` before application startup. Compare the two outputs, check an isolated home and exercise actual operations separately.
3. Update [README](../../README.md), [Chinese README](../../README.zh-CN.md), [distribution](../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md), [architecture](../reference/ARCHITECTURE.md), the owner, this iteration and the derived records. Record the observed support limits and leave #616 and #1189 open.

## Validation and recovery

Use the pinned Rust toolchain and tracked lockfile. Run `cargo fmt --all -- --check`, locked tests and strict Clippy for text, plugin, CLI, tools, runtime and TUI. Check the no-default text and plugin builds, WASM-only plugin, the independent SDK and ABI 2 consumers, `bash scripts/validate_language_plugins.sh` and Windows MSVC test compilation per [LOCAL-DEV](../sop/LOCAL-DEV.md). Run both governance validators and `./scripts/release_preflight.sh`. Require independent security and API review on the submitted revision, native CI, the applicable five-platform Test Kit builds and download verification, and a separate maintainer merge decision.

Stop on an altered existing route, schema regression, unwarranted capability claim or diagnostic side effect. Revert the inventory and lookup changes together, preserving I370 and I371, installed files, explicit inputs, trust and user choices. No first-use prompt, managed activation, parser retirement, new permission, production key or release.

## Review on 2026-12-14

The [owner record](../backlog/active/LANG-004-C-language-capabilities.md#candidate-validation-on-2026-12-14) covers lookup parity, real operations, read-only CLI results, installation isolation, explicit routing and withdrawal. The [distribution guide](../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#inspect-this-build) explains report limits. Keep #616 and #1189 open through the remaining work. Await independent review, native checks, five-platform Kit downloads and a separate maintainer decision.

## Acceptance on 2026-12-14

[Implementation #1315](https://github.com/wjhuang88/talos/pull/1315) delivered both diagnostic formats at `725841d7`. The [owner](../backlog/active/LANG-004-C-language-capabilities.md#acceptance-on-2026-12-14) records lookup parity, workspace and native checks, independent review, downloaded Kit qualification and the final merge decision. Keep #616 and #1189 open. A user still needs an explicit directory to select a guest.
