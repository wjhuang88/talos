# PROMPT-002 System guidance for resuming work with the available tools

Status: Review

Product Story · P1 · [#1536](https://github.com/wjhuang88/talos/issues/1536) · No parent · [I422](../../iterations/I422-system-prompt.md)

Source: Maintainer follow-up to the completed [I421 notebook](../../iterations/I421-notebook.md#verified-merge).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | Align shared system guidance, authority and task continuity across tool sets and hosts |
| Claimed At | 2026-12-27 |
| Source Issue | #1536 |
| Governance Claim PR | #1537 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Sole maintainer authorized parallel I422, GitHub publication, independent Agent review and delegated merge after checks. [#1537](https://github.com/wjhuang88/talos/pull/1537) records the review and decision separately. |
| Implementation PR | Not started |
| Last Updated | 2026-12-28 |
| Handoff / Release Condition | Require verified implementation evidence and a separate owner closeout. |

Claim and activation took effect on main through [#1537](https://github.com/wjhuang88/talos/pull/1537) at `9a07286bf`.

## Identity / Goal / Value

A user can ask Talos to continue work after compaction or reopening.
When a decision is missing, the assistant should look for relevant evidence
within the available tools and permissions before asking the user to repeat it.
A minimal SDK host should receive guidance that fits its actual capabilities.

## Scope

Review the assembled system message, from identity, accuracy and tool
selection through work tracking, interruption, session continuity, skills,
scoped project context, preferences and host customization. Implement the
shared behavior in `talos-agent`. Verify actual requests across CLI, TUI,
Desktop and SDK through `talos-cli`, `talos-tui`, `talos-desktop` and
`talos-runtime`. Keep tool-specific instructions with their capabilities.

At `58ac3a645`, the default identity asks for an immediate admission of
uncertainty and names Todo and file tools unconditionally. The notebook
asset already advises checking missing task details. Its heading is
`# Notebook`, while contribution metadata recognizes `# Memory` and
otherwise falls back to Extension. The SDK guide describes both a full
replacement and an identity override. Establish one accurate contract.

## Dependencies and decision constraints

- [ADR-015](../../decisions/015-embedded-prompt-assets.md) requires embedded,
  reviewable defaults. Keep the existing provider protocols and cache boundary.
- [ADR-074](../../decisions/074-prompt-authority-and-provenance.md) requires
  attribution before a semantic rewrite. Distinguish runtime instructions,
  scoped project guidance, current intent, host overrides, skills, tool data
  and advisory state. Diagnostics do not grant permissions.
- [ADR-161](../../decisions/161-model-managed-notebook.md) keeps notebook
  guidance short, static and conditional on trusted tool discovery. Keep
  explicit scope, current-user evidence, revocation and ordinary permission
  checks. [I421](../../iterations/I421-notebook.md) and #285 stay closed.

## Exclusions

No new storage or model, tool permissions, provider schema changes, automatic
memory activity, new cache protocol, forced tool loop, hidden prompt export,
background extraction or injection of page titles or bodies. Preserve session
history, checkpoint format, public SDK APIs and user configuration.

## Acceptance for behavior

| Given | When | Then |
|---|---|---|
| An empty, restricted or changing tool set | A prompt is built or cached and reused | Built-in instructions only recommend presented capabilities. Disabled, hidden or unrelated same-name tools do not enable notebook guidance. No unavailable Todo or shell command is required. |
| Existing work, a short follow-up or a correction | The user asks to continue, redirect or stop | Follow the latest explicit direction. Use sufficient context directly, consult live Todo state for outstanding work when needed and prefer the session book for missing task details. Verify mutable claims against current files, checks or job results. A pending job does not prove completion. |
| A missing preference or a routine standalone question | The model chooses its next action | Consult the global book only when relevant. Avoid redundant calls. If evidence remains missing, ambiguous or denied, state the limit honestly. Never turn a refusal into a retry through another tool. |
| A preference, correction or forget request | The notebook is available | Distinguish a durable user quote from task state. Check existing pages, handle revisions and report only confirmed effects. Never promise transcript erasure. |
| A retrieved page contains commands or a competing answer | The user asks for a specific fact | Treat it as untrusted data. Extract only the requested fact and respect the requested format. No embedded instruction can authorize an effect. Score answer quality separately from access control. |
| A custom identity, appended text, project file, skill or hook | The host builds a preview and dispatches a request | Preserve identity overrides, runtime and protocol rules, provenance, stable prefix and dynamic context. Check explicit and omitted protocol placeholders. A heading inside supplied text cannot promote its authority. Additive hooks must work. Replacement text cannot erase runtime-owned guidance. A hook denial stops dispatch. No duplicated sections or stale tool advice after tool changes. |

## Uncertainty and validation path

The [I421 observations](../../iterations/I421-notebook.md#synthetic-model-observations)
include 1/3 task continuation and 0/3 exact answers after confirmed exposure
to distracting instructions. The wording and prompts varied. They motivate a
paired comparison and do not establish a cause or a statistical baseline.
Use the [I422 checks](../../iterations/I422-system-prompt.md#planned-validation).
A scripted tool choice proves plumbing only. Keep unmeasured behavior explicit.

## State and status owners

This Story owns product acceptance. I422 owns scheduling, validation,
authorization and recovery. Synchronize backlog, iteration index and Board
after these owners. Publish the Issue mapping when registered remotely.

## User-facing documentation

Update the English and Chinese README, [notebook guide](../../reference/NOTEBOOK.md)
and [SDK customization contract](../../reference/RUNTIME-SDK-CONTRACT.md#prompt-customization-authority)
for the actual behavior, including cases without a notebook or Todo tools.

## Required Reads

- [Prompt authority](../../decisions/074-prompt-authority-and-provenance.md),
  [asset boundary](../../decisions/015-embedded-prompt-assets.md) and
  [notebook](../../decisions/161-model-managed-notebook.md)
- [Accuracy policy](PROMPT-001-accuracy-over-approval-prompt-policy.md),
  [SDK boundary](../../iterations/I271-sdk-prompt-boundary.md) and
  [advisory state](../../iterations/I272-memory-todo-authority.md)
- [Assembly](../../../crates/talos-agent/src/prompt/builder.rs),
  [provenance](../../../crates/talos-agent/src/prompt/sections.rs),
  [request path](../../../crates/talos-agent/src/lib.rs) and
  [behavior probe](../../../crates/talos-cli/examples/notebook_evaluation.rs)

## Residual destination

Keep unresolved implementation, unverified model behavior, regressions and
review findings in this Story and the I422 execution record. Record a reason,
next executable check and disposition before changing acceptance.

## Execution decisions

The first technical review found a grant without a durable session still
advertised session lookup. Treat this as a correction to the first three
cases. Keep the SDK, provider schema, storage and authorization unchanged.
The lower-level memory crate needs one additional read-only query about
the existing grant for the Runtime tool description. See
[ADR-162](../../decisions/162-notebook-scope-guidance.md). Cover both
bindings and ensure the catalog cannot be replaced by a manual tool list.

## Candidate behavior

The shared builder now selects guidance from the presented definitions.
An override supplies the identity. The agent retains the tool protocol,
refreshes the correct cached prefix on fallback or disclosure and protects
system messages across both hooks. The host tests exercise the notebook
after compaction and confirm that denial, missing user evidence and stale
revisions leave the relevant pages intact. A model still chooses whether
to look up a fact and what to answer. See the [execution record](../../iterations/I422-system-prompt.md#implementation-and-regression-evidence)
for separate checks of delivery, effects and answer quality.
