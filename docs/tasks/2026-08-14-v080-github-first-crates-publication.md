# v0.8.0 GitHub-First Crates Publication Long Task

Completion Commit: `b0354ae6b7c349ccbc101a046ded1d8aafdda3ff`,
`d8e1aa268d3419ee957b78a46a57c68bad50c3f5`, and
`d5de4a6573e8f3b77fbfc80c5dc1504f078f1ee7` (pre-existing I203 release implementation evidence)

> Status: Complete (2026-08-17)
> Created: 2026-08-14
> Candidate release: v0.8.0
> Planning base: `main@1b129c951df22a7de63e14735e02b1e8a79a9cd7`

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Coordinate the ordered I159-I162 readiness chain and I203 release without inheriting any child implementation authority. |
| Claimed At | Not applicable |
| Source Issue | None |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Maintainer requested this release before I196 implementation, required CLI and runtime Cargo publication, and fixed GitHub-before-Cargo ordering. Each child still needs its own effective claim. |
| Implementation PR | Child delivery through #236, #240, #250, #251, #255, and release PR #264 |
| Last Updated | 2026-08-17 |
| Handoff / Release Condition | Closed after I203/REL-003 completed GitHub-first release, 20-package publication, and external CLI/SDK acceptance. |

## Closure Ledger

Requested outcome: release Talos before I196 implementation, with GitHub Release completed before
Cargo publication, `talos-cli` installable as the `talos` binary, and `talos-runtime` published as
the SDK facade.

Artifacts to create or update: ARCH-031/A-D, I159-I162, REL-003/I203, release surfaces, package
manifests/guards, publication matrix, runtime SDK contract and external fixtures.

Existing assets to preserve: I159-I162 published baselines, I196 effective P0 claim, I188/I189/I195
independent claims, #227 planning, Dashboard/Desktop lane boundaries, `talos-models` quarantine,
stashes, recovery PRs #120/#121 and all user worktrees.

State/status owners to synchronize: child Story then iteration, ARCH-031, this task, Product
Backlog, iteration index, Board, manifest and relevant Issues.

Validation required: each child acceptance matrix; locked workspace/release preflight; governance;
GitHub assets/checksums; crates.io visibility; external Cargo install/runtime fixtures.

Evidence and uncertainty: v0.8.0 is the next minor after v0.7.0 and is selected for the new public
distribution surface. Registry ownership/rate limits and the final metadata graph must be
reconfirmed immediately before irreversible execution.

Residual-work destination: RUNTIME-006/#234 for the stronger single-direct-dependency facade;
REL-002 for stable qualification; a new patch release task for any immutable release failure.

## Outcome

Complete I159-I162 in their published order, then execute I203 so GitHub owns the first public
v0.8.0 release event and crates.io publication follows only after the GitHub Release is complete.
After closure, resume I196 from its effective claim on then-current `main` through a fresh exact-head
inventory.

## In Scope

- I159 feature boundary;
- I160 shared composition;
- I161 sandbox fallback/coding preset with independent security review;
- I162 external fixture, metadata closure, publish guards/package readiness and GO packet;
- I203 release commit/tag/GitHub workflow, then Cargo publication and external verification;
- owner-first status, Issue and derived-view synchronization.

## Out Of Scope

- I196 P0 implementation until this task closes;
- RUNTIME-006/#234 implementation;
- Desktop or Dashboard work;
- `talos-models` publication;
- v1/REL-002 qualification;
- activation of I188, I189, I195 or proposed I197-I201.

## Ordered Task Items

| ID | Task | Expected Output | Depends On | Completion Gate | Fallback | Status |
|---|---|---|---|---|---|---|
| V080-00 | Establish release plan and first claim | Target-branch plan plus effective I159 claim | None | Exact-head governance/CI, independent review and CAS | Keep all implementation blocked | Done — claim merge `fa635b4e` |
| V080-10 | Execute I159 | Lightweight `talos-tools` default with product parity | V080-00 | I159 acceptance and Completion Commit | Record blocker; do not skip to I160 | Done — PR #236 merge `f79c1ead` |
| V080-20 | Execute I160 | One shared internal CLI/runtime composition | V080-10 | I160 acceptance and Completion Commit | Record blocker; do not skip to I161 | Done — Completion Commit `0524e82f`; PR #240 merged as `97556149`, closeout PR #241 as `2d48bd2c` |
| V080-30 | Execute I161 | Fail-closed fallback and explicit coding preset | V080-20 | Security review, runtime matrix and Completion Commit | Record blocker; do not skip to I162 | Done — PR #250 merged `d2b4bdd1`; matrix-closure PR #251 merged `da5a43a2`; Completion Commits `74c5502d`/`3ca2ec62` |
| V080-40 | Execute I162 | External fixtures, 20-package dry-runs and GO/NO-GO packet | V080-30 | I162 Completion Commit and explicit GO | Stop before release on NO-GO | Complete — I162 NO-GO preserved at `077b347d`; I204 supplied reviewed conditional GO through evidence `f46094e3` and closeout `8eaa22a2` |
| V080-50 | GitHub v0.8.0 release | Immutable tag, five assets and checksums | V080-40 | GitHub workflow and Release complete | No Cargo publish; use patch after repair | Done — tag `v0.8.0`, merge `f425e7bc`, workflow `31953951828`, five archives plus checksum |
| V080-60 | Cargo publication | 20 visible crates.io packages in dependency order | V080-50 | Per-package visibility and no omitted closure package | Checkpoint partial state; never overwrite | Done — all 20 packages visible at `0.8.0`; `talos-models` remains excluded |
| V080-70 | External acceptance and closeout | Cargo install, runtime fixture and owner evidence | V080-60 | External tests plus owner-first closeout | Keep Review/Blocked with exact residual | Done — isolated install returned `talos 0.8.0`; registry-only runtime fixture passed default and `coding` modes |

## Publication evidence

Release implementation PR #264 merged as `f425e7bc` after exact head `d5de4a65` passed CI
`31952144946`, independent approval `5307931428`, and merge-time CAS. Post-merge
`./scripts/release_preflight.sh v0.8.0` passed. Annotated tag `v0.8.0` points to the merge commit;
GitHub Release workflow `31953951828` completed successfully at `2026-08-16T15:23:21Z` with five
platform archives and `checksum.sha256` before the first Cargo upload.

The metadata-derived 20-package closure then published in six dependency waves. Crates.io rate
limits rejected only the still-unpublished `talos-runtime` and later `talos-cli`; both retries
waited until the registry-provided timestamps and then succeeded. All 20 packages are visible at
`0.8.0`, while `talos-models` remains `publish = false`. An isolated crates.io install returned
`talos 0.8.0`. A temporary independent Cargo root with only registry versions of the Talos crates
ran the `talos-runtime = "0.8.0"` fixture successfully in default and `coding` modes. The long task
is Complete; RUNTIME-006/#234 and REL-002 remain separate residual work.
