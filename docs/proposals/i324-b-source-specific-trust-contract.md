# I324 option B — source-specific compatibility contract

**Proposed / non-operative; requires independent security/API review and separate
exact-text maintainer acceptance.** Refs #919, effective #920, D1 #1019,
static evidence #1027/#1032 and feasibility #1037. The maintainer selected B
for redesign and review ([decision receipt](https://github.com/wjhuang88/talos/issues/919#issuecomment-7213718098)),
not permission to activate a weaker runtime policy. Strict D1 remains effective.

## Decision candidate

Separate the ordinary host execution trust boundary from the additional proof
of source equivalence required by a missing query. Do not build a general
Windows loader in Talos. Investigate accepting a **narrow, conditional**
equivalence claim under the same explicitly reviewed trusted host execution
premise used for supported fixed Git CLI calls, plus exact source-specific
evidence. A successful proof may replace only the selected unavailable query.
If that premise is not already defensible, or a new trusted deployment fact
cannot be established, refuse. Do not treat this proposed premise as an
existing permission or infer it from Command Execute, a version string, a
pathname, archive provenance or a root EXE hash.

### What changes relative to D1

D1 demands a complete relevant pre-spawn loader/search closure. B would
remove that universal prerequisite **only if** the independent reviewer
accepts an explicit shared host-execution assumption for these substitutions.
Under that assumption, the platform and selected Git installation execute
the reviewed Git semantics, including dependencies and startup path logic.
Talos must still bind the selected native image, frozen invocation, exact
source paths and all admitted effects. This is a conditional security claim,
not proof against arbitrary native code execution or DLL hijacking.

A malicious DLL that changes config source selection after a correct
static profile match is a concrete counterexample outside that premise.
In particular, a DLL could make fixed discovery queries report expected
values but cause the final mutation to use a different source; the same
possibility exists for a malicious host writer under the existing CLI
boundary, but this observation **does not** prove the new static nomination
is equally safe against an installation/namespace attacker. Review must
explicitly establish whether excluding such an attacker is acceptable,
which component enforces the trusted installation premise, and whether
the substitution introduces an additional differential risk for an attacker
that remains in scope. If the existing contract actually protects against
that attacker, B must preserve that protection or remain Unsupported.
No unconditional OS-loader trust, no blanket assumption based on approval.

## Split by query instead of one universal attestor

| Query | Candidate source basis | Independent negative gate |
|---|---|---|
| GIT_ATTR_GLOBAL | Effective admitted configuration, exact core.attributesFile semantics or verified XDG/HOME fallback; same repository context | Unknown expansion, precedence, absent/empty source, ambient/default home uncertainty, conditional include effects or unsupported context refuse. |
| GIT_CONFIG_GLOBAL | Verified Git-version semantics for ordered XDG and HOME entrypoints and frozen environment | Preserve both potential roots, even empty/missing, explicit overrides only where already authorized; no invented HOME. |
| GIT_ATTR_SYSTEM | Selected writer profile with reviewed exact compiled root and runtime-prefix behavior | Unknown installation or spelling, source profile mismatch, unproven prefix or system attribute semantics refuse. |
| GIT_CONFIG_SYSTEM | Selected writer profile plus all actual platform startup/global configuration roots in order | ProgramData/known-folder behavior and startup sources must be proved, not inferred from an environment marker; unknown source refuses. |
| check-attr --source | Existing #928 supplied-byte selector, exact admitted target tree/objects, ordered system/global/tree/info attribute evidence | No --cached substitution, no implicit object store or omitted roots, ambiguous macro/filter semantics refuse. |
| GIT_SHELL_PATH | Separate Push shell effect contract | Out of this candidate; existing refusal remains. |

These are independent proof obligations, **not independent activation
permissions**: Checkout/Commit still refuse when any required source or
effect is unresolved. The global roots are the smallest first research
slice because they may be derived from already admitted configuration and
frozen inputs instead of the compiled system prefix. No claim that this
alone makes a full operation succeed.

Use exact source revision
[Git for Windows v2.36.1.windows.1 attr.c](https://github.com/git-for-windows/git/blob/v2.36.1.windows.1/attr.c),
[config.c](https://github.com/git-for-windows/git/blob/v2.36.1.windows.1/config.c),
[path.c](https://github.com/git-for-windows/git/blob/v2.36.1.windows.1/path.c)
and [Git 2.36 configuration docs](https://git-scm.com/docs/git-config/2.36.3).
The table is a hypothesis to test, not a completed semantic proof.

## Proposed evidence pipeline (no production implementation)

1. Reuse existing selected-writer capture/rebound and frozen environment;
   bind to actual invocation, not outer shim. Retain current guards and
   revalidation. Check already captured admitted bytes against a reviewed,
   exact-image source profile. A match identifies known source semantics
   only under the explicitly accepted host-execution premise; it is not an
   executable trust attestor. Unknown image, missing MinGit rebound, or
   unproven installation premise refuses. No fallback to bin/git.exe.
2. Retain already authorized fixed config --show-origin --null --list
   --includes and supported ordinary/cached attributes and exec-path.
   Reconcile observed ordered records with candidate sources; origin
   records cannot prove absent/empty roots. Never discard an unexpected
   origin, and never introduce a new command, retry on arbitrary exit
   failures, or force environment variables to suppress sources.
3. Nominate finite lexical paths from exact reviewed semantics, without
   stat/open/readlink/process or ambient environment. Existing admission
   mechanisms only for their accepted semantics; any new use needs review.
   Exact Read continuation precedes bytes, metadata, missing-source and
   ancestor evidence, include and target object expansion. Reuse current
   bounds, one-use proof and stale checks; do not silently widen
   git:configuration-chain or grant recursive filesystem access.
4. Reconcile native fixed-query output and byte-derived source/effect
   semantics in the same bound invocation. Verify negative paths and
   identity just as required by the existing prepared plan; distinguish
   prevention from sampling/revalidation and do not claim a stronger
   race guarantee than the actual admitted API supplies. If any source
   requires a guarantee not provided, refuse.
5. Use the unchanged selected system Git final mutation and all current
   effect, Command/Path/Remote, output/stage budget, hooks/filter and stale
   checks. A candidate proof cannot authorize any changed operation.
   Never retry denial, timeout or unrelated failure through the new path.

## Concrete validation and decision gates

First a test-only source-semantics matrix over pinned 2.36.1 and a pinned
newer Git, with synthetic explicit HOME/XDG, core.attributesFile values
(absolute, relative, tilde and unsupported forms), include order,
missing/empty roots, Unicode/spaces, and platform startup source cases.
Use isolated fixtures and independently reviewed oracle invocations, not
new production CLI rights. Compare known newer var queries and actual
old-Git source observations; demonstrate false-negative detection rather
than infer absent roots from show-origin. Treat unobservable negative cases
as unresolved. Record actual archive/image provenance and fixture limits.
Use #1027/#1032 only as diagnostic evidence, not a general runtime prerequisite.

Before production work, independent security/API reviewer must answer:
- Is the shared host-execution premise consistent with the *actual* accepted
  ADR-089 and existing process/security boundary? What attacker is in scope?
- What concrete evidence or enforcing component establishes the premise for
  a real Scoop installation, including relevant namespace changes? If none,
  can any narrower per-query route satisfy the existing attacker model
  without this assumption? Name the counterexample or missing proof.
- Does the proposed nomination add an effect or a read/metadata permission?
  Can existing stages and bounds actually carry the exact evidence?
- Which explicit D1 text would need replacement, and which security
  guarantees are unchanged, conditional, or unsupported?

If the shared premise is rejected, do not implement it. If it is accepted
in principle but no enforceable mechanism exists, restrict work to source
matrix research; no runtime activation. If a concrete candidate is viable,
submit a separate exact-text ADR redline and maintainer decision before
implementation. Afterwards require independent protected-scope review,
locked exact-head CI/governance and real original Scoop/newer Git >16 MiB
Checkout/Commit, denial/stale/negative cases and unapproved-child sentinel.
No production enablement or #919 completion in this proposal.


## 2026-12-02 — bounded decision after 76 native source rows

**Decision review only.** The existing Accepted ADR-089 remains authoritative.
Its I324 D1 section is expressly Proposed, not Accepted; strict D1 is the
current conservative research/implementation gate, not a general accepted
loader prerequisite for existing CLI. No runtime behavior is authorized here.

### Evidence and actual enforcement boundary

#1133 merged `f669daa2fdf477bf030b27bb03886da5e044f4d2`, exact candidate
`ece8f4390a61fc2c0bfb8c82a9132ae7be560a6b`,
[CI #4989](https://github.com/wjhuang88/talos/actions/runs/46841257162)
12/12, 76/76 Windows native source-only rows and
[independent APPROVE](https://github.com/wjhuang88/talos/pull/1133#issuecomment-7339529032).
Both pinned versions passed nested source order and four aggregate expected
exit-128 refusals. This evidence narrows source semantics, not executable
trust. In particular the actual tested image is mingw64/bin/git.exe, not
the rebound writer selected by production. The exact-tag sources and
#1062 evidence support one default installation-root etc/gitconfig for
these versions, not an unconditional ProgramData source; explicitly
configured ProgramData includes remain ordinary sources. Do not generalize
to unreviewed builds or assume empty/missing files were proved absent.

Audit at main `f669daa2fdf477bf030b27bb03886da5e044f4d2`:

- [Accepted ADR-089 API and configuration discovery](../decisions/089-structured-git-effect-authorization.md#accepted-api-amendment-2026-10-11)
  explicitly promises application-level TOCTOU reduction, not OS containment.
  The closed configuration-chain capability is specific to fixed Git
  inspection and its admitted origin sources. It is not a generic file grant.
  The Accepted text explicitly refuses missing path queries.
- [prepared_add.rs, sender migration and discovery](../../crates/talos-tools/src/git_write/prepared_add.rs#L825-L935):
  existing #1007 Scoop mapping and separately admitted rebound executable
  identity precede configuration queries. `ProgramEvidence` (L5171-L5265)
  retains bytes and a non-write/non-delete sharing handle; Windows equality
  compares captured entry bytes, not complete dependency or mapped-image
  identity. `SenderProgramBinding` and `revalidate` separately bind path
  identity and frozen command. Neither proves absence of an alternate DLL.
  GIT-ENV-001 is Complete; reuse it, do not reopen or broaden its exception.
- [config_state.rs](../../crates/talos-tools/src/git_write/config_state.rs#L846-L976):
  `capture_host_mode` preserves ordered native output and captures reported
  origins under the existing admitted discovery. Its supplemental HOME/XDG
  nomination is not a complete replacement for the actual writer's root
  queries (notably reference-version APPDATA existence-dependent selection).
  Do not promote this heuristic into an equivalence proof. Preserve unknown
  origins and include declarations, including absent targets.
- [prepared_add.rs](../../crates/talos-tools/src/git_write/prepared_add.rs#L1126-L1175)
  also inspects child repository configuration/attribute roots; top-level
  replacement alone cannot imply child coverage. Root discovery at
  L1418-L1505 inserts auxiliary/stable paths and transitions to exact reads.
  Query helpers L3530-L3610 currently collapse several command errors into
  generic refusal. Do not use that generic error as an unsupported signal.
- [auxiliary_paths.rs](../../crates/talos-tools/src/git_write/auxiliary_paths.rs)
  already separates component resolution from complete exact Read frontier
  and captures/revalidates leaf evidence. Accepted ADR-089 auxiliary resolver
  binds the source set to admitted configuration/selected operation. New
  compatibility nominations must explicitly be approved as inputs to this
  resolver; if additional stages are required, review them separately.
  No reset of its 64-hop / cumulative 4096-entry / 4 MiB allowance.
  Existing command/effect policy, environment guard, one-use admission,
  time/output/stage limits and cancellation remain unchanged.

### Two concrete alternatives for independent security disposition

**A — preserve strict D1.** Under the current conservative gate no
installation/namespace attacker is excluded merely because the EXE is
admitted. The actual same-user mutable Scoop installation has no verified
complete loader/search closure or enforcing deployment receipt. Keep affected
operations Unsupported. Additional source matrices or static parser features
cannot remove this blocker. A concrete trusted enforcing mechanism, not a
claim of a trusted machine, is required to satisfy A.

**B1 — explicitly conditional host trust (proposed alternative, not a
finding of existing protection).** Review the following exact policy text
as a possible replacement for D1 item 3 only, contingent on separate
maintainer acceptance. It is deliberately a change in the security claim,
not a method for proving A:

> For prepared Checkout/Commit, the compatibility substitution is permitted
> only inside an explicitly established trusted-host-installation boundary.
> The selected Git installation, executable dependencies, OS loader and its
> effective search namespaces are trusted to implement the reviewed Git
> semantics throughout the prepared operation. Repository, configuration
> and input attackers remain in scope, including their attempts to influence
> dependency selection through the worktree, current directory, environment,
> path aliases or other repository-controlled state. The enforcing component
> must independently establish that these inputs cannot redirect the effective
> loader/dependency namespace throughout discovery and mutation. Only an
> attacker who can defeat that independently established trusted host boundary
> itself is outside the conditional claim; repository-controlled influence
> must not be reclassified as such a host attacker. If separation or enforcement
> cannot be established, the operation remains Unsupported.
> Command Execute, successful CLI output, EXE digest, user approval of a
> Git mutation and an installation pathname do not establish this premise.
> A deployment must identify the responsible enforcing component, scope,
> selected installation and lifetime, or the operation remains Unsupported.
> No permission, file-read scope or process authority is granted by the
> premise. The actual rebound writer must match a reviewed image/profile,
> with the existing path/byte/guard binding and stale checks. Only source
> paths independently derived from that profile and frozen inputs may be
> nominated, and then only through separately admitted existing bounded
> resolution/Read stages. All existing source/effect, one-use and stale
> checks remain mandatory. The selected final writer is unchanged.
> Existing supported CLI is not subject to this new compatibility gate.

The independent [security disposition](https://github.com/wjhuang88/talos/pull/1135#issuecomment-7341676628)
selects A; B1 runtime activation is NOT APPROVED. The reviewer requested
clarification because the native Git subprocess uses the worktree as cwd
(e.g. prepared_add.rs L3533). Repository control and loader-namespace
control may overlap; this is a threat-model counterexample, not a
reproduced DLL-loading exploit. The revised candidate retains repository
attackers in scope and requires independent enforcement of separation,
including repository-controlled cwd and search inputs. No such enforcing
component or trustworthy receipt for ordinary Scoop is identified today. A same-user declaration/checkbox, an administrator group
membership test, a signed archive, or checking ACLs once is not enforcement.
B1 therefore cannot be activated on current evidence. An explicit decision
to treat an operator-selected, mutable installation as trusted *without*
enforcement would be a further different threat model, not B1 and not
authorized by the maintainer's earlier B research choice. Do not implement
such a relaxation implicitly. Reviewer must say whether B1 can actually
close the gap and identify a concrete mechanism, or reject it. Do not
approve a hypothetical enforcing component as a delivered solution.

### Smallest implementation slice if and only if the decision permits it

1. Private operation-local compatibility profile, selected from already
   admitted actual rebound EXE bytes and exact invocation layout, never
   version-only, wrapper-only or archive-only. Unknown profile or missing
   rebound remains Unsupported. Do not change sender migration. A profile
   contains only reviewed per-query semantics and capability facts; no
   executable path input from model/repository, no broad environment allowlist.
2. First implement pure lexical root nomination for the pinned old writer
   with explicit unambiguous HOME/XDG and proven system prefix. Preserve
   ordered roots and absent/empty candidates. For explicit core.attributesFile
   use already admitted effective config and the actual repository context;
   ambiguous expansion or startup HOME refuses. Newer supported queries
   continue unchanged. Do not guess APPDATA/default home or ignore overrides.
   If classification requires a probe beyond existing approved commands,
   return to review; never retry arbitrary nonzero/denial/cancellation.
3. Carry nominated roots into a fresh authorized auxiliary frontier; resolve
   metadata then exact Read. Confirm source identity and native ordered output
   at the existing boundaries. No replacement file body read under the
   configuration-chain token; reconcile all observed origins and retained
   declared include destinations. Scope child/target contexts explicitly:
   if any required context cannot be supported, refuse the whole operation.
4. Reuse #928 supplied-byte attribute primitive only after actual target OID,
   object/tree, ancestor and root evidence are admitted. Ordinary/cached
   attribute queries remain native; never substitute cached for target-tree
   semantics. Push and shell query are separate residuals, no partial success
   claimed when Checkout/Commit still need an unresolved source.
5. Red/green tests: exact old writer/profile and supported new writer;
   unknown hash/layout, absence-to-presence, link/ancestor replacement,
   mismatched environment, unexpected origin, stale/replay, denied Read and
   exhausted budget; no unapproved subprocess. Use a controlled differential counterexample to test whether a proposed
   attestor incorrectly accepts changed dependency selection, including
   repository-controlled search inputs. Under A, any unproved dependency
   closure must refuse; under B1, independently enforced separation must
   be established before the conditional claim applies. Native original Scoop/newer 17 MiB
   Checkout/Commit is a subsequent mandatory gate, not satisfied by #1133.

### Required independent decision (not more generic feasibility research)

Return explicit disposition for A/B1 and the following questions:

- Is the difference between accepted native command effects and static
  source substitution defensible under the proposed trust premise? Give
  a concrete differential counterexample if not.
- Identify a real enforcing component/receipt for B1 on the original Scoop
  installation, including scope and lifetime, or explicitly conclude that
  B1 is not currently implementable. Separate approval of conditional text
  from approval of enforcement or production use.
- Does the lexical nomination plus existing resolver/Read continuation
  need an exact ADR extension for source-set derivation? Identify necessary
  new proof or stage and whether it fits current budgets.
- Identify which per-query obligations can safely be developed as pure
  supplied-input primitives without enabling the writer; avoid requiring
  another general loader/parser experiment merely to accumulate evidence.
- If no viable route preserves the current security claim, request a
  concrete maintainer scope/threat-model decision. Do not treat continued
  source-only experiments as progress toward an established trust premise.

A separate exact-text ADR decision and protected review remain mandatory
before any runtime substitution. The next milestone is a disposition
of this trust decision, not another arbitrary expansion of the matrix.
#919 stays Open; no Completion Commit or production activation.

### Review disposition and permitted non-activating work

The reviewer selected A and did not identify a viable B1 enforcement mechanism.
Retain strict D1 and the accepted missing-query refusal. The revised B1 text
is retained only as a rejected-for-current-activation conditional alternative,
not a request to relax the repository attacker model. The next permitted work
is a supplied-input lexical nomination primitive with explicit synthetic profile,
frozen environment/config inputs and operation context. It must produce only
ordered candidate paths or Unsupported, with no filesystem/metadata access,
ambient environment, subprocess, implicit gix open, admission token or runtime
call site. Such a primitive cannot establish profile authenticity, host trust,
source completeness or permission; production activation remains blocked.
Do not implement an enforcement bypass, change cwd, or modify loader policy
as part of the documentation remediation. Obtain independent re-review of
this exact correction and preserve the earlier disposition.


## 2026-12-03 — source-set and stage-budget decision for review

**Proposed / non-operative. A retained; B1/runtime NOT APPROVED.**
Audit baseline `1a4da2d9017af85e6d15c326f16f247d98baea0f`.
All six unsupported query forms now have merged test-only evidence:
#928, #1138, #1140, #1148, #1151 and #1152. The last merge
`1a4da2d9017af85e6d15c326f16f247d98baea0f`, exact PR #1152 head
`2b8c378e59d4650afa835ccbad8a732700b19c20`, has
[CI #5084](https://github.com/wjhuang88/talos/actions/runs/47055155794)
12/12, six named Windows shell tests, and independent
[APPROVE](https://github.com/wjhuang88/talos/pull/1152#issuecomment-7370682750)
for test-only scope. No native writer trust or original Scoop product
acceptance follows. The [conditional text](https://github.com/wjhuang88/talos/issues/919#issuecomment-7370156039)
and [API audit](https://github.com/wjhuang88/talos/issues/919#issuecomment-7371960187)
are consolidated here for exact-head independent review. The issue-level
review request has no recorded response as of this checkpoint.

### Conditional additive ADR text (candidate, not accepted)

For prepared Checkout/Commit only, select replacements of the four
unavailable root queries and target-tree check-attr --source before using
any replacement, from an operation-local exact-image source profile of
the already admitted actual rebound writer, bound to invocation spelling,
layout, frozen environment, repository/target/child context and plan
identity. A profile match alone is insufficient: independently reviewed
D1 dependency/search closure or another separately accepted, actually
enforced host boundary must hold throughout discovery and mutation.
Unknown profile/context, ambiguity, missing trust evidence and unrelated
native failure refuse. Preserve supported fixed queries and final writer.

Derive ordered root semantics and declared include/attribute destinations
for each actual context, including missing and empty entrypoints. Reconcile
all native reported origins; missing origin is not absence. Preserve semantic
order separately from deduplicated physical evidence paths. Never reuse a
top-level effective config or source selection as a child/target result.
Unknown required context/source refuses the entire operation.

Pure nomination grants no metadata or body access. For a replacement source
set, publish a new immutable private prepared plan carrying the exact
nominated spellings, their ordered semantic provenance and context, bound
writer/profile/frozen environment and identity. Admit that continuation
before the closed auxiliary resolver consumes its frozen nominated set.
The existing named token is not itself a source-set attestor; no new
generic caller-controlled path parameter is authorized. The 64-link-hop limit per resolution chain and the invocation-cumulative
4096-entry and 4 MiB evidence allowances remain unchanged.
Publish fresh exact Path Reads for resolved targets and required directory
dependencies; admit the complete frontier before source body capture.
Retain proof consumption, phase and source identities; new sets require
fresh admission and cannot be appended under a consumed proof. Any
necessary change to the capability compiler, carrier, or stage structure
requires separate protected review. Do not extend configuration-chain
authority, grant recursive Read, add subprocesses, or raise budgets.

Retain original ancestor/link/negative evidence and context across capture,
supported probes and final mutation revalidation. Drift, denial,
cancellation, replay and exhaustion refuse, with no fallback retry.
Application-level revalidation is not OS containment. For --source use
only admitted OID-bound target bytes, complete admitted external and
tree/ancestor layers and separately verified filter-driver effects;
ordinary/cached queries remain native. Unsupported behavior refuses.
Push shell is a distinct effect contract excluded from this amendment.

### Exact static stage accounting

At the audit baseline, [prepared.rs](../../crates/talos-core/src/tool/prepared.rs)
42–44, 88–99 permits eight fresh prepared identities, 65,536 cumulative
facets and 16 MiB cumulative profile text. The following are structural
lower bounds assuming successful transitions and no other continuations,
not measured native acceptance or claims that every path is reachable on
the original installation. Count each admitted identity including mutation,
not just calls to a phase name.

| Existing branch (Windows) | Minimum identities | With one added source-set metadata identity |
| --- | ---: | ---: |
| Direct native entry, plain Checkout/Commit | 3 | 4 |
| Scoop mapping then internal rebound, plain Checkout/Commit | 3 | 4 |
| Existing child, additional attribute frontier needed | 4 | 5 |
| Target conditional config, complete on first read, then hook frontier | 5 | 6 |
| Deletion inventory complete in one read, no target/child frontier | 4 | 5 |
| New gitlink with no .git marker, no further frontier | 4 | 5 |
| New child with .git marker and full successful discovery, no extra target/deletion frontier | 8 | 9 (exhaustion) |
| New child full discovery plus target conditional config/hook frontier | 10 | 11 (exhaustion) |

Basis in [prepared_add.rs](../../crates/talos-tools/src/git_write/prepared_add.rs):
825–958 initial sender phase requests separately admitted internal Git;
Scoop mapping bind and internal nomination occur within the same initial
admitted phase, not an additional identity. Second sender identity binds
internal Git and performs discovery; third is ordinary mutation.
1613–1652, 1666–1736, 1791–1965, 1966–2116: new-child path adds five
identities (new gitlinks, marker, metadata, configuration, worktree);
worktree phase co-publishes child attribute frontier before mutation.
2150–2280: target configuration requires at least one source stage and a
distinct hook stage, with further identities when includes, worktree
configuration or hook ancestors expand. 2305–2343: deletion can repeat.
4180–4240 and 5398–5500: existing-child mutation phase can return a fresh
identity for newly selected attribute sources; if none new, no extra
identity is consumed. Combinations and repeated source/deletion expansions
can already exhaust the cap, even without replacement. Do not claim a
new product regression without a native reproducer; the eight-stage path
has no spare identity under these assumptions. The one-added-stage column
is a lower bound for one new source-set frontier only, not a proof that
multiple context-specific sets can fit.

In [authorization.rs](../../crates/talos-core/src/tool/authorization.rs)
149–160, 208–215, the auxiliary named token checks tool/nature/kind/name,
not a source-set digest. [auxiliary_paths.rs](../../crates/talos-tools/src/git_write/auxiliary_paths.rs)
35–125 accepts caller-supplied paths after named capability and anchor Read;
157–173 emits target facets, 206–276 requires target Reads before capture.
The resolver deduplicates/sorts physical paths, so the private evidence
carrier must preserve semantic root order independently. Existing stage
dispatch consumes the proof for request and identity before phase work;
that does not on its own establish the new profile-derived set was frozen
before admission.

### Smallest conditional D2 plan and decision

If and only if host trust and exact amendment are accepted, first support
Windows plain Checkout/Commit with no required child, target conditional
or deletion discovery. One additional explicit source-set metadata stage
after rebound/native configuration evidence and before resolved-target
Read is a plausible four-identity schedule, not yet an implemented or
reviewed path. Actual context classification must refuse before any
unrepresented effect; no supported existing native path is disabled.
Do not claim this restricted slice satisfies original full scope.
A child/target context that can fit the existing stages may be supported
only after a concrete independently reviewed sequence; the eight-stage
new-child branch must refuse additional-stage paths unless a reviewed
alternative preserves all existing frontiers. No raising cap, dropping
reads, resetting budgets, reusing a proof, or silently changing scope.

Required independent disposition:
1. Review the conditional exact text and source-set/private-plan binding.
2. Verify the static stage counts against actual branch transitions and
   identify any additional mandatory frontier.
3. Identify a concrete independently enforced trust mechanism for the
   actual ordinary Scoop rebound writer, or explicitly conclude none
   established. Do not approve hypothetical enforcement.
4. Separate documentation publication approval from security acceptance
   and actual runtime authority. If no concrete route, require explicit
   maintainer scope/threat-model decision instead of further prototypes.

Current gate A remains: refusal for unsupported queries. B1 is not
approved. Operator trust without independent enforcement is a different
threat model, not implicitly authorized by the earlier B choice. No
Accepted ADR modification, runtime code, new permission or claim of
17 MiB original-environment acceptance in this slice. #919 remains Open;
#4657 deferred.
