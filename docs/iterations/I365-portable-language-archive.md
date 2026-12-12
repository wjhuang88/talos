# I365 Portable language archive validation

Status: Complete

Completion Commit: 257f805c898b6a8903dd5de8d755503bcc69be4e

The [PLUGIN-002-C owner](../backlog/active/PLUGIN-002-C-language-archive.md) holds the single Collaboration Claim. The claim, activation and [ADR-116](../decisions/116-portable-language-archives.md) offline format decision require independent review and a governance merge before implementation.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | Shared offline schema 2 portable language ZIP reader and standalone Test Kit qualification |
| Claimed At | 2026-12-12 |
| Source Issue | #1189 |
| Governance Claim PR | #1290 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer selected official Bundle delivery under #1189. Require independent API and security review of the offline profile and implementation, exact-head CI and a separate merge decision. |
| Implementation PR | #1291 |
| Last Updated | 2026-12-12 |
| Handoff / Release Condition | Record the reviewed archive contract, shared vectors and candidate results, then hand off release qualification to B and production trust and installation to the parent. |

This table mirrors the Story's claim. The same scope and claimant became effective when #1290 reached main at `07c2e2a3`.

## Selection and dependency disposition

At main `a9caad02a`, I249 remains deferred. Retain I277, I302 and I318 in Review for their human or platform checks. I324 retains its production decision blocker and native evidence. I334 and I340 retain their runtime and provider work. I359, I360 and I362 continue Computer qualification and composition. I363 retains Git approval. Leave I364 Planned for the search owner in #1288. I329 and I339 are closed for their bounded scopes, with outstanding search gates unchanged. No separate iteration has a Blocked status header. No open PR owns this reader. Keep the stage 1 implementation in #1282 and the release handoff in #1285. Coordinate qualification metadata on top of #1285. The independent receiving producer stays in talos-plugins.

## Ordered acceptance

1. Check pinned Rust, the supported ZIP dependency, features and licenses. Exercise bounds, canonical names, malformed headers, duplicate and competing entries, unknown fields, limits, unsupported versions, capabilities, targets, ABI, assets and digest failures. Include parser property tests. Prove failed and static checks leave files unchanged without instantiating a guest.
2. Reuse the validated bytes in explicit Kit probes. Verify the production and author paths against shared positive and negative vectors. Check ABI mismatch, a failed probe and a corrupt second member. Verify the independent Rust and Python artifact digests in a clean temporary root. Keep directory compatibility tests.
3. Update the author guide in `crates/talos-plugin-testkit/README.md`, the host architecture reference and the packaged qualification records. Run locked tests and strict Clippy for the affected crates, the binary dependency tree, release verification tests and `./scripts/release_preflight.sh`. Require both governance checks, independent API and security review, and native CI on the candidate SHA.
4. Return to the existing directory workflow if the new reader fails qualification. The old installed data and guest sources must remain usable. Keep production installation, publisher trust and native carriers outside I365.

## Execution

The [candidate checks](../backlog/active/PLUGIN-002-C-language-archive.md#candidate-checks) record the Linux musl binary, real guest digests and cross-repository results. The reader preflights directory entries and total expansion before decompression. Shared tests compare library and CLI outcomes, cover a trapping ABI probe, detect a corrupt second entry before execution, and preserve directory verification. Platform qualification also requires rejecting a declared ABI mismatch. [Final qualification](../backlog/active/PLUGIN-002-C-language-archive.md#final-qualification) records the independent review, full local and native checks, the Windows rerun and the five verified binaries for #1291. The signed installer and official release remain separate.
