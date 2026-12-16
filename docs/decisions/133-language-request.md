# ADR-133 Request a language in the TUI

Status: Proposed for [PLUGIN-002-H](../backlog/active/PLUGIN-002-H-interactive-language-demand.md) / [I385](../iterations/I385-language-request.md). Effective only on reviewed merge of [#1369](https://github.com/wjhuang88/talos/pull/1369).

## Context

An empty symbol result can mean that the current provider stopped. A machine with no installed package can still have a built-in grammar. Even a valid [manual download preview](../proposals/PLUGIN-002-H-language-request.md#reproduce-the-distinction) can survive a disable followed by a clear. The host needs the live route, local policy and a fresh user choice before obtaining an external package.

## Local request

Start with `/language rust` and `/language python` in the interactive TUI. Inspect locally off the render loop. Keep ordinary startup, highlighting, symbol calls, `/plugins`, automation, Desktop and SDK defaults free of these prompts and requests. Use the host's Rust libraries for transport, verification, TBND decoding and installation. No additional interpreter, helper program or shell is required.

1. Resolve the current sender, store and [route](../../crates/talos-cli/src/language_routing.rs). Retain the canonical language and package identity of explicit and managed choices. Show a bound provider even under another ID. A stopped or uncertain choice keeps its place. Explain recovery without probing a guest with source or inferring absence from a failed call. Consult [built-in support](123-language-capabilities.md) only when unbound.
2. Use [bounded discovery](120-local-bundle-discovery.md) and the requested language's [revision](127-managed-language-revocation.md). Show local support and package state independently. An eligible unselected installation leads to [session instructions](125-managed-language-session.md). Exclusion, removal history even after clear, expired or withdrawn evidence, conflict, contention, missing session information or any inspection issue suppresses retrieval. Retain the documented fallback.
3. For a clean absence and one approved record, show the language, publisher and ordered sites. A working built-in remains the default. Require an explicit external choice before offering a review in that case. Coalesce concurrent requests by live session and language. Skip or dismissal suppresses repeats until an explicit retry or session replacement. Disable requires a separate private [policy preview and confirmation](124-bundle-policy.md), including migration warnings. A skip never edits policy.

## Authority and consent

Use the [host's immutable publisher records](131-installed-publisher.md) with the exact [language profile](../proposals/PLUGIN-002-official-delivery-contract.md#language-demand-and-first-run), initial pin, qualified release and module, plus one or two approved direct HTTPS bases. Ship zero entries. Only internal tests may populate records or inject test transport. A real entry requires separate producer and trusted host release evidence. With no mapping, unsupported target or offline policy, explain local options and send nothing. No site, project, environment override or third-party key can assign official status.

Only an affirmative live interaction with the currently displayed choice can authorize an operation. Use a safe default. Reject paste, replay, queued input, model and tool events as consent. Keep previews, private paths and approvals out of transcripts, model context and logs.

- **Review official package** permits only [bounded metadata requests](119-language-download.md). Let users place an approved regional site first. Follow [ADR-129](129-language-mirror.md) for the ordered pair and its single permitted switch. Validate fresh signatures and the exact approved target. Show the verified identity, version, ABI, target, sites, destination, trust change, expiry, cache status, byte length and digest. A blocked preview cannot proceed.
- **Install** requires a separate confirmation bound to that entire preview, official record, source order, live sender, store, local route and language revision. Keep this authority in memory and separate from manual approval digests. Recheck eligibility and consent before network access, including fallback and payload requests, and again at publication. Restart review on change. Never send source, project information, local paths or model credentials. Show the actual supplying site or verified local reuse. Leave the installation inactive.

## Cancellation and publication

Apply the cooperative private store assumptions of [ADR-117](117-signed-offline-bundle-installation.md). Preserve the per-ID installation lock, prior state checks and verified trust progress. While holding that lock, account for this operation's own staging and lock files. Refuse unrelated uncertainty. Keep network work outside both the policy writer and the session transition.

After transfer and verification, keep the installation lock. Acquire exclusive use of the existing [policy writer name](../../crates/talos-plugin/src/signed/policy/edit.rs) without replacing policy. Recheck the committed exclusion and revision for this language. A completed edit to the other language alone preserves consent. Reject contention or an abandoned writer. Serialize the final check and atomic selection rename with session replacement and cancellation. Hold this short guard only for the local commit. Apply the same ordering to confirmed disable at the policy rename. Release only reservations this operation owns.

If replacement, cancellation or a same-language policy change wins first, discard the old choice and late results, even with a reused generation or cleared exclusion. Require a fresh preview. If publication wins, preserve the committed result, report it only to the originating session and let later policy edits stand. Keep prior selections on failure and retain authenticated trust progress. A cleanup error after commit cannot turn success into permission to retry silently.

## Consequences

The default distribution can describe local options. A populated test exercises the complete interaction and cannot qualify production trust. Require [I385's validation](../iterations/I385-language-request.md#execution-and-acceptance), including both race orderings. Withdraw the entry point on a consent, runtime dependency, verification or recovery regression. Preserve manual commands, existing wire and storage formats, and independent session authorization.
