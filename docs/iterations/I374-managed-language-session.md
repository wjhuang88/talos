# I374 Use installed Rust and Python in one session

Status: Complete

Completion Commit: a7e654679054986ecb16bab7eeb6fd1f04b9a059

[PLUGIN-002-K](../backlog/active/PLUGIN-002-K-managed-language-session.md) under #1189 owns explicit session use of installed language Bundles. The assignment, activation and [ADR-125](../decisions/125-managed-language-session.md) took effect together on main at `b5faf6b0` through [#1318](https://github.com/wjhuang88/talos/pull/1318).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-K explicit session use of separately installed Rust and Python Bundles with version binding and local revocation |
| Claimed At | 2026-12-14 |
| Source Issue | #1189 |
| Governance Claim PR | #1318 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Claim #1318](https://github.com/wjhuang88/talos/pull/1318) took effect at b5faf6b0. [Implementation #1320](https://github.com/wjhuang88/talos/pull/1320) passed [independent security and API review](https://github.com/wjhuang88/talos/pull/1320#issuecomment-7700171852) and [CI](https://github.com/wjhuang88/talos/actions/runs/49295007652). The [separate maintainer decision](https://github.com/wjhuang88/talos/pull/1320#issuecomment-7701858908) applied only to 3b8367d6. |
| Implementation PR | #1320 |
| Last Updated | 2026-12-14 |
| Handoff / Release Condition | Verify actual dispatch in one authorized session, denial and retirement, upgrades and rollback. Keep default installation, deletion, production trust and publication with #1189. |

## Selection and dependencies

On main `1ae574ee697d1a078a8728445161dd405296df9e`, [I373](I373-bundle-policy.md#acceptance-on-2026-12-14) met its acceptance through #1317. Record its closure first. Select K from the [remaining stage 3 work](../backlog/active/PLUGIN-002-official-bundle-delivery.md#remaining-stage-3-ownership). The [observed gap](../backlog/active/PLUGIN-002-K-managed-language-session.md#observed-baseline) is reproducible with the signed candidate, local discovery, exclusions and the I370–I371 router already on main. Keep B in Review for the deferred Kit publication. H and I require source, trust and consent decisions. LANG-004-D requires qualified availability and a distribution decision.

Keep I164 paused, I249 Planned and deferred, and I277, I302 and I318 in Review for visual, Windows and physical evidence. Keep I324's production change blocked. No other Blocked status header was found. I334 retains CLI and SDK parity under #1306. I340 retains provider authorization under #1089. Keep I359, I360 and I362 with Computer, I363 with Git approval and I364 with #1293. The three open PRs at selection did not claim managed language activation. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) retains independent production and publication.

## Ordered delivery

1. Reproduce the [baseline](../backlog/active/PLUGIN-002-K-managed-language-session.md#observed-baseline) on the effective target. Establish failing tests for the explicit preview, stale consent, ineligible packages and guest dispatch. Reuse the existing signature, TBND, discovery and policy checks. Test the public binding from an independent Rust consumer.
2. Connect the approved, version-bound providers to the existing registries, router and runtime handoff. Deliver `talos bundle session <rust|python> [--root PATH]` and repeatable `--use-language NAME=SHA256` with optional `--bundle-root PATH`. Verify [the full acceptance matrix](../backlog/active/PLUGIN-002-K-managed-language-session.md#acceptance) with two isolated homes, an offline store, the two real guests, distinct version fixtures and a loopback model. Confirm actual admission, dispatch counts, denial, retirement and local diagnostics across consumers.
3. Update [README](../../README.md), [Chinese README](../../README.zh-CN.md), [language distribution](../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md), [local Bundles](../reference/LOCAL-BUNDLES.md), [offline installation](../reference/OFFLINE-BUNDLES.md), [architecture](../reference/ARCHITECTURE.md), both owners and derived records. Document the lifetime and limitations of each approval. Record the exact producer and host revisions, input hashes, command outcomes and remaining work in #1189 and #616.

## Validation and recovery

Use the pinned toolchain and tracked lockfile. Run formatting, locked plugin and CLI tests, reduced feature builds, strict Clippy, [MSVC test compilation](../sop/LOCAL-DEV.md), both governance validators and `./scripts/release_preflight.sh`. Record native CI, five standalone Kit jobs and downloaded file verification. Require independent security and API review and a separate maintainer decision for the exact implementation. Treat fixture results, installed candidate results and released-byte acceptance separately.

Stop on any unintended guest execution, cross-language input, authority change, missed observed exclusion, stale publication or protocol regression. Withdraw managed admission and retain the evidence. Keep the existing stores, fallback behavior, explicit loading and all release gates. No startup install, automatic activation, production key, native execution, durable cleanup, grammar migration, Desktop or embedded runtime activation or release.

## Review on 2026-12-14

The [implementation report](../backlog/active/PLUGIN-002-K-managed-language-session.md#review-on-2026-12-14) separates control results, live dispatch, retirement and signed candidate inputs. Baseline CLI parsing rejected the new arguments, and the binding tests initially had no session API. The candidate covers the preview, explicit choices, local revocation and version-specific diagnostics. Reduced builds exposed a lifecycle test using a context method without its required code-intelligence feature. Keep activation and withdrawal checks in the WASM-only build and test shared contexts where available.

The first local preflight failed when the Git daemon fixture refused the connection. The isolated workspace test and a full preflight rerun passed. In the terminal harness, fixed delays sometimes advanced before inspection or transition finished. Repeated the five configurations and the upgrade sequence with waits for the actual local result, rollback or new session. The [review record](../backlog/active/PLUGIN-002-K-managed-language-session.md#review-on-2026-12-14) covers the policy snapshot, source limit and early route checks.

The claim merge's macOS local-storage test reproduced the [separate SDK issue](https://github.com/wjhuang88/talos/issues/1305#issuecomment-7698709035). [Attempt 2 passed all 12 jobs](https://github.com/wjhuang88/talos/issues/1305#issuecomment-7699692308). Retain the first failure and keep the root cause with #1305. Record the exact implementation commit, final local validation, producer hashes, native jobs, downloaded Kit evidence, independent reviews and maintainer decision on the implementation PR and linked issues. #1189 and #616 stay open.

## Acceptance on 2026-12-14

[Implementation #1320](https://github.com/wjhuang88/talos/pull/1320) delivered explicit use of installed Rust and Python in one invocation at `a7e65467`. The [owner](../backlog/active/PLUGIN-002-K-managed-language-session.md#acceptance-on-2026-12-14) records local preflight, independent review, the exact maintainer decision, native CI, downloaded Kit checks and [consumer evidence](https://github.com/wjhuang88/talos/issues/616#issuecomment-7701983053). A retired binding stays retired after clear. The current policy cannot report a transient exclusion between observations. Keep production trust, startup behavior, uninstall, cleanup and release with the parent.
