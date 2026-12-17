# I389 Retrieve signed packages through GitHub Releases

Status: Active on merge of #1391

[PLUGIN-002-R](../backlog/active/PLUGIN-002-R-github-releases.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189) covers system-managed GitHub asset downloads in [ADR-138](../decisions/138-github-bundle-delivery.md).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-R GitHub Release transport for approved Bundle requests and single-language downloads |
| Claimed At | 2026-12-17 |
| Source Issue | #1189 |
| Governance Claim PR | #1391 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1391](https://github.com/wjhuang88/talos/pull/1391) requires independent security and API review, applicable checks and a separate maintainer decision. The implementation requires its own review and decision. |
| Implementation PR | Not started |
| Last Updated | 2026-12-17 |
| Handoff / Release Condition | Verify direct and redirected GitHub assets under an independent pin, preserve direct HTTPS and isolate tool permissions. |

## Inventory and dependencies

At `95ebd8f5` the inventory covers 380 iteration files. Keep I164 paused, defer Planned I249 and retain I277, I302 and I318 in Review for visual, Windows and physical keyboard evidence. Keep I324 active with its Git production decision blocked. No additional owner has a Blocked header. Retain I334 with CLI and SDK (#1381), I340 with the provider owner (#1089), I359, I360 and I362 with Computer, and I363 with Git. I388 [#1388](https://github.com/wjhuang88/talos/pull/1388) owns offline native storage. Incorporate its merged CLI baseline before implementation if available. Keep the tool-side 302 decision under [#1389](https://github.com/wjhuang88/talos/issues/1389). No existing owner covers the GitHub transport.

Use [plugin decision 008](https://github.com/wjhuang88/talos-plugins/blob/941a3959c35ffe2ea877bc8a6afad9c96b60e815/docs/decisions/008-github-releases.md) and the existing signed verifier. Start implementation only from the effective claim merge or a later main. A released package is unnecessary for a controlled TLS rehearsal. Production acceptance still requires real signed assets and an independent production pin.

## Deliverable and verification

1. Exercise the [CLI request and acceptance cases](../backlog/active/PLUGIN-002-R-github-releases.md#acceptance) with both signed language candidates. First reproduce rejection of the current asset layout or redirect. Run the complete preview and apply on separate controlled TLS origins. Count requests, validate response budgets and reject alternate destinations. Show the noninteractive system path needs no redirect prompt.
2. Check the resulting selection, signed digest and absence of temporary URL material in output and local state. Verify a warm repeat, an upgrade, cancellation and failure. Recheck ordinary direct HTTPS, mirrors, TUI and quiet startup. Keep fixture keys and transport overrides outside production builds.
3. Update [language downloads](../reference/LANGUAGE-DOWNLOAD.md), [architecture](../reference/ARCHITECTURE.md#plugin-system), both READMEs and owner views. Run pinned formatting, locked affected tests and Clippy, both governance validators, Windows MSVC cross-checks per [local development](../sop/LOCAL-DEV.md), workspace preflight and applicable CI. Require separate independent security and API review and maintainer authorization. Keep #1189 open for [first setup](../backlog/active/PLUGIN-002-I-official-starter-installation.md), official enrollment, publication, regional qualification and cutover.
