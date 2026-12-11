# Iteration I324: GIT-COMPAT-001 Targeted Older-Git Query Compatibility

> Document status: Active / Claimed (effective #920; production decision-blocked after reviewed I350 handoff)
> Published plan date: 2026-11-11
> Current objective (maintainer correction 2026-11-19): keep already-authorized CLI preflight where supported and replace only query forms unsupported on older Git (first: `git var GIT_ATTR_SYSTEM/GLOBAL`), preserving prepared-operation authority.
> MVP deliverable: structured Checkout and Commit on native Windows Git 2.36.1 pass the admitted preflight and post-approval validation path; tested with older/newer Git.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | ChatGPT / GPT-6 |
| Work Slice | GIT-COMPAT-001 / #919 I324 only: retain supported authorized Git CLI preflight; replace proven Git 2.36-incompatible query forms with bounded gix/Talos-native alternatives, preserving Read/executable/effect/revalidation and final host-Git writer; no snapshot/TUI work |
| Claimed At | 2026-11-11 |
| Source Issue | #919 |
| Governance Claim PR | #920 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested implementation of the 2026-11-10 gix design on 2026-11-11 (conversation). Single-maintainer fallback is proposed for documentation-only claim because no separate reviewing maintainer is available; exact-head CI, both governance validators and no-overlap merge-time CAS are mandatory. No source implementation or security acceptance is claimed by this PR. Subsequent implementation requires independent Git authorization/security/API review and native Windows evidence. |
| Implementation PR | #928, #1138, #1140, #1148, #1151, #1152 merged (test-only); #1153 merged decision evidence; production not started |
| Last Updated | 2026-12-04 |
| Handoff / Release Condition | Exact-head independent Git authorization/security review, both governance validators, native Windows acceptance, no scope overlap; retain Review until actual evidence. |

## Selection inventory and non-overlap (2026-11-11)

- I300 / ADR-089 and I309 gix upgrade: Complete; do not reopen old outcomes or rewrite their authorization contract.
- GIT-SNAPSHOT-001 / TUI-APPROVAL-001: Review / Claimed emergency repairs in #903; own large-file evidence and UI only, not system-Git preflight compatibility.
- I320 ARCH-035 E0/E1 Review and I322 STORE-002 C proposed claim (#911), I319 Search-L PR #907, I318 TUI native repeat Review, I302 Windows handle Review, I277 deferred device Review, I249 Planned, I164 Paused, and proposed I323 Azure are retained as-is; no file, work slice or capability overlap.
- Existing open implementation PRs #917 (Session), #912 (storage), #907/#861 (Search) and #918 (Azure governance) do not claim Git write preflight. Recheck target branch and open PRs before claim merge.
- User expressly requested a separate implementation of the November 10 design. This parallel Git-only iteration must not bypass any unresolved authorization or competing claimant. No production implementation before effective claim.

## Published baseline

**Story:** [GIT-COMPAT-001](../backlog/active/GIT-COMPAT-001-gix-preflight-host-git-compatibility.md) / [Issue #919](https://github.com/wjhuang88/talos/issues/919). Depends on merged I300/I309, ADR-089 and existing snapshot repair in main.

**Hard constraints:** system Git still executes; resource discovery is path-only until exact Read admission; executable/cwd/env and configuration evidence remain bound and revalidated; unsupported behavior fails closed. No extra unsafe, no Cargo.lock/dependency changes, no permission-facet expansion, no network or hook/transport execution without authority.

**Required direction (maintainer correction 2026-11-19; supersedes November 12):** retain fixed Git CLI preflight queries that work on supported old Git, with their existing ADR-089 authorization. Replace only proven unavailable query forms, initially `git var GIT_ATTR_SYSTEM/GLOBAL`, with bounded gix/Talos-native alternatives using separately authorized exact source evidence. Other commands are not in scope unless their failure is independently reproduced. New native helpers must not run *unapproved* child commands or read unadmitted files; continuing already approved CLI is allowed. Preserve selected final system Git, one-use permission proof, source identity, environment and stale-plan revalidation. Installation-default provenance is a blocker only for an affected replacement requiring it; no generic trusted-profile requirement is imposed on unaffected CLI.

**Unverified assumption:** compatibility failures primarily arise from the unsupported `git var` queries; Windows log also contains URL rewrite/tracking mismatches. Distinguish root causes in tests.

### Ordered slices and gates

| Stage | Deliverable | Gate |
|---|---|---|
| T0 | Enumerate all CLI preflight call sites and their permission bounds; audit gix APIs for hidden Git subprocesses, unauthorized file reads and global caches; draft and obtain review of [ADR-089 gix-native amendment](../proposals/adr-089-gix-native-preflight-amendment.md) | Source-backed decision; if authorized command surface changes, amend/accept ADR-089 first |
| T1 | Replace only the verified unsupported Git 2.36 `git var GIT_ATTR_SYSTEM/GLOBAL` attribute-source queries; retain other supported authorized CLI | Red/green exact command differentials, path/absence/env/executable identity and precise Read tests |
| T2 | Characterize `GIT_INSTALL_ROOT` for selected final writer without hardcoded path/version exceptions; preserve dangerous environment refusal | Security differential and original environment native test |
| T3 | Differential test the replaced attributes source path and separate other failures on Git 2.36/newer, including 17 MiB checkout/commit; instrument for unapproved child commands in replacements | Prepared-plan mutation/staleness tests, retained CLI permissions and explicit unresolved matrix |
| T4 | Readme/docs and owner evidence, native Windows acceptance, locked full preflight, independent security/API review, exact-head CI, CAS | No Complete without implementation SHA and all required gates |

### Acceptance

- On the supported native Git 2.36.1 host, structured Checkout create/switch and Commit no longer fail solely due to unsupported attribute path queries or inert Scoop installation env.
- The original system Git effects, binding and all staging/permission/Read frontiers are preserved. No plan can be reused after configuration, executable, path or relevant source changes.
- Include/includeIf, HOME/XDG, alternate installation layouts, missing/empty global paths, Unicode/spaces and both Git 2.36/current Git are covered by source-backed tests.
- Tests prove *no unapproved Git subprocess in the newly substituted query path* (including hidden gix calls); retained ADR-authorized CLI remains legal. Compare replacement outcomes with selected system Git behavior on Git 2.36/newer; unsupported cases remain visibly unsupported.
- All relevant locked Rust + governance gates, exact-head Windows CI and independent security/API review succeed before implementation merge.

### Non-goals

No I300 reenactment, no new Git operations or automatic retry of ambiguous mutations; no full rewrite to gix, no blanket Git env bypass, no unreviewed authority/facet or persistence change; no GIT-SNAPSHOT/TUI repair or unrelated projects.

### Planned validation

```sh
cargo fmt --all -- --check
cargo test --locked -p talos-tools --features git --lib
./scripts/release_preflight.sh
scripts/validate_project_governance.sh .
scripts/validate_collaboration_claims.sh .
```

Cross-check with `cargo xwin` per LOCAL-DEV; native Windows tool tests/CI remain mandatory, and cannot be replaced by Linux cross-target compilation. Review focused tests for zero-test feature filtering.

### Docs and rollback

Update README/README.zh-CN Git compatibility language, this iteration and Story, documentation index, Board, and proposal status only after evidence. Revert this bounded compatibility patch to restore known conservative refusals if review identifies an authority regression; do not touch existing user worktrees.

## Native Windows handoff runbook

The reproducible Windows Git 2.36.1 command matrix, selected-Git comparison,
Rust regression commands and redacted evidence handoff are documented in
[the I324 Windows validation SOP](../sop/GIT-COMPAT-001-I324-WINDOWS-VALIDATION.md).
This is **a test procedure, not implementation/security acceptance**.

## Actual execution (active — implementation not yet delivered)

- 2026-11-11: requirement intake Issue #919 and governance-only selection baseline. Proposed claim/activation not effective until PR merges. T0 source investigation is read-only; no production implementation, validation pass or Completion Commit.

## Historical maintainer scope — 2026-11-12 (SUPERSEDED by 2026-11-19)

Historical note, superseded on 2026-11-19: the November 11 baseline mentioned bounded host probes as a possible compatibility bridge. The earlier maintainer clarification had selected **replace Git command-line preflight with gix**; this is no longer the current requirement. This correction is made to unmerged governance PR #920; its earlier exact-head CI no longer applies after these changes. Use gix/Talos-native planning over previously admitted content; keep file-path discovery separate from exact Read authorization and bind current evidence to final system Git execution. gix itself may spawn Git for installation path discovery: audit and exclude such APIs, rather than silently outsourcing the subprocess. If system Git compiled defaults cannot be proven from allowed sources, fail closed, report an explicit unsupported profile and seek a narrow decision. ADR-089's CLI command wording requires acceptance of the [proposed amendment](../proposals/adr-089-gix-native-preflight-amendment.md) before implementation. No product code or passing native tests are claimed.

- 2026-11-12: claim/activation PR #920 merged to `main` as `067dd3d4f5fd0fac910ac7f52bd23ee7f8f5bb80` after exact-head CI #4123 / run `43248451893`: both governance validators 0 warnings, remote Issue owner reconciliation and Windows installer fixture passed. The earlier planned claim is now effective; the proposed ADR-089 amendment is **not** accepted by this merge.
- 2026-11-12: T0 [gix/CLI preflight source audit](../reference/GIT-COMPAT-001-I324-GIX-PREFLIGHT-AUDIT.md) published on implementation branch. The host-Git compiled installation profile and complete no-CLI surface are unresolved. This is non-executable analysis, not a native Git 2.36 compatibility fix or an approval to widen access.

- 2026-11-17: verified effective claim #920 merge `067dd3d4f5fd0fac910ac7f52bd23ee7f8f5bb80` and retained this existing Work Slice. Native Windows validation of Draft #928 exact head `71c923b95e4aff29ac7a7d71703d26f8d42ff530`: 12 candidate tests passed; original full Git suite 272 passed / 113 failed, controlled removal of only `GIT_INSTALL_ROOT` 305 passed / 80 failed. Controlled 17 MiB mutation rejection passed, actual Checkout/Commit failed before mutation. Unix-only sentinel/gitdir tests are uncovered on Windows. [Report and evidence](../reference/WINDOWS-VALIDATION-2026-11-17-I324.md) record failure classification, serial reproductions and failed format/preflight/governance gates. Production behavior unchanged; no Complete, ADR acceptance or independent review asserted.

## Updated work-slice boundary — 2026-11-19

Authoritative [Issue #919](https://github.com/wjhuang88/talos/issues/919) correction restricts I324 to **unsupported old-Git command forms**. Continue supported approved CLI; do not treat T0 inventory of 14 Git command constructors as a replacement checklist. Source/audit candidates from the previous broad program remain reusable but historical. Revised [ADR #931](https://github.com/wjhuang88/talos/pull/931) is Proposed / NOT ACCEPTED; native Git 2.36.1 large Checkout/Commit and independent security/API review remain open. No production switch or completion claim.


## 2026-11-20 newly confirmed compatibility surface — target attributes

The official [Git 2.40 release notes](https://github.com/git/git/blob/master/Documentation/RelNotes/2.40.0.adoc) introduce `git check-attr --source`; Git 2.36 cannot use this to read target-commit attributes. The current `prepared_add.rs` target-tree filter prediction invokes that option, separately from compatible current-worktree and `--cached` inspections. A new **test-only** native fixture in Draft #928 differentiates committed tree/index/worktree and checks a supplied-byte gix target selection. On older Git, keep the approved existing `check-attr` modes where supported, replacing **only the unsupported target-tree option** after exact tree/object/path Read, precedence/effect and stale-plan validation. Do not treat `--cached` as a target-tree synonym; no temporary index/extra subprocess without separately accepted authorization. This is source-backed scope, not native 2.36 verification or accepted ADR.

## 2026-11-21 Windows machine execution

Executed the repository runbook from `2bbd3c3441ea14e3ac853ced8101de6424463cf8`.
[Results](../reference/WINDOWS-VALIDATION-2026-11-21-I324.md): pinned and installed
Git 2.36.1 matrices match, confirming five unsupported var queries and unsupported
target-tree source option, while normal/cached work. Fixed test-only read-only
object cleanup after initial exit-1 runs; repaired reruns exit 0. Format and 15
candidate tests pass; original-environment 17 MiB preparation fails on the Git
environment guard. No runtime implementation, acceptance or completion asserted;
preserve all review/provenance and original-environment mutation gates.


## 2026-11-24 D1 acceptance and D2 dependency-nomination candidate

D1 design constraints accepted by the maintainer on exact
[#1019](https://github.com/wjhuang88/talos/pull/1019) head
`6fd83f13ba4ada473ced3d96296880f0259eb6ff` and merged as
`262b6ca7fa7ec39b27fbee457f74913fbc8e8cc0` after CI #4627 (8/8) and
independent D1-only approval. See the
[maintainer authorization](https://github.com/wjhuang88/talos/pull/1019#issuecomment-7131458487)
and [merge receipt](https://github.com/wjhuang88/talos/issues/919#issuecomment-7131469051).
The reviewed ADR proposal text remains non-operative for production effects;
the strict design constraint is accepted, no runtime permission is granted.
Previous status references above are historical checkpoints.

D2 first bounded code candidate: pure PE32+ AMD64 import and RVA-based delay-import
name enumeration from caller-supplied bytes, using no dependency/lock changes,
unsafe, filesystem/ambient environment reads, loader calls or child processes.
Test-only registration until approved production admission exists. Bound image,
section, directory, descriptor and name sizes; reject truncated, unmapped,
overlapping, malformed or unsupported forms. Names are not paths or authority.
Synthetic fixtures exercise both import kinds, empty lists, malformed ranges,
unsupported name/delay formats and budget failures.
[PE format](https://learn.microsoft.com/en-us/windows/win32/debug/pe-format)
defines the structures; [Windows DLL search order](https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-search-order)
also includes OS-controlled redirection, API sets, SxS, loaded modules, KnownDLLs
and search paths. Static declared names do not establish their resolution,
transitive/forwarded/dynamic load closure, mapped bytes, or race-resistant
pre-spawn identity. An empty import list is not loader safety. No trusted
attestor is delivered and no root/profile is activated.

Next gates: independent review of the parser, exact-head CI, actual pinned
image differential; separately reviewed binding of complete relevant loader
resolution and exact admitted file/absence witnesses, then source nomination
and the five Checkout/Commit replacements. MinGit missing rebound layout and
Windows known-folder inputs remain unresolved. Do not infer Scoop acceptance
from PortableGit evidence; Push shell remains separate. No production behavior
or permission changes in this candidate, no Complete claim, #919 remains open.


Follow-up on #1027: initial CI #4629 passed all eight jobs; independent
inline review identified missing `SizeOfHeaders` validation and the review
comment identified missing exact descriptor-count boundary coverage. The
candidate now rejects header overlaps in raw and virtual ranges, invalid
header sizes, and verifies 256/257 descriptors (ordinary and delay, duplicate
names included). Eight synthetic tests plus one explicitly ignored Windows
fixture adapter. The new branch-scoped Windows differential reuses pinned
archive checksums and extraction only: compile the standalone test harness
with pinned Rust, compare declared import-name union with MSVC
[DUMPBIN /IMPORTS](https://learn.microsoft.com/en-us/cpp/build/reference/imports-dumpbin)
for MinGit native bin and PortableGit bin, rebound image and five previously
observed package DLLs. No extracted Git execution or repeated config probes.
New-head CI and re-review pending. This compares static declared names only,
not the ordinary/delay split independently or transitive/dynamic loader
resolution; never infer complete pre-spawn attestation from it.


## 2026-11-26 D2 supplied-image graph checkpoint

[#1027](https://github.com/wjhuang88/talos/pull/1027) merged as
`b0b262cd32b89345d8d44fdf1179dd47e5ce8613`: exact-head CI #4647
8/8, 10 synthetic parser tests, 8 pinned-image DUMPBIN comparisons,
Windows talos-tools 1167 passed/1 ignored, both governance validators and
independent candidate-only review. See [merge receipt](https://github.com/wjhuang88/talos/issues/919#issuecomment-7167796280).
No production authority granted.

Next test-only candidate: iteratively traverse declared ordinary/delay import
edges from an explicit root byte slice through a supplied canonical DLL-label
catalog. Reject duplicate labels, unsupported labels, malformed reachable
images, and aggregate image/byte/edge budget overruns. Preserve cycles, shared
dependencies, per-node import kinds, and the unresolved-name set; a catalog
match is not a path or mapped-image identity. Unreachable supplied images are
counted toward the input budget but not parsed. Limits: 32 total image
labels, 128 MiB supplied bytes, 2048 distinct per-node/kind edges, plus
existing per-image bounds. No filesystem/environment/process access by the
graph itself, no new dependency or production call site.

The existing pinned Windows oracle now also supplies the PortableGit actual
rebound git.exe and its five observed sibling package DLLs to the graph.
Expected six reachable images and six unresolved names (advapi32.dll,
kernel32.dll, msvcrt.dll, ntdll.dll, user32.dll, ws2_32.dll) are derived from
the prior exact-image differential; new execution must confirm. Those names
are **unresolved**, not trusted OS images or proof of absence. The fixture
adapter reads only the six fixed extracted paths, no installed Git or ambient
DLL search. No selected package executable is run. The prior MinGit missing
rebound-image observation remains unsupported, not a substitute route.

Remaining D2 blocker: actual trusted pre-spawn resolution (including OS
KnownDLLs/API-set/SxS/redirection/forwarders and dynamic loads, search order,
exact admitted file/absence/ancestor identity and race prevention) is not
demonstrated by this graph. Neither empty unresolved names nor matching
supplied labels may authorize the five compatibility replacements. Keep
existing supported CLI and ADR-089 authority; native original-environment
17 MiB Checkout/Commit, independent security review and maintainer
acceptance remain required. #919 stays Open.


## 2026-11-27 D2.2 accepted evidence and D2.3 decision gate

#1032 merged `ec3504ef4036abf76cb44fa3c781cdb57c98c918` after exact-head
CI #4666 rerun success, 13 standalone tests, 6 reachable images/24 declared
edges/6 unresolved names, 1170 Windows talos-tools passed/2 ignored,
both governance validators and independent candidate-only APPROVE.
Remote #1033 registration remains a separately routed advisory residual;
prior Windows checkpoint failure remains historical evidence.

See [D2.3 feasibility proposal](../proposals/i324-loader-source-equivalence-feasibility.md).
It records why the static graph, file guards and device-wide code integrity
are not a complete pre-spawn attestor, defines the source-equivalence
property and falsifiers, and requests independent review of any concrete
enforced deployment boundary. Recommendation: preserve strict D1 and keep
affected replacements Unsupported until a concrete trusted mechanism is
proven or a separate exact-text decision is accepted. No production
implementation, permission change or issue completion is claimed.


## 2026-11-27 option B redesign (not accepted)

Maintainer chose B for redesign/review only, recorded in
[#919 decision receipt](https://github.com/wjhuang88/talos/issues/919#issuecomment-7213718098).
#1037 merged as `3fa91ea4ba7cefae7cb4a3164b543c0047346d37` and remains
non-operative feasibility evidence under strict D1. See
[option B source-specific contract](../proposals/i324-b-source-specific-trust-contract.md)
for the conditional host-execution premise, explicit differential
counterexample, query-by-query proof obligations and staged source matrix.
Independent security/API disposition and separate exact-text maintainer
acceptance are required before any changed trust contract can operate.
No production change; strict D1 remains effective, #919 stays Open.


## 2026-11-27 B global-source matrix candidate

#1043 merged `088c7f2d59d56133b838e6154dd483bdfef07159` as non-operative
research evidence (CI #4687 overall success, both governance validators,
[independent review](https://github.com/wjhuang88/talos/pull/1043#issuecomment-7213787037)).
The reviewer rejected a currently established trusted-installation premise
for runtime activation; retain strict D1. #1039/#1041 remote intake
reconciliation is an unrelated advisory residual, not owned by I324.

Direct source comparison reveals a version-specific distinction:
[2.36.1 path.c](https://github.com/git-for-windows/git/blob/v2.36.1.windows.1/path.c#L1562-L1580)
uses explicit nonempty XDG or HOME/.config.
[2.47.1 path.c](https://github.com/git-for-windows/git/blob/v2.47.1.windows.1/path.c#L1480-L1516)
also checks APPDATA/Git/<filename> when XDG is not nonempty; an existing
empty file can shadow the HOME fallback and config/attributes can select
different roots. See [newer var implementation](https://github.com/git-for-windows/git/blob/v2.47.1.windows.1/builtin/var.c)
and [config.c](https://github.com/git-for-windows/git/blob/v2.47.1.windows.1/config.c).
Do not generalize newer behavior backward, or assume pure lexical nomination
can decide a file-existence-dependent branch without admission.

New test-only GlobalMatrix mode uses exact MinGit 2.36.1 and reference
2.47.1 archives; the latter SHA-256
`50b04b55425b5c465d076cdb184f63a0cd0f86f6ec8bb4d5860114a713d2c29a`
is from the
[release announcement](https://groups.google.com/g/git-for-windows/c/tGboK4nk2aE)
and [release](https://github.com/git-for-windows/git/releases/tag/v2.47.1.windows.1).
Archive check precedes extraction/execution. Native bin image and archive
hashes logged; explicitly source-only, not the rebound writer or installed
Scoop. Eleven cases per version: explicit XDG populated/empty/missing,
HOME fallback with APPDATA absent/empty/populated/config-only/attr-only,
and absolute/tilde/relative attributesFile override with spaces. Assert
marker consumption and order; newer var output additionally compared
with expected path spellings including absent/empty sources (relative
override consumption only). Expected results based on the pinned sources;
native execution still pending. Fixture uses isolated HOME, XDG, APPDATA,
LOCALAPPDATA, empty template and system-disabled test invocations, bounded
per-process timeout, existing disposal/cleanup. No host configuration
writes, new production commands, or permission change. Disabling system
sources is fixture isolation only, not a proposed production workaround.
This is a partial global matrix: known-folder/ProgramData, absent HOME,
explicit config overrides, include/conditional contexts, full original
Scoop acceptance and adversarial namespace guarantees remain unresolved.
No claim of trusted source completeness from the marker outputs.


## 2026-11-28 B global-source matrix review remediation

Exact #1044 head `37447f470046216c20422f8d9c89ad758c17fa30` passed
[CI #4730](https://github.com/wjhuang88/talos/actions/runs/46120427025):
11/11 jobs, 22/22 original matrix rows, both governance validators
(0 and 2 warnings), remote issue reconciliation passed. The earlier
#4691 E0433 missing ignore failures are preserved as historical evidence;
main includes the git feature dependency repair. Native bin receipts:
2.36.1 SHA-256 `052e6b3832e83435815c9c2aa59f4f22e4dcaeaad3ae3c961d3b597f4319320d`;
2.47.1 `51c6331aab2426ae2df187975590587b5a10042e3423f4bc0fdcb54aeb3efab7`.
The prior override cases used identical markers, so do not claim they
independently distinguished the three override sources.

[Independent REQUEST CHANGES](https://github.com/wjhuang88/talos/pull/1044#issuecomment-7214552836)
requires distinct markers for absolute/tilde/relative override files and
two additional mixed APPDATA cases: empty config with missing attributes,
missing config with empty attributes. Both changes are implemented in this
candidate: all three files coexist with unique values, and consumption must
match the selected form. The old version should retain HOME fallback in
both mixed rows; the reference version should independently shadow only
the file that exists empty. Newer var path checks remain mandatory for all
root rows, absolute and tilde overrides. Relative override remains
consumption-only; do not infer absolute path admission.
Thirteen rows per version (26 total); new native CI and re-review pending.
No changed timeouts, hashes, production permission, source/loader trust
or issue completion. Known-folder, explicit config overrides, absent HOME,
conditional includes and original Scoop acceptance remain unresolved.


## 2026-11-28 B global-source evidence accepted; override/include matrix

#1044 merged `5bec207d3d5774ab44217652f013a137a5c807f6`. Exact-head
`1033f3df5ce159f2506dbac3fea9635a3fe832fc` CI #4742 attempt 2:
11/11 jobs, 26/26 native source rows, both governance validators,
remote reconciliation and independent candidate-only APPROVE
[7238284633](https://github.com/wjhuang88/talos/pull/1044#issuecomment-7238284633).
First-attempt checkpoint fork deadline, extended-path WAL probe and macOS
binding deadline failures retained; routed to #612 and #141. Rerun passed;
no root cause asserted. See [merge receipt](https://github.com/wjhuang88/talos/issues/919#issuecomment-7241361331).
Both mixed empty/missing APPDATA cases and all three distinct override
markers passed. This is source-only native bin evidence, not production
trust or installed Scoop acceptance.

Next bounded candidate extends the same two SHA-256-verified MinGit fixtures,
preserving all 26 earlier checks and the existing timeouts. Eight additional
cases per version: explicit global config override missing, empty, populated;
relative include with both branch/gitdir conditions matching; branch mismatch;
both mismatch; empty and missing unconditional child. HOME and XDG retain
distinct negative markers and local config provides a sentinel, so missing or
empty override cases do not depend on reinterpreting a failed query.
Compare exact NUL-framed ordered (file origin, value) pairs from
`config --show-origin --null --includes --get-all i324.profile`.
Allow only slash/case spelling and explicit local-config alias, not
canonicalization. The reference version also reports the override root only
via `var GIT_CONFIG_GLOBAL`, including missing and empty roots; included
sources must not appear as roots. All writes and symbolic HEAD changes
are within the generated disposable repository and fixture; no commit,
checkout, installed Git, system configuration change or new production
command. The same semantic eight-case fixture was smoke-tested on Linux
Git 2.47.3 (8/8); this is not execution of the PowerShell script or either
pinned Windows binary. Exact-head native CI and independent review pending.

This is not complete include resolution: no recursive/nested depth,
hasconfig, path aliases, linked worktree, explicit empty override variable,
missing HOME or Windows known-folder/ProgramData proof. It does not convert
origin absence into a negative filesystem witness. Preserve strict D1 and
all existing admission/identity/budget requirements; #919 stays Open.


## 2026-11-29 B system-root and historical ProgramData distinction

#1058 merged `f82f81bc8a63bca6e92b5bb40cbab234079cd04d`; exact head
`37795018d45b337748118625c53f3ccffc17634a`, CI #4753 attempt 2 success
11/11, 42/42 source-only rows, both governance validators and remote
reconciliation passed, [independent APPROVE](https://github.com/wjhuang88/talos/pull/1058#issuecomment-7241415915).
First-attempt macOS binding deadline failure remains recorded in
[#612](https://github.com/wjhuang88/talos/issues/612#issuecomment-7241697831).
Rerun success is not a root-cause fix.

**Source correction hypothesis:** The original
[Git for Windows 2.24.0 announcement, 2019-11-04](https://groups.google.com/g/git-for-windows/c/YwRMIxDFihk/m/_8yzNqxGEwAJ)
explicitly records the move from split mingw64/etc and ProgramData system
configuration to installation-root etc/gitconfig and etc/gitattributes.
Direct inspection of pinned
[2.36.1 config.c](https://github.com/git-for-windows/git/blob/v2.36.1.windows.1/config.c#L2041-L2122)
and [2.47.1 config.c](https://github.com/git-for-windows/git/blob/v2.47.1.windows.1/config.c#L2003-L2095)
shows one system config root from GIT_CONFIG_SYSTEM or system_path(ETC_GITCONFIG),
followed by global/local roots; see
[2.36.1 runtime prefix](https://github.com/git-for-windows/git/blob/v2.36.1.windows.1/exec-cmd.c#L40-L60),
[2.47.1 runtime prefix](https://github.com/git-for-windows/git/blob/v2.47.1.windows.1/exec-cmd.c#L46-L66)
and the pinned Makefiles. The native startup environment functions in
compat/mingw.c have HOME fallback logic, not a ProgramData config lookup.
Consequently ProgramData may be an obsolete unconditional-root requirement
for these exact versions, rather than a new Known Folder implementation
requirement. Prior negative env-marker observations alone did not establish
this; do not reinterpret them as proof. Explicitly configured ProgramData
paths/includes still require normal exact admission and source validation.
A revised source contract requires independent review and acceptance.

Candidate adds nine cases per pinned MinGit version (18 new, 60 cumulative):
default root with conflicting legacy-root and synthetic ProgramData
markers, independently disabled system config/attributes, empty/missing
default roots, populated/empty/missing explicit system config override,
and positive explicit include of the synthetic ProgramData file.
Compare exact ordered marker origins and values plus all nonempty config
origins (no values logged), ordinary attribute consumption and newer
enabled var root outputs. The disabled var exit status is not tested.
Use .NET CommonApplicationData folder lookup with DoNotVerify to distinguish
the real OS location from the synthetic PROGRAMDATA/ALLUSERSPROFILE
environment; no harness file read/write targets the actual Known Folder
or installed Git. This is not a direct trace of child filesystem reads
or a proof of negative source absence. Empty/absent extra sources and actual
host Known Folder file consumption remain untested by the oracle; source
review is required to support the correction. All writes stay within the
disposable extracted package/repository. Preserve exact hashes, prior 42
cases, existing process and step timeouts. Native CI and independent review
pending; no local Windows/PowerShell execution claimed.

Strict D1 remains effective. No production authority, generalized Windows
source trust, installed Scoop equivalence, or runtime activation. This
experiment is not proof of complete loader/search closure.


## 2026-12-02 B nested include and conditional URL source matrix

#1062 merged `7ca4328496526f4a23bab14706d53c4ef08a2085` after exact head
`abb183d4e80ee23809cbff04e5e9ac9fb13dfbfc`, [CI #4976](https://github.com/wjhuang88/talos/actions/runs/46817174523)
12/12 success, 60/60 native source-only rows, both governance checks and
[independent APPROVE](https://github.com/wjhuang88/talos/pull/1062#issuecomment-7335973382).
Prior Windows workspace and macOS plugin timeout receipts remain historical,
not root-cause fixes. The ProgramData source hypothesis remains bounded to the
pinned native binary and fixture; no Scoop or loader equivalence follows.

This test-only candidate extends the same checksum-pinned MinGit oracle by
eight rows per version (16 new, 76 cumulative). Relative nested includes
resolve against the including config; test populated, empty and missing
grandchild files. `hasconfig:remote.*.url` matches a later local URL, does
not match a different URL, and does not match an absent URL. Direct and
nested URL declarations in conditionally included files must fail with
exit 128 and the exact diagnostic fragment. The ordinary oracle still
requires exit zero; negative cases specify both exit and diagnostic, never
reinterpret arbitrary failures. Successful rows retain ordered NUL-framed
marker origin/value assertions and reference-version root-only checks.
Restore the local sentinel-only config before the unchanged system rows.
All URLs use example.invalid; no remote action or network query added.
All writes stay in the disposable fixture; pinned versions and existing
process/step timeouts are unchanged.

Exact-tag source: [2.36.1 config.c](https://github.com/git-for-windows/git/blob/v2.36.1.windows.1/config.c#L141-L443)
and [2.47.1 config.c](https://github.com/git-for-windows/git/blob/v2.47.1.windows.1/config.c#L144-L451).
Local Git 2.47.3 Linux semantic smoke on disposable fixtures: 8/8 and
cleanup sentinel passed, ordered origin/value pairs and two refusal diagnostics
checked. This is not execution of the PowerShell script or pinned Windows
binaries. Native exact-head CI and independent review are pending. The
10-level upstream include bound is source evidence only, not a tested
boundary here; aliases, linked worktree, absent HOME, direct child-read
and negative-absence proof, and original Scoop acceptance remain unresolved.
Strict D1 remains operative. No production activation, permission change,
new dependency, user-facing behavior change or #919 closure.


## 2026-12-02 B decision checkpoint after native matrix

#1133 merged `f669daa2fdf477bf030b27bb03886da5e044f4d2`; exact head
`ece8f4390a61fc2c0bfb8c82a9132ae7be560a6b`, CI #4989 12/12 success,
76/76 native source-only rows, both governance checks and independent
APPROVE [7339529032](https://github.com/wjhuang88/talos/pull/1133#issuecomment-7339529032).
All four expected refusal receipts passed; no rebound/Scoop equivalence,
child I/O or absence proof. Prior published plan and scope unchanged.

The [option B decision checkpoint](../proposals/i324-b-source-specific-trust-contract.md#2026-12-02--bounded-decision-after-76-native-source-rows)
now maps the actual Accepted ADR-089 and source code to A (strict D1) and
B1 (conditional trusted installation with an independently established
enforcing boundary). B1 is proposed exact policy text, not accepted;
ordinary Scoop enforcement remains unidentified. Require independent
security/API disposition of concrete alternatives and any resolver-source
extension before a binding decision. Do not expand the matrix by default.
No runtime code or permission changes. D1 remains the conservative gate,
existing accepted missing-query refusal remains operative, #919 stays Open.

Independent review [7341676628](https://github.com/wjhuang88/talos/pull/1135#issuecomment-7341676628)
selected A, rejected B1 runtime activation, and requested documentation
changes for overlapping repository/loader namespace control (worktree cwd).
Revised B1 text retains repository/config/input attackers in scope and
requires independent enforcement of separation; no such mechanism is
identified. CI #5005 passed all six applicable jobs, six scope-skipped;
review remains a separate gate. Bounded pure supplied-input lexical
nomination may be developed as non-activating evidence, not production
permission. No Accepted ADR or product change. Re-review and fresh CI
required on the revised head.


## 2026-12-02 bounded supplied-input lexical root candidate

#1135 merged `519f756d6f0f62b1b650beedbd269936dff54fe7`; exact head
`6f6653af37b62bfe083f4e2553896639bc202b0a`, CI #5013 SUCCESS (six
applicable jobs, six scope-skipped), independent
[publication APPROVE](https://github.com/wjhuang88/talos/pull/1135#issuecomment-7347480940).
A retained; B1 and runtime activation NOT APPROVED. Accepted ADR unchanged.

The next candidate is one isolated Rust integration-test target
`crates/talos-tools/tests/i324_lexical_roots.rs`, with no production module,
call site, dependency or permission change. Its supplied synthetic legacy
source model and prefix do not identify or authenticate any actual writer.
Source basis: exact Git for Windows 2.36.1
[path.c](https://github.com/git-for-windows/git/blob/v2.36.1.windows.1/path.c#L1562-L1583),
[config.c](https://github.com/git-for-windows/git/blob/v2.36.1.windows.1/config.c#L2041-L2064)
and [attr.c](https://github.com/git-for-windows/git/blob/v2.36.1.windows.1/attr.c#L841-L856).
It derives four root-query candidates (two ordered global config roots) from
explicit prefix, HOME/XDG and caller-supplied effective attribute value,
without observing filesystem existence. Missing/empty files are not omitted.
For the old model only, APPDATA does not select XDG roots. The model does not
parse or attest the effective configuration/include chain, apply modern
APPDATA selection, select a writer or infer trusted prefix. Deliberately
restrict input to unambiguous slash-spelled drive-absolute lexical forms
and simple HOME expansion; reject relative/unsupported forms, ambiguous
environment, Git override variables, unknown model, unresolved config and
child/target contexts. Do not interpret refusal as an upstream Git limitation.
Nine named test groups exercise success/order and rejection; no host access,
ambient environment, child process, gix repository open, permission token or
runtime invocation. No local Rust toolchain available; exact-head CI must
compile and execute the tests, and independent technical/security review is
required. CI must not be treated as native writer or 17 MiB product acceptance.
The separate #4657 current-Git residual is deferred from this slice, not
formally transferred or resolved. #919 stays Open.


## 2026-12-02 supplied attribute layer composition

#1138 merged `c6ad5b4e55d7922fd64b0db87876dddf6603bac0`; final head
`a4f181720db6ae4860a8bef17fb330fc66e3f730`, [CI #5016](https://github.com/wjhuang88/talos/actions/runs/46899536959)
12/12, nine named Windows lexical-root tests passed. #5015 was cancelled
after format failures; final commit changed formatting only, verified
against the prior [independent REQUEST CHANGES](https://github.com/wjhuang88/talos/pull/1138#issuecomment-7347913589).
A separate final-head independent approval was not found in the retrieved
review/comments; do not invent one. The observed merge is not production
acceptance. A retained, B1/runtime NOT APPROVED.

This candidate reuses #928's existing test-only
`checkout_state::select_captured_target_filter` validation and matcher.
The new test-only layered entry point requires explicit supplied state for
each system/global/info source (Missing, Present, Unresolved); unresolved
refuses even when a higher source would override the result. Missing and
empty are supplied synthetic inputs, not filesystem evidence. Load system,
global, target ancestors from the committed supplied tree, then info, into
one gix Search; preserve the original tree-only entry point and its macro
behavior. Combined mode conservatively refuses all explicit macro
definitions until cross-layer parity is proved; malformed assignments,
forged target OIDs and cumulative byte/entry limits refuse. Distinguish
no matching filter from explicit !filter reset and -filter unset. This
does not resolve configured driver effects, actual source paths, object
admission, absence, case/alias or stale evidence. No filesystem access,
ambient environment, subprocess, new dependency, runtime call site or
permission change in the new evaluator.

Four new named Rust tests cover seven precedence/reset lookups, every
unresolved external state, empty/missing supplied state, malformed/macros,
non-UTF-8 selected values, forged OID and cumulative byte budget. Local
Linux Git 2.47.3 isolated fixture oracle passed 7/7 for global/frozen-index/info
with system attributes disabled (system-only path unspecified). This is
not Rust execution, system-source differential or native target-source
product acceptance; the test-only frozen index is deliberately populated
with the target bytes, not a production substitute for --source.
Rust compiler/rustfmt unavailable locally; exact-head CI compilation,
format and named-test receipts pending, independent review required.
#4657 deferred; #919 stays Open. No Accepted ADR amendment or activation.


## 2026-12-03 cross-layer macro parity probe

#1140 merged `e11dd01092ae027f00594f7e57f362588c8ec980`, exact head
`5a2d5f41192439ea1e3e04213d27fa60df054d47`,
[CI #5027](https://github.com/wjhuang88/talos/actions/runs/46916889412)
12/12 success and four named layered tests in Windows job 143589442469.
Independent [re-review](https://github.com/wjhuang88/talos/pull/1140#issuecomment-7350808454)
confirmed formatting and four focused tests, no new findings. The six intervening
main commits did not change candidate paths or the Accepted ADR.

This bounded follow-up adds a separate integration-test target
`crates/talos-tools/tests/i324_macro_parity.rs`. It uses the existing exact
gix-attributes 0.37.1 dev dependency, supplied byte buffers and fresh search
metadata only. Eleven fixed lookups in five named tests cover cross-layer
definition/use, later definitions, direct overrides, unset vs explicit reset,
ignored nested macro definitions, a finite macro chain and a small cycle.
The synthetic system-layer case is separate from the ten other lookups.
Exact-tag Git source:
[2.36.1](https://github.com/git-for-windows/git/blob/v2.36.1.windows.1/attr.c#L1029-L1137)
and [2.47.1](https://github.com/git-for-windows/git/blob/v2.47.1.windows.1/attr.c#L1102-L1208).
A higher-layer macro definition can change a lower-layer rule, so separate
per-layer filter results cannot simply be merged.

Re-ran a disposable Linux Git 2.47.3 worktree oracle for ten of the eleven
lookups: 10/10 exact NUL path/attribute/value triples, with system attrs
disabled, isolated HOME/XDG, explicit global config/attribute paths and empty
template. The initial fixture setup omitted the empty .git/info directory;
corrected setup and reran all ten. Nested macro definition emitted a warning.
Native unspecified alone cannot distinguish no assignment from explicit reset;
the gix probes assert selected source presence separately. The synthetic
system-layer case, general macro resource bounds, target --source parity,
native pinned Windows differential and actual writer trust remain unproved.
Upstream gitoxide main currently advertises 0.38.0, so its macro metadata
implementation is a lead, not exact locked 0.37.1 source evidence; tests are
required on the locked dependency. Local Rust/rustfmt absent, network
installation unavailable; no Rust compile/fmt/test success claimed yet.

Do not change the existing combined selector's macro refusal in this slice;
the new independent test target is a parity gate, not a new production
selector. No new dependency, runtime call site, file discovery, permission,
or Accepted ADR changes. Obtain exact-head CI and independent review before
merging. A retained, B1/runtime NOT APPROVED; no claim of general macro
equivalence from fixed cases. #4657 deferred, #919 remains Open.


Independent [REQUEST CHANGES](https://github.com/wjhuang88/talos/pull/1148#issuecomment-7364085443)
reported 5/5 focused tests and fmt passing, but questioned the nested source
root argument. CI #5051 macOS preflight and remaining completed non-Windows
jobs passed; Windows workspace was cancelled and its aggregate failed.
No completed native Windows acceptance is claimed.

The review suggests passing `nested` as root to the gix buffer API.
Current upstream gix-glob `List::from_bytes` documents that a relative
source path uses an empty root and derives the base by stripping that
root from the source parent. Passing `nested` for
`nested/.gitattributes` would instead remove that directory base.
This upstream main source is not the locked 0.29.1 release; exact-version
source could not be retrieved here. Resolve the disagreement empirically
on the locked dependency rather than treating either interpretation as
proved. Preserve the repository-relative root argument, replace the
nested fixture's pattern with anchored `/file.txt`, and require four
lookups: nested/file.txt gets the root macro; file.txt, sibling/file.txt,
and nested/deep/file.txt must have no assignment. Local Git 2.47.3 isolated
worktree oracle actually executed all four exact NUL triples successfully.
The revised test suite has five named tests and fourteen fixed lookups.
The three new controls guard against widening scope; they do not activate
macro support. Require exact-head locked-dependency CI and independent
re-review; no production selector or authority change.

Rebase on `bc3b2b832ac337acb786561fd73e5d7bb7eccc89`: three intervening
main commits have no candidate-path overlap; retain previous evidence
and original claim. #919 stays Open.


## 2026-12-03 bounded macro composition candidate

#1148 merged `aadc1557e467258e0db4c98071a3f4fe8aff505d`, exact head
`a78b6cd6624fc9d29278a9dcb2fb5c4faccb6994`, CI #5065 SUCCESS 12/12,
five named Windows tests in job 143987773584 (14 fixed lookups).
Independent [re-review](https://github.com/wjhuang88/talos/pull/1148#issuecomment-7366799503)
resolved the earlier nested-root objection using locked gix-glob 0.29.1
source and pinned fmt/focused tests. Existing macro refusal was retained
in that evidence slice. Prior #5051 cancellation remains recorded.

This follow-up changes only the existing cfg(test) layered selector:
enable macros in system/global/root/info inputs in one fresh gix
metadata collection and reject macro definitions in nested tree sources.
The existing 4 MiB combined byte and 4096 tree-entry limits remain;
add candidate-specific cumulative limits of 4096 parsed records, 64
macro-definition records and 4096 assignments across all supplied
layers before matching. These are deliberately conservative input limits
chosen for this test-only candidate, not an ADR policy, proof of bounded
wall time/allocations, or exhaustive native macro equivalence. Preserve
strict parsing, missing/unresolved distinction, target OID validation,
nested base, original tree-only entry point and selected non-UTF-8 refusal.

Add two named tests exercising six cross-layer macro selections and
inclusive/exclusive cardinality boundaries; update the prior macro
refusal fixture to a nested definition while retaining malformed and
forged-byte refusals. Existing #1148 tests remain unchanged. No new
dependency, source I/O, ambient environment, runtime call site, permission
or Accepted ADR change. This execution environment has no cargo/rustfmt;
no local compile or test pass claimed for the new candidate. Require
exact-head CI and independent review. Native pinned source equivalence,
actual writer trust and Read admission/absence remain unproved.
A retained, B1/runtime NOT APPROVED. #919 remains Open, #4657 deferred.


## 2026-12-03 supplied effective Windows shell lookup candidate

#1151 merged `fe11127ac4f749641ab59fe88f07bd5471b8e291`, exact head
`98c3da81ac83cd2cd20ab2b6ef6eb222bd2ca831`, CI #5072 SUCCESS 12/12,
six named Windows layered-filter tests in job 144034085056.
Independent [re-review](https://github.com/wjhuang88/talos/pull/1151#issuecomment-7368756470)
confirmed pinned fmt and six focused tests after the whitespace-only fix.
Byte/entry equality and execution resource bounds remain unproved.

Push is a distinct shell-effect obligation. Source review of exact
Git for Windows tags:
[2.36.1 run-command.c](https://github.com/git-for-windows/git/blob/v2.36.1.windows.1/run-command.c#L268-L286),
[2.36.1 compat/mingw.c](https://github.com/git-for-windows/git/blob/v2.36.1.windows.1/compat/mingw.c#L1572-L1680),
[2.36.1 exec-cmd.c](https://github.com/git-for-windows/git/blob/v2.36.1.windows.1/exec-cmd.c#L279-L320),
[2.47.1 run-command.c](https://github.com/git-for-windows/git/blob/v2.47.1.windows.1/run-command.c#L277-L310),
[2.47.1 compat/mingw.c](https://github.com/git-for-windows/git/blob/v2.47.1.windows.1/compat/mingw.c#L1667-L1785)
and [2.47.1 builtin/var.c](https://github.com/git-for-windows/git/blob/v2.47.1.windows.1/builtin/var.c#L55-L58).
The legacy shell command passes sh to mingw_spawnvpe, which uses
path_lookup(cmd, 0); the newer git_shell_path queries the same lookup
family and converts slashes. Per nonempty semicolon-delimited PATH
directory, sh.exe precedes extensionless sh; an extensionless script
may involve another interpreter. No direct match may lead to BusyBox.
Git prepends its effective exec path during setup_path. Raw inherited
PATH or a guessed usr/bin/sh.exe is therefore not sufficient evidence.

Add a test-only shell module to the existing lexical-root integration
target, reusing the conservative Windows path validator. A synthetic
legacy profile and explicitly supplied effective PATH nominate ordered
sh.exe/sh candidate pairs. Require supplied exact-path observations of
all preceding candidates before selecting a regular sh.exe spelling.
Unresolved/nonordinary observations, extensionless matches, unknown
profile/effective PATH, unsupported path spellings and fallback refuse.
No direct match is Unsupported, not proof that no native shell exists.
Empty PATH segments are skipped; a conservative slash-spelled local
drive-absolute subset, 64 segments, 16 KiB PATH and 252-byte directory
limit avoid silently reproducing MAX_PATH truncation. Six named tests
cover order, negative prefix completeness, unresolved/script refusal,
fallback, lexical restrictions and budgets.

These are synthetic inputs and pure selection only: no actual startup
PATH proof, filesystem probes, negative witnesses, PE identity, shell
dependency/startup-effect proof, new command, Read/Execute permission,
receiver effect or runtime call site. A selected regular-file spelling
is not proof that the file is a supported shell. Existing
inspect_git_shell_path, receiver shell identity and final rediscovery
remain unchanged. The profile/source equivalence, exact native Windows
differential, evidence acquisition/revalidation and separate Push security
review are still prerequisites. A retained, B1/runtime NOT APPROVED.
This execution environment has no cargo/rustfmt; exact-head CI and
independent technical/security review required. No local Rust/native
Windows execution claimed. #919 remains Open; #4657 remains deferred.


## 2026-12-04 — I350 handoff and I324 decision gate (non-operative)

I324 remains actively claimed by @wjhuang88 under #920; the production path is decision-blocked, not delivered. [#928](https://github.com/wjhuang88/talos/pull/928) merged as `bcd63400d9556669f75478d3b77e404446d7390a` (test evidence only); [#931](https://github.com/wjhuang88/talos/pull/931) merged as `c13df1bc72bd51f665a79d1f4b47fec698f1e373` (non-binding proposal, not accepted ADR). The six unsupported query forms have merged test-only candidates #928/#1138/#1140/#1148/#1151/#1152; last test evidence `1a4da2d9017af85e6d15c326f16f247d98baea0f`, [CI #5084](https://github.com/wjhuang88/talos/actions/runs/47055155794) 12/12. The [source-set and stage decision #1153](https://github.com/wjhuang88/talos/pull/1153) merged `bfc0c317850b2a1851ab14684bc7580eedb50a4f`; its independent review retains A and rejects B1/runtime enablement. These are not product acceptance. The 76 native source-only rows use bin/git.exe, not production rebound writer; no original-environment 17 MiB Checkout/Commit success established. GIT-ENV-001/#1007 is already complete and must not be reopened or broadened.

I350 / #1154 is Complete / Closed via [#1162](https://github.com/wjhuang88/talos/pull/1162) and [#1180](https://github.com/wjhuang88/talos/pull/1180), research publication `aeb65a55d338649edb2e851e61c55ea94a03ffba`, closure `483bf7f20af915bb03450e4877308af76ea17921`. [Reviewed handoff](https://github.com/wjhuang88/talos/issues/919#issuecomment-7414801054) and [proposal](../proposals/i350-external-native-program-trust-boundary.md) establish no independently enforced trust closure for ordinary Scoop; the candidate mechanisms are conditional, not deployed guarantees. I324 retains its original compatibility requirement, same claimant, accepted fixed native inspections, selected final writer and current unavailable-query refusal. No new claim or security authorization inferred from the handoff.

### Maintainer decision alternatives — none newly accepted

| Route | What it can deliver | Gate / limitation |
| --- | --- | --- |
| Retain A and original ordinary Scoop acceptance (current default) | Preserve security constraints and original #919 objective | Requires concrete independently enforced code/namespace evidence for the actual rebound writer throughout discovery/mutation, plus exact source/effect semantics. No viable ordinary Scoop mechanism established; remain decision-blocked. |
| C: separately provisioned controlled native Git | Candidate for a narrower managed-deployment compatibility claim | Requires independently protected tool/namespace, actual enforcement on target OS, explicit new scope/claim and accepted contract. Does not satisfy ordinary Scoop acceptance by itself; no transparent writer substitution. |
| B: explicit revised operator-trust threat model | Potentially changes which mutable installation actors are trusted | Requires an explicit security decision identifying excluded actors and demonstrably retaining the repository/cwd adversary boundary. Excluding installation/same-user attackers alone does not solve repository-controlled code selection. B1 remains NOT APPROVED; no implementation by default. |
| D plus explicit product support-scope revision | Retain existing supported-query-only behavior and document unsupported older contexts / user-selected compatible Git | Requires separate maintainer product decision and evidence of working supported versions; no guessed minimum version, automatic upgrade/fallback or declaration that the original Git 2.36.1 acceptance passed. Cannot silently close #919 as delivered. |

Current recommendation is to retain A and not fabricate a route. If ordinary Scoop 2.36.1 remains mandatory, demand concrete new enforcement evidence before drafting a binding ADR amendment. If product priorities permit changed deployment/support scope, record that explicit decision and review the new acceptance before work starts. Do not resume speculative pure primitives: all six query candidates exist; no independently approved source-set/lifetime authority or complete native evidence. The structural plain Checkout/Commit schedule is three existing identities plus at least one proposed private source-set frontier; full new-child eight-stage path has no spare identity. No cap increase or dropped reads. Push shell remains separately gated.

### Resume gates (not satisfied)

1. Record maintainer route decision or concrete new independently enforced boundary evidence for the actual selected writer. Do not accept a new threat model by editing this status note.
2. If viable, prepare exact ADR-089 additive text, independent security/API review, explicit maintainer acceptance and appropriate effective claim before production authority changes.
3. Only then integrate bounded replacements with immutable private context-specific source set, exact metadata/Read frontier, one-use proofs, stale/absence and effect revalidation, no unapproved child, no hidden gix I/O or generic fallback; keep unchanged native queries and selected final writer. Refuse exhaustion and unknown contexts.
4. Run original Scoop and newer pinned Git native >16 MiB Checkout/Commit and negative/stale/denial/replay/no-extra-child acceptance, locked CI/governance and independent protected review. Product scope revision, if explicitly approved, must define separate truthful acceptance rather than report original acceptance passed.

No operative ADR, product code, runtime test, policy, permission or new trust grant in this reconciliation. #919 remains Open / decision-blocked with effective claim; #4657 deferred. Do not record Completion Commit for #919.

## 2026-12-12 change-control handoff

#1268 proposes separately governed I363 command-level human approval when an evidenced query is unsupported. I324 retains its published precise-effect acceptance and failed Windows result. #919 remains open pending disposition. Production authority requires separate ADR acceptance and review.
