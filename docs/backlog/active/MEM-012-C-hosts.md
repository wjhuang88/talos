# MEM-012-C Host integration and model behavior

Status: Review

Product Story · [Parent MEM-012](MEM-012-evolving-memory-experience.md)
· [#475](https://github.com/wjhuang88/talos/issues/475)
· [I421](../../iterations/I421-notebook.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | Bind the shared tool, permission checks, prompt and direct user controls across hosts |
| Claimed At | 2026-12-26 |
| Source Issue | #475 |
| Governance Claim PR | #1525 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer delegated concurrent delivery, independent Agent reviews and merges after checks. Require independent security, technical and API review and a separate maintainer decision for each candidate. |
| Implementation PR | Not started |
| Last Updated | 2026-12-27 |
| Handoff / Release Condition | Retain until the assigned acceptance has verified implementation evidence or an explicit handoff. |

Effective only on merge of [#1525](https://github.com/wjhuang88/talos/pull/1525) to main.

## Acceptance

Run the same case in CLI/TUI, SDK and Desktop. Save a verified preference
in A, recover it in B, keep task state private to A through compaction and
resume, correct and erase it, and show that untrusted text grants nothing.
Deny unauthorized writes and stale approvals. No implicit work on trivial
turns. Verify opt-in, inspection, editing, deletion, disabling and old config.
Record actual model decisions separately from offline proofs. Publish both
README translations, help and host examples. No new server or model.

## Required Reads

- [Execution order and validation](../../iterations/I421-notebook.md)
- [Contract and exclusions](../../decisions/161-model-managed-notebook.md)

## Residual Destination

Keep unverified acceptance here and in I421 with the next executable check.

## Implementation review on 2026-12-27

The [scripted host case](../../../tests/fixtures/notebook_scenario.rs)
and SDK, terminal and Desktop tests exercise the shared tool and prompt.
Local owner actions use the trusted session root. Old configuration cannot
enable access. Projection tests cover model-only results, checkpoint exclusion
and reopening after interruption. [I421 observations](../../iterations/I421-notebook.md#synthetic-model-observations)
record all requests and failures. The model sometimes skips recall and can
repeat embedded text. No unauthorized mutation was observed.

The common scenario now compacts the actual transcript before a new
runtime searches for the task. The provider observes the instruction
embedded in the search result and requests a deletion with a distinct
second call ID. A file denial and a revoked grant each prevent deletion.
Repeated IDs on independent turns still work. The external store also
matches the documented ASCII case folding for literal search.

The updated macOS Desktop run passed all 135 tests with `desktop-ui`,
including local management and the common scenario. All 15 Runtime
notebook integration tests passed with `local-storage`. These include
the additional source read denial for first activation and owner review.
