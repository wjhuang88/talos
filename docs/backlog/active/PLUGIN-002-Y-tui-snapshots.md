# PLUGIN-002-Y Review a renewed GitHub snapshot in the TUI

Status: Intake / Unclaimed

[Official delivery](PLUGIN-002-official-bundle-delivery.md#official-installation-and-language-demand) under [#1189](https://github.com/wjhuang88/talos/issues/1189) needs a route to a renewed index when an operator requests a language in the TUI. [I396](../../iterations/I396-snapshot-download.md) covers only the manual command. At `55c8626e`, [the interactive client](../../../crates/talos-cli/src/bundle/interactive.rs) supplies the package version for both network steps. [Transport](../../../crates/talos-cli/src/bundle/transport.rs) therefore rejects the reviewed 0.3.1 tag for an unchanged 0.3.0 package.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | None |
| Executing Agent | None |
| Work Slice | PLUGIN-002-Y use the reviewed GitHub index tag independently of the approved package version in the TUI |
| Claimed At | None |
| Source Issue | #1189 |
| Governance Claim PR | Pending |
| Authorization Mode | None |
| Authorization Evidence | Awaiting proposal |
| Implementation PR | Not started |
| Last Updated | 2026-12-19 |
| Handoff / Release Condition | Check both languages with renewed metadata and preserve explicit consent, exact package identity and offline defaults. Leave production trust with #1189. |
