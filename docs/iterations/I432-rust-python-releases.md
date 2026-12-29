# I432 Install and restore Rust and Python releases

> Document status: Complete
> Published plan date: 2026-12-29

[LANG-004-E3](../backlog/active/LANG-004-E3-rust-python-releases.md)
· [#616](https://github.com/wjhuang88/talos/issues/616)
· [ADR-167](../decisions/167-rust-python-releases.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-E3 offer pinned Rust and Python releases with explicit upgrade and recovery |
| Claimed At | 2026-12-29 |
| Source Issue | #616 |
| Governance Claim PR | #1578 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The maintainer requested host acceptance and installation for Rust and Python under #616. See the [independent technical, API and security review](https://github.com/wjhuang88/talos/pull/1579#issuecomment-8179927234) and the separate [delegated merge decision](https://github.com/wjhuang88/talos/pull/1579#issuecomment-8179947428). |
| Implementation PR | #1579 |
| Last Updated | 2026-12-29 |
| Handoff / Release Condition | Verified explicit upgrades and offline rollback on main. Leave native retirement and the remaining matrix with #616. |

The claim and activation took effect when [#1578](https://github.com/wjhuang88/talos/pull/1578) merged into main.

## Selection

Inventory on 2026-12-29 at `59090bfc6` covers 423 numbered iteration
files. The [historical index](ITERATIONS-INDEX-pre-I170-closeout-2026-08-01.md)
marks I001 through I007 complete. Leave I164 and I404 paused, defer
I249 and retain I277, I302 and I318 in Review. Respect I324's Git
decision block. No separate Blocked header. Leave I363, I424 and
I428 with their actors. No overlap with #1445, #1541, #1573 or
#1574. Keep the signed store lock work in I404 separate.

[I431](I431-script-languages.md#verified-merge) verified the thirteenth
standalone retirement. Before another default change, make both
[0.3.2 releases](https://github.com/wjhuang88/talos-plugins/blob/10127a8a533fd6d86bf5ecf0a44cc06b5a159bc7/docs/releases/languages-0.3.2.json)
available through the same host with explicit recovery. The same
bytes passed the [prior host checks](https://github.com/wjhuang88/talos/issues/616#issuecomment-8156830437).
Retain both native grammars and the signed previews. Keep the eight
outstanding 0.1.0 decisions, retirement of Rust and Python, YAML and
the final matrix under #616. The #1535 claim covers coordination.

## Execution plan

Work mode: Standard. Deferred validation tracker: None.

Follow the [acceptance checks](../backlog/active/LANG-004-E3-rust-python-releases.md#acceptance)
in order after claim merge. Use a separate implementation branch.

| Step | Deliverable and verification | Recovery |
|---|---|---|
| A | Compare the public archives and modules with both lists. Add fixed 0.3.2 direct offers and exact offline restoration of both versions. | Keep existing files readable and preserve exclusions. |
| B | Check CLI and private TUI consent, cancellation, replacement, restart, mixed versions, denial and removal. | Restore either public preview and recheck the previous CLI offline. |
| C | Check real consumers, unrelated languages and shared features. Verify the guides and update owners. | Resolve any change to unselected routing or signed operations before proceeding. |
| D | Review the full change and install the verified main merge on GNU and musl. | Record failures here and resume at the first unverified row. |

Use Rust 1.99.0 and up to three build jobs per target. Run locked
tests, the language host suite, both governance validators and
`./scripts/release_preflight.sh` including workspace tests. Require
independent technical, API and security review, CI on the candidate
and a separate merge decision. Recheck current owners, feedback and
the merge tree.

Use temporary profiles, local fixtures and public GitHub assets.
No personal configuration changes, paid services, publisher or
signed store changes, moving index, package production, tags or
release. Retry transient failures on the same inputs. Revalidate
changed candidates. Append evidence here, update the Story, derived
views and #616, and resume from the last verified commit.

## Installed candidate

Built from `fc5b6e5d1df14ed4c2ad3f45e72e8c816087962c` after claim merge
`162a4b6e596f87e7e69f346d69e13f0df56d69da`. The [release run](https://github.com/wjhuang88/talos-plugins/actions/runs/52457024623)
and [manifest](https://github.com/wjhuang88/talos-plugins/blob/10127a8a533fd6d86bf5ecf0a44cc06b5a159bc7/docs/releases/languages-0.3.2.json)
identify the two portable 0.3.2 archives at source `b81af3dbb`.
The list SHA-256 is `6c92aabe5116efd63c4dbe264bdd3485b31f3045c384f6beed1e19a2ffaabc61`.
Anonymous downloads matched the earlier host inputs. GitHub release
and asset verification passed for both. This evidence grants no Talos
publisher trust.

| Language | Archive bytes | Module bytes | Archive SHA-256 |
|---|---:|---:|---|
| Rust | 535,922 | 3,304,357 | `e92bb289b152ca83adb4cc36d50564aacb7f1a882fcd257b0252679dc6050d47` |
| Python | 430,942 | 1,721,507 | `8c92eaaaf6636b1a3062709af1c82d11f43a0ae9bfa1be334837523bf7189933` |

Each differs from its public preview in one manifest byte. The module
digests match the [recorded values](https://github.com/wjhuang88/talos-plugins/blob/10127a8a533fd6d86bf5ecf0a44cc06b5a159bc7/docs/releases/languages-0.3.2.json).
The host checks the full archive before expansion on install.
An unpinned file already in the profile must have the old 0.3.0
manifest and pass the existing structural checks. This exception
cannot authorize installation. Keep profiles private.

Use Rust 1.99.0 on Linux x86_64. Run
`cargo install --offline --locked --path crates/talos-cli --bin talos --root "$OUT"`
in a clean tree. Use separate roots and target directories. For musl add
`--target x86_64-unknown-linux-musl` with `musl-gcc`. Use empty workspaces,
private temporary homes and an empty PATH when invoking the installed CLI.

| CLI | Bytes | SHA-256 |
|---|---:|---|
| GNU | 77,424,504 | `7b8645458ebbb2f91044082a2a2a1e72774774863d1dac04f6b203d4e4bb6b36` |
| musl | 77,547,440 | `2d2aebc5ae881f25a597cb05e82c89f97957bee8011a520ef6823763a30bed8e` |

### Checks per installation

1. Match `talos diagnostics languages --json` to I431. Both report
   24 known IDs, ten native grammars and 15 direct packages. Install
   all 15 by name and compare bytes. Repeat with the [offline commands](../reference/LANGUAGE-DOWNLOAD.md#restore-a-package-offline).
   Each rejected incorrect lengths, damaged contents, wrong IDs,
   busy writers, links, special files, unsafe modes and unclear policy.
   Verify removal and repair independently. GNU first stopped at Swift
   with a missing or invalid HTTPS response. The full unchanged retry
   passed. The cause is unknown.
2. Start from both public 0.3.0 files. Without external connectivity
   use `bundle add <id> --from-file <copy>` for Rust then Python,
   then restore both previews in that order. Repeat in reverse.
   Check all five states per order with `bundle list`, both new readers
   and the corresponding [I431 binary](I431-script-languages.md#verified-merge).
   The earlier host leaves 0.3.2 invalid without dispatch and reads
   restored previews again. Preserve the other 13 files.
3. Compare the four symbol operations with a loopback model fixture in
   print, pipe, inline and RPC modes. Check dispatch traces against the
   chosen provider. Include explicit directories in both orders,
   `--no-saved-languages`, disabled and removed records, changed bytes
   and independent removal. Each upgrade run exercised 198 sessions,
   792 operations and 680 guest dispatches across three executables.
   The primary candidate handled 144 sessions, the other libc build
   handled 20 and the previous I431 CLI handled 34.
4. Use the repository’s disposable signed test fixtures for separate
   Rust and Python choices. In 44 additional calls check 24 signed,
   eight direct and twelve built-in routes. Explicit `--use-language`
   bypasses saved choices. Both direct versions shadow the matching
   saved signed guest. A damaged direct file still blocks it. Removing
   that file restores it next session. The other language remains
   independent. Signed files and timestamps stayed unchanged.
5. In real terminal sessions check both built-ins and both archive
   versions, then ten mixed sessions with Rust, Python, Go and native
   TypeScript. Check lazy loading, dispatch and highlights. Inspect
   `/language rust` and `/language python` separately. Verify the
   release URL, warning, skip, retry, cancellation and six-digit
   confirmation. Both confirmed files matched exact bytes. These
   private commands made no model request.

### Reproduction and limits

`bash scripts/validate_language_plugins.sh` passed on the candidate.
It installs, removes and restores all 15 files, tests the direct
session and runs six consumer checks including production permission
denial. The regression derives each preview by changing the single
manifest byte and checks its full original digest. The installed
tests above use separately downloaded files. The older optional
successor exercise from I406 has been superseded. A valid preview
cannot satisfy an online offer. The original file survives an early
cancel, a cancellation at publication and an exclusion during fetch.
Running and restarted bindings highlight independently.

The guest limit is 262,144 source bytes. A space-padded outline
worked at that length. At 262,145 bytes both guests reported failure
and directory results retained TypeScript with omission counts.
There was no retry through native Rust or Python. Near the limit,
comment-heavy highlights can fall back to plain text and references
and imports can exhaust fuel. Use [smaller inputs or native analysis](../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#limits-of-the-direct-packages).

The targeted locked runs passed 11 archive, 50 signed download,
25 CLI and four integration tests. Archive-only compilation, format,
targeted strict Clippy and `cargo xwin check --locked --tests` for
both packages with `talos-cli/plugin-acceptance` on MSVC passed.
The optional strict all-targets check stopped on `useless_concat`
in `i340_provider_admission.rs:47`. Diagnostic comparison with the
base found that and `unwrap_used` in `transport/tests/github.rs:800`
on both trees. No new diagnostic or lint override. Native Windows
and workspace validation remain separate gates.

At candidate review, workspace preflight, independent assessment, CI,
the merge decision and installation on main were pending.

## Verified merge

Completion Commit: 863887a25fa764ccb2e5eb11595481c5385616fd

[Implementation #1579](https://github.com/wjhuang88/talos/pull/1579) merged
`32d3a45f118eb5d665a73ef447445555afd74fa1` into
`162a4b6e596f87e7e69f346d69e13f0df56d69da`. Verified both parents and tree
`b514f7d487f61809dcb9d0e49c21368559d99a5a`. The [independent assessment](https://github.com/wjhuang88/talos/pull/1579#issuecomment-8179927234)
confirmed the corrected session attribution. Locked workspace preflight
on the corrected head passed 6,528 unfiltered tests and 3 filtered
child checks. One existing fixture runs through its isolated parent.

[PR CI](https://github.com/wjhuang88/talos/actions/runs/52479516376) passed 22 jobs
on attempt 1. [Main CI](https://github.com/wjhuang88/talos/actions/runs/52484914682) passed
6 jobs on attempt 1 with 9 skipped.

Installed the main merge from a clean checkout with both commands
above. Both files matched the [candidate lengths and hashes](#installed-candidate)
byte for byte. Each build listed 24 IDs, ten native grammars and 15
direct offers. Repeated online installation and offline recovery of
all 15, source limits, terminal skip, cancellation and confirmation,
mixed routing and the separate 44 signed and direct precedence checks
per primary build. Private confirmations made no model requests.

Each upgrade run counted the three readers separately. The GNU run
used musl as its peer and the musl run used GNU. The I431 executable
matched the primary build’s libc.

| Reader per run | Sessions | Tool operations | Guest dispatches |
|---|---:|---:|---:|
| Primary build | 144 | 576 | 496 |
| Other libc | 20 | 80 | 80 |
| Previous CLI | 34 | 136 | 104 |
| Total | 198 | 792 | 680 |

The original Swift failure on the candidate remains unexplained.
Keep both native grammars, the signed 0.3.0 route and the existing
profile admission rules. No automatic update, runtime index, publisher
trust change or Talos release. Keep #616, plugin #197 and TOOL-008
open. Decide the remaining eight 0.1.0 languages and both 0.3.2
native grammars separately. YAML remains recognition only.
