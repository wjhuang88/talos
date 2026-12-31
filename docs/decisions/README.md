## Proposed checkpoint boundary — 2026-10-30

[ADR-096](096-whole-request-checkpoint-boundary.md) is proposed for I312/T4;
no implementation authority before effective activation.

# Architecture Decision Records

## Purpose

Record significant technical decisions that affect hard boundaries, security, durable state,
public APIs, or assumptions that require explicit validation.

Each ADR file is authoritative for its own status and decision. The complete pre-closeout index is
preserved unchanged at
[`DECISIONS-INDEX-pre-I170-closeout-2026-08-01.md`](DECISIONS-INDEX-pre-I170-closeout-2026-08-01.md).

[ADR-108](108-provider-authentication-capabilities.md) records the accepted provider authentication capability and threat model for #132.

## Status Model

- **Proposed** — decision is defined but not yet accepted by current implementation/review evidence.
- **Accepted** — the decision is approved and bound to recorded evidence.
- **Superseded** — retained as history; a newer ADR owns the current boundary.
- **Deferred / Rejected** — the proposed direction is intentionally not active.

Changing an Accepted decision requires an amendment where allowed or a superseding ADR. Do not
silently rewrite the reason or boundary that governed an earlier implementation.

## Current Decision Gates

[ADR-139](139-tool-redirect-confirmation.md) was accepted in #1398 for [I391](../iterations/I391-confirm-http-redirect.md) under #1389. Each HTTP 302 in the three ordinary tools requires a new user decision before the next request. System-managed downloads retain their own policy.

| ADR | State | Current Boundary / Gate |
|---|---|---|
| [179 Standalone automation traces](179-automation-traces.md) | Accepted on merge of #1649 | [I449](../iterations/I449-automation-traces.md) records host-reported outcomes and authorized evidence before cleanup. |
| [177 Streamed tool correction](177-streamed-tool-recovery.md) | Accepted on merge of #1646 | [I448](../iterations/I448-streamed-tool-recovery.md) limits correction to undispatched native calls. |
| [178 Full visual tasks](178-computer-visual.md) | Accepted on merge of #1651 | Explicit twelve-operation selection. |
| [176 Semantic actions on Linux and macOS](176-unix-computer-actions.md) | Accepted on merge of #1630 | [I445](../iterations/I445-unix-computer-actions.md) restricts explicit action setup to seven operations on these platforms. |
| [175 Retain unfinished command output](175-command-output-retention.md) | Accepted on merge of #1618 | [I444](../iterations/I444-command-output-retention.md) protects issued cursors and shares authorized paging with SDK wrappers. |
| [174 Remote MCP session recovery](174-mcp-remote-recovery.md) | Accepted on merge of #1615 | [I443](../iterations/I443-mcp-remote-recovery.md) checks the original binding and preserves delivery uncertainty across session replacement. |
| [173 Native syntax highlight ranges](173-native-language-highlights.md) | Accepted on merge of #1612 | [I442](../iterations/I442-native-language-highlights.md) resolves native overlap before rendering while preserving strict external validation. |
| [172 Language distribution and size comparisons](172-language-distribution-footprint.md) | Accepted on merge of #1601 | [I439](../iterations/I439-language-distribution-footprint.md) compares native and installed language support on a common baseline. The [CLI size amendment](172-language-distribution-footprint.md#cli-size-amendment) withdraws the executable size limit. |
| [171 Native Rust and Python options](171-rust-python-native-options.md) | Accepted on merge of #1598 | [I438](../iterations/I438-rust-python-native-options.md) checks both native switches, offline recovery and operation without built-in grammars. |
| [170 JavaScript and TypeScript packages](170-javascript-typescript-languages.md) | Accepted on merge of #1594 | [I437](../iterations/I437-javascript-typescript-languages.md) checks separate installation, native routing and recovery for JavaScript and TypeScript. |
| [169 Computer task actions](169-computer-actions.md) | Accepted on merge of #1590 | [I436](../iterations/I436-computer-actions.md) requires opt-in Windows action setup and separate capture and disclosure. |
| [168 Data and markup languages](168-data-markup-languages.md) | Accepted on merge of #1581 | [I433](../iterations/I433-data-markup-languages.md) checks separate distribution and native recovery for JSON, TOML, SQL, HTML, CSS and Markdown. |
| [167 Rust and Python direct releases](167-rust-python-releases.md) | Accepted on merge of #1578 | [I432](../iterations/I432-rust-python-releases.md) keeps existing selections and verifies offline rollback. |
| [166 Script language packages](166-script-languages.md) | Accepted on merge of #1572 | [I431](../iterations/I431-script-languages.md) requires comparison and recovery per language. |
| [165 Compiled language packages](165-compiled-languages.md) | Accepted on merge of #1565 | [I429](../iterations/I429-compiled-languages.md) requires separate host and recovery checks per language. |
| [164 Computer access for a task](164-computer-task-access.md) | Accepted on merge of #1555 | [I427](../iterations/I427-computer-tasks.md) adds opt-in task access while preserving manual approval. |
| [163 Go language distribution](163-go-language-distribution.md) | Accepted in #1549 | [I425](../iterations/I425-go.md#verified-merge) makes Go an optional package in the standalone CLI and keeps native Go available to embedded hosts. |
| [162 Notebook scope in the tool description](162-notebook-scope-guidance.md) | Accepted on merge of #1548 | [I422](../iterations/I422-system-prompt.md) describes the bound scopes without reading pages or exposing session IDs. |
| [161 Model-managed notebook](161-model-managed-notebook.md) | Accepted on merge of #1525 | [I421](../iterations/I421-notebook.md) retires the cognitive path and preserves session truth and legacy data. |
| [160: Local Browser session](160-browser-session.md) | Accepted / #1523 | [I420](../iterations/I420-browser-session.md#verified-merge) verifies five isolated operations through an explicitly selected [local Browser package](../reference/I295-BROWSER-HOST-MIGRATION.md#isolated-browser-session). |
| [159: Linux GNU helper selection](159-computer-gnu-musl.md) | Accepted on merge of #1513 | [I418](../iterations/I418-computer-gnu-musl.md) adds explicit static musl selection to the embedding API. |
| [158: Computer platforms](158-computer-platforms.md) | Accepted in #1493 | [I413](../iterations/I413-computer-platforms.md) extends the managed local session to Windows and macOS. |
| [156: TUI Computer](156-tui-computer.md) | Accepted in #1488 | [I412](../iterations/I412-tui-computer.md) limits acquisition and execution to an explicitly selected session. |
| [155: Managed Computer session](155-computer-session.md) | Accepted in #1481 | [I411](../iterations/I411-computer-session.md) restricts live helper execution to explicit operator selection and exact grants. |
| [154: Inline image drops](154-inline-image-drops.md) | Accepted in #1480 | [I410](../iterations/I410-inline-attachment-markers.md) binds an explicit path paste to a validated inline image. |
| [157: Search provider boundary](157-search-provider-boundary.md) | Accepted on merge of #1489 | [#1392](https://github.com/wjhuang88/talos/issues/1392) evaluates isolated synthetic parsing only. No M2 activation or live delegation. |
| [153: Direct GitHub Releases delivery](153-direct-releases.md) | Accepted | #1189 on-demand language installation and producer cutover. |
| [152: Release signed store locks](152-signed-store-locks.md) | Accepted in #1444, implementation paused under #1447 | #1189 [I404](../iterations/I404-signed-store-locks.md) scopes explicit Unix unlock to the final owner in the acquiring process. |
| [151: Released language checks](151-released-language-check.md) | Accepted in #1441 | #1189 [I403](../iterations/I403-released-language-check.md) checks the reviewed public files against host consumers offline. |
| [150: Review preview applications](150-preview-publisher-review.md) | Accepted in #1436 | #1189 [I401](../iterations/I401-preview-publisher-review.md) checks developer proofs and local admission separately from installed trust. |
| [149: Bound portable version history](149-portable-history.md) | Accepted in #1432 | #1189 [I400](../iterations/I400-portable-history.md) preserves the removal inventory limit at install time. |
| [148: Interrupt one WASM language probe](148-wasm-cancellation.md) | Accepted in #1430 | #1189 [I399](../iterations/I399-wasm-cancellation.md) exercises cancellation and cleanup in the Kit. |
| [147: Use reviewed GitHub snapshots in the TUI](147-tui-snapshots.md) | Accepted in #1424 | #1189 [I398](../iterations/I398-tui-snapshots.md) separates the tag and package version. |
| [146: Check recorded helper exchanges](146-helper-protocol.md) | Accepted in #1421 | #1189 [I397](../iterations/I397-helper-protocol.md) checks offline messages with the host and Kit. |
| [145: Select a GitHub snapshot](145-snapshot-download.md) | Accepted in #1419 at `c06713bd` | #1189 [I396](../iterations/I396-snapshot-download.md) lets a download name an index separately from its target. |
| [144: Signed metadata refresh](144-bundle-refresh.md) | Accepted in #1417 at `c0970429` | #1189 [I395](../iterations/I395-bundle-refresh.md) for an explicit renewal or withdrawal of an installed language. |
| [143: Allocator neutrality](143-allocator-neutrality.md) | Accepted on reviewed #1414 merge | #1414 decision-only; host allocator choice and explicit memory ownership; no runtime or native execution authorization. |
| [138: GitHub Release assets](138-github-bundle-delivery.md) | Accepted | #1189 [I389](../iterations/I389-github-releases.md) for automatic GitHub asset retrieval and independent validation. |
| [137: Signed offline native Bundles](137-native-offline.md) | Accepted | #1189 [I388](../iterations/I388-native-offline.md) under #1387 for automatic host matching, inactive storage and rollback. No native execution. |
| [142: Installed languages in Desktop](142-desktop-languages.md) | Accepted | #1189 [I394](../iterations/I394-desktop-languages.md) for explicit per-task decisions under #1407. |
| [141: Installed languages in the SDK](141-sdk-languages.md) | Accepted | #1189 [I393](../iterations/I393-sdk-languages.md) for one explicitly approved runtime under claim #1403. |
| [140: Saved language choices](140-saved-languages.md) | Accepted | #1189 [I392](../iterations/I392-saved-languages.md) for operator-approved restart and first use in CLI and TUI. |
| [136: Static native TBND inspection](136-native-tbnd-inspection.md) | Accepted | #1189 [I387](../iterations/I387-native-tbnd-inspection.md) under [#1382](https://github.com/wjhuang88/talos/pull/1382) covers helper, CLI and service checks without installation or execution. |
| [135: Consecutive identical tool calls](135-consecutive-tool-calls.md) | Accepted | [I386](../iterations/I386-repeated-tool-calls.md) allows twenty identical checks and resets after an intervening call. |
| [134: Windows command console allocation](134-windows-command-console.md) | Proposed | #1363 [I384](../iterations/I384-windows-console-visibility.md) covers non-interactive commands in a host without a console. [I434 option](134-windows-command-console.md#i434-private-console-for-native-utf-8) accepted for #1557 in [#1591](https://github.com/wjhuang88/talos/pull/1591). |
| [133: Interactive language request](133-language-request.md) | Accepted | #1189 [I385](../iterations/I385-language-request.md) under [#1369](https://github.com/wjhuang88/talos/pull/1369) covers local route inspection and a separate choice for one inactive install. |
| [132: Bounded tool results and continuation](132-tool-output-continuation.md) | Accepted | #1338 [I383](../iterations/I383-tool-output-continuation.md) under [#1366](https://github.com/wjhuang88/talos/pull/1366) covers file pages and command diagnostics. |
| [131: Installed language publisher](131-installed-publisher.md) | Accepted | #1189 [I382](../iterations/I382-installed-publisher.md) covers offline comparison with an empty shipping table under [#1360](https://github.com/wjhuang88/talos/pull/1360). |
| [130: Immediate feedback on repeated tool failures](130-tool-failure-feedback.md) | Accepted | #1346 [I381](../iterations/I381-tool-failure-feedback.md) effective with #1348 at `e890466e`. |
| [129: One approved alternate for language downloads](129-language-mirror.md) | Accepted | #1189 [I380](../iterations/I380-language-mirror.md) under [#1345](https://github.com/wjhuang88/talos/pull/1345), [implementation #1350](https://github.com/wjhuang88/talos/pull/1350) at `3f654982`. |
| [128: Remove the fixed tool count stop](128-turn-tool-count.md) | Accepted | #1336 [I378](../iterations/I378-turn-tool-count.md) effective in #1337, implemented in #1342. |
| [127: Local revocation across language calls](127-managed-language-revocation.md) | Accepted | #1189 [I376](../iterations/I376-managed-language-revocation.md) effective with #1333 at `ae4ef683`. |
| [126: Explicit uninstall of a signed Bundle](126-managed-bundle-uninstall.md) | Accepted | #1189 [I375](../iterations/I375-managed-bundle-uninstall.md) effective with #1321 at `5c464185`. |
| [125: Explicit session use of installed languages](125-managed-language-session.md) | Accepted | #1189 [I374](../iterations/I374-managed-language-session.md) effective with #1318 at `b5faf6b0`. |
| [124: Operator changes to Bundle exclusions](124-bundle-policy.md) | Accepted | #1189 explicit policy updates in [I373](../iterations/I373-bundle-policy.md) under #1316. No removal or activation. |
| [123: Local language capabilities](123-language-capabilities.md) | Accepted | #616 local language inventory in [I372](../iterations/I372-language-capabilities.md). No provider execution or download. |
| [122: Explicit CLI language routing](122-cli-language-routing.md) | Accepted in #1312 | #616 CLI symbol tools under [I371](../iterations/I371-cli-language-routing.md). No new tool or managed activation. |
| [121: Explicit language routing](121-explicit-language-routing.md) | Accepted in #1309 | #616 TUI language selection and symbol tools. No managed activation. |
| [120: Read-only discovery of installed Bundles](120-local-bundle-discovery.md) | Accepted in #1304 | #1189 shared local diagnostics with no network, mutation or activation. |
| [119: Consented language download](119-language-download.md) | Accepted in #1300 | #1189 explicit retrieval of one portable language package. No startup request or activation. |
| [118: One Talos Bundle file format](118-tbnd.md) | Accepted upon reviewed #1297 merge | #1189 / I367 single .tbnd file for plugin distribution and the Kit. |
| [117: Signed offline Bundle installation](117-signed-offline-bundle-installation.md) | Accepted upon reviewed #1292 merge | #1189 / I366 signed offline candidate, installation and rollback. No activation or production keys. |
| [116: Portable language archives](116-portable-language-archives.md) | Accepted upon reviewed #1290 merge | #1189 offline schema 2 reader and author tooling. Publisher trust and installation are separate. |
| [113: X11 window capture](113-x11-window-capture.md) | Proposed | #1192 / I359 optional X11 helper dependency and capture boundary. |
| [115: Independent semantic and pixel observations](115-computer-semantic-observation.md) | Proposed | #1192 / I362 per-operation observation and input admission. |
| [114: Linux accessible text replacement](114-linux-accessible-set-value.md) | Proposed | #1192 / I359 session-bound AT-SPI SetValue. |
| [112: Linux desktop backend qualification](112-linux-computer-backend-qualification.md) | Proposed | #1192 / I359 native niri inventory and focus. |
| [111: Computer executor domain contract](111-computer-executor-domain-contract.md) | Accepted on #1220 merge | #1192 / I356 desktop executor contract. |
| [110: Host-owned stdio MCP process supervision](110-host-supervised-stdio-mcp.md) | Accepted | #1033 / I352 host guard ownership and native macOS acceptance. |
| [106: SQLite native upgrade](106-sqlite-native-upgrade-and-error-type-migration.md) | Proposed | Five-consumer dependency/type migration, old-data compatibility, native path comparison; no patch release. |
| [104: Domain persistence and cross-host composition](104-host-composition-ownership-boundary.md) | Accepted on reviewed #936 merge **for ownership/placement only**; E2/E3 API, runtime wiring, native/local conformance and code separately gated. |
| [103: Azure OpenAI transport](103-azure-openai-transport-boundary.md) | Accepted on reviewed #918 merge | I323 / #914 atomic claim; Chat/Responses reuse, deployment/v1 paths and explicit credential boundary. |
| [102: Operation approval presentation](102-operation-approval-presentation.md) | Proposed | Typed operation summary, single-use decisions and in-process UI event migration. |
| [101: Default background completion continuation](101-background-completion-continuation.md) | Proposed atomic acceptance in #893 | BG-CONTINUE-001; independent exact-head review and target-branch merge required; no current implementation authority. |
| [100: Native clipboard image input](100-native-clipboard-image-input.md) | Proposed | Explicit host acquisition, OS ABI isolation, attachment retention and public UI event migration. |
| [099: Session-owned worktree admission](099-session-owned-worktree-admission.md) | Accepted on #889 merge | Ordinary workspace files allowed; external paths require authorization with human fallback; verified Session worktrees join the same workspace boundary. |
| [098: Model-Selectable Per-Process Memory Limits](098-model-process-memory-limits.md) | Proposed / independent design review passed | I316 / PROCESS-001; per-process memory policy, explicit inheritance, native enforcement/failure evidence; activation and implementation pending. |
| [097: Validation Host Execution API](097-validation-host-execution-api.md) | Accepted / I315 Complete | Unsafe sync host runner removed; injected owned async execution merged in #847 (`add669403`), native/SDK/review gates passed and #852 closed owners; next minor only, no 0.10 patch release. |
| [095: Custom-Model Capability Authority](095-model014-catalog-capability-authority.md) | Proposed / I311 #813 | Unique canonical identity, explicit-negative overrides and per-field provenance; no implementation authority before atomic claim merge. |
| [093: Wire-Protocol Family Expansion Boundary](093-openai-responses-protocol-boundary.md) | **Proposed / #724 intake (amended 2026-10-20)** | Umbrella principles for all wire families (confirmed-support default, statelessness, no cross-protocol downgrade, model-level resolution) plus the OpenAI Responses contract for PROVIDER-008-A. No claim or implementation yet. |
| [092: Embedded Skill Progressive Disclosure](092-embedded-skill-progressive-disclosure.md) | Accepted / I303 Complete | Effective at #720 merge `9b7ba281`; confined shared disclosure, RuntimeHandle skill context, opt-in `skill_read`. |
| [091: Test-Only Current-Process Handle Snapshots](091-test-only-current-process-handle-snapshots.md) | Accepted via #718; TEST-004 amendment proposed #730 | I305 known-resource acceptance becomes effective only after #730 protected review/CI/CAS/main merge; retain I302 unknown-resource residual and historical failed +2 gate. |
| [090: Invocation-Bound Search Endpoint Authority](090-invocation-bound-search-endpoint-authority.md) | Accepted contract / #712 activation proposed | Opt-in owned prepared network call; complete manifest/config Session grant binding, live Agent-minted authority, controlled compatibility rehosting and real-dispatch gates. Acceptance/effective scope only after exact-head protected review, CI and #712 merge. |
| [089: Structured Git Effect Authorization](089-structured-git-effect-authorization.md) | Accepted / I300 activation proposed (#704) | Maintainer accepted 2026-10-11; literal paths, actual repository/index effects, configured execution authorization and diff fidelity. Claim and activation effective only upon #704 merge. |
| [088: Trusted Todo Result Presentation](088-trusted-todo-result-presentation.md) | Accepted / I299 Complete | Producer-owned bounded transient spans; exact-text/invocation binding, literal fallback and raw-history preservation delivered by #701 (`69092675`). Public Rust API migration remains required for the next pre-1.0 minor release; no release authorized. |
| [087: Authoritative Context Budget And Recovery](087-authoritative-context-budget-recovery.md) | Accepted / I298 | Shared admission telemetry, bounded request-only recovery, raw-history preservation and presentation API migration. |
| [086: Frame-Aware Browser Invocation Boundary](086-frame-aware-browser-invocation-boundary.md) | Accepted / I295 | [#683](https://github.com/wjhuang88/talos/pull/683) delivered the opt-in v2 host contract, raw admission and one-shot permission. |
| [085: Talos-Owned Web Search Routing And Backend Boundary](085-talos-owned-search-routing-boundary.md) | Accepted / I288; A1 accepted via #902 | Existing SearchRouter, permission, source and G/H route gates retained; [A1](085-talos-owned-search-routing-boundary.md#amendment-a1--equivalent-build-package-retirement-2026-11-10-accepted-via-902) permits only evidence-backed, API-equivalent Cargo package substitution, the claim/ADR gate became effective with #902 merge; implementing L1 remains separately gated. |
| [083: Shared Evaluation Context And Delivery Boundary](083-shared-evaluation-context-boundary.md) | Accepted / I284 | Shared Runtime owns explicit revision-bound evaluation context and Delivery projection; Desktop is a client. No new durable schema or automatic evaluation is authorized. |
| [084: Session-Bound Desktop Evaluation Evidence Source](084-desktop-evaluation-evidence-source-contract.md) | Accepted / I287 | Runtime-owned, session-bound, revision-bound ephemeral evidence producer; Desktop remains a projection client and Delivery fails closed without current authoritative evidence. |
| [082: Owned Unix Sandbox Command Cancellation](082-sandbox-command-cancellation-ownership.md) | Accepted / I283 Active | Maintainer accepted owned-group cancellation and narrow Unix ABI use; deliberate group escape remains an unimplemented residual. Implementation and protected review are pending. |
| [080: Correlated Tool Activity Presentation](080-correlated-tool-activity-presentation.md) | Accepted by maintainer; I279 implementation pending | FIFO invocation identity and display body; preserve legacy history events, no execution authority; external exhaustive-match migration requires a pre-1.0 minor release. |
| [079: Rust Language Plugin Guest Buffer Boundary](079-rust-language-plugin-guest-buffer-boundary.md) | **Accepted / I278; #575 merged 2d4e064f** | Versioned guest-owned request buffer handshake; guest-only unsafe export attributes, no unsafe memory operations; bounded admission/execution and independent implementation review required. |
| [072: Capability, Provider, Plugin And Bundle Boundary](072-capability-provider-bundle-boundary.md) | **Accepted / I253 governance** | Supersedes ADR-029 package terminology only; separates executable Plugin from distributable Bundle. Runtime, API/schema and installation changes require separately claimed children. |
| [076: Language Provider Default Distribution Policy](076-language-provider-default-distribution-policy.md) | **Accepted / LANG-003** | Preserves current defaults and requires explicit verified Bundle distribution, per-language fallback and measured compatibility evidence. |
| [077: Consented On-Demand Bundle Resolution](077-consented-on-demand-bundle-resolution.md) | **Accepted / DIST-001-B** | Requires exact-identity consent, verified bounded download/quarantine, separate activation and fail-closed network behavior. |
| [078: Read-Only Browser Provider Connector](078-read-only-browser-provider-connector.md) | **Accepted / BROWSER-001** | Constrains the first connector to bounded read-only `fetch_url` context, redaction, origin/TTL and permission/disclosure boundaries. |
| [071: Local Convergence And Scoped Remote Gates](071-local-convergence-and-scoped-remote-gates.md) | **Accepted / governance workflow** | Converge locally and keep repairs scoped. Remote Issue-owner reconciliation gates dependent CI tests. Exact-head CI and applicable independent review remain required. |
| [070: Shell Auto Classifier Context And Precedence](070-shell-auto-classifier-context.md) | **Accepted / I243 Complete** | Claude-like shell classification after deterministic Deny/Ask, using isolated exact-action and trusted-environment context. Decision-only; I244 is Review/Claimed under effective claim #465. |
| [068: Windows Job Object Process Ownership](068-windows-job-object-process-ownership.md) | **Accepted / I225 Complete** | Decision-only contract for assigned-before-exec Job Object ownership, allowlisted stdio handles, kill-on-close descendants, bounded OS-ABI/unsafe and fail-closed migration. D1-B implementation remains separately gated; Windows background admission remains fail-closed. |
| [066: First-Class Scoped Permission Grants](066-first-class-scoped-permission-grants.md) | **Accepted / PERM-006-B Review/Claimed** | Decision content commit `17088d88` separates session grants from policy rules and freezes Deny/multi-facet/provenance/external-path boundaries plus the v0.9+ API migration. I219's claim became effective through PR #359 merge `781bb112`; its locally converged implementation still requires stable-candidate CI/review/CAS. |
| [067: Agent-Owned Permission Pipeline And Migration Contract](067-agent-owned-permission-pipeline.md) | **Accepted / I220 Complete** | Decision commits `c21bb7f3`/`820586ea`; PR #373 merged as `5d2d2dcf` after exact-head CI `32619757871`, independent permission/security/API review `5384374028` and CAS. I221 separately owns implementation. |
| [065: Encapsulated Permission Rules And Diagnostic Provenance](065-structured-permission-rule-provenance.md) | **Accepted / I189 Complete** | Decision content commit `dae98460` became effective through PR #355 merge `9579df7a`. I189 implemented the boundary at Completion Commit `6b577d6a`; PR #356 merged as `54241bdd` after exact-head CI `32511672926`, independent Agent-role review `5376591491` and CAS. |
| [064: Bounded Model-Assisted Auto Permission Decisions](064-bounded-model-assisted-auto-permission.md) | **Accepted / I218 Complete** | Completion Commit `a289a07f`; exact-head CI `32505438495`, independent security review `5372825090`, CAS and PR #353 merge `c129d4a5` passed. Default-on means attempted assistance, never default Allow; only capability-relative atomic no-clobber creation is initially eligible. No behavior or child authority is granted. |
| [069: Model-First Permission Triage](069-model-first-permission-triage.md) | **Accepted / I242 Complete** | Decision-only boundary for deterministic-first, model-assisted triage of bounded read-only/local-validation requests. Accepted with decision content `8c570f84`, PR #457 merge `3e423259`, exact-head CI `33464911927` and independent reviews `5488254817` + `5488336387`; I241 implementation remains separately claimed and reviewed. |
| [063: Bounded Runtime Shutdown And Finalizer Coordination](063-bounded-runtime-shutdown-finalization.md) | **Accepted / I214 Complete** | One SDK/actor admission-start arbiter, validated borrowing structured shutdown, first-valid-request arbitration, one total deadline, actor-owned ADR-058 reconciliation, frozen ordered finalizers and a redacted shared report are accepted at Completion Commit `6719c876`. RUNTIME-005-B later completed through I216 at `c123328d`; C is Ready/Unclaimed and TOOL-024 production remains dependency-gated. |
| [062: Typed Provider Retry Progress Boundary](062-typed-provider-retry-progress.md) | **Accepted / I210 Review** | Provider retry progress uses a defaulted additive request-local typed channel, existing non-exhaustive Agent/session events and a distinct reconnecting phase. Retry policy, persistence and dependencies remain unchanged; implementation evidence is `6efee2b8`. |
| [060: Supervised Background Command Job Lifecycle](060-supervised-background-command-jobs.md) | **Proposed / I188 Review / PR #228** | Session-owned bounded supervisor, explicit `background:` permission resource, live-only terminal event and Unix-first group cleanup are proposed. Independent exact-head review gates acceptance; production still waits for RUNTIME-005 and PERM-006-C, and Windows waits for a separate D Job Object decision. |
| [061: Canonical Work Domain And Todo Migration Boundary](061-canonical-work-domain-and-todo-migration.md) | **Proposed / I196 Active** | One Work Graph is the long-term planning authority; current `talos-session` Todo remains the sole durable authority until a separately reviewed P1 compatibility/cutover slice. No new crate, schema, dual-write or public API is authorized by P0. |
| [059: Desktop Renderer, Host, And Motion Quality Boundary](059-desktop-renderer-host-motion-boundary.md) | **Accepted / I194 Complete / I277 Active** | Maintainer accepted isolated GPUI renderer/native/execution-domain boundary; dependency verification, actual platform behavior and measured interaction performance are not self-certified by acceptance. |
| [058: Partial-Turn Durable Finalization Boundary](058-partial-turn-durable-finalization.md) | **Accepted / I187 Complete** | One atomic, idempotent Success/Error/Cancelled finalizer, closed display-safe partial prefixes, explicit turn outcomes and first-writer conflict semantics gate separately claimed SESSION-008-B. No B or RUNTIME-005 implementation is authorized by acceptance. |
| [008: Bundled SQLite for Local Storage](008-sqlite-bundled-storage.md) | **Accepted; amended by I183** | Exactly four runtime consumers plus quarantined non-runtime `talos-models`; locked-metadata validation rejects allowlist, version, bundled-feature, or quarantine drift. |
| [056: Transactional Steering Submission And Turn Ownership Boundary](056-transactional-steering-submission-boundary.md) | **Accepted (2026-08-06)** | Durable structured queue custody, receipt-based ownership transfer, generation-safe lifecycle, Actor user/Scheduler arbitration, transcript-before-journal finalization and exact request-plan semantics are authoritative. PR #131 merged at `685d3b4f4088a172551f8c844a89f5dee9469430`; exact Head `90165cace4625c0f27616b3e1b9871bcb6a10186`, CI `31010166558`, and rebuilt real-terminal acceptance passed. Issue #136 is a non-blocking diagnostic wording residual. |
| [057: Windows PowerShell Process Boundary](057-windows-powershell-process-boundary.md) | **Accepted (2026-08-01)**, [I419 amendment](057-windows-powershell-process-boundary.md#i419-amendment-for-redirected-text-on-2026-12-26) accepted in [#1522](https://github.com/wjhuang88/talos/pull/1522), [I434 amendment](057-windows-powershell-process-boundary.md#i434-native-pipeline-decoding-and-status) accepted for #1557 in [#1591](https://github.com/wjhuang88/talos/pull/1591) | Windows uses one native `powershell.exe -NoLogo -NoProfile -NonInteractive -Command` boundary; Unix retains `bash`/`sh -c`; child environment removal is local; timeout is one absolute direct-child boundary; reusable Windows templates use an inert-token allowlist. PR #126 merged at `592254d73a98166df48da0139a02df67e9cd2cd6`. |
| [053: Tool Registration Composition](053-tool-registration-composition.md) | Accepted; I158 Review | Current checked-contribution/outer composition boundary remains authoritative. I158 closure still requires scheduler/status exception disposition and final documentation. |
| [054: Alternate-Screen App-Owned Transcript Rendering](054-alternate-screen-app-owned-transcript-rendering.md) | Accepted; I184 amendment Accepted; I186 delivered | TUI owns full-frame alternate-screen rendering, history reflow and terminal restoration. Bounded application-owned visible-cell selection completed at `a5115f5c` after exact-code-head Alacritty and Terminal.app acceptance. |
| [052: SDK Publication And Composition Boundary](052-sdk-publication-and-composition-boundary.md) | Accepted | Runtime/SDK publication and composition work remains gated through I158-I162; no implicit publication authorization. |
| [049: Steering Queue Projection Boundary](049-steering-queue-projection-boundary.md) | Accepted; extended by ADR-056 | Engine owns queued steering state and read-only UI projection before durable Actor acknowledgement. ADR-056 owns transactional consumption, custody and later-Turn execution. |
| [042: Embedded Durable Runtime Session Boundary](042-embedded-durable-runtime-session-boundary.md) | Accepted | Durable successful turns and host-selected session binding remain the runtime/session foundation for steering persistence. |
| [039: Runtime Event Semantic Single-Flow Boundary](039-runtime-event-semantic-single-flow.md) | Accepted | Canonical ordered lifecycle, live output and actor-owned persistence remain mandatory for protocol and runtime work. |

## Accepted Core Boundaries

The following Accepted ADRs remain active unless their own files say they are superseded or amended:

| Range | Areas |
|---|---|
| [001](001-runtime-self-evolution.md)–[006](006-event-architecture-boundary.md) | evolution, storage, TUI/session event architecture and single-flow ownership |
| [007](007-process-hardening-unsafe.md)–[013](013-provider-config-schema-boundary.md) | process unsafe, local storage dependency, tool provenance, Git/search dependencies, Guardian/exec policy and provider schema |
| [014](014-log-retention-and-rotation.md)–[018](018-tui-job-control-unsafe.md) | bounded logs, embedded prompts, layered memory, exploration storage and TUI job-control unsafe |
| [020](020-tree-sitter-code-analysis.md)–[026](026-multi-resource-tool-permissions.md) | tree-sitter, tool-call protocol, shared agent config, credentials, embeddable runtime, ripgrep libraries and multi-resource permissions |
| [027](027-plugin-runtime-boundary.md)–[034](034-reasoning-thinking-boundary.md) | plugin/runtime extension boundaries, command taxonomy, loopback dashboard, wasmtime review, associative memory policy and reasoning data |
| [036](036-zstd-compression-dependency.md)–[042](042-embedded-durable-runtime-session-boundary.md) | session compression/log format, workspace trust, runtime events, logical sandbox evidence, scheduler API and durable runtime sessions |
| [045](045-transient-model-private-tool-projection.md)–[057](057-windows-powershell-process-boundary.md) | model-private edits, memory admission, external-path authorization, model variants, transactional steering, multimodal/image safety, SDK/tool composition, TUI transcript and Windows shell/process boundaries |

Use the individual ADR document—not this range summary—when making implementation or review decisions.

## Superseded / Deferred Decisions

- [011: Guardian Approval Boundary](011-guardian-approval-boundary.md) — Superseded by ADR-064;
  retained as the historical disabled-by-default/read-only first-version boundary.
- [019: TUI Splash Scrollback-Only Boundary](019-tui-splash-scrollback-boundary.md) — Superseded by amended ADR-054.
- [035: TUI Conversation History Scrollback Boundary](035-tui-history-scrollback-boundary.md) — Superseded by amended ADR-054.
- [043: Defer Persistent Task Runtime](043-defer-persistent-task-runtime.md) — Persistent task runtime intentionally not authorized.
- [044: Defer Multi-Instance Discovery](044-defer-multi-instance-discovery.md) — Automatic A2A discovery intentionally not authorized.

## I169 / ADR-056 Acceptance Evidence

ADR-056 acceptance is bound to:

- exact implementation Head `90165cace4625c0f27616b3e1b9871bcb6a10186`;
- exact-head CI run `31010166558` / CI #1233, attempt 1, all jobs successful;
- independent architecture/code review and completed remediation;
- rebuilt real-terminal A/B/C queue, restart, restoration, fork, delete and recovery walkthrough;
- release binary SHA-256 `2fe9f07679bd3f513165e849c59335ef11f47662852283c8f22051e954b2683d`;
- merged PR #131 / completion commit `685d3b4f4088a172551f8c844a89f5dee9469430`;
- maintainer acceptance and merge authorization;
- TUI-044 / I169 completion and Issue #119 closure.

Issue #136 remains Open and independently owns only direct `/delete` recovery-command wording. It
does not reopen ADR-056's accepted custody, retryability or no-false-success boundary.

## I170 / ADR-057 Acceptance Evidence

ADR-057 acceptance is bound to:

- exact implementation Head `8cfe8edb2dbda581244f583fb809591391a54298`;
- exact-head CI run `30705366763` (`CI` run 718);
- Windows walkthrough artifact `8820174164`;
- merged PR #126 / completion commit `592254d73a98166df48da0139a02df67e9cd2cd6`;
- accepted security review at `docs/reference/I170-WINDOWS-SHELL-SECURITY-REVIEW-2026-08-01.md`;
- maintainer readiness and merge authorization.

The accepted residual remains direct-child-only timeout cleanup. Full descendant process-tree
supervision, a PowerShell grammar parser, PowerShell 7 selection and Job Object lifecycle remain
outside ADR-057/I170.

## Writing And Review Rules

Write or amend an ADR when work:

- chooses between materially different architectures;
- changes security, permission, process, persistence or public API boundaries;
- relies on an assumption whose failure changes the product contract;
- overrides an existing constraint;
- supersedes an Accepted decision.

Every proposed decision must name validation and reversal triggers. Every acceptance must point to
implementation/review evidence. Passing tests alone does not establish acceptance for security- or
architecture-sensitive work.

## History

The original detailed decision descriptions and ordering are retained at:

- [`DECISIONS-INDEX-pre-I170-closeout-2026-08-01.md`](DECISIONS-INDEX-pre-I170-closeout-2026-08-01.md)

All individual ADR documents remain in this directory and are not replaced by the compact index.

- [ADR-094: Gemini protocol/authentication](094-google-gemini-protocol-boundary.md) — accepted
  proposal effective only with governance #811; PROVIDER-008-B / I310 / #810.

- [ADR-105: Selected CLI Session History Recovery](105-selected-session-history-recovery.md)
  — proposed emergency candidate; independent safety/API review pending.
