# I439 Verify language distribution and footprint

> Document status: Complete
> Published plan date: 2026-12-30
> Planned objective: Compare native and optional language support after the last default grammar moved.
> MVP deliverable: Run the installed language checks offline and compare build and package sizes.

[LANG-004-F](../backlog/active/LANG-004-F-language-distribution-footprint.md)
· [#616](https://github.com/wjhuang88/talos/issues/616)
· [ADR-172](../decisions/172-language-distribution-footprint.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-F verify the default language distribution and measure native and installed sizes |
| Claimed At | 2026-12-30 |
| Source Issue | #616 |
| Governance Claim PR | #1601 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer directed continued retirement under #616. See the [independent technical, API and security review](https://github.com/wjhuang88/talos/pull/1603#issuecomment-8207068027) and the separate [delegated merge decision](https://github.com/wjhuang88/talos/pull/1603#issuecomment-8207092161). |
| Implementation PR | #1603 |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Verified the main installations, size comparisons and offline checks. Keep #616, plugin #197 and TOOL-008 open. |

The claim and activation took effect when [#1601](https://github.com/wjhuang88/talos/pull/1601) merged into main.

## Selection

Inventory on 2026-12-30 at `8f39afcf8` covers 430 numbered iteration files.
The [historical index](ITERATIONS-INDEX-pre-I170-closeout-2026-08-01.md)
marks I001 through I007 complete. Leave I164 and I404 paused.
Defer I249 in Planned and keep I277, I302 and I318 in Review. I324 remains active
with its Git decision block. No separate Blocked header. Retain I363,
I424, I435 and I436 with their existing owners. The three open PRs
cover signed store locks (#1445), Vertex (#1541) and Search records
(#1596). None owns the language distribution matrix. Recheck the shared indexes
and open work on the current main revision before merge.

[Go](I425-go.md#verified-merge) and the six E steps through
[I438](I438-rust-python-native-options.md#verified-merge) are complete.
Select the ready F child of [LANG-004](../backlog/active/LANG-004-language-provider-composition-migration-closure.md#delivery-sequence-for-616).
Claim #1535 covers coordination.

## Execution plan

Work mode: Standard. Deferred validation tracker: None.

Follow the [five acceptance rows](../backlog/active/LANG-004-F-language-distribution-footprint.md#acceptance).
Use a separate worktree from the effective claim on main. Verify the
inputs and standalone baseline first. The native comparisons in A can
then run alongside B. C requires both sets of results. D follows C.
Keep local checkpoints and resume from the last verified revision.

| Step | Output and gate | Recovery |
|---|---|---|
| A | Verify both sets of reviewed files and build identities. Compare the empty CLI, each native switch, common eight and full set. | Keep targets separate and repeat any unmatched configuration. |
| B | Add an explicit local input to the host suite. Check the installed table and totals, refusal cases, consumer fixtures and online control. | Preserve default online checks. Reject incomplete inputs without a download. |
| C | Publish the distribution and download guides and compare all six TOOL-008 criteria with actual features and tests. | Record discrepancies and retain the original target. |
| D | Review the diff, run preflight and CI and repeat installation on main. Record evidence in both owners, parent, derived views and #616. | Repeat affected checks after changes. Leave failures in Review and resume at the first unresolved check. |

Use pinned Rust 1.99.0, three build jobs and locked Cargo commands.
Keep the local run within the session window. Bound each build group
to 12 GiB and run the long release builds in sequence.
Check debug and release diagnostics, feature graphs, CLI and TUI
consumers and `talos-tools` with default, all and explicit native
features. Run the host suite, both governance validators and
`./scripts/release_preflight.sh` with workspace tests. Require
independent technical, API and security review, CI for the final head,
current ownership, feedback and tree checks and a separate delegated
merge decision.

Use temporary profiles and read-only inputs. Keep Bash and host
utilities confined to the existing Unix validation path. Without the
required local tools, report the check as unavailable. Reconsider the
script when an equivalent portable harness exists. Use public assets
and the existing GitHub review workflow. No paid services, user data
changes, destructive operations, release, tags or permission changes.
Keep the CLI, runtime, trust rules, root guides and production package
selection unchanged. Record failures before retrying unchanged inputs.
Leave query limits with #616 and independent size goals with TOOL-008.

## Distribution checks on 2026-12-30

The [claim merge](https://github.com/wjhuang88/talos/pull/1601)
`1f770720bef4205350bbe5d9b4a10ae3d458bf34` has tree
`f789f5e4cab7e8455c2b5a48a02aaeb2ebb40ca1`.
Both [PR](https://github.com/wjhuang88/talos/actions/runs/52615757670) and
[main](https://github.com/wjhuang88/talos/actions/runs/52616522669)
passed the documentation path. The implementation branch started
from that verified merge. The [test changes](https://github.com/wjhuang88/talos/commit/5be1cf95094a90f2adc965de4d9a938323e7c690)
and [guide](https://github.com/wjhuang88/talos/commit/b36f505bfad57977b0bd1c0bfd2f73498d0f1d9f)
preserve production code, dependencies, features, permissions, startup
and the existing [direct pins](../../crates/talos-plugin/src/signed/download/direct.rs).

### A. Build and storage measurements

Used clean checkouts of the claim revision on x86-64 Linux with
Rust 1.99.0, LLVM 23.1.1, three Cargo jobs and the stripped
[release profile](../../Cargo.toml). Ran the standalone
`cargo build --locked --offline --release -p talos-cli --bin talos`
for GNU and with `--target x86_64-unknown-linux-musl` and `musl-gcc`
for musl. Both defaults matched their respective
`--no-default-features` builds and the clean I438 main installations
byte for byte.

Repeated the builds with the eight switches from TOOL-008 and all
23 switches on both targets, then each single switch on GNU.
For all 29 configurations, compared `diagnostics languages --json`
with the expected 24 IDs, 23 direct choices and exact built-in operation
sets in an empty profile with an empty executable search path.
Checked the selected language features against
`cargo tree --locked --offline -p talos-cli -e normal --prefix none --format '{p}|{f}'`
with matching target and features. YAML stayed recognition only.
The full set built two extra parser dependencies for JSDoc and YAML.
For example, Markdown alone also compiled HTML, CSS, JavaScript, JSDoc,
TOML and YAML. It registered just Markdown.

| Target | Native grammars | Executable bytes | SHA-256 |
|---|---:|---:|---|
| GNU | 0 | 62,676,344 | `3575a5c34d0761664b98ef659c0460b205513bea500d63493eee86eef4e5661b` |
| GNU | 8 | 74,789,496 | `f77e580c89eb3244bd71c82bd3775df7071c5fe74c63870e610dfb542d0a2b81` |
| GNU | 23 | 104,562,168 | `ea3b2996514704716ad6e25aea749e353fbfec9e2d1333c2f381f782497a9d4a` |
| musl | 0 | 62,789,552 | `d9f4eafdb5b16d8c81ffaa6bc71e6e1d65f97728760fab5c644713c9ec9dd7e3` |
| musl | 8 | 74,909,616 | `36ad908ed6725e3a16ed28d6fe270bc228e92d7ff1bdba41e5c90b5ad71f5234` |
| musl | 23 | 104,688,176 | `99ee3733088c212b793d36455f47ab0b0dc6fdc75e85f580382417ea20309cde` |

Verified [21 archives](https://github.com/wjhuang88/talos-plugins/blob/7535cd755d30e9a9dadf748322750de5853f81f0/docs/releases/languages-0.1.0.json)
and [two archives](https://github.com/wjhuang88/talos-plugins/blob/10127a8a533fd6d86bf5ecf0a44cc06b5a159bc7/docs/releases/languages-0.3.2.json)
by identity, length and SHA-256, including their decoded modules.
Manifest SHA-256 values in the same order were
`0aa7ddb097a1d8e47998eda5474ab5e0ba2119f9afcf1e61731de926a9b4b523`
and `6c92aabe5116efd63c4dbe264bdd3485b31f3045c384f6beed1e19a2ffaabc61`.

Tested each default executable with four new profiles. Installed
zero, Rust and Python, the common eight, then all 23 from local copies.
Checked `bundle list`, exact files and versions, enablement without
publisher verification, unchanged build facts and zero file bytes
after removal. Only the archives contributed to installed file lengths.
Each had one empty lock. All 23 occupied 10,944,479 bytes, or
10,993,664 bytes in allocated file blocks on this filesystem.
Decoded modules totalled 69,453,435 bytes. The
[comparison](../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#compare-installed-sizes)
gives all individual and combined results. Including the installed
files saved 30,941,345 bytes on GNU and 30,954,145 on musl over full
native builds. Six of 23 single-language comparisons favored native
code on GNU. These measurements establish neither memory use nor speed.

Long builds ran consecutively with CPU quota 350%, memory high at 9 GiB,
maximum 12 GiB and no swap. The 27 additional builds took about
150 minutes. Peak usage reached the soft limit with 19,142 high events.
Sampled pressure stayed low in the unit, with inactive file cache
available for reclaim. No hard limit or OOM events. System I/O pressure
was high before the run and remained high. No timing comparison used it.

### B. Host acceptance

Ran the [host checks](../../scripts/validate_language_plugins.sh)
with `--offline` and a relative directory containing spaces, cached
Cargo inputs and only loopback available. Repeated without arguments
using GitHub Releases. Both successful runs installed, removed and
restored all 23 under a fresh HOME, compared the files, and required
the same table of versions, archive and module lengths. They ran
the two direct tests, the guest examples and all four named
[consumer tests](../../scripts/validate_language_consumers.sh).
This covered TUI output, symbol tools, production permission denial,
independent lifetimes, stopped providers, rollback to the exact public
0.3.0 archives, cancellation and exclusion changes.

The first online run completed 17 packages and stopped at Ruby with
`missing or invalid bundle HTTPS response`. The log does not identify
the cause. A full rerun with unchanged code and new temporary state
passed. Retain the [earlier observations](I438-rust-python-native-options.md#verified-merge).

Local negative controls rejected ten argument and directory cases and
eleven file cases. These included missing, mismatched, damaged, short,
oversized, writable, hard-linked and symbolic inputs, a directory in
place of an archive and the two old previews. No online add, substitute
or change to the input files. The first external probe expected the
file-type error for a symbolic link. Linux reported its writable mode
first. Corrected that expectation and reran the group. Another eight
invalid build reports and three invalid installed inventories failed
before guest use, including a CLI built with Desktop, an altered
download ID, extra content and missing or nonempty locks.

### C. Hosts and TOOL-008

Debug build diagnostics reported 0 native grammars for standalone
CLI, 0 with defaults off, 23 when built with Desktop and 0 after
rebuilding separately. Verified dependency graphs for each host.
Default `talos-runtime` and `tool-composition` enable no grammars.
`shared-composition`, `language-provider` and `managed-languages`
each enable all 23. The SDK retains its own selection policy. Separate
Rust and Python guest checks passed against the standalone host
libraries, the native pair and the SDK compatibility build. Oversized
requests and stopped guests remained unavailable. Native captures can
still overlap. Retain the [query limits](../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#limits-of-the-direct-packages).

The [six original criteria](../backlog/active/TOOL-008-tree-sitter-on-demand.md#acceptance-criteria-phase-2)
remain with TOOL-008. The following observations do not change them.

| Criterion | Result on this revision |
|---|---|
| Per-language gating | Verified 23 individual `builtin-<id>` switches. Embedded dependencies can compile other parsers. No `lang-*` or `all-languages` CLI switch. |
| Common eight by default | Unmet. These require explicit selection. The standalone CLI defaults to zero. |
| Default release at most 35 MB | Unmet on both targets. GNU measured 62,676,344 bytes and musl 62,789,552. |
| Default tools with symbols | `cargo test --locked -p talos-tools` passed 82 tests. Its defaults enable file read and search. Symbol tools are absent, so this command cannot satisfy the symbol requirement. |
| All features with all parsers | `cargo test --locked -p talos-tools --all-features` passed with symbols but no native grammars. Adding `--features talos-text/builtin-compat` passed with all 23. The original command alone lacks that coverage. |
| Plain fallback | Verified. Six TUI highlight tests passed both without native grammars and with compatibility enabled. Invalid spans, absent grammars and stopped providers retained the documented fallback. |

For both all-feature runs, checked compiled features and test targets.
Each passed 1,464 unfiltered tests. The one ignored Git child fixture
passed under its isolated parent. Each included twelve symbol unit
tests and the installed language integration test. Used the checked
Rust and Python directories in `TALOS_LANGUAGE_BUNDLE_ROOT`.
The unrelated Computer test also requires
`TALOS_TEST_LOCAL_COMPUTER_TBND`. Followed the
[CI procedure](../../.github/workflows/ci.yml) with the local musl
rebuild from plugin source `ae68a51c2`, a private D-Bus session and no
desktop access. Both independent Computer test binaries passed again
with inherited descriptors closed.

Eleven focused CLI tests and both three-test language identity groups
passed. Checked Bash syntax, workspace formatting, strict Clippy on the
CLI binary and focused integration tests and
`cargo xwin check --locked -p talos-cli --features plugin-acceptance --tests --target x86_64-pc-windows-msvc`.
Broader CLI test Clippy still reports `concat!` in
`i340_provider_admission.rs` and `unwrap_err()` in
`bundle/transport/tests/github.rs`. Both files are unchanged.
Native Windows execution remains a CI check.

### D. Review checkpoint

Both governance validators passed. The claim checker retained two
existing warnings for unrelated Search intake records. See the
[verified merge](#verified-merge) for the final checks.

## Verified merge

Completion Commit: 314aa637afd1b4a2b1791018b73935cbab6c950c

[Implementation #1603](https://github.com/wjhuang88/talos/pull/1603) merged
`38d126be2555cde60ac294cfa466b050f07ff95c` into
`34cb45f6ac1285fe308329ce773ea6233996ff82`. Verified both parents and tree
`cd827e0cb717828533482d8adbadae1f46127e3a`. See the [independent assessment](https://github.com/wjhuang88/talos/pull/1603#issuecomment-8207068027)
and the separate [delegated merge decision](https://github.com/wjhuang88/talos/pull/1603#issuecomment-8207092161).
Full locked workspace preflight passed 6,539 unfiltered tests
and 3 filtered child checks. The one ignored Git fixture ran under
its parent.

[PR CI](https://github.com/wjhuang88/talos/actions/runs/52649547479) passed 12 jobs
on attempt 2 with 3 skipped.
[Main CI](https://github.com/wjhuang88/talos/actions/runs/52661156219) passed 12 jobs
on attempt 5 with 3 skipped.

The candidate was unchanged after [#1602](https://github.com/wjhuang88/talos/pull/1602)
added the PowerShell claim on main. The GitHub preview still referenced
the earlier claim base. Independently compared both patch directions
on the updated main. All five files from #1602 and the twelve
candidate changes were preserved. Repeated both governance checks
and obtained an independent review of the integrated tree. The actual
merge matched that tree. The extra rejection run used the Desktop
build report itself, identical to the full GNU report.

PR attempt 1 passed the Linux language host job and all Desktop jobs.
The [macOS workspace job](https://github.com/wjhuang88/talos/actions/runs/52649547479/job/162932360406)
failed the expected expiry assertion in
`quorum_proves_possession_only_and_revocation_is_terminal`.
The [Windows workspace job](https://github.com/wjhuang88/talos/actions/runs/52649547479/job/162932360583)
failed the final status check in
`runtime_coding_artifact_survives_two_checkpoints_and_fork_recovery`
and timed out waiting for the provider in
`runtime_fork_rejects_active_turn_and_then_succeeds_when_idle`.
All three tests were unchanged and passed in local workspace preflight.
Each passed ten more times on the Linux preflight binaries.
[macOS](https://github.com/wjhuang88/talos/actions/runs/52649547479/job/162944645727)
and [Windows](https://github.com/wjhuang88/talos/actions/runs/52649547479/job/162944645535)
each recorded all three as passing in the failed-job rerun on the same
commit. The initial causes remain unknown. No assertion, timeout or
workflow changed.

On [main attempt 1](https://github.com/wjhuang88/talos/actions/runs/52661156219/attempts/1),
Windows, all Desktop jobs and Linux language checks passed.
The [macOS job](https://github.com/wjhuang88/talos/actions/runs/52661156219/job/162970958052)
passed workspace preflight, then was cancelled during the offline
dependency audit. The dependent summary failed. The [#1596 push](https://github.com/wjhuang88/talos/actions/runs/52667760368)
started in the same [concurrency group](../../.github/workflows/ci.yml)
13 seconds before cancellation. Waited for the group to clear before
rerunning the incomplete jobs on the original merge.

[Attempt 2](https://github.com/wjhuang88/talos/actions/runs/52661156219/attempts/2)
started after the intervening main runs had ended. Its [macOS job](https://github.com/wjhuang88/talos/actions/runs/52661156219/job/163019778290)
was cancelled during cache restoration when the [#1607 push](https://github.com/wjhuang88/talos/actions/runs/52676563719)
started. The summary again failed. Neither cancelled attempt provides
a completed offline dependency audit.

On [attempt 3](https://github.com/wjhuang88/talos/actions/runs/52661156219/job/163022000703)
the [native highlight assertion](../../crates/talos-text/tests/language_identity.rs#L196)
in `builtin_paths_include_empty_results_and_unavailable_grammars`
failed on macOS. It expected spans. The same macOS image and commit
passed this test in attempt 1. The failure log identifies neither the
language nor the reason. The [adapter](../../crates/talos-text/src/lib.rs#L314)
can return plain text after an error or a call above its 500 ms budget.
The test, adapter and lockfile were unchanged in #1603.
All 20 further runs of the original three-test Linux preflight binary
passed. A separate local timing probe using the same preflight library
returned the expected results for all 24 IDs in ten new processes.
This does not establish the cause on macOS.

[Attempt 4](https://github.com/wjhuang88/talos/actions/runs/52661156219/job/163031361645)
reported `Busy` in
`withdrawn_and_expired_evidence_allows_only_offline_removal`
before the native highlight test ran. This signed removal test passed
in macOS attempts 1 and 3. The log does not identify the operation.
[I429](I429-compiled-languages.md#verified-merge) recorded the same
symptom. The cause is unknown. Lock lifetime remains with the paused
[I404](I404-signed-store-locks.md). No signed store code changed.

The Linux test passed 20 times in isolation and all 279 plugin tests
passed with four threads. The first local checker then expected the
macOS count of 278. After correcting that check, another 20 isolated
runs and three complete four-thread runs passed on the same Linux
preflight binary. The repeat allowed the external checker 300 seconds
per process instead of 150. All four suites finished within 83 seconds.

[Attempt 5](https://github.com/wjhuang88/talos/actions/runs/52661156219/job/163039200391)
passed both tests, the full macOS preflight and the offline audit
on the original merge. The [summary](https://github.com/wjhuang88/talos/actions/runs/52661156219/job/163058709484)
passed. The repository's time limits, assertions and workflow stayed
unchanged.

Installed the CLI from a clean checkout of this merge with
`cargo install --offline --locked --path crates/talos-cli --bin talos`
and separate roots and target directories. Added
`--target x86_64-unknown-linux-musl` for musl.
Both installations matched the [default binaries](#a-build-and-storage-measurements)
byte for byte. Both reported 24 IDs, 23 direct choices and zero native
grammars. Replayed the four storage profiles on each installed binary.
The installed versions, bytes, inventory and removal results agreed.
The [offline suite](../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#check-offline-copies)
on this checkout repeated the 23-package table and all six named checks.

Keep #616 and plugin #197 open for query and highlighting limitations.
TOOL-008 retains its six criteria. No new release, tag, publisher trust,
default change or runtime index lookup.
