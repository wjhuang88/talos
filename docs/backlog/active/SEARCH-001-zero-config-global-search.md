# SEARCH-001: Zero-Config Global Search Architecture & Provider Internalization

**Status**: Intake / Unclaimed
**Type**: Architecture / Domain Epic
**Parent Epic**: None

| Field | Value |
|---|---|
| Story ID | SEARCH-001 |
| Priority | Proposed P2; not selected into the active Desktop cycle |
| Source Issue | [#624](https://github.com/wjhuang88/talos/issues/624) |
| First child | [SEARCH-001-A / #625](SEARCH-001-A-architecture-migration-contract.md) |
| Selected Iteration | None — Epic parents are not executable iterations |
| Related | TOOL-009; CAP-001 / #466; ADR-072; NET-001 / #199; WEBFETCH-001; TOOL-012/013/014 |

[SEARCH-001-M](SEARCH-001-M-provider-plugins.md) / [#1392](https://github.com/wjhuang88/talos/issues/1392) tracks the proposed provider migration using the shared #1189 delivery path. [M1](SEARCH-001-M1-search-plugin-design.md) covers offline design only upon merge of #1446. Existing admission decisions remain in force.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | None — the Epic is a coordination owner; children require separate claims |
| Claimed At | Not applicable |
| Source Issue | #624 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | None — Epic parents are not implementation units |
| Last Updated | 2026-11-01 |
| Handoff / Release Condition | Keep parent open until the terminal-state acceptance below is met and residuals are owned. |

## Identity / Goal / Value

A user should be able to issue a web search from a fresh Talos installation in a wide variety of networks, including real mainland-China network environments, without choosing a provider or obtaining keys. Network reachability should guide routing; explicit premium or self-hosted configuration should remain optional. This is a **best-effort** product objective; an offline machine, upstream access controls, regional/legal restrictions, or widespread upstream failure cannot be solved or guaranteed by a zero-configuration local-only client.

Talos must own the domain contract, routing decisions, safety boundaries and compatibility tests. No single external scraper crate should remain a critical dependency of the default search capability.

## Current Code Truth — Intake Snapshot (A must verify)

- `crates/talos-tools/src/web_search.rs` currently implements `WebSearchTool` plus DuckDuckGo via `rust-websearch`, optional direct Tavily/SearXNG requests and Wikipedia OpenSearch fallback.
- `crates/talos-tools/Cargo.toml` includes optional `rust-websearch = "0.1"` under the `network` feature; inspected lockfile contains `rust-websearch 0.1.2`.
- Existing `tokio::select!` picks a first-completed branch. Confirm and test whether a fast failure causes fallback while other providers remain in flight, contrary to intended first-valid-success behavior.
- ADR-072 already governs Capability/Provider vocabulary and lifecycle. NET-001/#199 already owns generic retry/circuit-breaker semantics; reuse rather than duplicate.

This snapshot is not a proof of supported regional endpoints, provider terms, or shipped auto-selection behavior.

## Scope

- Accept an architecture through separately governed child A before new runtime work.
- Preserve the externally visible `web_search` capability, Network permission and progressive Tool disclosure during migration.
- Make default routing no-config, runtime-owned and recoverable across network/proxy changes; never hardcode a country→provider rule or make a startup network probe mandatory.
- Establish security, privacy, provider terms/maintainability and evidence requirements before native zero-key provider admission.
- Incrementally introduce at least two meaningfully independent native zero-key routes into the default distribution, without a forced user setup step.
- Normalize opt-in premium/keyed/self-hosted override without automatically spending paid quotas simply because a key exists.
- Set a measured `rust-websearch` de-risk/retirement gate rather than promising an untested removal.

## Exclusions

- No production provider code, new crate, dependency, public API, persistence/config migration or behavior change is authorized by this parent.
- No guaranteed universal availability, default proprietary Talos relay, automatic VPN/proxy, CAPTCHA bypass, upstream access-control circumvention or unsolicited startup network traffic.
- No competing global lifecycle, retry system or circuit breaker independent of ADR-072 and #199.
- Do not pre-open all proposed future child Issues or select the Epic itself as an iteration.

## SEARCH-001-H Completion Checkpoint — 2026-11-04

I314 / SEARCH-001-H / #832 is **Complete / Closed** after implementation #842 merged as
Completion Commit `9ba327728bfc87775ed31740d58636ba73a5c68e`. CI3800 passed 8/8, independent security/API
review reported no blockers, and merge CAS passed. Tavily and SearXNG are
explicit opt-in only; Auto remains zero-key and `rust-websearch` is retained.
The wider parent #624 remains open, SEARCH-001-E/F/G remain blocked after the
D ZERO-ADMISSION outcome, and SEARCH-001-I remains separately gated.

## SEARCH-001-K Completion Checkpoint — 2026-11-07

[I317 / SEARCH-001-K](SEARCH-001-K-compat-fallback-ownership.md) / #850 delivered
private Talos-owned compatibility helpers in #860, existing Completion Commit
`e32ea0a6220889e8346676d368110310171e2cce`. [CI3862](https://github.com/wjhuang88/talos/actions/runs/42340480867) passed 8/8; [independent API/network/security review](https://github.com/wjhuang88/talos/pull/860#issuecomment-6702564750) found no blockers.
The protected zero-key compatibility fallback is still **one existing provider family**,
not two independently admitted native providers. The dormant `rust-websearch` package,
legacy tool and test oracle remain; D/#644 is still ZERO-ADMISSION, E/F/G blocked,
I unactivated. Parent #624 remains Open and all other parent completion gates unchanged.

## SEARCH-001-D3 research checkpoint — 2026-11-13

[SEARCH-001-D3 / #937](SEARCH-001-D3-bing-direct-html-feasibility.md) is a separately documented **Intake / Proposed / Unclaimed** feasibility Spike, not a new search-provider implementation. Existing `cn.bing.com/search` and `bing_parser.rs` are Talos-owned compatibility; `www.bing.com/search` and `bing.cn` alias/redirect behavior are unverified candidates in **one Bing family**. The [dated source/fixture packet](../../reference/SEARCH-001-D3-BING-DIRECT-HTML-2026-11-13.md) records Microsoft terms effective 2026-09-30 and BLOCKED new distributed-default usage/result-rights, UNKNOWN live and mainland-China observations, and offline-only tests for any separately claimed future scope. It does not reopen completed #901, replace D/#644 ZERO-ADMISSION, admit a provider, activate E/F/G/I or close this Epic.

## SEARCH-001-D3 T2 closure and rights checkpoint — 2026-11-15

[SEARCH-001-D3-T2 / #947](SEARCH-001-D3-T2-bing-sponsored-ancestor-rejection.md)
has completed its independently governed narrow parser fix: source #949
Completion Commit `5b2fa4358b83698ca4c0e517ce24a6dbba021d99`,
owner-first #950 closeout `6c5505abdc8d964ec39c01d221e9e3297a3458cf`,
and #947 Closed. The accepted synthetic-only exclusion applies solely to
`li.b_algo` with exact `b_ad` ancestor class; it does not demonstrate
real Bing sponsored quality, region availability, or source independence.

[Parent D3/#937](SEARCH-001-D3-bing-direct-html-feasibility.md)
remains **OPEN / Intake / Unclaimed**. Current Microsoft service terms,
retired Bing Search APIs, distinct commercial Foundry Grounding/Web Search
and Web IQ products [rechecked 2026-11-15](../../reference/SEARCH-001-D3-BING-DIRECT-HTML-2026-11-13.md#7-rights-and-next-action-recheck--2026-11-15)
do not establish permission for an uncredentialed Talos-distributed
automated Bing HTML route or its title/snippet/LLM-context rights.
Written scoped access/output authorization plus separately claimed
live mainland-China/comparator evidence remain prerequisite; no additional
`www.bing.com`/`bing.cn` endpoint or independent provider is admitted.
D/#644 ZERO-ADMISSION, E/F/G/I blocking and all parent completion
requirements remain unchanged.

## Child Dependency Map

The table is a proposal for child **outcomes**, not blanket implementation authorization. Completed
children retain their own authoritative owners; blocked/proposed children still require their own
accepted claims before executable work.

| Child | Outcome | Depends on | Issue / State |
|---|---|---|---|
| SEARCH-001-A | Code-truth audit, migration matrix, architecture ADR, provider qualification gates | None | [#625](https://github.com/wjhuang88/talos/issues/625), **Complete / Closed (I288 only)**; accepted ADR-085 and source Completion Commit `4567bf85ef1fb151fbb07a30e1f5f26a81feeed7` (#629), after owner-first governance reconciliation |
| SEARCH-001-B | Domain extraction with current-behavior-compatible adapters | A ADR accepted | [#642](https://github.com/wjhuang88/talos/issues/642), **Complete / Closed (I292 only)**; [canonical owner](SEARCH-001-B-compatible-search-backends.md), private seam #653, compatibility adapters #656, final fixture source Completion Commit `7728f7681df11a9d715a0e479590c1002c53a26f` (#660), prior docs #663, after owner-first reconciliation |
| SEARCH-001-C | Talos-owned auto router, deadlines, error semantics, #199 integration | B / A | [#643](https://github.com/wjhuang88/talos/issues/643), Complete / Closed; I293; Completion Commit `eb870cdf0a63f45f20d89f1a50eba276f9198643` (#808) |
| SEARCH-001-D | Provider feasibility and real multi-region (incl. mainland China) evidence gate | A; research may overlap B | [#644](https://github.com/wjhuang88/talos/issues/644), Complete / Closed with **BLOCKED / ZERO-ADMISSION** outcome; I294; #831 merge `bdb98b2b47dbb76111f5b053a226efbb033c6b34` |
| SEARCH-001-D3-T3 | Preferred non-CN Bing HTML → CN failover *within one family*; separately governed offline decision/tests, **no production admission** | D3/#937 research, existing parser, explicit rights/ADR-090 gate | [#957](https://github.com/wjhuang88/talos/issues/957) / [owner](SEARCH-001-D3-T3-bing-dual-host-zero-key-route.md) / [I329](../../iterations/I329-search-bing-dual-host-offline.md): proposed claim, **ineffective until merge**; live/default activation blocked |
| SEARCH-001-D3 | Direct Bing HTML multi-entry evidence, legal/right-to-use and offline contract plan; **same provider family**, not admission | Existing C/L complete, prior D zero-admission preserved | [#937](https://github.com/wjhuang88/talos/issues/937) / [owner](SEARCH-001-D3-bing-direct-html-feasibility.md) — **Intake / Proposed / Unclaimed**, documentary rights gate BLOCKED; no new endpoint, Auto selection or tests |
| SEARCH-001-E | First Talos-native zero-key provider with fixtures | C + D admission | **Blocked** — D admission did not occur; no implementation authorization |
| SEARCH-001-F | Second meaningfully independent native zero-key provider | C + D admission + E interface | **Blocked** — D admission did not occur; no implementation authorization |
| SEARCH-001-G | Global auto-routing, change recovery, smoke/soak validation | E / F | Blocked on E/F |
| SEARCH-001-H | Opt-in premium and self-hosted overrides, secret and fallback policy | C | [#832](https://github.com/wjhuang88/talos/issues/832) / [owner](SEARCH-001-H-explicit-search-overrides.md), **Complete / Closed** at I314; existing Completion Commit `9ba327728bfc87775ed31740d58636ba73a5c68e` (#842), CI3800 8/8, independent review |
| SEARCH-001-K | Own protected zero-key compatibility helpers; preserve legacy rollback | C / H | [#850](https://github.com/wjhuang88/talos/issues/850) / [owner](SEARCH-001-K-compat-fallback-ownership.md), **Complete / Closed** in I317 on governance publication; existing Completion Commit `e32ea0a6220889e8346676d368110310171e2cce` (#860), CI3862 8/8, independent review |
| SEARCH-001-L | Own legacy `WebSearchTool` and retire crate build dependency with frozen parity; **not** a provider | C/H/K + effective ADR-085 A1; independent of E/F/G global acceptance | [#901](https://github.com/wjhuang88/talos/issues/901) / [owner](SEARCH-001-L-legacy-dependency-retirement.md), [I319](../../iterations/I319-search-legacy-dependency-retirement.md) — **Complete / Closed**. Governance #902 and upstream-oracle #904 merged; actual implementation Completion Commit `3cfe8927ac7c71976e8cb3aa02a44ad21c3ca970` (#907), CI4121 8/8; owner-first closeout #927 merged `f2e30d99421d195704d410b07b2cf1fa98b15e0a`. Parent #624 and G-dependent SEARCH-001-I remain Open/Blocked |
| SEARCH-001-I | Evidence-based `rust-websearch` de-risk/retirement gate | G / H (existing retirement gate; proposed split pending review) | **Blocked / not activated**. [2026-11-10 code-truth preflight](../../reference/SEARCH-001-I-DEPENDENCY-RETIREMENT-PREFLIGHT-2026-11-10.md) proposes considering build-dependency decoupling separately from G's multi-provider acceptance; this is **not** approval to edit the crate, remove the dependency, or weaken G |

Each child needs its own selection, claim, tests, review and rollback. SEARCH-001-K was separately authorized in #851 and implemented in #860; SEARCH-001-H was separately authorized via #841 and merged in #842; this does **not** authorize E/F/G/I, which retain their own unfulfilled gates.

## Historical Coordination Checkpoint — 2026-11-01

SEARCH-001-C is complete at #808. SEARCH-001-D is also complete as a research gate, but its final
#831 disposition admitted **zero** native providers. Therefore E/F remain unauthorized and G cannot
start. H is now the only dependency-ready proposed child because it depends on C rather than D
admission; #832 and its owner record intake only. Parent #624 remains open.

## Decision Links And Constraints

- ADR-072: Capability and Provider boundaries; provider implementation identity is not Plugin installation or permission grant.
- ADR-085 / ADR-090: accepted SearchBackend/SearchRouter and invocation-bound endpoint-authority boundaries established by completed A/C work.
- NET-001 / #199: shared bounded network retry and per-failure-domain circuit breaking; search policy may select providers, not quietly duplicate a global mechanism.
- TOOL-009, TOOL-012/013/014 and WEBFETCH: preserve search tool registration, permission and existing URL-fetch separation.
- Code dependencies and default configuration remain unchanged until a reviewed child explicitly authorizes a migration.

## Uncertainty And Validation Path

D's blocked closeout does not establish regional availability or native-provider admission. Its
accepted evidence provides a reproducible bounded acquisition path and records why Mwmbl/Purili
remain unadmitted. Any future native-provider admission requires new governed evidence including
real target-network observations; CI cannot stand in for missing geographic evidence.

## State / Status Owners

- Epic contract, child map and final closure: this owner document.
- Requirement discussion and external progress: [Issue #624](https://github.com/wjhuang88/talos/issues/624).
- Architecture decision: [SEARCH-001-A](SEARCH-001-A-architecture-migration-contract.md) / #625 and accepted ADR-085.
- Completed router child: [SEARCH-001-C](SEARCH-001-C-search-router.md) / #643.
- Completed blocked provider-evidence child: [SEARCH-001-D](SEARCH-001-D-provider-evidence-gate.md) / #644.
- Completed explicit opt-in child: [SEARCH-001-H](SEARCH-001-H-explicit-search-overrides.md) / #832, Completion Commit `9ba327728bfc87775ed31740d58636ba73a5c68e`.
- Completed protected compatibility-helper child: [SEARCH-001-K](SEARCH-001-K-compat-fallback-ownership.md) / #850, existing Completion Commit `e32ea0a6220889e8346676d368110310171e2cce` (#860); no native provider admission, Cargo removal or parent closure.
- Compact inventory: `docs/backlog/PRODUCT-BACKLOG.md`; selected work only on `docs/BOARD.md`.

## Required Reads

- [Issue #624](https://github.com/wjhuang88/talos/issues/624), completed children #625/#642/#643/#644/#832, network #199 and CAP-001 #466.
- `docs/sop/REQUIREMENT-INTAKE.md`, `docs/sop/AGENT-COLLABORATION.md`, `docs/sop/START-ITERATION.md`, `AGENTS.md`.
- `docs/backlog/active/TOOL-009-internet-search-tool.md`, `docs/decisions/072-capability-provider-bundle-boundary.md`, ADR-085 and ADR-090.
- `crates/talos-tools/src/web_search.rs`, `crates/talos-tools/Cargo.toml`, `Cargo.lock`.

## Acceptance / Completion Definition

- [x] Search domain contract/router and fallback ownership are shipped with compatible tool and permission behavior. SEARCH-001-C completed at #808.
- [ ] At least two independently admitted Talos-native zero-key providers can satisfy a default search without `rust-websearch`. SEARCH-001-D closed blocked with zero admissions.
- [ ] Global default Auto routing across independently admitted Talos-native providers and recovery across network changes remains pending under E/F/G; the separately governed **explicit premium/self-hosted override** is already Complete / Closed in SEARCH-001-H / I314 (Completion Commit `9ba327728bfc87775ed31740d58636ba73a5c68e`, #842). This unfinished parent criterion does not reopen H or admit a native provider.
- [ ] Controlled tests and provenance-backed real-network evidence cover multiple regions including mainland China; limitations are honestly documented.
- [ ] Fixtures, cancellation, error classification, security/privacy gates and real smoke/soak results are recorded for the terminal chain.
- [ ] `rust-websearch` is demonstrably no longer a critical default-search dependency; the disposition (optional adapter or removal) has a reviewed decision and rollback.
- [ ] All child completion evidence, owner/Board/backlog status and remaining residuals are reconciled before Epic closure.

Completing the router or closing D with blocked admission **must not** close this Epic.

## 2026-11-10 SEARCH-001-I dependency-retirement preflight — proposal only

The [current-code inventory and decision packet](../../reference/SEARCH-001-I-DEPENDENCY-RETIREMENT-PREFLIGHT-2026-11-10.md)
examines the remaining `rust-websearch` calls in dormant `WebSearchTool`, test-only
parity oracles, the `talos-tools/network` feature and Cargo/package locks.
It proposes separating **physical dependency/legacy-path decoupling** from the
unrelated E/F/G zero-key provider admission and worldwide availability claims.
**This changes neither the published G/H prerequisite for SEARCH-001-I nor its
unclaimed/blocked status until an explicit reviewed governance decision accepts a
narrow scope amendment and independent atomic claim+iteration.** No code, default
search behavior, API, permission, provider admission or Cargo manifest change is
authorized by this preflight.

## 2026-11-16 maintainer Bing endpoint-priority direction

[SEARCH-001-D3-T3 / #957](SEARCH-001-D3-T3-bing-dual-host-zero-key-route.md)
sets the desired *Bing-family* zero-key HTML variant order: non-CN
`www.bing.com/search` first, then existing CN `cn.bing.com/search` if the
first is unavailable **and** fallback is authorized; `bing.cn` is not admitted.
This does **not** reorder DDG vs Bing, count as a second native provider, enable a
new query recipient, or waive D3/#937's Microsoft access/output-use and region
qualification gates. I329 proposes strictly offline policy tests only; E/F/G/I
remain blocked and this Epic remains Open.

## Bing technical GO handoff — 2026-11-20 (not Epic acceptance)

Maintainer decision: Bing direct HTML is a **technical GO candidate**; existing Talos-owned parser and accepted synthetic T1/T2/T3a policy permit a separately governed engineering integration. [New bounded D3-T4 / #991](SEARCH-001-D3-T4-bing-prepared-dual-host-integration.md) proposes [I333](../../iterations/I333-search-bing-prepared-dual-host-integration.md), governance [PR #992](https://github.com/wjhuang88/talos/pull/992), for offline prepared dual-host request/permission mock integration without changing deployed DDG-first CN-only behavior. Claim not effective until main merge. Do not redo A/B, C, L, or I329.

Technical feasibility does not imply confirmed distributed search/result-use rights, real `www.bing.com` or mainland-China reachability, or **two independent native providers**. #957 real/default activation and external evidence remain unverified; original #644 ZERO-ADMISSION and parent #624 Open remain unchanged. Network permission, redirect/SSRF, proxy, cancellation, deadline and physical send budget cannot be loosened to compensate for missing evidence.

## D3-T4 I333 technical-only acceptance — 2026-11-22

Separately governed [D3-T4/I333](SEARCH-001-D3-T4-bing-prepared-dual-host-integration.md) source [#994](https://github.com/wjhuang88/talos/pull/994) merged **Completion Commit `c3b75e1e118dff37f29d7f028c99ac2336ba7b59`** after [CI #4483](https://github.com/wjhuang88/talos/actions/runs/44868769900) attempt 4 **8/8 SUCCESS**, [independent Agent APPROVE](https://github.com/wjhuang88/talos/pull/994#issuecomment-7075229507) and merge-time CAS. Owner-first closeout records **only** the private, inert WWW-first/CN-fallback prepared-plan integration and nine offline Rust synthetic tests as Complete/Closed. Existing DDG-first → Bing CN default behavior is unchanged. Parent SEARCH-001/#624 and D3/#937 remain Open; #957 T3b live/default rights and real-region evidence remain BLOCKED/Unclaimed; historical #644 ZERO-ADMISSION unchanged, E/F/G/I not admitted.

## Technical handoff after I339 — 2026-12-12

| Track | Delivered scope | Remaining decision |
|---|---|---|
| [Hosted MCP / #848](SEARCH-001-D2-keyless-mcp-admission.md) | I337 synthetic observation, I339 bounded execution, and I364 supplier-specific offline contracts accepted. | NO-GO for Exa and Parallel default admission; #848 closes after owner-first publication. Access/output rights, deployed compatibility, regional reachability and independence remain unverified. #624 stays open; Auto and admission gates are unchanged. |
| [Bing / #937](SEARCH-001-D3-bing-direct-html-feasibility.md) | [I335 / #1001](SEARCH-001-D3-T5-bing-dual-runtime.md) implemented the explicit opt-in transport after I333. | #1000 tracks access and output rights. #957 retains the real-region and default activation gates. The two Bing hosts count as one provider family. |

#624 remains open. These deliveries add zero admitted default providers. The historical #644 decision and E/F/G/I gates remain unchanged.
