# I415 Match Computer downloads to the Linux musl host

Status: Complete

Completion Commit: e3a2384b7cf68796823d6f4ef83690efbea39b3d

[COMPUTER-004](../backlog/active/COMPUTER-004-musl-download.md) · [#1496](https://github.com/wjhuang88/talos/issues/1496) · [ADR-156](../decisions/156-tui-computer.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I415 fetch the exact qualified Linux musl Computer package on explicit TUI request |
| Claimed At | 2026-12-24 |
| Source Issue | #1496 |
| Governance Claim PR | #1497 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Independent technical, security and API reviews](https://github.com/wjhuang88/talos/pull/1498#issuecomment-8023254351) approved `f07af549`. The [delegated maintainer decision](https://github.com/wjhuang88/talos/pull/1498#issuecomment-8024146290) is separate under the shared account. |
| Implementation PR | #1498 |
| Last Updated | 2026-12-24 |
| Handoff / Release Condition | Demonstrate target selection on both Linux musl builds, explicit acquisition, offline reuse, failure handling and Linux x64 session behavior. Verify the merged host and synchronize the producer. |

[#1497](https://github.com/wjhuang88/talos/pull/1497) established ownership and activation on main. The merged implementation and validation are recorded below.

## Selection on 2026-12-24

At `83d4262f3`, the 406 numbered iteration files include I413 in Review. This proposal first closes I413 with its merged host evidence. Retain I277, I302 and I318 in Review for their outstanding manual or platform checks. Leave I164 and I404 paused and I249 deferred Planned. I324 remains blocked on Git policy. I340, I363 and I414 retain their independent provider, Git and Search assignments. No other Blocked item or overlapping work in open #1089, #1445 and #1473. The earlier GNU download in I412 and the I413 local installation are delivered. Select the ready COMPUTER-004 Story for the two newly qualified release targets.

## Delivery and verification

- Install the Rust CLI and demonstrate `talos diagnostics computer` and `/computer enable` on the supported targets. Use the [Story criteria](../backlog/active/COMPUTER-004-musl-download.md#acceptance) as the acceptance contract. This is a consumer change in talos-cli and CI. Preserve the plugin archive reader, helper protocol, permissions and profile format.
- First reconcile the merged I413 host, review the immutable release and verify effective ownership. Then select the attachment, reuse the constrained release transport and private cache, and verify the real user flow. Update README, README.zh-CN, COMPUTER, LOCAL-BUNDLES, these owners and their derived views before review.
- Test exact mapping and controlled HTTPS failures, cancellation and cache reuse on native x86_64 and aarch64 Linux musl. On x64 exercise the real public URL without launching a downloaded executable. Use an isolated test session and a matching trusted rebuild for offline selection, readback and recovery. Keep the GNU compatibility checks. Run locked local validation with Rust 1.99.0, both governance validators, release preflight, applicable CI, independent security, technical and API reviews and merge-time checks.
- Before selection both public URLs returned one GitHub 302 and an exact 200 response. Both downloaded files matched the immutable release and the published native receipts. This precheck does not exercise the new CLI.
- GitHub availability and an accessible operator-controlled Linux desktop are soft dependencies for retrieval and actions respectively. If unavailable, stop the affected operation. Preserve trusted local selection, chat and pending state. Never redirect to an alternative build. Revisit the dependency if release policy changes. No new host tools at runtime.
- Standard execution under the maintainer's delegation. Use bounded builds, temporary profiles and a disposable desktop only. No changes to real user data, other repositories, product releases or trust. Checkpoint results here. Resume at the first unverified step after checking main, scope and claims. On failure withhold the affected mapping or revert by reviewed PR, preserving cache and recovery data. Keep the Story open for missing host evidence. The producer retains interactive platform qualification and publication.

## Local validation

[#1497](https://github.com/wjhuang88/talos/pull/1497) established this claim at `5e601f9e4b6689f53f6adf01d9f3669d6f62c112`. The previous musl binary reported its target but only offered manual selection. The new `computer_diagnostics_and_help_announce_only_matching_entry_points` assertion reproduced that omission before the change.

- Installed debug CLI builds with Rust 1.99.0 using `cargo install --locked --offline --path crates/talos-cli --debug --bin talos`, separate temporary roots and `--target x86_64-unknown-linux-musl` for the musl build. `talos diagnostics computer` reported the exact target and “Use /computer enable to request the qualified Linux AT-SPI download.” On musl the TUI displayed the matching GitHub URL, 1437663 bytes and the [reviewed digest](../backlog/active/COMPUTER-004-musl-download.md#required-reads). Cancel left no package. Confirmation fetched the identical public attachment and opened the application picker. No helper started. Verified reuse did not rewrite the private file. The GNU build retained its earlier release.
- In an offline Linux x64 test profile, refusing or failing the download left chat usable. ARM64 musl, x64 GNU and damaged bytes at the x64 musl path stopped setup without replacement. Explicit selection of a GNU file also failed. The controlled TLS tests covered a missing attachment, invalid redirects, size and digest errors, cancellation after the redirect, linked files and offline reuse.
- Only a local rebuild from the pinned producer source ran in the disposable musl desktop. It matched the public file byte for byte. With the rechecked cache, `/computer enable` required a live application and separate approval. Five individual grants allowed one replacement. Independent GTK readback found the requested value in the selected field only. Declining a write added no effect. Disable, session change and exit withdrew access. Losing a receipt retained the pending record across restart and blocked another setup even with the cache removed. `talos computer recover` preserved it on refusal and reconciled it on confirmation without replay.
- Both x64 builds passed the producer’s seven isolated session checks and ordinary TUI tests. With no interpreter or shell in the child root, the musl CLI and TUI also completed no-device sessions. The two hosts and the [I413 Test Kit](https://github.com/wjhuang88/talos/actions/runs/51511297432) agreed on five target reports and rejected all 105 mismatched, truncated, extended or damaged inputs. No downloaded helper executed.
- Locked MSVC tests cross-check and Clippy passed. Both Linux runners tested their own musl target. Windows and macOS keep explicit local selection. The producer’s [separate no-device run](https://github.com/wjhuang88/talos-plugins/actions/runs/51519066844) used the I413 host and a [newer Windows build](https://github.com/wjhuang88/talos-plugins/blob/f63712184027c0b45be72a40067d282a8032d2d2/docs/tasks/computer-extraction.md#installed-windows-and-mac-hosts-on-2026-12-24).

## Verified merge

[#1498](https://github.com/wjhuang88/talos/pull/1498) merged `f07af549d5179003d526f77a9439f65c1d33f8e9` onto `5e601f9e4b6689f53f6adf01d9f3669d6f62c112` at [`e3a2384b`](https://github.com/wjhuang88/talos/commit/e3a2384b7cf68796823d6f4ef83690efbea39b3d). Both parents and the tree matched the merge rehearsal. All [17 applicable checks](https://github.com/wjhuang88/talos/actions/runs/51525260339) passed. The [independent reviews](https://github.com/wjhuang88/talos/pull/1498#issuecomment-8023254351) and [maintainer decision](https://github.com/wjhuang88/talos/pull/1498#issuecomment-8024146290) are separate. The [local preflight](https://github.com/wjhuang88/talos/pull/1498#issuecomment-8023260701) included both governance validators and 6,338 unfiltered passes.

| Native runner | Verification | Whole-package SHA-256 |
|---|---|---|
| [aarch64-apple-darwin](https://github.com/wjhuang88/talos/actions/runs/51525260339/job/159240475362) | Installed CLI and TUI, no device access | `2555984ecab9752d50b14cd731be8821a2842cd51acb99d18821afc4715fddd8` |
| [aarch64-unknown-linux-musl](https://github.com/wjhuang88/talos/actions/runs/51525260339/job/159240475205) | Diagnostics, HTTPS and offline cache | `df370273d25a224475efe922c54a0c6be764c829284e871ee2a38a5d4f01a943` |
| [x86_64-apple-darwin](https://github.com/wjhuang88/talos/actions/runs/51525260339/job/159240475369) | Installed CLI and TUI, no device access | `148c7e7c8751b1d45eb8a58476c3bb98844e070bad9c168ae230914dd26dcb52` |
| [x86_64-pc-windows-msvc](https://github.com/wjhuang88/talos/actions/runs/51525260339/job/159240475410) | Installed CLI and TUI, no device access | `9ebfa3a11fbcbf23cf04daed9c0c9558501dd912eda529605deda0cfa97b1c5a` |
| [x86_64-unknown-linux-musl](https://github.com/wjhuang88/talos/actions/runs/51525260339/job/159240475303) | Diagnostics, HTTPS and offline cache | `e4d28c5166ae1f2d69b3524f372c0b010b2e53fe54726f654a4d8ca56fe59a10` |

Both Linux runners verified the matching public attachment as data in controlled HTTPS [host tests](../../crates/talos-cli/src/bundle/transport/tests/github.rs). The three other runners built local peers from [90bbc7d4](https://github.com/wjhuang88/talos-plugins/commit/90bbc7d46f4fea1f3106b3ff2fa732e8df35ba4c). See [native receipts](https://github.com/wjhuang88/talos/pull/1498#issuecomment-8024133947). The Windows digest identifies only this build. The producer retains interactive UIA and AX qualification and publication under [plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10). The merge leaves the released host, trust settings and explicit activation unchanged.

The [post-merge installation checks](https://github.com/wjhuang88/talos/pull/1498#issuecomment-8024229558) found byte-for-byte matches for both Linux x64 binaries, GNU and musl. Both fetched the expected public file without starting a helper. The offline checks used matching local rebuilds for the isolated sessions, including recovery without replay. The five-target offline comparison again accepted all 15 valid inputs and rejected all 105 invalid ones. In a 52 × 8 terminal, the download prompt showed the full URL and digest over two pages. Typing before the final page or pasting the code did not authorize a download.

We sent the verified host revision and the [five-target results](https://github.com/wjhuang88/talos/pull/1498#issuecomment-8024133947) to the producer. The original diagnostic failure showed why a local GNU build cannot establish coverage for a musl archive. The [CI matrix](../../.github/workflows/ci.yml) now runs the diagnostics and release tests on each shipping Linux architecture.
