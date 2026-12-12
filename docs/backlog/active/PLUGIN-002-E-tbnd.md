# PLUGIN-002-E Single TBND distribution format

Status: In Progress upon #1297 merge for [I367](../../iterations/I367-tbnd.md) under [PLUGIN-002 / #1189](PLUGIN-002-official-bundle-delivery.md). Ownership and activation require a finalized governance merge.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | PLUGIN-002-E single TBND file format for host validation, signed installation, rollback and standalone Kit |
| Claimed At | 2026-12-13 |
| Source Issue | #1189 |
| Governance Claim PR | #1297 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer chose .tbnd and direct replacement. Require independent API and security review, exact-head checks and a separate merge decision. No release. |
| Implementation PR | Not started |
| Last Updated | 2026-12-13 |
| Handoff / Release Condition | Record both candidate commits, digests and host verification. Retain published Kit consumption, discovery, online transport and activation with their existing owners. |

## Operator and author outcome

The maintainer chose `.tbnd` for a recognizable file with readable metadata and asked to replace the pre-release ZIP candidate in one step. The main repository owns the [wire decision](../../decisions/118-tbnd.md), reader, signed local admission, stored file and standalone Test Kit. [Plugin #31](https://github.com/wjhuang88/talos-plugins/issues/31) owns its independent encoder, publisher, author checks and candidate CI. Each side works from the same reviewed document revision and immutable artifacts. No sibling source dependency.

## Required reads and dependencies

Read [ADR-116](../../decisions/116-portable-language-archives.md), [ADR-117](../../decisions/117-signed-offline-bundle-installation.md), [ADR-118](../../decisions/118-tbnd.md), [I366](../../iterations/I366-signed-offline-installation.md), the [Kit distribution owner](PLUGIN-002-B-testkit-distribution.md) and [offline guide](../../reference/OFFLINE-BUNDLES.md). The unpublished I365 and I366 candidates established the checks being carried over. The package format is a breaking input change before the first release. Preserve public Rust signatures. Preserve explicit schema 1 developer directories and do not introduce a second file format.

## Acceptance

Given a fresh host and a signed two-language TBND repository, the operator can verify, approve, install, inspect, upgrade, repeat and explicitly roll back once. The standalone Kit accepts the same bytes with both providers in either declaration order. Every consumer rejects naked ZIP and renamed ZIP, unsupported versions, malformed lengths, ambiguous manifests, corrupt or excess data and signature substitutions. Old test stores remain untouched. Qualify actual producer and consumer bytes on [I367's checklist](../../iterations/I367-tbnd.md#ordered-acceptance).

This scope includes `talos-plugin`, `talos-plugin-testkit`, `talos-cli`, packaging and release validation scripts, affected CI and documentation. Keep formal Kit publication and digest pinning with B, session composition with [#616](https://github.com/wjhuang88/talos/issues/616), and online distribution, mainland carrier measurements, discovery and official cutover with the parent. No activation, grant, process carrier, native backend, deleted producer, production key, tag or release.
