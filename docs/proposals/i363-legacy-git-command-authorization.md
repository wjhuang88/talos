# I363 — Legacy Git command authorization candidate

Status: Proposed; non-operative. Claim #1269; source #1268; historical acceptance #919 remains open. This is a review candidate, not an accepted ADR or implementation authorization.

## Scope and source audit

The initial candidate is Checkout and Commit only. Other operations retain existing behavior. At the claim baseline c040c88a36bb6ca58a0feb0ed9758df0fe890b6d, prepared_add.rs contains the following query sites:

| Query | Site | Eligibility constraint |
|---|---|---|
| GIT_ATTR_SYSTEM | inspect_attribute_path_at, 3587; shared discovery 1420 | Candidate for root Checkout/Commit; child and Push callers excluded initially |
| GIT_ATTR_GLOBAL | same | same |
| GIT_CONFIG_SYSTEM | inspect_config_paths, 3530; shared 1434 and target conditional 1285 | Candidate only after operation-specific configuration and policy checks |
| GIT_CONFIG_GLOBAL | same | same |
| GIT_SHELL_PATH | inspect_git_shell_path, 2350 | Not eligible until caller and helper policy audit |
| check-attr --source | target filter prediction, 3839 | Checkout candidate only; cached mode remains distinct |

These are source locations, not proof of eligibility. Existing runner errors conflate capability failures with other errors. The previous I324 test-only evidence does not prove a production fallback. Audit the actual callers, permission producer/consumer and supervisor before final ADR acceptance.

## Proposed ADR-089 delta (not accepted)

Extend the concrete-command contract accepted for Native Pull on 2026-10-23 only to individually reviewed legacy Checkout/Commit cases. Preserve precise prepared authorization as the default. Only an explicitly classified, evidenced unsupported query before mutation can nominate a candidate; no version-only decision, generic exit-code inference, malformed response, timeout, cancellation, denial, stale identity, budget exhaustion or runner failure may nominate it. Unsupported classification must be tied to the selected executable and exact fixed query. If evidence is insufficient, retain refusal.

Prefer reuse of the existing command-level proof and supervised executor, not a new permission system. Compare a separately authorized invocation with an integrated route; the existing ADR forbids automatic integrated fallback, so no implementation until an explicit amendment is accepted. Do not transfer a precise-plan approval to a command-level request. Discard incomplete plan authority, preserve all already applicable restrictions, and require a fresh human-only AllowOnce for the frozen native command. No model approval, persistent grant, shell interpolation, writer substitution, automatic retry or unapproved preparation reads. Explicit Deny and finer-grained restrictions remain authoritative; if policy compatibility cannot be established, refuse. No trusted human channel means refusal.

Bind executable identity, argv, cwd, repository identity, relevant environment/configuration evidence and invocation identity. Revalidate before consuming the single-use proof and dispatch; fail closed on drift. Command-level approval covers ordinary transitive effects, not an exhaustive effect manifest or OS confinement. Do not claim precise source equivalence. Reuse existing deadlines, output bounds, process supervision, cancellation and partial-effect reporting.

## Approval presentation

Reuse the ordinary command approval UI, shortcuts and denial/cancellation states. Show a short compatibility reason, exact command and cwd, and the command-level scope including possible configured helpers. Mask credentials; do not hide material authority. Only AllowOnce or Deny. No new approval screen or broad remembered grant.

## Review and acceptance

Before accepting the amendment, trace each candidate from query through operation dispatch, policy compatibility, human approval producer, proof consumer and supervisor. Prove no route around existing Read/Execute boundaries, explicit Deny or headless restrictions. Include negative tests for unsupported lookalikes, malformed responses, cancellation, timeout, denial, stale identity/config/env, replay, no duplicate writes and policy incompatibility. Verify supported Git retains the precise path. Validate separate 17 MiB Checkout and Commit on original Windows Scoop Git 2.36.1 and a capable comparator, with selected writer and actual repository effects. Keep #919 original acceptance outstanding until explicit scope disposition. Update both READMEs after verified behavior.

Independent security/API review and separate maintainer acceptance required before production implementation. No new unsafe, dependencies, permissions or production code in this proposal. Source audit incomplete; no local Rust validation claimed.
