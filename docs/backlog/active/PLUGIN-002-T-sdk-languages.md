# PLUGIN-002-T Use two installed languages from an embedded runtime

Status: Review

An application embedding Talos can ask an operator to select Rust and Python from an explicit private store for one session. The application's existing symbol tools use the reviewed versions for matching files. This is part of [stage 3](PLUGIN-002-official-bundle-delivery.md#remaining-stage-3-ownership) under [#1189](https://github.com/wjhuang88/talos/issues/1189) and [I393](../../iterations/I393-sdk-languages.md).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-T explicit one-session admission and lazy routing of installed Rust and Python in the embedded SDK |
| Claimed At | 2026-12-18 |
| Source Issue | #1189 |
| Governance Claim PR | #1403 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1403](https://github.com/wjhuang88/talos/pull/1403) took effect at [91600147](https://github.com/wjhuang88/talos/commit/91600147010e5b5fcff2e5c3bfb490c99c088a5b). The implementation needs independent security and API review, applicable CI and a separate maintainer decision. |
| Implementation PR | Not started |
| Last Updated | 2026-12-18 |
| Handoff / Release Condition | Verify the external SDK with both languages, actual permission handling, revocation, shutdown and lease release. |

## Acceptance

| Given | When | Required result |
|---|---|---|
| A signed installation with a CLI saved choice | Start an ordinary SDK runtime, inspect the store, preview, decline or cancel | No implicit selection or guest execution. Disabled discovery never touches the store. Keep configuration and approvals private. |
| A trusted absolute store and an explicit session decision per language | Build on a worker, inspect, then request symbols for Rust, Python and Go | Show the two installed identities and pinned versions. Observe zero startup probes and independent first use in either order. Exercise real WASM output and verify the Go built-in. |
| Invalid, crossed, duplicate or stale choices, changed policy, missing files or conflicting identities | Construct the runtime | Fail before publication or execution. Give the host a bounded local explanation. Never silently degrade a requested session. |
| Shared tools, a coding preset or caller overrides in either order | Publish the chosen symbol providers | Respect the actual winning tools. A missing or replaced symbol prevents the requested binding. Never promote caller code, add new tools or change permission decisions. |
| A denied request, damaged guest, withdrawal, disable followed by clear or failed initialization | Request symbols | Withhold the denied input. Keep a failed assignment unavailable. Preserve independent routing and verify private data stays out of requests and history. |
| An upgrade, new session, active lease or shutdown | Compare versions, cancel, drop or stop through the controller | Keep old sessions pinned. Deny new operations on retired routes. Release unused leases and check both restart and uninstall. |

## Required reads

Follow [ADR-141](../../decisions/141-sdk-languages.md), [host assembly](../../decisions/104-host-composition-ownership-boundary.md), [local discovery](../../decisions/120-local-bundle-discovery.md), [explicit session use](../../decisions/125-managed-language-session.md), [revocation](../../decisions/127-managed-language-revocation.md), [saved choices](../../decisions/140-saved-languages.md), the [SDK support contract](../../reference/RUNTIME-SDK-CONTRACT.md) and [I393 validation](../../iterations/I393-sdk-languages.md#validation-and-recovery). The application supplies its own consent UI. Keep Desktop, first setup, remote withdrawal, production signing, permanent policy and distribution with their existing owners. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) supplies independent signed candidates.

## Candidate evidence

[Local SDK acceptance](../../iterations/I393-sdk-languages.md#local-verification-on-2026-12-18) covers real signed Rust and Python guests, normal tool permission checks, a concurrent upgrade, revocation and shutdown. [Host integration](../../reference/RUNTIME-SDK-CONTRACT.md#installed-languages-in-one-runtime) requires an explicit private directory and one new choice per language. Production trust and release remain open under #1189.
