# I439 Verify language distribution and footprint

> Document status: Review
> Published plan date: 2026-12-30
> Planned objective: Compare native and optional language support after the last default grammar moved.
> MVP deliverable: Run the installed language checks offline and compare build and package sizes.

[LANG-004-F](../backlog/active/LANG-004-F-language-distribution-footprint.md)
· [#616](https://github.com/wjhuang88/talos/issues/616)
· [ADR-172](../decisions/172-language-distribution-footprint.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-F verify the default language distribution and measure native and installed sizes |
| Claimed At | 2026-12-30 |
| Source Issue | #616 |
| Governance Claim PR | #1601 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer directed continued retirement under #616 after publication of the language packages. Require independent Agent review and a separate delegated merge decision on each verified head. |
| Implementation PR | Not started |
| Last Updated | 2026-12-30 |
| Handoff / Release Condition | Verify the matrix, offline installation and size comparisons on main. Leave #616, plugin #197 and TOOL-008 open. |

Both claim and activation take effect only on the reviewed [#1601](https://github.com/wjhuang88/talos/pull/1601) merge into main.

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

Resume with both governance validators, full locked preflight,
independent review and CI on the candidate. Check the target, open work,
authorization and merge tree. Verify both clean main installations
and repeat offline consumption before marking this child complete.
Leave #616, plugin #197 and TOOL-008 open.
