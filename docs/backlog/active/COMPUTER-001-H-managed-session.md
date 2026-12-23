# COMPUTER-001-H Managed Computer session

Status: Ready

[Parent](COMPUTER-001-managed-computer-use.md) · [#1192](https://github.com/wjhuang88/talos/issues/1192) · [Producer #10](https://github.com/wjhuang88/talos-plugins/issues/10)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | I411 local Computer TBND, supervised v1 session, explicit host approval, recovery and cross-repository acceptance |
| Claimed At | Not applicable |
| Source Issue | #1192 |
| Governance Claim PR | Pending |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-23 |
| Handoff / Release Condition | Reproduce authorized semantic input and no replay on an isolated Linux desktop. Record separate platform, release and recovery evidence. |

## Delivery

An operator selects a locally built Computer package and application explicitly. Talos runs an authorized session only on demand. SDK hosts may embed the same Rust backend. Reuse the existing managed host, versioned domain and TBND reader. Keep the native code in the plugin repository.

The maintainer selected the Linux end-to-end path for host acceptance on 2026-12-23. The new Windows and macOS interactive receipts and formal release now belong to plugin #10. Windows logoff remains under #1267. This proposal has no effect before merge.
