# LANG-004-A Explicit Rust and Python in one TUI session

Status: In Progress only upon reviewed #1309 merge

Parent [LANG-004](LANG-004-language-provider-composition-migration-closure.md) under [#616](https://github.com/wjhuang88/talos/issues/616). This is the first host composition step for [PLUGIN-002](PLUGIN-002-official-bundle-delivery.md). [I369](PLUGIN-002-G-local-discovery.md#acceptance-on-2026-12-14) delivered read-only discovery in #1308. The claim, [I370](../../iterations/I370-explicit-language-routing.md) and routing decision take effect together only when [#1309](https://github.com/wjhuang88/talos/pull/1309) reaches main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | LANG-004-A deterministic routing for explicitly selected TUI language providers and symbol tools |
| Claimed At | 2026-12-14 |
| Source Issue | #616 |
| Governance Claim PR | #1309 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer requested the same-session milestone in #1189. Require exact-head CI, independent API and security review and a separate maintainer decision for #1309. No managed activation or release. |
| Implementation PR | Not started |
| Last Updated | 2026-12-14 |
| Handoff / Release Condition | Verify selection, session replacement, revocation and real mixed-language use under both explicit orders. Retain managed activation and production acceptance with #1189. |

## User outcome

A developer who starts the TUI with two explicit language directories can use both in one offline session. Rust and Python code blocks and symbol queries go to their own providers. Other languages keep their built-in behavior. A duplicate assignment has an actionable diagnostic. Stopping one provider leaves the other usable.

## Required reads

- [Parent](LANG-004-language-provider-composition-migration-closure.md), [I278](../../iterations/I278-root-plugin-source-delivery.md), [ADR-072](../../decisions/072-capability-provider-bundle-boundary.md), [ADR-076](../../decisions/076-language-provider-default-distribution-policy.md), [ADR-079](../../decisions/079-rust-language-plugin-guest-buffer-boundary.md) and [the explicit routing decision](../../decisions/121-explicit-language-routing.md).
- [TOOL-008](TOOL-008-tree-sitter-on-demand.md) owns feature selection and size goals. [CODE-003](CODE-003-tree-sitter-usage-pattern-analysis.md) owns query semantics and indexing. The earlier language and root guest work delivered the existing contracts. This child depends on those contracts. It changes neither parser selection nor query algorithms.
- [Local discovery](PLUGIN-002-G-local-discovery.md) and [the receiving task](https://github.com/wjhuang88/talos-plugins/issues/4) describe independent boundaries. A development directory is an explicit input. Keep the signed installation path inactive.

## Observed baseline

On 2026-12-14 a disposable Linux test ran against Talos main `4dd31d295f30640f95c7f0184275ab814cbecedf` and [#1308](https://github.com/wjhuang88/talos/pull/1308) at `88decc6aa9bd0706721d22c2312616f21d1b1610`. The development directories came from [the independent producer](https://github.com/wjhuang88/talos-plugins/pull/43) at `13cf7f550f4e37aa87ddf7f5b1f71ad595600cd4`. The Rust WASM SHA-256 was `9fc56d315df56ca4a26eddce40ed24ad97cfc559ef656d70070c95ba26531fd5`. Python was `ecb167f943fb30997eff752d97341225f11021fab396c96bdcd51f9f1a1932ef`. These were test inputs, with no build dependency on the producer.

A test-only model issued five uniquely identified `list_symbols` calls per prepared TUI session through the normal permission pipeline. Each file contained one named function. Both host revisions produced the same results.

| Explicit input order | Rust | Python | TypeScript | Go | Directory with all four |
|---|---|---|---|---|---|
| None | Found | Found | Found | Found | All four |
| Rust then Python | Found | Unavailable | Unavailable | Unavailable | Unavailable |
| Python then Rust | Unavailable | Found | Unavailable | Unavailable | Unavailable |

Each activated guest worked independently with the other present in the same capability registry. Stopping one left the other usable. Building the TUI retained only the first language for both symbol and highlight requests. These observations identify the gap. They provide no implementation or installed-session acceptance.

The [real terminal comparison](https://github.com/wjhuang88/talos/issues/616#issuecomment-7684711925) repeated the three rows and both single-package controls on `d7aadbd97948bb712fc2bbe265c160455b9ba23d`, the file tree merged in #1308. Five clean Linux processes used the [independent producer build](https://github.com/wjhuang88/talos-plugins/actions/runs/49189135959) with the same WASM digests. The two single-package controls each succeeded on their own file only. Both diagnostic sections showed both packages in the paired runs. Reversing the inputs reversed which language produced colored keywords and symbol results. The mixed directory still failed. A [separate replacement test](PLUGIN-002-G-local-discovery.md#session-replacement-follow-up) changed the available language with `/new`. Diagnostics and tools switched but highlighting kept the startup provider.

## Acceptance

1. Given the real digest-checked Rust and Python development packages from one independently built revision, launch the actual binary with `talos --tui --plugin <rust-dir> --plugin <python-dir>` and repeat in reverse order. Use an isolated terminal, offline provider fixture and clean user home. Demonstrate two source-dependent responses per language, a mixed file tree, real TUI colors and exact text reconstruction. Cover `find_symbol`, `find_references`, `list_symbols` and `list_imports`. Verify the dispatched provider identities and call counts independently of output so matching built-in results cannot satisfy this requirement.
2. With no plugins, either one alone and both together, verify the same TypeScript and Go outputs as the default session. Check actual symbol results, source reconstruction, a colored control and the known overlapping-capture cases. Verify the existing extension, canonical fence and unknown-language behavior. No traffic to unrelated guests. No change to the zero-plugin path.
3. Reject two explicit providers for one language independent of order, even for distinct IDs. Cover identical paths, aliases, unrelated tool collisions, incompatible ABI and failed initialization. No partial registration, initialization side effects exposed to consumers or lost existing session.
4. Exercise retained clones, in-flight and queued requests, stop and the replacement cases below. Verify traps, malformed output, time and size limits, unavailable providers and panic containment. No new invocations after stop or silent retry through a built-in. Preserve unrelated providers. Prove real permission denial prevents invocation and that paths and tool output scope remain host-owned.
5. For a normal runtime and a rebuild, check that the TUI display and tool registry share the same selection. Distinguish an explicit loaded directory from a managed inactive installation. Preserve the existing print, inline, administration, Desktop, SDK and tool registration contracts. No startup acquisition, managed activation or new default behavior without explicit plugin inputs.

### Session replacement

Use the existing [transition owner](../../../crates/talos-cli/src/session_transition.rs). Cover a new session, resume, fork and a rebuild of the same logical session. Bind by the published runtime even when two sessions have equal generation numbers. Observe tool calls, rendering and both sections of `/plugins` independently.

| Transition outcome | Expected behavior |
|---|---|
| Preparation fails or is cancelled before retirement | Discard only the proposed selection. The running session keeps its providers and can serve a new request. |
| Retirement starts and publication fails or is cancelled | No further dispatch through the retired or unpublished selection. Restoring a logical session ID gives no execution rights. Preserve plain text and require successful resume or retry before serving new requests. |
| Publication succeeds | Both consumers use the replacement. Retained handles to the previous selection reject new calls. Ignore late results from the previous runtime. |

## Verification and documentation

Exercise `talos-text`, `talos-plugin`, `talos-tools`, `talos-runtime`, `talos-cli` and `talos-tui` with locked focused tests and strict Clippy. Run the existing language validation script, independently supplied guest checks, native CI, applicable Kit checks, both governance validators and the full workspace preflight. Verify the pinned toolchain, no-default builds and an independent consumer of the existing single-provider API. Follow LOCAL-DEV for MSVC test compilation. Record actual operating systems, input revisions, digests and runtime outcomes. Require independent API and security review and a separate maintainer decision before merging.

Update both READMEs, the language provider distribution guide, architecture, plugin usage and local discovery wording where it mentions session use. Explain duplicate failures, unsupported operations, stop, fallback and the retained print and inline limitation. Preserve historical ABI 1 fixtures. Update this owner and the iteration first, then indexes, Board and Issue. No production approval, publication or automatic activation. Do not retire the old producer or close either parent.
