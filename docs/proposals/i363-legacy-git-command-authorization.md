# I363 — Legacy Git command authorization candidate

Status: Proposed; non-operative. Claim #1269; source #1268; historical acceptance #919 remains open. This is a review candidate, not an accepted ADR or implementation authorization.

## Scope and source audit

The initial candidate is Checkout and Commit only. Other operations retain existing behavior. At the claim baseline c040c88a36bb6ca58a0feb0ed9758df0fe890b6d, prepared_add.rs contains the following query sites:

| Query | Site | Eligibility constraint |
|---|---|---|
| GIT_ATTR_SYSTEM | inspect_attribute_path_at, 3587; shared discovery 1420 | Candidate for root Checkout/Commit; child and Push callers excluded initially |
| GIT_ATTR_GLOBAL | same | same |
| GIT_CONFIG_SYSTEM | inspect_config_paths, 3530; shared 1434 and target conditional 1285 | Excluded; required configuration evidence must remain available |
| GIT_CONFIG_GLOBAL | same | same |
| GIT_SHELL_PATH | inspect_git_shell_path, 2350 | Excluded; no receiver or helper exception |
| check-attr --source | target filter prediction, 3839 | Excluded; late failure after admission cannot reopen authorization |

These are source locations, not proof of eligibility. Existing runner errors conflate capability failures with other errors. The previous I324 test-only evidence does not prove a production fallback. Audit the actual callers, permission producer/consumer and supervisor before final ADR acceptance.

## Proposed ADR-089 delta (not accepted)

Proposed insertion after the prohibition on automatic fallback:

> For root Checkout and Commit only, before mutation and before consumption of a precise mutation grant, a verified unsupported GIT_ATTR_SYSTEM or GIT_ATTR_GLOBAL query at initial sender discovery may end precise preparation and nominate one separate direct-argv command stage within the invocation. Nomination grants no execution or read authority. Retain all supported inspections and independently establish required policy, configuration and identity evidence under existing permissions. Require a fresh, trusted human approval for this exact command once. Consume its distinct proof at most once at matching supervised dispatch. If any prerequisite is missing, refuse. No other query, operation or subsequent failure may initiate this transition.

### Decision order

1. Continue precise preparation on success. On ambiguous failure stop. On an eligible unsupported query invalidate the incomplete plan and record the failed query and selected executable. Never restart the invocation or reset its deadline.
2. Account for checks the early return would have skipped. In particular, an unattempted GIT_CONFIG_SYSTEM/GLOBAL lookup is unknown. If required configuration discovery is also unsupported and no independently reviewed equivalent evidence exists, stop before presenting approval. Do not infer empty configuration from missing evidence. This combination may still block Scoop Git 2.36.1. Test both combined failure and isolated attribute failure.
3. Evaluate operation-specific command authority including transitive effects. If finer restrictions cannot be enforced, stop. Present one ordinary single-use prompt only after these checks. Reject stale or mismatched responses. Revalidate and consume once before starting the writer. Report uncertain effects after dispatch without retry.

### Binding and failure semantics

Preserve precise prepared authorization as the default. Only an explicitly classified, evidenced unsupported query before mutation can nominate a candidate; no version-only decision, generic exit-code inference, malformed response, timeout, cancellation, denial, stale identity, budget exhaustion or runner failure may nominate it. Unsupported classification must be tied to the selected executable and exact fixed query. If evidence is insufficient, retain refusal.

Prefer reuse of the existing command-level proof and supervised executor, not a new permission system. The proposed integrated stage requires explicit amendment acceptance. Until then retain refusal and the existing separate-invocation guidance. Do not transfer a precise-plan approval to a command-level request. Discard incomplete plan authority, preserve all already applicable restrictions, and require a fresh human-only AllowOnce for the frozen native command. No model approval, persistent grant, shell interpolation, writer substitution, automatic retry or unapproved preparation reads. Explicit Deny and finer-grained restrictions remain authoritative; if policy compatibility cannot be established, refuse. No trusted human channel means refusal.

Bind executable identity, argv, cwd, repository identity, relevant environment/configuration evidence and invocation identity. Revalidate before consuming the single-use proof and dispatch; fail closed on drift. Command-level approval covers ordinary transitive effects, not an exhaustive effect manifest or OS confinement. Do not claim precise source equivalence. Reuse existing deadlines, output bounds, process supervision, cancellation and partial-effect reporting.

## Approval presentation

Reuse the ordinary command approval UI, shortcuts and denial/cancellation states. Add only “当前 Git 不支持完整影响分析，本次需人工确认。” to the ordinary summary. Use existing details for the exact command and cwd, and the command-level scope including possible configured helpers. Mask credentials; do not hide material authority. Offer ApproveOnce (single-use AllowOnce) or Deny. Omit reusable shortcuts. If the actual command cannot be shown safely and faithfully, refuse. No new approval screen or broad remembered grant.

## Review and acceptance

Before accepting the amendment, trace each candidate from query through operation dispatch, policy compatibility, human approval producer, proof consumer and supervisor. Prove no route around existing Read/Execute boundaries, explicit Deny or headless restrictions. Include negative tests for unsupported lookalikes, malformed responses, cancellation, timeout, denial, stale identity/config/env, replay, no duplicate writes and policy incompatibility. Verify supported Git retains the precise path. Validate separate 17 MiB Checkout and Commit on original Windows Scoop Git 2.36.1 and a capable comparator, with selected writer and actual repository effects. Keep #919 original acceptance outstanding until explicit scope disposition. Update both READMEs after verified behavior.

Independent security/API review and separate maintainer acceptance required before production implementation. No new unsafe, dependencies, permissions or production code in this proposal. Source audit incomplete; no local Rust validation claimed.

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

### Narrow first implementation candidate for review

Only root Checkout and Commit at the early GIT_ATTR_SYSTEM/GLOBAL discovery frontier are initial candidates. All other query sites remain refusal-only until their separate eligibility is reviewed. In particular, do not transition from a consumed precise mutation proof at check-attr --source. This is a staged proposal, not a change to I363's published acceptance; all six sites must receive explicit final dispositions. No additional probe authority is implied.

Require a distinct internal prepared stage with a fresh identity, a command-level transitive policy evaluation, and a non-optional observed-human ApproveOnce requirement. No ordinary Allow shortcut, no automatic resolver, no AlwaysApprove. Keep the ordinary approval presentation; deny if the host cannot supply trusted attribution. Proof must bind the requirement as well as the exact plan and be consumed only by the matching stage. Review whether existing permission-state APIs can express this without broad changes; otherwise retain refusal. Keep exact admitted executable and repository identity, retained configuration/environment, and supervised command execution. Do not reuse a partial precise plan as completed evidence.

Review questions: prove configuration capture and retained Read rights at the early failure frontier; establish transitive Deny handling for unknown effects; prove observed attribution from each supported UI to admission; verify stage limits and no mutation before transition. The proposal is ready for preliminary technical feedback, not ADR acceptance or production enablement.
