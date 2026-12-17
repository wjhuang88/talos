# PLUGIN-002-R Retrieve signed Bundle files from GitHub Releases

Status: Complete

Completion Commit: 807396b4f35f352dae6aba6b59cd9aa9e9e852af

[PLUGIN-002 / #1189](PLUGIN-002-official-bundle-delivery.md) uses [GitHub Releases](https://github.com/wjhuang88/talos-plugins/issues/80) for initial official publication and downloads. The host owns reliable transport and the [future initial setup](PLUGIN-002-I-official-starter-installation.md). Platform selection and mainland coverage move to [plugin #81](https://github.com/wjhuang88/talos-plugins/issues/81).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-R GitHub Release transport for approved Bundle requests and single-language downloads |
| Claimed At | 2026-12-17 |
| Source Issue | #1189 |
| Governance Claim PR | #1391 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1391 review](https://github.com/wjhuang88/talos/pull/1391#issuecomment-7801330406) and [maintainer decision](https://github.com/wjhuang88/talos/pull/1391#issuecomment-7801445573) cover the claim at 95f4be80. [#1396](https://github.com/wjhuang88/talos/pull/1396) passed [independent security and API review](https://github.com/wjhuang88/talos/pull/1396#issuecomment-7802728982), [native CI](https://github.com/wjhuang88/talos/actions/runs/50029697160) and [five Kit jobs](https://github.com/wjhuang88/talos/actions/runs/50029696789). The separate [maintainer decision](https://github.com/wjhuang88/talos/pull/1396#issuecomment-7812067562) covered `104c2bcd`. |
| Implementation PR | #1396 |
| Last Updated | 2026-12-18 |
| Handoff / Release Condition | Verify direct and redirected GitHub assets under an independent pin, preserve direct HTTPS and isolate tool permissions. |

## Outcome

An operator can run `talos bundle download rust --source github --version X.Y.Z --root-sha256 PIN --root STORE`. The host maps the selected ID and exact version to the plugin repository tag. Inspect the stable URL and signed offer, repeat with the reviewed `--approve SHA256` and inspect the inactive selection. Use `python` independently. The application handles a validated GitHub asset redirect automatically. Preserve normal consent for package retrieval and installation. Keep the system download path reusable by first setup without enabling an empty starter set.

## Acceptance

| Given | When | Required result |
|---|---|---|
| One language, release and independently trusted root | Preview on a clean host | Construct the exact immutable tag and fetch flat metadata only. Preserve absent next-root handling. Bind the canonical origin and release to consent. |
| Valid direct assets or one allowed GitHub 302 per request | Approve the unchanged request | Fetch only the selected signed payload. Verify exact bytes and keep it inactive. No tool, redirect prompt or external runtime dependency. Record the stable origin only. |
| An unexpected redirect, malformed route, second redirect, private address, failed TLS or transport limit | Preview or apply | Reject before contacting a disallowed destination. Never disclose temporary URLs. Keep one shared deadline and bounded traffic. |
| A wrong pin, expired or changed release, incompatible target, withdrawal, cancellation or interrupted transfer | Retry or upgrade | Preserve validated trust, prior selections and policy. Require fresh review for changed inputs. Never grant activation. |
| An ordinary source, alternate site, empty starter set or model tool | Existing behavior runs | Preserve direct HTTPS and mirror restrictions. No startup request or new tool permission. |

## Review

The [I389 rehearsal](../../iterations/I389-github-releases.md#local-rehearsal-on-2026-12-17) used signed Rust and Python inputs from [plugin main](https://github.com/wjhuang88/talos-plugins/actions/runs/50021615929). The command accepts `github` or the matching release base. The private panel can use the same route for a reviewed offer. The shipping publisher table is empty. Keep [official publication](https://github.com/wjhuang88/talos-plugins/issues/80), production pins and [first setup](PLUGIN-002-I-official-starter-installation.md) separate.

## Required Reads

Read [ADR-138](../../decisions/138-github-bundle-delivery.md), [single-language delivery](../../decisions/119-language-download.md), [dual sources](../../decisions/129-language-mirror.md), [TUI requests](../../decisions/133-language-request.md), the [publisher mapping](https://github.com/wjhuang88/talos-plugins/blob/941a3959c35ffe2ea877bc8a6afad9c96b60e815/docs/decisions/008-github-releases.md) and [I389](../../iterations/I389-github-releases.md). Keep packaging, publication, production signing, root enrollment, releases, automatic activation, native downloads and first setup behavior outside this implementation. On regression suspend the GitHub route and preserve [offline installation](../../reference/OFFLINE-BUNDLES.md).

## Acceptance on 2026-12-18

[I389](../../iterations/I389-github-releases.md#acceptance-on-2026-12-18) records the [#1396 merge](https://github.com/wjhuang88/talos/commit/807396b4f35f352dae6aba6b59cd9aa9e9e852af). Rust and Python each passed the controlled HTTPS download, inactive installation, repeat, upgrade and offline rollback. [First setup](PLUGIN-002-I-official-starter-installation.md) still has no approved starter. Keep production signing, publication, mainland qualification and source cutover open. Ordinary tool redirects belong to [#1389](https://github.com/wjhuang88/talos/issues/1389).
