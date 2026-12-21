# I390 Upgrade rmcp for MCP and hosted search

Status: Complete

Completion Commit: bae81dcebc1340e681b4d7bb8f0fbb5c1875bb70

The maintainer requested the latest stable rmcp. This standalone dependency iteration follows the [upgrade procedure](../sop/DEPENDENCY-UPGRADE.md) and the [I309 precedent](I309-gix-090-upgrade.md). The deliverable is a Talos CLI that runs its existing MCP server, supervised client and hosted search fixtures with one locked rmcp 3.15.0.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | I390 upgrade rmcp from 3.2.0 to 3.15.0 for CLI, MCP, hosted search and external fixtures |
| Claimed At | 2026-12-17 |
| Source Issue | None, direct maintainer request |
| Governance Claim PR | #1395 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1395 review](https://github.com/wjhuang88/talos/pull/1395#issuecomment-7802207626) and [decision](https://github.com/wjhuang88/talos/pull/1395#issuecomment-7802291540) cover the claim at 4b76b328. [#1397](https://github.com/wjhuang88/talos/pull/1397) passed [independent security and API review](https://github.com/wjhuang88/talos/pull/1397#issuecomment-7804622458), [native CI](https://github.com/wjhuang88/talos/actions/runs/50043318420) and [five Kit jobs](https://github.com/wjhuang88/talos/actions/runs/50043317841). The separate [maintainer decision](https://github.com/wjhuang88/talos/pull/1397#issuecomment-7811961087) covered `a205cd56`. |
| Implementation PR | #1397 |
| Last Updated | 2026-12-18 |
| Handoff / Release Condition | Verify one resolution, protocol and feature boundaries, independent review and the post-merge baseline. |

## Inventory and dependencies

At [422d7533](https://github.com/wjhuang88/talos/commit/422d75339583b436af76e3565fd6698350b1acd1) the 381 iteration files include paused I164, deferred Planned I249, and I277, I302 and I318 in Review for visual, Windows and physical keyboard evidence. Keep their dispositions. Retain active I324 with its Git production decision blocked. Keep I334 with the CLI and SDK owner (#1381), I340 with the provider owner (#1089), I359, I360 and I362 with Computer, I363 with Git and I389 with Bundle delivery. No separate Blocked header. I329's follow-up rights decision remains blocked. No current assignment or open PR owns this upgrade. I339 and I364 stay closed with their historical receipts. Leave #1392 Search plugin migration unclaimed.

## Dependency evidence

On clean main at 2026-12-17 09:53 UTC the pinned compiler was Rust 1.99.0 and the workspace minimum was 1.96. Run `bash scripts/dependency_audit.sh --format json --registry FILE --baseline docs/reference/dependency-baseline.json` with the [crates.io response](https://crates.io/api/v1/crates/rmcp) under the rmcp key. This targeted audit selects only rmcp. Its latest stable non-yanked [3.15.0](https://crates.io/crates/rmcp/3.15.0) was published on December 15 with Rust 1.88 and Apache-2.0. The downloaded crate matched SHA-256 `1bc956cc52c2f4e749a22e0f8f88749ced0622a9743ea897dedc1ecf182c5036`. The audit reports advisory and deprecation coverage as unknown.

The CLI normal and dev declarations and talos-mcp use `^3.2.0`. The optional talos-tools network edge pins `=3.2.0`. The main, BrowserHost and runtime SDK locks each resolve only 3.2.0. The accepted snapshot predates the tools edge. Preserve the original requirement styles and feature choices while advancing all four declarations to 3.15.0. Expect the corresponding macros where enabled and inspect all transitive changes. Preserve [ADR-085](../decisions/085-talos-owned-search-routing-boundary.md) isolation by replacing just the exact model dependency version for hosted search. Keep default features disabled there. Keep the bounded parser, HTTP authority and independent [stdio supervision](../decisions/110-host-supervised-stdio-mcp.md).

## Acceptance and verification

1. Start after the reviewed claim reaches main. Check the [upstream changes](https://github.com/modelcontextprotocol/rust-sdk/blob/64dcfe7ca0ced60b010613888101f01bbfc8cf04/crates/rmcp/CHANGELOG.md). Update tracked locks in place. Check duplicate versions, feature graphs, licenses, advisory evidence, native boundaries and MSRV. Keep the no-network tools build free of rmcp. Do not upgrade unrelated direct dependencies, centralize declarations, enable search providers or change permissions, release settings or production trust.
2. Run locked CLI, MCP, hosted search, minimal, default and optional feature checks plus both standalone fixtures. Exercise initialization, unsupported versions, serialization, cancellation, timeouts, stdio shutdown and streamable HTTP through local fixtures. Preserve tool schema and strict validation. Assess public API compatibility before migration. Breaking Talos changes need a separate ADR and migration plan.
3. Require pinned format, locked workspace all-target all-feature check and Clippy, all-feature workspace tests, `./scripts/release_preflight.sh`, both governance validators and `bash scripts/test_dependency_audit.sh`. Use [MSVC cross-checks](../sop/LOCAL-DEV.md), native CI, independent security and API review and a separate maintainer decision.
4. Record evidence here and in [the dependency reference](../reference/DEPENDENCY-BASELINE.md). Update operator documentation for any visible change. Regenerate the accepted snapshot and derived table only from the verified merged dependency tree. Explain existing drift separately. If incompatible, retain the complete 3.2.0 graph or revert manifests, locks and necessary migrations together. Record a concrete blocker and revisit condition. No release or tag.

## Local upgrade evidence on 2026-12-17

Started at the effective [#1395 merge](https://github.com/wjhuang88/talos/commit/4b76b3281fa60db8ab00acfcee4f665ac9cc891e). All four declarations now use 3.15.0 with the original range or exact pin. The workspace and both fixture roots each resolve one rmcp 3.15.0. The workspace resolves rmcp-macros 3.15.0. No macro dependency is present in the fixtures. The registry replay reports current for each rmcp row. The accepted baseline still names 3.2.0 until post-merge verification.

The workspace lock gains Jiff 1.1 alongside 0.2.46. The child process feature advances process-wrap 9.1.0 to 11.1.0, nix 0.31.3 to 0.32.0 and cfg_aliases 0.2.1 to 0.2.2. The Windows bindings gain a separate 0.101.0 family. Keep earlier consumers on their existing versions. The external locks retain unrelated Windows and temporary file resolutions. Of the 25 new package-version pairs across the three locks, none declares a native `links` library. Licenses include Apache-2.0, MIT, Unlicense and Unicode-3.0. A [batch OSV query](https://google.github.io/osv.dev/post-v1-querybatch/) for these 25 crates.io versions returned no advisory records on December 17. This check covers published records for those inputs only. General deprecation coverage remains unknown.

The initial loopback regression reproduced the SDK default switching from 2025-11-25 to 2026-07-28. The latter uses per-request metadata instead of the existing handshake. Use the new ClientConfig and ServerConfig aliases, preserve the initialization ceiling and allow supported older peers. Preserve the existing stdio and legacy SSE method-not-found compatibility. Invalid HTTP bodies can now fail immediately with a response excerpt. The client maps those transport diagnostics to a category or numeric status. Tests check that private fixture text is absent and a failed listing never calls the tool. No Talos public signatures changed.

- Checked the locked graph with `cargo tree --locked --offline -e normal --target TARGET --format '{p} features={f}'` over Linux x86_64 and aarch64 GNU, Intel and Apple silicon macOS, and Windows x86_64 MSVC. Across 55 combinations, minimal and default tools and the default, local-storage and bundle-discovery SDK omit rmcp. Network and coding tools, the BrowserHost fixture and coding SDK use the model-only edge. MCP and CLI include the client. Both hosted profiles still generate the same four messages each with the existing bounded encoder.
- Passed locked workspace check and strict Clippy with `--all-features --all-targets`, the MSVC cross-check with tests and all features and `cargo +1.96.0 check --locked -p talos-cli -p talos-mcp -p talos-tools --all-features` on Linux. The development toolchain stays at 1.99.0. The offline audit parity suite passed with PowerShell 7.7.0 and 117 collected records. PowerShell is used only by that test suite.
- The minimal and default tools checks passed, along with 384 isolated network search tests, 103 MCP tests and nine filtered CLI tests. The external BrowserHost example passed explicit permission and default denial. The standalone SDK ran in default, coding, local-storage and bundle-discovery configurations.

The HTTP regression test first captured an unexpected `notifications/initialized` after the server returned 2026-07-28. In the updated client, the HTTP adapter checks the response ID and supported version before the SDK acknowledges the peer. Unsupported versions, malformed initialization JSON and HTTP 403 now stop after one request. A review of [the first candidate](https://github.com/wjhuang88/talos/commit/ed73057640b4f4144808ab8ab4fc5ccd2af2b47c) found that the SDK worker logged a private body and automatically replayed a listing after a 404 recovery had accepted an unsupported protocol. Both failures reproduced with local fixtures. The adapter now removes transport error details before they reach the worker and applies the same checks on JSON and SSE reinitialization. The SDK still applies its configured response limits and can retry a listing once after valid recovery. Five repeated runs of both regression tests passed.

Ran `talos --mode mcp-server` on Linux with a private home, empty PATH, system CA file and no network. Compared the 3.2.0 control at [104c2bcd](https://github.com/wjhuang88/talos/commit/104c2bcd5136aea0f007d31941e1627af6f6de35) and this candidate. Both negotiated the four supported versions as requested, offered 2025-11-25 to a 2026-07-28 client, exposed the same 32 tool input schemas and denied an unauthorized shell invocation. Removing the CA file also reproduced a pre-existing startup panic in [SaveUrlTool::new](../../crates/talos-tools/src/save_url.rs) on both builds. Track missing trust-store handling separately from the SDK upgrade. Keep TLS verification mandatory.

Native CI, the independent implementation review, the maintainer decision and the post-merge baseline remain separate gates.

The initial candidate passed `cargo test --locked --workspace --all-features` with 6,354 tests and the pinned `./scripts/release_preflight.sh` with 6,196 tests plus its standalone checks. Both runs list one existing Git child fixture as ignored because the parent runs it in isolation. Both governance validators passed with the two existing Bing claim warnings. Comparing the targeted registry reports before and after the upgrade showed that 114 of the 117 direct requirement records were unchanged. All three changed records belong to rmcp.

After the review fixes in [#1397](https://github.com/wjhuang88/talos/pull/1397), the serial locked all-feature workspace suite passed 6,356 tests and the complete preflight passed 6,198 tests. Both retained the isolated Git child. The initial two-thread all-feature run stopped at the history pagination fixture's `expect("host")`. The same binary passed five isolated reruns. The cause remains unconfirmed. Repeated the locked format, workspace check and strict Clippy, MSVC test compilation, MCP, CLI, minimum Rust and isolated stdio checks on the revised client.

The [first Windows Desktop job](https://github.com/wjhuang88/talos/actions/runs/50035536925/job/154246117838) timed out after Auto allowed the PowerShell test and the process started. The Windows Desktop dependency tree reaches only the hosted model types through talos-tools. The same test appears in the [earlier CI inventory](../reference/TEST-005-A-failure-fingerprints.tsv). Keep the original timeout and require the revised candidate to pass native Windows CI.

The [next review](https://github.com/wjhuang88/talos/commit/1b91f3c07de7e65f43fb42d1b808df8a001134fa) identified an additional regression. Replacing SSE body errors concealed the limit type used by the [SDK reconnect policy](https://github.com/modelcontextprotocol/rust-sdk/blob/64dcfe7ca0ced60b010613888101f01bbfc8cf04/crates/rmcp/src/transport/common/client_side_sse.rs). The 16-byte test counted two GETs after an oversized event. Preserve the original stream errors on both GET and POST. The same fixture now records a single GET after exceeding the limit and two after an ordinary disconnect. All three HTTP regression tests passed five consecutive runs. Repeated the workspace checks, Clippy, MSVC test compilation, Rust 1.96 check, MCP and CLI tests and isolated stdio comparison. The serial locked workspace suite with all features passed 6,357 tests. The preflight passed 6,199 tests and its standalone checks. Both retained the isolated Git child. The registry still listed 3.15.0 as the latest stable version and the checksum matched all three locks.

## Acceptance on 2026-12-18

[#1397](https://github.com/wjhuang88/talos/pull/1397) merged at [bae81dce](https://github.com/wjhuang88/talos/commit/bae81dcebc1340e681b4d7bb8f0fbb5c1875bb70). Both parents and the merge tree matched the reviewed result. All 17 candidate checks passed. The [main run](https://github.com/wjhuang88/talos/actions/runs/50095887737) was cancelled when main advanced. The history pagination test had also failed on the [earlier I388 build](I388-native-offline.md#acceptance-on-2026-12-17) with rmcp 3.2.0. Its cause remains unknown.

[Hosted search #1059](https://github.com/wjhuang88/talos/pull/1059) added an optional model dependency pinned to the existing 3.2.0. Its merge and first parent resolve the same single version and checksum. After #1397 the workspace and both external fixtures resolve one rmcp 3.15.0 each. Only the workspace needs the matching macros.

Generated the [accepted baseline](../reference/DEPENDENCY-BASELINE.md) offline from the clean merge. Bash and PowerShell agreed on the 117 records, derived Markdown and a comparison with zero drift. The three rmcp records cover four declarations. The other 114 direct records match the pre-upgrade tree. The older I309 baseline predates separate dependency and consumer changes.
