# SOP: Iteration Workflow

## Purpose

Define how to execute work during an active iteration.

## Local Convergence Loop

### 1. Pick a Story

From the active iteration, select the next story:

1. Prefer stories whose dependencies are complete.
2. Prefer stories that unblock others.
3. Prefer stories that reduce risk (spikes, core infrastructure).

### 2. Implement

Follow `NEW-FEATURE.md` for feature work:

1. Read affected crate code and existing patterns.
2. Write tests first when possible (see `TESTING.md`).
3. Implement the minimum that satisfies acceptance criteria.
4. Run `cargo check --workspace`, `cargo clippy --workspace`, `cargo test --workspace`.
5. Fix all errors and warnings before proceeding.

Repeat implementation and verification locally until the whole Work Slice is coherent. Local
commits and corrections do not require GitHub CI or review because no remote candidate exists yet.
Do not push a partial candidate to use CI as a formatting, compile, test or documentation loop.

Global Issue reconciliation and unrelated Board/matrix synchronization are not part of this edit
loop. Record them as separately owned governance residuals and continue when the selected slice has
its own owner, claim, acceptance, and relevant local checks.

### Subtask Tracking Boundary

An iteration may contain local subtasks and intermediate checkpoints without creating a GitHub
Issue for each one. Design adjustments, focused test repairs, documentation corrections, reviewer
follow-ups, and owner/derived-view synchronization stay in the current iteration and candidate PR
when they do not change the Work Slice or acceptance target. Create a new Issue or child Story only
for an independently deliverable requirement, a new ownership boundary, a durable cross-session
handoff, or a required external/manual validation queue.

### 3. Verify

For each story:

- [ ] All acceptance criteria pass
- [ ] `cargo test --workspace` exits 0
- [ ] `cargo clippy --workspace` has no warnings
- [ ] New public items have doc comments
- [ ] No `unwrap()` in library code
- [ ] No `unsafe` without an ADR in `docs/decisions/`
- [ ] `README.md` updated to reflect changes (features, usage, architecture)
- [ ] **End-to-end runtime evidence** recorded (see gate below)

### 3a. End-to-End Runtime Acceptance Gate (MANDATORY)

> Originating lesson: I008 passed all unit tests and every acceptance box was checked,
> yet the feature was a no-op at runtime because the library was never wired into the
> binary. Passing unit tests is **necessary but not sufficient**.

A story that changes observable behavior may be marked Done **only** when its capability
is exercised through the actual `talos` binary, not just isolated unit tests:

- [ ] The feature is reachable from a real run path (`talos ...` / TUI), not only from `#[test]`.
- [ ] There is at least one test or recorded manual transcript that drives the feature through
      the binary and asserts the user-visible result.
- [ ] Newly added library types are referenced by non-test runtime code
      (a `never used` / `never constructed` warning on a feature's core type is a **gate failure**).
- [ ] The evidence (command + observed output, or integration-test name) is pasted into the
      iteration file's Verification section.

If the runtime path is intentionally out of scope for this story, the story is **library-only**:
say so explicitly, and register the integration work as a residual item — do not mark the
behavior-facing parent story Done.

### 3b. Deferred Human Validation In A Long Task

When the active long-task contract explicitly selects `Deferred Human Validation Mode`, unavailable
natural-person review or device-dependent acceptance may be scheduled into its linked validation
Issue instead of idling the next non-overlapping child. Apply all of these rules:

- run and record every non-deferred automated, technical-review, security-review and merge-time
  gate first;
- append the exact implementation head and remaining human/manual rows to the tracker;
- keep this Story and iteration Review, with `Completion Commit: Pending`;
- record an explicit predecessor disposition before activating the next child;
- treat the linked Issue as a deferred-validation queue, not as an implementation blocker; a later
  child may start once its own claim and dependencies are satisfied and the predecessor's machine,
  technical-review, security and merge gates are terminal;
- never defer an `AGENTS.md` security-review hard gate;
- close the source owner only after the cleanup-validation phase records a pass, or create a new
  corrective owner when it fails.

The tracker is scheduling evidence, not acceptance evidence. An unchecked row cannot be inferred
from a green CI run or an Agent review.

### 4. Commit

Follow `GIT-WORKFLOW.md`:

- One commit per completed story.
- Reference the story ID in the commit message.
- Review `git diff --cached` before committing.

### 5. Stable Candidate Checkpoint

Before the first remote implementation push:

- [ ] Scope, acceptance, code, tests, docs and owner Review state agree.
- [ ] Focused and required full/local validation pass from the candidate tree.
- [ ] Runtime/manual evidence available locally is recorded; unavailable human rows use the
      explicitly selected long-task mode.
- [ ] `git diff --cached` or the final branch diff contains no unrelated files or secrets.
- [ ] Residuals and non-goals are explicit.
- [ ] The candidate can be reviewed end-to-end without requesting routine remote debugging.

Push only after this checkpoint. If remote review finds substantive defects, return to the local
loop, batch corrections, rerun the checkpoint and push a new stable head. Fresh exact-head CI and
review are then required; do not open a new PR for each correction.

Track unrelated reconciliation in its own batch. In [Talos CI](TESTING.md#pull-request-ci-routing),
a failed Issue-owner check still blocks dependent tests. After a remote-only repair, rerun the
affected checks on the same head. If the fix changes the candidate or relevant base, obtain fresh
exact-head evidence. A skipped test cannot satisfy a required check.

### 6. Update Status

Mark the story as "Done" in the backlog and iteration file.
Record any residual work or follow-up items.

## Completion

Before closure, reconcile temporary CI checks with the
[standalone check policy](TESTING.md#standalone-checks-and-delivery-acceptance).
For each entry record the owner, cost and final disposition with evidence.
Fold a regression into its normal suite, remove a delivery-only check once
its evidence is archived, or justify permanent isolation with an independent
contract. A remaining temporary exception needs a reviewed owner, future
expiry and exit condition. Keep the iteration in Review if disposition is
missing. Run project governance and `python3 -B scripts/test_ci_workflows.py`
after reconciliation.

When all stories are done:

1. Run full verification: `cargo test --workspace && cargo clippy --workspace`
2. Confirm the End-to-End Runtime Acceptance Gate (3a) passed for every behavior-facing story;
   an iteration whose deliverable is not runnable end-to-end is **not** Complete — mark it Review.
3. Update iteration file with execution results, including the runtime evidence.
4. Update `docs/iterations/README.md` "Current Iterations" table state.
5. Write a brief retrospective: what worked, what didn't, lessons for `EVOLUTION.md`.
6. Record any decisions made during implementation in `docs/decisions/`.
7. Update `.agent-governance/manifest.yaml` `last_audited_at`.

## Doom Loop Prevention

If you find yourself:

- Re-reading the same files without making progress → stop, write down what's unclear, ask
- Trying 3+ approaches to the same problem → stop, record what failed, consult the architecture doc
- Adding features not in the iteration scope → stop, add to proposals, return to scope
