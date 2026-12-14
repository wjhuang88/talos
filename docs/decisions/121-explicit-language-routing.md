# ADR-121 for explicit language routing

Status: Proposed only for [LANG-004-A](../backlog/active/LANG-004-A-explicit-language-routing.md) under [#616](https://github.com/wjhuang88/talos/issues/616). Effective only upon reviewed [#1309](https://github.com/wjhuang88/talos/pull/1309) merge. [ADR-072](072-capability-provider-bundle-boundary.md), [ADR-076](076-language-provider-default-distribution-policy.md), [ADR-079](079-rust-language-plugin-guest-buffer-boundary.md) and [ADR-120](120-local-bundle-discovery.md) still apply.

## Problem

The CLI accepts multiple explicit plugin directories and can initialize both language guests. The TUI currently picks the first context while building symbol tools and again when registering plugins for display. A valid Rust guest can consequently prevent a Python query, although both packages appear in the loaded list. A directory scan can fail on the first unrelated file. Some built-in grammars return overlapping highlight captures. A plain block, a failed tool or the absence of a managed package cannot prove that a language implementation is missing.

## Decision

Build one host-owned language selection per TUI runtime from the already admitted explicit packages. Retain the provider and its lifecycle authority together. Use the same decision for highlighting and all four existing symbol operations. Pass only the source associated with the selected language to the provider. Preserve caller-owned paths, language ABI and permission checks. Registration alone grants no access.

Use the validated declaration, never the filename, visible tool name or iteration order. Obtain the declaration and provider from the same loaded instance without a second manifest read. Use the existing canonical `LanguageId` for dispatch. Preserve existing consumer eligibility, including case-sensitive symbol extensions, canonical TUI fences and the distinction between a recognized extension and a compiled grammar. Reject ambiguous declarations before publishing the batch. Reject duplicate canonical language keys across the explicit batch even for different package IDs. Report the conflict in a stable order. Use the exact canonical spelling for dispatch. A declaration such as `rs` must not acquire access to `rust` source through alias expansion. Reject noncanonical TUI assignments with a clear diagnostic before making any selection available. Preserve the existing language manifest reader and legacy ABI. An author can rebuild a corrected development directory with `rust` or `python` and its matching guest. Never rewrite the user's existing manifest or a signed file.

| Local evidence for this language | Highlight | Symbols |
|---|---|---|
| No explicit selection, built-in supports the operation | Existing built-in renderer | Existing built-in query |
| No eligible provider | Preserve plain source | Existing unsupported or unavailable result |
| One explicitly selected and active provider | That provider only | That provider only |
| Selected provider stopped, rejected a request or failed | Preserve plain source | Existing unavailable result for that operation |
| Duplicate explicit claims or failed admission | Reject explicit setup before publishing a partial set | Same decision |

A request admitted before stop may finish within the existing limits. Recheck activity when acquiring the provider for a queued request. Stop prevents new admissions, including through retained clones. Preserve unrelated providers and built-ins. A stopped selection remains unavailable for that language until an explicit rebuild. Never substitute a different implementation after a failed request.

The [session transition owner](../../crates/talos-cli/src/session_transition.rs) separates preparation, retirement and publication. Before retirement, a failed or cancelled preparation discards the candidate and preserves the running selection. Revoke the old selection when its runtime retires. Publish the new selection to highlighting and tools only on successful handoff. If publication fails or is cancelled after retirement, neither selection can serve new requests. Restoring a logical session ID cannot restore retired execution rights. Resume or retry must publish a fresh runtime. A generation number alone cannot distinguish two logical sessions. Ignore late results from a superseded runtime.

Keep the built-in renderer contract for this slice. Compare against no-plugin output, including cases where validation falls back to plain text. Preserve the complete source and reject invalid external spans. Track the existing raw-capture normalization problem separately under LANG-004. Keep language support, attempted operation and successful output distinct.

## Limits and alternatives

Preserve the public provider traits, existing single-provider callers and feature combinations. Read the admitted language through the existing active lifecycle before moving out the shared context. Any required public extension needs separate review. No public struct field changes, persisted schema changes, additional language registry, new native dependency, broader read authority or ABI changes. CLI adapters must not select providers independently. A missing language is never inferred by invoking every candidate with source. Discovery observes package identity only. No runtime source is loaded from a managed store by this decision.

Retaining the first or last provider depends on argument order. Trying providers sequentially can expose the same source to unrelated guests and defeat revocation. One shared selection keyed by language avoids both failure modes. Apply this selection to the TUI path only. Keep existing print and inline behavior for this first slice, with follow-up ownership in LANG-004-B.

## Reproducible built-in behavior

Arborium 2.18.2 [returns raw spans](https://docs.rs/arborium/2.18.2/arborium/struct.Highlighter.html#method.highlight_spans). Its [flat-token renderer](https://docs.rs/arborium-highlight/2.18.2/arborium_highlight/fn.spans_to_flat_tokens.html) resolves overlaps. The current built-in adapter maps the raw spans and the renderer rejects a whole overlapping result. The Python sample `def myfunction():` followed by an indented `pass` produced both a function and a variable capture at bytes 4 through 13. The same test found valid symbols. Record that fallback without inferring a missing language or changing parser defaults.

## Verification and reversal

Follow the [owner matrix](../backlog/active/LANG-004-A-explicit-language-routing.md#acceptance). Verify the negative cases using fixture providers and real guests. Retire the change on inconsistent session binding, unexpected dispatch after stop, permission drift, startup regression, unsupported feature combinations or source loss. Revert composition together with both consumers. Preserve the user's explicit packages, configuration, store, trust state and installation records. The earlier host retains its documented single-context limitation. No release or shared source cutover follows from this decision.
