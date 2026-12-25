# COMPUTER-001: Managed Computer Use

Status: Complete

Completion Commit: 0d67b7ae99e1594670087718ac096201abc9e12f

**Type**: Epic (Architecture / API / Security / Product)
**Source**: [GitHub Issue #1192](https://github.com/wjhuang88/talos/issues/1192)
**Related delivery Epic**: [PLUGIN-002](PLUGIN-002-official-bundle-delivery.md) / #1189
**First child**: [COMPUTER-001-A](COMPUTER-001-A-upstream-feasibility.md)
**Baseline for this intake**: `main@55486b63fbc927de315a9df7963dc6b2957faa9c`, 2026-12-06.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Computer Use domain functionality and conformance, not shared delivery infrastructure |
| Claimed At | Not applicable |
| Source Issue | #1192 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | None at aggregate level. Child H delivered host integration in #1483. |
| Last Updated | 2026-12-23 |
| Handoff / Release Condition | Aggregate only. All implementation claims closed in the child owners. See the revised scope and producer handoff below. |


## Current acceptance on 2026-12-23

The maintainer selected a working host path with isolated Linux acceptance. [I406](../../iterations/I406-direct-releases.md) closed #1189 with source transfer and direct language downloads. Earlier stage dependencies below are historical. Preserve all original criteria and receipts for handoff.

- A–D delivered the study, v1, admission and simulator. [E](COMPUTER-001-E-cua-backend.md) and [F](COMPUTER-001-F-linux-backend.md) retain the standalone results and platform limits. [G](COMPUTER-001-G-product-composition.md) supplied the explicit product and SDK entry points. [Host acceptance](#host-acceptance-on-2026-12-23) covers the local package and observed recovery.
- [H](COMPUTER-001-H-managed-session.md) / [I411](../../iterations/I411-computer-session.md) under #1481 delivered the live Computer carrier and Linux consumption in #1483. Use [ADR-155](../../decisions/155-computer-session.md). Require a reusable Rust session, actual isolated Linux execution with fresh targets and per-call consent, durable uncertainty and no replay. Keep the default runtime inactive.
- The revised I handoff requires producer and consumer evidence for the same local package, a fresh isolated host run, working recovery, documented limitations and a recorded handoff. The maintainer assigned the formal GitHub release, its rollback, and new macOS and Windows device qualification to [plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10). Do not count those rows as verified here. The maintainer reserved Windows logoff for [#1267](https://github.com/wjhuang88/talos/issues/1267). [#1447](PLUGIN-003-publisher-trust.md) retains publisher work.

## Host acceptance on 2026-12-23

[PR #1483](https://github.com/wjhuang88/talos/pull/1483) at [`0d67b7ae`](https://github.com/wjhuang88/talos/commit/0d67b7ae99e1594670087718ac096201abc9e12f) and [plugin #149](https://github.com/wjhuang88/talos-plugins/pull/149) at [`6f1875ad`](https://github.com/wjhuang88/talos-plugins/commit/6f1875ad31f5ba5f1175eac65e18d8d593e7c2d7) satisfy the revised host scope. [I411](../../iterations/I411-computer-session.md#acceptance-on-2026-12-23) records the reviewed commits, validation, package digests and isolated installation. Use the [operator guide](../../reference/COMPUTER.md) for the optional Linux command or the [SDK guide](../../reference/RUNTIME-SDK-CONTRACT.md#local-computer-sessions-on-linux) for explicit composition.

| Work | Result |
|---|---|
| A–D | Feasibility, v1 contract, permission checks and simulator are recorded under #1211, #1214, #1218 and #1219. |
| [E](COMPUTER-001-E-cua-backend.md) and [F](COMPUTER-001-F-linux-backend.md) | The standalone results cover the specific operations and devices recorded in each owner. No new Windows or macOS integrated session is enabled. |
| [G](COMPUTER-001-G-product-composition.md) and [H](COMPUTER-001-H-managed-session.md) | The installed Linux CLI used a selected local package for one turn with a loopback model. The isolated test driver answered a fresh terminal prompt for each operation. A lost reply after an actual write blocked restart until independent inspection and confirmation. Recovery never repeated the write. The same backend also ran embedded in Rust. Default registration stays off. |
| I | The [producer handoff](https://github.com/wjhuang88/talos-plugins/issues/10#issuecomment-7983281789) records the local Linux scope. The receiving repository owns formal distribution, release rollback and fresh Windows and macOS qualification. The [2026-12-25 follow-up](COMPUTER-001-E-cua-backend.md#windows-logoff-on-2026-12-25) for #1267 verified standalone helper cleanup after real Windows logoff. Managed host logoff remains unverified. |

The source build supports semantic observation and literal replacement. It has no live pixel capture or global input. The published v0.12.0-preview.4 predates the command. The original three-platform release requirements below remain as history. They were transferred, and no evidence here qualifies a public Computer release.

## Implementation handoff

The [2026-12-16 handoff](PLUGIN-002-official-bundle-delivery.md#native-plugin-ownership-on-2026-12-16) identifies [talos-plugins #10](https://github.com/wjhuang88/talos-plugins/issues/10) as the destination for the existing [standalone helper](https://github.com/wjhuang88/talos-plugins/blob/90697170abd34de8a2866a201301fe59e409de86/computer/README.md), platform backends, private tests, probes and producer workflows. Keep the public interface, runtime integration and [recovery acceptance](COMPUTER-001-G-product-composition.md) here. The existing assignments and device evidence remain valid. The [I406 handoff](PLUGIN-002-AE-direct-releases.md#acceptance-on-2026-12-22) transferred the helper workspace, probes and producer CI to the plugin repository. At the time of transfer, product composition and live device qualification were still open. See the [current result](#host-acceptance-on-2026-12-23).

Use the [receiving workspace](https://github.com/wjhuang88/talos-plugins/blob/6f1875ad31f5ba5f1175eac65e18d8d593e7c2d7/computer/README.md#use-a-local-linux-session) for the implementation. The earlier incubation path and projected #1189 stage numbers below describe the original plan. Source transfer does not qualify the carrier, native execution or product release. Keep the contract, permissions and integration gates here. Publisher trust and keys are deferred to [#1447](PLUGIN-003-publisher-trust.md).

## Original goal and boundaries

The following plan and dated handoffs preserve the original scope. Where the release, platform or carrier requirements differ, use the [2026-12-23 scope](#current-acceptance-on-2026-12-23) and [host acceptance](#host-acceptance-on-2026-12-23).

Provide a Talos-owned, optional `computer` tool for authorized desktop observation and interaction on Windows, macOS and Linux; align with BrowserHost without importing backend-specific types. Maintain host functionality here and the extracted implementation in talos-plugins under the revised #1189 scope. SDK explicit host-supplied executors remain first-class after migration. Default runtime does not build or launch native desktop helpers, request OS permissions or disclose an unavailable tool.

- Main repository owns versioned model-facing closed schema, ComputerExecutor SPI, ComputerHost/ManagedComputerTool, target identities, typed results/errors, permission/admission and projection, conformance fixtures and runtime composition. Reuse CapabilityRegistry, PreparedToolInvocation, AuthorizedToolInvocation, PreparedExecutionOutput, EphemeralImage and browser lifecycle lessons; review generalization of browser-specific original-byte ingress and wrappers, no fabricated raw proof.
- Incubate optional official implementation under `plugins/computer/` (path provisional), standalone workspace/lock/toolchain, explicit build, no default workspace backend dependency, no relative parent checkout source or include!, no unpublished Git main dependency. Use versioned wire schema and fixtures or a published minimal protocol crate. Proposed `talos.computer.executor/v1`; IDs, framing and schema subject to ADR. Backend SPI private to plugin. One logical official computer plugin with platform-specific implementation is preferred; Cua Driver for Windows/macOS and agent-sh/computer-use-linux for Linux are candidates, not approved dependencies. Evaluate Cua Linux where useful.
- #1189 owns the shared process carrier, trust/installation, manifest, discovery, provider selection, signing, version pinning/revocation, official multi-component Bundle, cross-repo extraction and publication. No competing loader, permission engine, process supervisor, update scheme or product defaults. Browser native owner #452 retains its own functional work; #508 read-only connector not expanded.
- Explicit SDK injection and mock contract tests need no #1189 implementation. Standalone helper tests may execute on consenting test desktops; temporary IPC fixture/explicit dev adapter must be bounded, non-default, removable, reviewed before real delegated operations. No production native dispatch through a test-only bridge. If no reviewed transport is available, record separate host/real-helper evidence, leave real E2E pending; use formal carrier once accepted. Proposed shared wire envelope coordinated with PLUGIN-002 stage 0/5; do not freeze competing protocol.
- Rust-first and no arbitrary C/C++ bindings, Python FFI, Node runtime or unsafe without ADR under AGENTS.md. Review upstream native/runtime exceptions, provenance, licenses and redistribution, privileged APIs, signing/TCC/UIPI/Wayland constraints before adopting or shipping. Existing HOST-TRUST-001/#1154 and #919 are research/limited scope, not general native execution approval. Review #1033 MCP supervision for reuse without assuming it authorizes native carrier.

## Domain contract and safety design (proposed)

Model tool `computer` uses strict discriminated operation, unknown/duplicate fields rejected; no arbitrary shell, scripts, raw OS handles, process commands, credential material, persistent keydown or unrestricted upstream MCP tool exposure. Initial candidates: capabilities, session-open/close, application-list, window-list, observe, click, type-text, press-key, scroll, focus-window; invoke-element/set-value only where supported; drag/launch/wait later under separate scope. Distinguish semantic targets and coordinates tied to observation, display/window, geometry, scale, focus, generation and session. No silent target rebind, backend switching or downgrade. Capability claims must match actual tested backend behavior.

Separate permission for startup/probe, inventory, observe/capture, semantic and global pointer/keyboard input, focus/lifecycle; no grant by installation, registration or workspace trust. Host resolves trusted context and binds exact action/payload digest, target, expiry, generation and one-shot ticket; final check immediately before delegation; backend verifies actual target at effect boundary. Foreground races cannot be cured by a pre-check alone: if backend cannot bind target safely, fail closed/limit capability, require separately reviewed explicit global-input policy. Serialize competing input per desktop; cancel on revocation, session loss and target change. Cancellation or disconnect after dispatch may be PartialEffect/Indeterminate; never auto-replay. Fresh authorized discovery required. Screenshot bytes bounded, validated, short-lived, request-only via EphemeralImage; separate approval for capture/model disclosure, no default persistence/logging, safe projection. Explicit OS permission denial, revocation, unsupported desktop, bounded shutdown/child-tree cleanup; process separation is not a security sandbox.

## Child scope and acceptance

| ID | Scope / deliverable | Dependency / exit |
|---|---|---|
| COMPUTER-001-A | Documentary feasibility Spike and controlled PoC plan | First child, no #1189 implementation prerequisite. Pin Cua and computer-use-linux revisions; license/redistribution, dependencies, permissions, protocol and security matrix for each OS/session; reproduce only after separately authorized scope, distinguish source vs measured claims; decision proposal and evidence/blockers. |
| COMPUTER-001-B | Versioned contract, strict schema, SPI, mock conformance | A findings and reviewed ADR; compatible public API, strict invalid-input/unknown operation/duplicate key rejection, no default registration; agreed wire fixtures with PLUGIN-002. |
| COMPUTER-001-C | ComputerHost and permission/admission/projection | B; unauthorized zero delegation; one-use, exact target, deadline, cancel, revocation, stale references, bounded output, screenshot non-persistence, indeterminate effect tests. |
| COMPUTER-001-D | Standalone in-repo helper, backend SPI and protocol adapter | B; independent build from exported subtree, no parent path dependency, mock handshake/cancel/failure; no parallel loader or production supervisor. |
| COMPUTER-001-E | Cua backend | A/D and approved platform/dependency/security decisions; Windows/macOS native observations and authorized input, refusal, revoke, focus/target changes, cleanup; record OS versions, TCC/UIPI, DPI/Unicode and actual support. |
| COMPUTER-001-F | Linux backend | A/D and approved decisions; native X11/Wayland sessions incl GNOME/KDE/COSMIC/niri where feasible; precise support/unsupported matrix, same real tests as E. No silent fallback. |
| COMPUTER-001-G | Explicit composition and pre-extraction function acceptance | C/D/E/F; SDK/CLI/TUI/Desktop applicable paths, provider raw integrity and cancellation, default behavior unchanged, missing backend diagnostic. Separate fixture, standalone real and reviewed E2E evidence; leave unavailable E2E pending. |
| COMPUTER-001-H | Formal carrier integration | G evidence + #1189 stage 5 accepted carrier and trust boundary; jointly verify authenticated/bounded handshake, manifest compatibility, disabled/missing/incompatible/no default launch, zero unauthorized dispatch, revocation and crash/no replay. #1189 owns common carrier, this child only domain adapter/conformance. |
| COMPUTER-001-I | Domain release acceptance / handoff | #1189 stages 6/7 own migration/official release. Export subtree, compare before/after behavior, fresh checkout build, same conformance suite, released digest, clean install and real three-platform evidence; source cutover and delete old build/bridge only after host switches. Record completion commit and residuals. |

A/B design may proceed while PLUGIN-002 progresses; no implementation until effective child claim, accepted decisions and dependencies. C/D and E/F may parallelize only with distinct non-overlapping owners/claims. G cannot claim production E2E before reviewed transport; H/I may not duplicate PLUGIN-002 implementation or release ownership. Exact scope and child owner files finalized at intake, no iteration numbers reserved.

## Backend selection acceptance for E, F and G

For semantic observation, InvokeElement and SetValue, prefer the platform accessibility interface (Windows UI Automation, macOS Accessibility, Linux AT-SPI) when the control exposes the requested operation and the backend can verify its identity and authorization at dispatch. Preserve the requested effect: text replacement, text insertion and a physical key event have different semantics. Pixel capture uses its own window binding and capture grant.

Exercise selection with two instrumented backends offering the same operation. An eligible accessibility backend must receive the call and the alternate backend must receive zero calls. If the capability is unavailable before dispatch, consider another backend only when it independently meets the same operation, authorization and target-binding requirements. On denial, revocation, stale identity, or uncertain delivery, assert zero alternate calls and zero retries. Record the selected interface and actual results for each platform during native acceptance.

G must exercise a semantic-only observation through the managed host with capture permission denied. Return the session, window, fresh observation identity and editable element identities, including a valid observation for a window with zero controls. Require zero screenshot calls and zero image bytes. For a writable control, verify an authorized SetValue succeeds using the same identities. For a pixel-targeted operation using that semantic-only observation, require refusal before input dispatch.

For an independently authorized pixel observation, bind source-pixel dimensions to the captured window and validate the image against them. Exercise the existing image receipt and disclosure path at 1× and 2×. In the [GTK/X11 measurement](https://github.com/wjhuang88/talos/issues/1192#issuecomment-7551993794), AT-SPI reported 160 × 100 at both scales while the same window measured 320 × 200 pixels at 2×. The existing v1 host requires positive pixel dimensions for every observation. Record the compatible contract or migration decision before changing that public API and retain the existing pixel receipt fixtures.

## Completion / governance

User-facing docs: tool availability, consent and OS permission setup, supported platform matrix, SDK explicit injection, failure diagnostics and migration/installation via #1189. Test negative cases, multiple sessions, stale target/coordinates, Unicode/DPI, malformed/oversized messages, helper crash/timeout/cancel, zero unauthorized effects, ephemeral screenshot budgets/privacy, no implicit permission escalation; native platform runs separate from cross-checks. Use pinned toolchain, --locked, fmt/clippy/tests and release_preflight as applicable, both governance validators and exact-head CI, independent security/API review, merge CAS. Record actual commit, CI, reviewer, device/session, backend revision, bundle digest and limitations. Never mark Complete without pre-existing implementation evidence and owner-first closeout.

Required Reads: AGENTS.md; docs/sop/REQUIREMENT-INTAKE.md, NEW-FEATURE.md, AGENT-COLLABORATION.md, START-ITERATION.md, DOC-CHECK.md, LOCAL-DEV.md; ADR-027/072/073/086; docs/reference/I295-BROWSER-HOST-MIGRATION.md; PLUGIN-002 owner and #1189; WEB-007/#452 and #618/#683; HOST-TRUST-001 and #1033 as relevant. Upstream candidate references: https://github.com/trycua/cua/tree/main/libs/cua-driver and https://github.com/agent-sh/computer-use-linux (pin and inspect in A).

At the original checkpoint, the feasibility study in A had passed through #1211 (I355). B contract delivered in #1214 and C host delivered in #1218. D mock helper delivered in #1219. I359 selects F on merge of #1222. Review Linux dependency and platform decisions before native implementation. E activates through I360 on merge of #1224. G–I and #1189 carrier/delivery gates remain open.

## State/Status Owners

This file owns the Epic. Execution and claim history belong to each child owner. The original intake gave PLUGIN-002 the distribution work and WEB-007 the Browser work. The [current handoff](#host-acceptance-on-2026-12-23) records the revised responsibilities. The Product Backlog, Board, issue register and #1192 mirror these owners. The development order selected on 2026-12-06 preserves the dependency, security, ADR and release requirements.

## Required Reads

- `AGENTS.md`; `docs/sop/REQUIREMENT-INTAKE.md`, `NEW-FEATURE.md`, `AGENT-COLLABORATION.md`, `START-ITERATION.md`, `DOC-CHECK.md`, `LOCAL-DEV.md`.
- [PLUGIN-002](PLUGIN-002-official-bundle-delivery.md), [WEB-007](WEB-007-optional-managed-browser-tool-core.md), [WEB-007-F](WEB-007-F-frame-aware-contract.md), [HOST-TRUST-001](HOST-TRUST-001-external-native-program-trust.md).
- [ADR-027](../../decisions/027-plugin-runtime-boundary.md), [ADR-072](../../decisions/072-capability-provider-bundle-boundary.md), [ADR-073](../../decisions/073-bundle-manifest-migration-contract.md), [ADR-086](../../decisions/086-frame-aware-browser-invocation-boundary.md), [I295 migration](../../reference/I295-BROWSER-HOST-MIGRATION.md).
- #1033 and existing native trust decisions before any process-hardening or dependency work.

### 2026-12-10 G dependency clarification

On merge of #1246, [G's explicit composition slice](COMPUTER-001-G-product-composition.md) may use the delivered C host and D helper interfaces to develop provider ingress, semantic observation and injected SDK/application entry points while E/F qualify native backends. The C/D/E/F dependency in the baseline table applies to full G acceptance. Record native standalone results separately from injected-host tests. Production end-to-end acceptance requires a reviewed transport. H/I retain their original carrier and distribution gates under #1189.

### 2026-12-11 post-merge handoff

E records the macOS and Windows standalone helper evidence from #1264, F the Linux focus-race replay from #1263, and G the injected entry points from #1260. Their Story owners retain the operation-specific acceptance gaps. H awaits the reviewed #1189 carrier to verify authorization, disconnection and recovery. I requires published artifacts and clean three-platform installations. Keep #1192 open through these gates.
