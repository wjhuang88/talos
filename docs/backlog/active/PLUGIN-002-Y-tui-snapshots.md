# PLUGIN-002-Y Review a renewed GitHub snapshot in the TUI

Status: Complete

Completion Commit: 413149d4f4c2dbaf3c3372256131c9ddf0b0473f

[Official delivery](PLUGIN-002-official-bundle-delivery.md#official-installation-and-language-demand) under [#1189](https://github.com/wjhuang88/talos/issues/1189) needs a route to a renewed index when an operator requests a language in the TUI. [I396](../../iterations/I396-snapshot-download.md) covers only the manual command. At `55c8626e`, [the interactive client](../../../crates/talos-cli/src/bundle/interactive.rs) supplies the package version for both network steps. [Transport](../../../crates/talos-cli/src/bundle/transport.rs) therefore rejects the reviewed 0.3.1 tag for an unchanged 0.3.0 package.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-Y use the reviewed GitHub index tag independently of the approved package version in the TUI |
| Claimed At | 2026-12-19 |
| Source Issue | #1189 |
| Governance Claim PR | #1424 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1424](https://github.com/wjhuang88/talos/pull/1424) established the claim and activation at `5b58ac70`. [#1425](https://github.com/wjhuang88/talos/pull/1425) records the independent technical, security and API review of `0c6a798c` and the maintainer decision after all 12 checks passed. |
| Implementation PR | #1425 |
| Last Updated | 2026-12-19 |
| Handoff / Release Condition | Check both languages with renewed metadata and preserve explicit consent, exact package identity and offline defaults. Leave production trust with #1189. |

## Deliverable and acceptance

For a reviewed Rust or Python offer, use the exact GitHub release named by the site during review and installation. Follow [ADR-147](../../decisions/147-tui-snapshots.md) and [I398](../../iterations/I398-tui-snapshots.md). The assignment took effect on merge of #1424.

- In isolation, both languages can use release 0.3.1 to review an eligible 0.3.0 package. Fetch only metadata during review. A second decision installs only the exact signed archive and leaves it inactive. Check the displayed origin and receipt.
- Reject a wrong owner, repository, ID, noncanonical tag, moving alias or GitHub mirror pair before contact. A withdrawal or missing signed target must stop installation. Preserve matching tags, direct sites and direct mirrors. Keep the explicit release selector requirement for a different tag in the manual command.
- Keep the shipping publisher table empty and ordinary requests offline. Exclude production roots, new dependencies, persistent format or API changes, automatic updates and first setup.

## Required reads

Read [interactive consent](../../decisions/133-language-request.md), [GitHub transport](../../decisions/138-github-bundle-delivery.md), [manual snapshots](../../decisions/145-snapshot-download.md), [language demand](../../../crates/talos-plugin/src/signed/demand.rs), [the operator guide](../../reference/LANGUAGE-DOWNLOAD.md) and [the release handoff](https://github.com/wjhuang88/talos-plugins/blob/a14dd70d239852af68c92fb33faa24aa71080e8b/docs/tasks/github-releases.md). Signing and publication stay with [plugin #80](https://github.com/wjhuang88/talos-plugins/issues/80).

## Candidate verification

The [interactive rehearsal](../../iterations/I398-tui-snapshots.md#local-rehearsal) used the same 0.3.0 Rust and Python packages under an approved test URL ending in 0.3.1. The panel displayed the exact ID, package version and site before contact. A signed withdrawal before review or between review and installation stopped the request without fetching the archive. The [operator guide](../../reference/LANGUAGE-DOWNLOAD.md#ask-in-the-tui) explains which version each field identifies. The current publisher table is empty.

## Delivery evidence

The [implementation](https://github.com/wjhuang88/talos/commit/0c6a798cb19e76bcf9adcdd3ad470190056f2c0a) merged in [#1425](https://github.com/wjhuang88/talos/pull/1425) at [`413149d4`](https://github.com/wjhuang88/talos/commit/413149d4f4c2dbaf3c3372256131c9ddf0b0473f). [I398](../../iterations/I398-tui-snapshots.md#acceptance-on-2026-12-19) records the tests and review. See [the operator guide](../../reference/LANGUAGE-DOWNLOAD.md#ask-in-the-tui). Keep [#1189](https://github.com/wjhuang88/talos/issues/1189) open for production trust and released downloads.
