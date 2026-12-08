# PLUGIN-002 Official plugin bundle delivery

Status: Intake / Unclaimed

Source: [GitHub Issue #1189](https://github.com/wjhuang88/talos/issues/1189)

Track the proposed standalone plugin project and user-level official bundle discovery. The first requested milestone loads Rust and Python in the same session. The Epic also calls for live browser and native computer execution evidence. The issue owns the cross-repository phase plan.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Cross-repository official plugin bundle delivery |
| Claimed At | Not applicable |
| Source Issue | #1189 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-06 |
| Handoff / Release Condition | Select a bounded delivery phase after reconciling existing plugin owners |


## Incubate and Extract — maintainer direction 2026-12-06

[COMPUTER-001](COMPUTER-001-managed-computer-use.md) / [#1192](https://github.com/wjhuang88/talos/issues/1192) owns Computer Use functionality; [WEB-007](WEB-007-optional-managed-browser-tool-core.md) / #452 owns Browser-specific work, consuming accepted #618/#683 contract. PLUGIN-002 owns shared process carrier, trust, installation/discovery, Bundle, cross-repository source cutover and official release. Preserve #616 language owner and #508 read-only connector. Do not allocate a duplicate implementation owner.

Two parallel lanes: domain contract/host, mock and explicit SDK composition, standalone independently built in-repo helper and authorized real-platform validation can proceed without PLUGIN-002 implementation (after the domain's own accepted decisions and effective child claim). PLUGIN-002 advances its infrastructure stages independently. Before the reviewed shared carrier exists, a bounded test-only explicit connector may validate wire fixtures; real delegated operations need their own reviewed security/lifecycle boundary. Separate host fixture and standalone native evidence is not integrated E2E. No competing production supervisor, loader, policy, release path or default activation. Coordinate provisional wire protocol at stage 0; freeze only after review.

Incubation: plugin implementation under standalone `plugins/<domain>/` workspace with own locked build, no default workspace native deps, no relative parent source/include!, no unpublished cross-repo main. Only public versioned wire contract/fixtures or published minimal contract crate. Host API, permissions and domain conformance remain in main; private backend and backend tests move. SDK explicit executor remains supported. No new native/unsafe/runtime dependency exception without ADR; review HOST-TRUST-001 and #1033 before process integration.

Stage 0 adds incubation constraints/ownership and common envelope decision. Stages 1–4 retain language-first goals. Stage 5 owns shared carrier and official Browser integration, consuming WEB-007 functional evidence. Stage 6 consumes COMPUTER-001 G evidence and coordinates H/I domain adapter/acceptance, not duplicate Computer feature work. Stage 7 retains real cross-repo release acceptance. Earlier functional acceptance does not close the official delivery Epic.

Migration gates, for each domain:
1. Pin source commit, protocol/toolchain/lock, conformance and real-platform evidence; identify residuals.
2. Build from exported subtree/clean plugin repo without main checkout; same conformance/real behavior, signed/digest-verified release candidate.
3. Integrate official carrier and Bundle on host, verify install, disabled/missing/incompatible handling, new-session upgrades/revocation/rollback and real authorized calls; no source path or temporary bridge dependency.
4. Switch artifact source, establish single authoritative implementation in plugin repo; remove old source/build tasks and test-only bridge after switch, retain host contract/negative fixtures. No indefinite dual maintenance. Record both repositories' commits, exact-head CI/review, digests and owner-first closure; rollback uses verified prior release, not divergent source.

Status remains Intake / Unclaimed; no stage or ADR accepted, no implementation authorization. #1189 is the operational phase index; this document governs scope and ownership. Preserve existing published iteration baselines.

## I356 domain payload compatibility

Fixture revision `d1df3c93` contains the [v1 payloads](../../../crates/talos-core/tests/fixtures/computer/v1). The domain owns the version, operation, session/window tokens, completed result and stale-target error. Stage 0 retains correlation, framing, authentication and transport negotiation; none of the three fixtures carries these fields. The external executor test consumes the same request with live and replaced mock targets. This establishes compatibility with the documented ownership split. Byte-level carrier interoperability remains pending its implementation and stage 5 tests.
