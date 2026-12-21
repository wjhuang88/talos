# PLUGIN-003 Publisher trust and signing

Status: Deferred / Unclaimed

Source: [GitHub Issue #1447](https://github.com/wjhuang88/talos/issues/1447)

The maintainer deferred this work on 2026-12-21. Keep the existing signed installer, publisher checks, enrollment, saved approvals, history, revocation, renewal and tests as prior work. [I404](../../iterations/I404-signed-store-locks.md) remains unfinished in [draft #1445](https://github.com/wjhuang88/talos/pull/1445). [Plugin #80](https://github.com/wjhuang88/talos-plugins/issues/80) holds the author and release tooling. Keep the two public 0.3.0 previews unchanged. See the [existing rules](../../reference/OFFLINE-BUNDLES.md) and [publisher review](../../decisions/150-preview-publisher-review.md) for those clients. Grant and metadata expiry continue to apply there.

To resume, agree a separate scope with the maintainer and review the retained code, migration, key custody, recovery and withdrawal requirements. Test compatibility, expiry, rotation and recovery in isolation before any decision to enable production trust. A direct download must never confer publisher status. No key operations, publication or activation are scheduled here. Additional distribution platforms stay in [plugin #81](https://github.com/wjhuang88/talos-plugins/issues/81).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Independent publisher trust and signing review |
| Claimed At | Not applicable |
| Source Issue | #1447 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-21 |
| Handoff / Release Condition | Wait for a separate decision and effective claim. |
