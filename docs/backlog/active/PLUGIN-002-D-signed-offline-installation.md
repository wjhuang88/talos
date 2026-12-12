# PLUGIN-002-D Signed offline Bundle installation

Status: In Progress upon #1292 merge. [I366](../../iterations/I366-signed-offline-installation.md) is the next stage 2 host deliverable under [PLUGIN-002 / #1189](PLUGIN-002-official-bundle-delivery.md).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | PLUGIN-002-D signed offline Bundle verification, consented installation and rollback for portable language archives |
| Claimed At | 2026-12-12 |
| Source Issue | #1189 |
| Governance Claim PR | #1292 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer selected candidate development and permits a higher Rust minimum. Require independent security and API review, exact-head CI and a separate merge decision. No publication. |
| Implementation PR | Not started |
| Last Updated | 2026-12-12 |
| Handoff / Release Condition | Record installed offline candidate evidence, trust and recovery tests. Return online transport, production keys, activation and discovery to the parent. |

## Deliverable

Use [ADR-117](../../decisions/117-signed-offline-bundle-installation.md) to verify independently pinned local repository metadata, select a signed release for this host, import its intact portable ZIP into a private user directory and explicitly return to the previous eligible version. Provide read-only verification and status plus consented install and rollback commands. Require a shared host library with bounded inputs, typed failures and no guest execution. Preserve directory loading, explicit resolution and existing state.

[Plugin task #26](https://github.com/wjhuang88/talos-plugins/issues/26) owns independent signed test output. Pin the reviewed decision there. Test identical producer bytes in both repositories and record the source revisions, initial public root digest, ZIP digests and checks. Keep disposable keys outside production trust. The published executable and fixed consumer digest stay with [B](PLUGIN-002-B-testkit-distribution.md).

## Boundaries

Do not enable online access, automatic startup, tool dispatch, new grants, native activation, publication or source removal. The [regional route](../../proposals/PLUGIN-002-official-delivery-contract.md#mainland-china-delivery-and-fallback) must later use the same signed identity and verification rules. Keep the three-carrier field tests, signed official releases, #616 multi-language composition, Browser #452 and Computer #1192 in their existing scopes. The parent owns separate HTTPS transport and offline discovery decisions.
