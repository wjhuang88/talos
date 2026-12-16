# Requesting one language in an interactive session

Proposal for [PLUGIN-002-H](../backlog/active/PLUGIN-002-H-interactive-language-demand.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189). [ADR-133](../decisions/133-language-request.md) records the proposed decision for [I385](../iterations/I385-language-request.md). Only the reviewed merge of [#1369](https://github.com/wjhuang88/talos/pull/1369) establishes the assignment. Official entries and activation require separate decisions.

## User choice

Start with the interactive TUI. Keep `/plugins` a local diagnostic. A proposed `/language rust` or `/language python` action would check the active session and show what can serve that language. Offer a separate **Review official package** action when the user wants an external provider despite working built-in support. The default build already has both grammars.

Treat the typed command as a request for local information. Require a separate live UI selection for any action with side effects or network access. Never derive that selection from model output, tools, file discovery, syntax highlighting, pasted text, restored history or queued prompts. A language request alone sends no traffic. Preserve the existing startup, print, pipe, RPC, inline and SDK behavior. [First setup](../backlog/active/PLUGIN-002-I-official-starter-installation.md) excludes languages.

| What the host can establish locally | What the user sees |
|---|---|
| A working provider is bound, even under another package name | Show the selected provider and keep using it. |
| Built-in support works | Show the built-in route. Only the separate external choice can lead to a review. |
| An eligible package is installed but unselected | Explain the separate [session choice](../reference/LOCAL-BUNDLES.md#choose-an-installed-language). Skip the download. |
| A package is disabled or removed, or a removal record survives a clear | Explain how to inspect and recover it manually. Preserve the choice. |
| The session or inventory is uncertain, a selection has stopped, or evidence conflicts, fails or expires | Show the local diagnostic and recovery path. Suppress the offer. |
| Support is missing and exactly one eligible official package is available | Offer **Review official package**, **Skip** and **Disable**. Show the language, publisher and proposed sites before contacting either site. |
| No approved mapping, offline mode or no supported target | Keep the documented local fallback and explain why no offer is available. |

Treat the table as independent checks. A local route can remain usable while a package is excluded. Apply every exclusion, conflict and uncertainty check before offering the external package, including when requested explicitly. Resolve the language through the [live session route](../../crates/talos-cli/src/language_routing.rs). A negative result from a provider can also mean retirement or failure. Preserve the route identity without probing a guest with user content. Consult [build facts](../decisions/123-language-capabilities.md) only for the built-in fallback and [discovery](../decisions/120-local-bundle-discovery.md) for local installation evidence. A report with issues or missing session information cannot prove absence.

## Publisher and package

For the first release, include an exact compatibility list in an independently authenticated host distribution. For each supported language bind the publisher, [Bundle ID and capability](PLUGIN-002-official-delivery-contract.md#language-demand-and-first-run), initial root file SHA-256, one qualified version, portable target, archive length and digest, and allowed direct HTTPS bases. Verify the same mapping against the signed repository. Require fresh metadata even when the host contains a digest. A withdrawal or an incompatible local trust history blocks installation. Never select an older version automatically.

Pinning one tested version limits automatic discovery of later releases. Updating this list would require another trusted host distribution. A separately updated catalog would need its own authenticated update and recovery design. Keep [manual downloads](../reference/LANGUAGE-DOWNLOAD.md) available with independent operator verification. Neither a workspace, a mirror, a test key nor a familiar ID can assign official status. With no approved entries the interactive flow stays local.

[Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) supplies signed packages, full root history, matching site inventories and release receipts. Talos owns the official mapping, session context, consent, transport and installation. Allow the user to put the regional site first. Use two sites only if [ADR-129](../decisions/129-language-mirror.md) is accepted and the client supports a reviewed pair. Show the order and require a fresh review after a change. Preserve [regional field acceptance](PLUGIN-002-official-delivery-contract.md#mainland-china-delivery-and-fallback).

## Review and cancellation

1. Coalesce concurrent requests for the same language in the same live session. **Skip** or dismissal suppresses repeat offers for that session until explicit retry. **Disable** opens the existing [policy preview](../decisions/124-bundle-policy.md) and requires its own approval. Do not store a skip as a removal.
2. **Review official package** permits the bounded metadata requests only. Keep work off the render loop. Present the verified [download preview](../decisions/119-language-download.md) privately, including the exact version, destination, sites, trust, expiry, file size and digest. Keep the approval and local paths out of chat history, model input and logs. Never approve a blocked operation automatically.
3. Require an affirmative installation choice tied to that preview, the active sender and store, the selected language's [policy revision](../decisions/127-managed-language-revocation.md) and the approved mapping. Check these facts before network access, before requesting the target and at publication. A metadata preview can start only after the local review choice. Reuse the existing per-ID installation lock and trust checks. Coordinate publication with policy writers so that a completed disable cannot be lost between the final check and making the selection visible. Define and test the ordering before implementation. Avoid holding the policy writer during network operations.
4. Cancel on session replacement even if the generation number is reused. Discard stale results. A policy edit followed by clear for the requested language invalidates earlier consent. A change to the other language alone must preserve independent use. On interruption retain authenticated trust progress, previous selections and exclusions. A retry needs a new preview. Report a completed installation truthfully if publication won the race.
5. Show the installed version and supplying site, or verified local reuse. Leave it inactive. [Session use](../decisions/125-managed-language-session.md) and [language routing](../backlog/active/LANG-004-language-provider-composition-migration-closure.md) retain their own authorization and tests.

## Reproduce the distinction

On the [host candidate](https://github.com/wjhuang88/talos/pull/1350) at `19c199822d5d5493d3776b5cda972145fabcda97`, use a fresh private store for each language and the [producer's disposable repositories](https://github.com/wjhuang88/talos-plugins/actions/runs/49505566794). Use new test material after expiry. Confirm each initial pin against its signing step.

- Run `bundle list`, preview an offline `bundle install`, then preview and approve `bundle policy <id> disabled` and `clear` separately. Repeat the installation preview after each edit. For Rust and Python the three previews matched despite revisions zero, one and two. A disposable test using the [TLS fixture](https://github.com/wjhuang88/talos/blob/19c199822d5d5493d3776b5cda972145fabcda97/crates/talos-cli/src/bundle/transport/tests/mirror.rs) repeated the sequence for explicit paired downloads. Each preview made five primary metadata requests, zero alternate requests and zero archive requests. The previews still matched.
- After a separately approved installation, compare `bundle session` before and after disabling and clearing the same language. Only the language policy revision changed in the preview. A change to the other language left the approval unchanged. After confirmed uninstall and clearing the exclusion, discovery still reported `removed`.

The manual commands let an operator manage files independently of session use. The proposed interactive flow must honor the later choice even when the download preview still matches. Before activation, review the official records, UI input boundary, cancellation and publication ordering. Require the [owner's acceptance cases](../backlog/active/PLUGIN-002-H-interactive-language-demand.md#acceptance), independent review and a separate effective claim.
