# ADR-122 for explicit CLI language routing

Status: Accepted for [LANG-004-B](../backlog/active/LANG-004-B-cli-language-routing.md) under #616 only upon reviewed merge of [#1312](https://github.com/wjhuang88/talos/pull/1312).

## Problem

[ADR-121](121-explicit-language-routing.md) scoped explicit language composition to the TUI. The [other CLI consumers](../backlog/active/LANG-004-B-cli-language-routing.md#observed-baseline) construct symbol tools before they register explicit packages. A valid response from an unrelated built-in parser can conceal a missing route. Replacing tools after registration risks changing their provenance or permission behavior.

## Decision

Use the same admitted explicit batch and canonical selection as I370 for the four existing symbol operations in print, piped input, inline and RPC. Compose these tools with their provider during normal registry construction. Keep their built-in provenance, workspace handling, search choices and permission checks. Load each explicit package once per runtime. Keep the controller with its selection until retirement, including between turns. Publish the tool registry only after the whole batch passes validation and collision checks. A failed setup must discard its candidate.

Keep the [selection and stop rules](121-explicit-language-routing.md#decision). A missing assignment retains existing built-ins. A stopped or failed assignment remains unavailable for that operation. Never try a different provider with the same source after failure. Apply the existing permission decision before reading or forwarding source. A denied request makes zero guest calls. Preserve failure, cancellation and retirement behavior of mixed tool and language packages. The runtime owns withdrawal of the selection, even when a tool clone survives. Cancelling a turn alone need not retire an otherwise live runtime.

Maintain each entry point's stream format, exit behavior and tool profile. Keep the legacy REPL's explicit tools without adding symbol operations or sending it language source. Preserve MCP server, SDK, Desktop and TUI behavior. No second language map, new public API, dependency, grammar policy, managed loader, automatic network access or new permission. The [distribution owner](../backlog/active/PLUGIN-002-official-bundle-delivery.md) retains installed-package activation.

## Consequences

Scripts using trusted explicit language directories may now receive guest results and diagnostics for invalid assignments. To retain only the built-in language path, omit the language directories. Keep stdout limited to the existing mode's protocol. Verify provider calls separately from returned results and preserve paths using the [owner matrix](../backlog/active/LANG-004-B-cli-language-routing.md#acceptance). [I371](../iterations/I371-cli-language-routing.md#validation-and-recovery) records rollback and validation.
