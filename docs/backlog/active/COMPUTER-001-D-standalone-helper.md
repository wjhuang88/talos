# COMPUTER-001-D Standalone desktop helper incubation

Status: Complete

Completion Commit: 294d0e7d94175bbdf05c88fabc10f5e8bce35040

Validation: exported locked build and tests, SDK round trip, cancellation after acceptance and bounded fixture cleanup. Independent review and all 12 CI checks passed in [#1219](https://github.com/wjhuang88/talos/pull/1219).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | I358 independent helper workspace, private backend interface and mock domain adapter |
| Claimed At | 2026-12-08 |
| Source Issue | #1192 |
| Governance Claim PR | #1216 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested full #1192 delivery; activation requires B on main and merge of this record. |
| Implementation PR | #1219 (merged) |
| Last Updated | 2026-12-08 |
| Handoff / Release Condition | Merge exported-subtree build, mock contract evidence and operator instructions; E/F supply approved native backends and H consumes the formal carrier. |

## Deliverable and acceptance

Incubate one optional official helper under plugins/computer with its own Cargo workspace, tracked lock and pinned toolchain. Copy versioned B fixtures into the export and test their equivalence with the canonical domain payloads. From a fresh directory containing only that subtree run locked build and tests. Inspect Cargo metadata and source includes for dependencies on the parent checkout, unpublished Git main, or native dependencies in the default Talos build.

Use a private backend interface and a deterministic mock. Test compatible and incompatible domain versions, rejection of malformed and oversized messages before backend calls, cancellation before dispatch, partial/indeterminate outcomes after dispatch, no replay and bounded mock failure/teardown. Document independent build and fixture-run commands and their expected results. Fixture handshake and cancellation exercise the application adapter only. PLUGIN-002 owns authenticated transport, installation, supervision, signing and release. E/F own actual native desktop operations. Review any proposed temporary IPC before delegated use; prefer an in-process fixture harness for D.

Validate interoperability in both directions: have the helper decode a request produced by the main B API, then use the main public result types to decode success and error bytes emitted by the running helper harness. Assert operation, target identity and effect outcome; fixture file comparison alone cannot satisfy this gate. Exercise an unsupported version, an unknown field, duplicate nested keys and a malformed target. The helper must reject these before backend invocation. Verify default workspace membership and dependency closure from main and run the exported tests without parent files.
