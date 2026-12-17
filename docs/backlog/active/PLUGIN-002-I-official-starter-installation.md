# PLUGIN-002-I Official starter installation at first setup

Status: Intake / Unclaimed

[PLUGIN-002 / #1189](PLUGIN-002-official-bundle-delivery.md#official-installation-and-language-demand) tracks automatic retrieval and installation of an approved official starter set during first interactive setup. A user must be able to continue offline or opt out. No iteration, package list, trust root, consent change or installation is approved here.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | PLUGIN-002-I install an approved non-language starter set at first interactive setup |
| Claimed At | Not applicable |
| Source Issue | #1189 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-17 |
| Handoff / Release Condition | Verify a nonempty approved installation, quiet startup, opt-out and recovery. Retain activation and permissions with their host owners. |

## Current gap

The approved set is empty. That means zero requests and zero installations. This is a required control. Successful first-run delivery still needs an eligible nonempty set.

The existing [download selector](../../../crates/talos-plugin/src/signed/download.rs) admits Rust and Python. Both belong to [language demand](PLUGIN-002-H-interactive-language-demand.md). The [TBND reader](../../../crates/talos-plugin/src/archive.rs) checks portable language components and statically inspects native helpers. A non-language starter needs a reviewed component contract shared by the host, Test Kit and packager within the single TBND format. Exclude all language packages, third parties and native helpers.

The [model setup wizard](../../../crates/talos-cli/src/main.rs) and the presence of a model configuration cannot establish whether a user wants starter packages. An empty store can also follow removal. Never infer a new installation from either condition.

## Decisions before activation

The maintainer chose [GitHub Releases](PLUGIN-002-R-github-releases.md) as the first channel for approved startup packages. Talos handles the GitHub asset hop as a system request. No per-hop tool approval applies. Keep the initial fingerprint independent. The [publisher](https://github.com/wjhuang88/talos-plugins/issues/80) owns the signed files. [Additional platforms](https://github.com/wjhuang88/talos-plugins/issues/81) can follow. The approved starter set remains empty.

The [first setup proposal](../../proposals/PLUGIN-002-I-first-setup.md) outlines one review of the selected downloads, recovery across restarts and an empty-set control after uninstall. The decisions below remain open.

1. Name each eligible package and capability, compatible version and target, official publisher, independently authenticated initial root, allowed origins and regional mirrors. Establish a verified non-language profile and a host retrieval path for it. Keep the language allowlist exact. The [plugin repository](https://github.com/wjhuang88/talos-plugins/blob/main/docs/migration.md) owns the actual packages, signatures and independent releases.
2. Specify the interactive setup event, supported host surfaces, per-user scope, what constitutes a completed setup and how existing installations upgrade. Distinguish skip, durable opt-out, exclusion, interrupted setup and explicit retry. Decide how concurrent clients coordinate and how recovery works across host versions before writing persistent state.
3. Decide how the user reviews the set. [ADR-077](../../decisions/077-consented-on-demand-bundle-resolution.md) requires consent bound to each exact identity, version, source and integrity digest. Unattended installation requires a reviewed policy change. A distribution default, an empty configuration or prior use of a different package cannot supply approval.

## Acceptance

| Given | When | Required result |
|---|---|---|
| An empty approved set, offline operation, disabled setup or durable opt-out | The host starts | No starter network requests, installation or prompt. Keep the session usable. |
| Help, version, completion, administration, automation, a non-interactive call or default SDK | A process starts with a fresh home | No starter work. Model and project state cannot select a source or root. |
| A nonempty approved set and a first interactive setup | The applicable consent conditions are met | Automatically fetch and install only eligible missing members. Check signed identity, compatibility, size, digest and freshness. Leave them inactive and preserve unrelated files and permissions. |
| Existing selections, exclusions, a removal record or incomplete inventory | Setup or explicit retry runs | Preserve known choices. Do not treat uncertainty or removal as a fresh installation. Recheck current state before publishing. |
| Two clients start together or restart after interruption | One setup is pending | Coalesce work, bound delays and retries, and report each outcome. No duplicate download or implicit retry of declined items. |
| A mirror is stale, an archive fails verification or a transfer stops | A user continues or retries | Preserve last verified selections and trust history. Keep successful items visible, identify remaining work and support explicit recovery without resetting exclusions. |

## Verification and handoff

Use isolated homes, controlled HTTPS including the GitHub Release hop and valid signed non-language fixtures. Check request paths, counts, payloads, installed digests and status across restarts in `talos-cli` and each participating interactive client. Test cold, warm, simultaneous and interrupted starts, skip, opt-out, retry, upgrade, rollback and uninstall. Compare the default SDK and scripted commands with their previous behavior. Never load a guest or launch a helper as evidence of successful setup. Test activation separately. Keep [mainland network verification](../../proposals/PLUGIN-002-official-delivery-contract.md#mainland-china-delivery-and-fallback) and released-host acceptance open until measured.

On regression withdraw the setup path and preserve private state, opt-out, manual operations and prior installations. Update [README](../../../README.md), [Chinese README](../../../README.zh-CN.md), [local management](../../reference/LOCAL-BUNDLES.md) and the relevant client setup guides when the behavior ships.

## Required Reads

Read the [delivery contract](../../proposals/PLUGIN-002-official-delivery-contract.md#language-demand-and-first-run), [signed installation](../../decisions/117-signed-offline-bundle-installation.md), [TBND](../../decisions/118-tbnd.md), [transport limits](../../decisions/119-language-download.md), [discovery](../../decisions/120-local-bundle-discovery.md), [exclusions](../../decisions/124-bundle-policy.md) and [removal owner](PLUGIN-002-L-managed-bundle-uninstall.md). The host owns setup, consent, identity checks and installation. Keep this task unclaimed until its decisions and separate activation are reviewed.
