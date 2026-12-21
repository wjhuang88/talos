# LANG-004-A Explicit Rust and Python in one TUI session

Status: Complete

Completion Commit: d48d7c44132285d8b56117e7c8a03ef9f29f8bf9

Parent [LANG-004](LANG-004-language-provider-composition-migration-closure.md) under [#616](https://github.com/wjhuang88/talos/issues/616). This is the first host composition step for [PLUGIN-002](PLUGIN-002-official-bundle-delivery.md). [I369](PLUGIN-002-G-local-discovery.md#acceptance-on-2026-12-14) delivered read-only discovery in #1308. [I370](../../iterations/I370-explicit-language-routing.md) and the routing decision took effect with [#1309](https://github.com/wjhuang88/talos/pull/1309).

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | LANG-004-A deterministic routing for explicitly selected TUI language providers and symbol tools |
| Claimed At | 2026-12-14 |
| Source Issue | #616 |
| Governance Claim PR | #1309 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [Claim #1309](https://github.com/wjhuang88/talos/pull/1309) merged at ce956d24. Require independent API and security review, exact-head CI and a separate maintainer decision for this implementation. No managed activation or release. |
| Implementation PR | #1310 |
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

## Local verification on 2026-12-14

[Claim #1309](https://github.com/wjhuang88/talos/pull/1309) reached main at `ce956d24f2929d3966cbb640f0a8257ea1a4d475`. [Host CI](https://github.com/wjhuang88/talos/actions/runs/49196219186) passed all twelve jobs. This child uses the [existing provider API](../../decisions/121-explicit-language-routing.md). The development inputs were version 0.3.0 from [producer CI](https://github.com/wjhuang88/talos-plugins/actions/runs/49189135959) on `d8b67a68eafc2ad91cd2af7e2a330ae377ccf100`. Both WASM files matched the SHA-256 digests under [observed baseline](#observed-baseline). These results cover explicit development directories only.

### Mixed project

Build `cargo build --locked -p talos-cli --bin talos` with Rust 1.99.0. Keep a separate executable for the entire terminal comparison. An earlier run shared the top-level Cargo binary with integration tests and its digest changed during the comparison. The repeated Linux x86_64 run used SHA-256 `6b31c746dc748080ba105f2cde1493eace588824677f59748eac915f3419afa0` before and after all sessions.

Use a fresh private home per run, a local test model and the [two explicit directories](https://github.com/wjhuang88/talos/blob/f0fd1fd558a40d90edd90353f80d148c1d75c35f/plugins/README.md#use-both-directories). Start `talos --tui` with the inputs below. Put two files per language in a clean project, each with an import, a distinct function and a call. Include `.RS` and unknown extension controls. Request one directory outline, an outline, imports and references for each eligible file, then a directory definition search for the first function in each language. These 29 requests per session produced 145 tool results. Compare the recovered terminal text and colors with the input, then inspect both sections of `/plugins` without another model call.

| Explicit input | Rust dispatches | Python dispatches | Mixed outline | Other languages |
|---|---:|---:|---|---|
| None | 0 | 0 | 12 symbols in 8 files | Baseline |
| Rust | 18 | 0 | Same | Matched |
| Python | 0 | 18 | Same | Matched |
| Rust then Python | 18 | 18 | Same | Matched |
| Python then Rust | 18 | 18 | Same | Matched |

With `RUST_LOG=off,talos_plugin::language=trace`, each selected instance reported eight `find_symbol`, four `list_symbols`, two `list_imports`, two `find_references` and two highlight calls. This opt-in trace includes the declared language and operation. It omits source, query arguments, paths and results. The instrumented provider tests also verify exact source and denied calls. The mixed outline excluded both control files. Paths, TypeScript and Go results and their rendered colors matched the control. Both Rust and Python keywords were colored with both inputs. The overlapping built-in Python example, alias and unknown fences preserved plain text. All thirteen lines in eight code blocks were recovered exactly.

### Replacement and stop

Start with just Rust. Move its disposable directory aside and try `/new`. After the error the running package still served requests and its local directory inspection was incomplete. Put Python at that path and retry `/new`. Switch back to Rust before `/fork`, then to Python before `/resume 1`. Repeat with opposite inputs. Five outlines at each of ten points returned the expected names for four files and the mixed directory. Each point dispatched two outline calls and one highlight to its current guest. Both diagnostic sections, colors and results tracked the published runtime. None of the ten diagnostic requests reached the model.

Run `cargo test --locked -p talos-cli --bin talos -- language_routing:: session_transition::` for eighteen checks. They cover same-session rebuild, equal generation numbers, cancellation, failed handoffs, retained handles and the real permission pipeline. Only the conversation loop holds the command watch receiver. A dropped loop prevents successful handoff even with a live highlighter. A rolled-back candidate releases its controller even if a command sender survives. A successful switch clears grants under the existing permission policy. Failure stops the proposal without reopening the retired selection.

Run the [two-guest test](https://github.com/wjhuang88/talos/blob/f0fd1fd558a40d90edd90353f80d148c1d75c35f/plugins/README.md#checks-and-limits) with `TALOS_LANGUAGE_BUNDLE_ROOT` pointing to the independent inputs. Stopping the first provider in each order left the other usable with two source-dependent examples. Both controllers stopped at retirement. The test also passed with the original compatibility builds in `bash scripts/validate_language_plugins.sh`. An independent Rust consumer exercised the existing single-provider host and context, a shared gate, retained clone, symbols and highlighting.

### Build checks and remaining gates

With an isolated home and target, `RUST_TEST_THREADS=4 cargo test --locked -p talos-text -p talos-plugin -p talos-tools -p talos-runtime -p talos-cli -p talos-tui` passed 2,975 tests. The earlier concurrent run failed the existing [search transport test](SEARCH-001-C-search-router.md) waiting for EOF. Its 150 ms request had zero accepted connections and no captured request or read errors. The same test binary passed the case three times in isolation and again in the six-crate run. The underlying cause is unknown. No search code, timeout, filter or assertion changed.

Strict `cargo clippy --locked` on those six packages with `--all-targets --features talos-cli/plugin-acceptance -- -D warnings` passed after naming the test call tuple. Locked checks without default features passed for the six packages together, text, tools and plugin individually, and plugin with only WASM enabled. `cargo xwin check --locked --tests --target x86_64-pc-windows-msvc` passed for the same six packages after making the existing SDK cache writable for the tool. Native CI, applicable Kit downloads, independent security and API review and a separate maintainer decision remain required. Keep #616 and #1189 open.

### Mixed-package review follow-up

Independent security review of local `03a158c4317bbe93e6286bbaf25e13253dd7af66` found that a package providing both a tool and a language could enter the stopped state after a tool failure with the language gate still open. A real failing WASM tool and cancellation of a controlled pending tool both reproduced the retained Rust handle on that revision. This was a local candidate. No merge or release used it.

Tool failure, cancellation and explicit stop now close the language gate owned by the same lifecycle before withdrawing registration. The TUI keeps the stopped assignment unavailable. A separate Python instance stays active. The queue test checks lock contention directly, then withdraws admission while an earlier call still holds the lock. No sleep determines the result.

Run `cargo test --locked -p talos-cli -p talos-plugin -p talos-text --lib --bin talos -- language_routing:: lifecycle::tests:: session_transition:: stop_rejects_queued`. All 66 tests passed, including the two new regressions. Both independent guest orders, strict Clippy, no-default builds and MSVC test compilation passed again. The corrected Linux executable SHA-256 was `40e00508810a22a0710b1510b9ed3dc6b37e64c44d6c9721ad2b5d99b97138ab`. Repeating all 195 tool requests with this executable produced the same results, dispatch counts, rendered text, colors and diagnostic transitions as above. Require fresh review and CI on the corrected implementation.

## Acceptance on 2026-12-14

[Implementation #1310](https://github.com/wjhuang88/talos/pull/1310) merged as `d48d7c44132285d8b56117e7c8a03ef9f29f8bf9`. The parents were `abf183e2d0bffe4dd35f2eccb04eb6097aeb7c9b` and the reviewed head `9ff47f8fb903eb6ada770b15fd11ff7591d6699e`. The cached preview still used the #1309 base. The [baseline check and maintainer decision](https://github.com/wjhuang88/talos/pull/1310#issuecomment-7687383564) compared the approved change against the current target. The three independent tree calculations and the final merge all yielded `92713254084372d4e97fbb3e9617d3adf19cb16b`. The new Git documents and permission test did not change the 28-file patch. Both governance validators and 174 permission tests passed on the updated tree. Two existing SEARCH-001 claim warnings remain.

One independent technical reviewer approved the security and API changes in separate passes on the corrected head. The [review record](https://github.com/wjhuang88/talos/issues/616#issuecomment-7686853513) and the maintainer decision are separate under the shared GitHub identity. The final review found no conflicting owner or blocking feedback. The locked workspace preflight passed with 6,029 tests. All twelve [host checks](https://github.com/wjhuang88/talos/actions/runs/49203646681) and five [Kit builds](https://github.com/wjhuang88/talos/actions/runs/49203646747) passed. [Download verification](https://github.com/wjhuang88/talos/pull/1310#issuecomment-7686698262) covered all five executable and record pairs, nine Linux Kit inputs, twelve commands on four TBND files and rejection of a damaged example.

The 195 terminal requests above meet this child's explicit TUI acceptance. [Plugin #47](https://github.com/wjhuang88/talos-plugins/issues/4#issuecomment-7687425435) supplied the same guest digests in independent downloads and preserved per-language verification and rollback. The signed installations remained inactive. Keep other CLI modes, language metadata, built-in grammar retirement and size evidence under [#616](LANG-004-language-provider-composition-migration-closure.md). Keep managed execution, publisher trust, source retirement and release under [#1189](PLUGIN-002-official-bundle-delivery.md).
