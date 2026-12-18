# PLUGIN-002-Y Review a renewed GitHub snapshot in the TUI

Status: Active on merge of #1424

[Official delivery](PLUGIN-002-official-bundle-delivery.md#official-installation-and-language-demand) under [#1189](https://github.com/wjhuang88/talos/issues/1189) needs a route to a renewed index when an operator requests a language in the TUI. [I396](../../iterations/I396-snapshot-download.md) covers only the manual command. At `55c8626e`, [the interactive client](../../../crates/talos-cli/src/bundle/interactive.rs) supplies the package version for both network steps. [Transport](../../../crates/talos-cli/src/bundle/transport.rs) therefore rejects the reviewed 0.3.1 tag for an unchanged 0.3.0 package.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-Y use the reviewed GitHub index tag independently of the approved package version in the TUI |
| Claimed At | 2026-12-19 |
| Source Issue | #1189 |
| Governance Claim PR | #1424 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1424](https://github.com/wjhuang88/talos/pull/1424) proposes the claim and activation together. Require independent technical, security and API review, both validators, applicable CI and a separate maintainer decision before merge. |
| Implementation PR | Not started |
| Last Updated | 2026-12-19 |
| Handoff / Release Condition | Check both languages with renewed metadata and preserve explicit consent, exact package identity and offline defaults. Leave production trust with #1189. |

## Deliverable and acceptance

For a reviewed Rust or Python offer, use the exact GitHub release named by the site during review and installation. Follow [ADR-147](../../decisions/147-tui-snapshots.md) and [I398](../../iterations/I398-tui-snapshots.md). The assignment takes effect on merge of #1424.

- In isolation, both languages can use release 0.3.1 to review an eligible 0.3.0 package. Fetch only metadata during review. A second decision installs only the exact signed archive and leaves it inactive. Check the displayed origin and receipt.
- Reject a wrong owner, repository, ID, noncanonical tag, moving alias or GitHub mirror pair before contact. A withdrawal or missing signed target must stop installation. Preserve matching tags, direct sites and direct mirrors. Keep the explicit release selector requirement for a different tag in the manual command.
- Keep the shipping publisher table empty and ordinary requests offline. Exclude production roots, new dependencies, persistent format or API changes, automatic updates and first setup.

## Required reads

Read [interactive consent](../../decisions/133-language-request.md), [GitHub transport](../../decisions/138-github-bundle-delivery.md), [manual snapshots](../../decisions/145-snapshot-download.md), [language demand](../../../crates/talos-plugin/src/signed/demand.rs), [the operator guide](../../reference/LANGUAGE-DOWNLOAD.md) and [the release handoff](https://github.com/wjhuang88/talos-plugins/blob/a14dd70d239852af68c92fb33faa24aa71080e8b/docs/tasks/github-releases.md). Signing and publication stay with [plugin #80](https://github.com/wjhuang88/talos-plugins/issues/80).
