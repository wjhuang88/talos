# I363 — Legacy Git command authorization candidate

Status: Design archived after acceptance. See the [accepted ADR-089 amendment](../decisions/089-structured-git-effect-authorization.md#i363-legacy-git-command-level-compatibility--accepted-amendment). Claim #1269 and source #1268 track implementation. Historical acceptance #919 remains open. The proposal and audits below preserve the original decision record.

## Revised contract

Preserve precise preparation on capable Git. For root Checkout and Commit, verified unsupported preflight capability before mutation may nominate a distinct native direct-argv command-level stage. Do not require the missing precise attribute/configuration source set or an equivalent reconstruction merely to present command-level approval. Unknown transitive effects are disclosed, not represented as verified absent. This is not precise source equivalence or OS confinement.

Use existing command-level policy semantics and supervisor, not a new Git-specific permission system. Preserve applicable explicit Deny, existing enforceable restrictions and Read/Execute boundaries; where a mandatory restriction cannot be honored under command-level authority, refuse. Human approval cannot override Deny. No extra preparation reads, automatic model approval, reusable grant, shell interpolation, writer substitution or automatic retry. Require fresh trusted human ApproveOnce even under ordinary Allow. Freeze executable, argv, cwd, repository identity, environment, available admitted evidence, invocation and policy revision; revalidate before one-use dispatch. Unknown configuration sources are not certified or silently read by Talos. Ordinary native command transitive effects are within the disclosed command-level scope only where existing policy permits that scope.

## Proposed ADR-089 amendment (not accepted)

For individually reviewed root Checkout and Commit cases, a proven unsupported fixed preflight query before mutation and before consumption of a precise mutation grant may terminate precise preparation and nominate a separate command-level stage in the same invocation. Nomination confers no authority. Preserve existing command-level restrictions, original deadlines and process supervision. Require a fresh trusted human single-use approval of the frozen command, disclose incomplete effect analysis, and consume its distinct proof once. Complete precise source discovery is not a prerequisite of this separate contract. If the command-level policy or trusted human channel is unavailable, refuse. No transition after denial, cancellation, timeout, malformed result, generic runner failure, identity drift, budget exhaustion or mutation. No automatic retry.

## Query dispositions for review

| Query | Candidate disposition |
|---|---|
| GIT_ATTR_SYSTEM / GIT_ATTR_GLOBAL | Early root Checkout/Commit candidate |
| GIT_CONFIG_SYSTEM / GIT_CONFIG_GLOBAL | Early root Checkout/Commit candidate; combined unsupported queries must not require reconstruction of the missing precise source set |
| GIT_SHELL_PATH | Retain refusal for receiver/helper cases pending separate audit |
| check-attr --source | Retain refusal at late consumed-proof site; no reopening mutation authorization |

These are proposed eligibility boundaries, not verified production classification. Review exact fixed-query evidence and actual call sites. Do not infer unsupported from version or exit code alone. Other operations retain current behavior. No additional probe authority.

## Approval presentation

Reuse ordinary command approval layout and shortcuts. Add “当前 Git 不支持完整影响分析，本次需人工确认。” Show exact command, cwd and command-level scope including possible configured helpers. Mask secrets without concealing material authority. Offer ApproveOnce or Deny only; remove persistent approval from rendering and input handling. Unsupported hosts refuse.

## Existing execution boundary audit (main 035e8b945f6bfdd4b9e7e4cacdc70ef28ded8979)

- prepared_add.rs:702–739 already constructs FrozenCommand for Pull, Add, Commit and Checkout; reuse the existing native command representation rather than introduce a second argv builder.
- 1484–1500 adds operation-specific Execute/Remote capabilities and removes configuration-chain authority only after discovery and revalidation. These existing facets are not a human-only command proof.
- 1599 and 1091 are receiver-related shell lookup sites; retain refusal for Push. The remaining caller at 2376 needs separate audit before any eligibility claim.
- 3622 onward requires Phase::Mutation, admitted auxiliary evidence and configuration, revalidation and operation-specific checks. Do not simply catch a discovery error and call execute_admitted with missing evidence.
- 5420 onward has a separate PullCommandMutation dispatch; 5480 and 5517 execute the precise path after admission, with 5513 consuming an AdmittedInvocation for the exact request and plan identity. The current stage error path completes with error, not a new admission.
- Candidate design: a distinct command-level admission stage, only after reviewed eligibility and before mutation, with refusal if the shared policy pipeline cannot represent the stage safely. Never synthesize a completed precise plan. Existing FrozenCommand is a representation, not authority.


## Shared Agent admission audit

- talos-agent/src/tool_execution.rs:957–1045 builds PermissionAuthorizationRequest from actual profile and input, rejects ambiguous evidence, requires plan identity and filters prepared command evidence to registered built-ins before authorize_prepared_plan_with_evidence.
- permission_pipeline.rs:939–1000 evaluates policy first; Allow can bypass resolver, Deny returns immediately, Ask may use model assessment unless explicit Ask. Consequently neither existing Ask nor FrozenCommand alone guarantees human-only admission. A trusted internal stage requirement must force a fresh human checkpoint even when ordinary policy permits Allow, without overriding Deny or policy incompatibility.
- permission_pipeline.rs:213–243 distinguishes ObservedHuman from legacy unattributed choices. Require trusted adapter provenance and AllowOnce; an ObservedHuman label alone is insufficient; reject Session, legacy/unattributed or model responses. The existing grant_source default at 497 is not proof of observed human input.
- Preserve registered builtin trust, plan identity, stage deadline and permission revision binding. Do not let model input or plugin evidence set or remove the requirement. Verify actual attribution propagation and MCP/SDK/headless behavior before acceptance.

This audit narrows the design but does not establish an existing reusable human-only proof producer. The remaining MCP and resolver-to-proof audit is a blocker, not an implementation claim.

## Resolver, MCP and native execution review

- Agent permission_pipeline.rs:995–1103 resolves prepared commands to ordinary ApprovalChoice and signs once/session grants; 1115–1132 admits the exact prepared identity. Existing choice-only route is insufficient for observed-human authority. Headless pipeline at 1170 uses Unavailable interaction and no resolver.
- MCP server/handler.rs:293–355 reserves request IDs, retains permission/invocation deadlines, checks stage history, constructs PreparedReview, authorizes and executes each stage; server/permission.rs:250–281 delegates to the same Agent pipeline. Carry the internal human-only requirement through both entry points; reject unsupported hosts before dispatch. Do not rely on MCP request origin as human attribution. SDK host support is not established; fail closed unless a trusted observed-human adapter is verified.
- prepared_add/pull_command.rs implements bounded config capture, verify_host, command facets, fresh plan identity and PullCommandMutation. execute_pull_command revalidates, verifies retained config, and dispatches run_native_pull_command via run_command_output with bounded deadline/output and truthful partial-effect reporting. Reuse this pattern, not its Pull-specific authority or configuration assumptions.


### Human decision and presentation

In crates/talos-cli/src/approval.rs:76–119 the terminal resolver uses a request UUID, a one-shot response and a timeout. Both choice-returning methods discard attribution via into_choice. Lines 123–155 render Always approve even for GrantScope::Once. The synchronous prompt_choice below is test-only. In crates/talos-agent/src/permission_pipeline.rs:400–410 the default prepared resolver returns ApprovalChoice and ignores the command evidence parameter. Switching the preview to Once alone would leave the wrong choice visible and would not establish who responded.

Reuse the normal prompt layout. For this stage only, keep [1] Approve once and [3] Deny on CLI. Remove [2] from the rendering and input handler. Never remap it to approval. Pass the frozen command and cwd through trusted details, without rebuilding execution arguments from display text. Test the real event loop, including stale key events, cancellation and a disconnected terminal. Verify equivalent controls separately on TUI and Desktop before enabling either.

The Agent should retain one pending request bound to the reviewed adapter, invocation, stage, frozen plan, policy revision and original deadline. Only the matching live adapter response to the displayed request can complete it. Consume that pending request atomically on resolution or retire it on cancellation or timeout. Reject generic resolver choices, caller-supplied attribution and unsolicited responses. A UUID correlates events but cannot attest to a human. If a reviewed adapter cannot be distinguished from an arbitrary resolver, refuse. The Agent alone may issue the stage-specific proof after a valid ApproveOnce. The writer must independently require and consume that proof once, even if an ordinary grant exists.


## Revised acceptance and review gates

Test separate 17 MiB Checkout and Commit on original Scoop Git 2.36.1 and capable comparator. Combined unsupported attribute/configuration discovery must be eligible for the command-level route when all command-level gates pass; verify actual writer and repository effects. Test capable Git unchanged, unsupported lookalikes, explicit Deny, incompatible mandatory restrictions, no trusted human channel, ordinary Allow/session without human response, denial, cancellation, timeout, stale binding, replay, no duplicate writes and truthful partial effects. Distinguish unknown precise source evidence from missing evidence required by the command-level contract. Audit actual policy evaluator and supported host input handlers; prove no bypass of existing command-level constraints. Document six query dispositions and update both READMEs after validation. #919 original precise-source acceptance is superseded as a product target by maintainer direction, but issue closure and formal scope reconciliation remain pending governed acceptance and native evidence.

Independent security/API review and explicit ADR acceptance remain required before production implementation. No production code changed, no local Rust validation claimed. Earlier draft's mandatory complete configuration-source discovery and transitive precise effect proof are superseded; the historical source audit above remains evidence, not operative requirements.

## Implementation decision checkpoint — maintainer direction 2026-12-12

Use the existing command-level policy implementation, not a second permission
system. The source audit of talos-permission/src/native_pull_command.rs confirms
that command_tool already recognizes git:checkout-command and git:commit-command.
native_pull_command_restriction routes non-Pull capabilities through
ordinary_transitive_effect_restriction: scoped explicit Ask on unknown
transitive effects refuses; transitive_effect_restriction conservatively refuses
active non-Internal Deny and preserves explicit human checkpoints. Reuse these
checks, the exact native command facet and the existing frozen command and
supervisor. Do not change policy precedence or relax these conservative checks.

Implement in the following order after the design gate:
1. Typed unsupported fixed-query outcome, restricted to reviewed early root
   Checkout/Commit sites. Preserve all other errors and existing budgets.
2. Separate command stage using existing command capabilities and fresh plan
   identity, without manufacturing a completed precise plan.
3. Internal Standard/HumanOnce approval requirement (names illustrative).
   Evaluate policy first; Deny wins. HumanOnce forces fresh approval even on
   Allow or existing session grant, disables model assessment and persistent
   grant, and requires a live response through a trusted host channel.
   Reuse existing permission admission and one-use proof; ensure an ordinary
   proof cannot authorize this stage. No new credential service or
   cryptographic human attestation is required within the trusted host boundary.
   Arbitrary SDK resolver attribution is not trusted host registration.
4. Adapt terminal and typed TUI channels, then Desktop only after its input
   boundary is verified. Keep ordinary layout, remove persistent option in
   both rendering and input handling for HumanOnce. Headless, generic SDK and
   MCP without verified trusted interaction refuse. Test the actual dispatch
   path and cancellation/revision fencing, not just mock resolver labels.
5. Run negative policy/proof/eligibility tests, capable Git regressions and
   separate native Scoop Git Checkout/Commit acceptance; record exact writer
   and effects and update user documentation.

The design review assesses this contract and its feasibility, not a claim
that implementation tests have already passed. Implementation PRs require
independent protected-scope security/API review before merge; design acceptance
does not waive it. Existing runtime behavior remains unchanged until reviewed
implementation. The initial scope is root Checkout/Commit only.
