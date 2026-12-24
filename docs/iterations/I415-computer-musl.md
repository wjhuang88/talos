# I415 Match Computer downloads to the Linux musl host

Status: Active

[COMPUTER-004](../backlog/active/COMPUTER-004-musl-download.md) · [#1496](https://github.com/wjhuang88/talos/issues/1496) · [ADR-156](../decisions/156-tui-computer.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I415 fetch the exact qualified Linux musl Computer package on explicit TUI request |
| Claimed At | 2026-12-24 |
| Source Issue | #1496 |
| Governance Claim PR | #1497 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer requested a working Computer flow via GitHub Releases and delegated verified merges. Require independent security, technical and API review, applicable CI and a separate decision under the shared account. |
| Implementation PR | Not started |
| Last Updated | 2026-12-24 |
| Handoff / Release Condition | Demonstrate target selection on both Linux musl builds, explicit acquisition, offline reuse, failure handling and Linux x64 session behavior. Verify the merged host and synchronize the producer. |

Ownership and activation take effect only when [#1497](https://github.com/wjhuang88/talos/pull/1497) reaches main.

## Selection on 2026-12-24

At `83d4262f3`, the 406 numbered iteration files include I413 in Review. This proposal first closes I413 with its merged host evidence. Retain I277, I302 and I318 in Review for their outstanding manual or platform checks. Leave I164 and I404 paused and I249 deferred Planned. I324 remains blocked on Git policy. I340, I363 and I414 retain their independent provider, Git and Search assignments. No other Blocked item or overlapping work in open #1089, #1445 and #1473. The earlier GNU download in I412 and the I413 local installation are delivered. Select the ready COMPUTER-004 Story for the two newly qualified release targets.

## Delivery and verification

- Install the Rust CLI and demonstrate `talos diagnostics computer` and `/computer enable` on the supported targets. Use the [Story criteria](../backlog/active/COMPUTER-004-musl-download.md#acceptance) as the acceptance contract. This is a consumer change in talos-cli and CI. Preserve the plugin archive reader, helper protocol, permissions and profile format.
- First reconcile the merged I413 host, review the immutable release and verify effective ownership. Then select the attachment, reuse the constrained release transport and private cache, and verify the real user flow. Update README, README.zh-CN, COMPUTER, LOCAL-BUNDLES, these owners and their derived views before review.
- Test exact mapping and controlled HTTPS failures, cancellation and cache reuse on native x86_64 and aarch64 Linux musl. On x64 exercise the real public URL without launching a downloaded executable. Use an isolated test session and a matching trusted rebuild for offline selection, readback and recovery. Keep the GNU compatibility checks. Run locked local validation with Rust 1.99.0, both governance validators, release preflight, applicable CI, independent security, technical and API reviews and merge-time checks.
- Before selection both public URLs returned one GitHub 302 and an exact 200 response. Both downloaded files matched the immutable release and the published native receipts. This precheck does not exercise the new CLI.
- GitHub availability and an accessible operator-controlled Linux desktop are soft dependencies for retrieval and actions respectively. If unavailable, stop the affected operation. Preserve trusted local selection, chat and pending state. Never redirect to an alternative build. Revisit the dependency if release policy changes. No new host tools at runtime.
- Standard execution under the maintainer's delegation. Use bounded builds, temporary profiles and a disposable desktop only. No changes to real user data, other repositories, product releases or trust. Checkpoint results here. Resume at the first unverified step after checking main, scope and claims. On failure withhold the affected mapping or revert by reviewed PR, preserving cache and recovery data. Keep the Story open for missing host evidence. The producer retains interactive platform qualification and publication.
