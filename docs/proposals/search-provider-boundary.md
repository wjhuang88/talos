# Search providers behind a host-controlled request boundary

Proposed · [SEARCH-001-M1](../backlog/active/SEARCH-001-M1-search-plugin-design.md) · [I405](../iterations/I405-search-plugin-design.md) · [#1392](https://github.com/wjhuang88/talos/issues/1392). Offline design only. All examples below are predictions for review. No provider, peer or installer was exercised.

## Problem

Moving parsers into a bundle is useful only if a new guest cannot change who receives the query, spend money, or restart a depleted search. **Proceed to an ADR for isolated, host-driven steps. Keep all live dispatch in the existing implementation.** The current proxy path alone prevents a claim of revocation between every physical send.

### What actually runs

The host baseline is [Talos c6d4d1d3](https://github.com/wjhuang88/talos/tree/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35). The receiving baseline is [talos-plugins 021ba1aa](https://github.com/wjhuang88/talos-plugins/blob/021ba1aa7484e1e8bf8fc57d961826c3e8bde054/docs/migration.md). Recheck both before implementation. The main branch contains [the activation](https://github.com/wjhuang88/talos/pull/1446). The open SDK, Git, signed-store and inference PRs did not own Search at inspection. No receiving Search claim was found.

| Entry | Preparation and execution | Boundary to preserve |
|---|---|---|
| Ordinary `web_search` | [Configuration](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/crates/talos-tools/src/search_backend/production.rs#L35-L175) and [selection](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/crates/talos-tools/src/search_backend/selection.rs#L86-L123) fix candidates. [Prepared invocation](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/crates/talos-tools/src/search_backend/prepared_invocation.rs#L44-L126) exposes the manifest and facets. [search_prepared](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/crates/talos-tools/src/search_backend/router.rs#L210-L232) executes [running candidates](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/crates/talos-tools/src/search_backend/composition.rs#L390-L410) with their authority and shared budget. | Retain ordered routing, final result admission and formatting. Direct uses the [compatibility plan](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/crates/talos-tools/src/search_backend/transport/compatibility/plan.rs#L180-L210). [Tavily](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/crates/talos-tools/src/search_backend/transport/compatibility/tavily.rs) and [SearXNG](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/crates/talos-tools/src/search_backend/transport/compatibility/searxng.rs) have separate plans. |
| Explicit BingDual | Production returns the [guarded tool](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/crates/talos-tools/src/search_backend/transport/compatibility/bing_dual/tool.rs#L108-L151) before constructing the ordinary router. Its [plan](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/crates/talos-tools/src/search_backend/transport/compatibility/bing_dual.rs#L53-L230) prepares the pair and guards a second attempt. | Exercise this path separately. Preserve its own manifest, limits and refusal behavior. |
| Common egress | [Transport](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/crates/talos-tools/src/search_backend/transport.rs#L734-L865) checks the endpoint, reserves units before DNS, applies address and proxy policy, checks before client execution and bounds the response. | Retain authority through the actual send. An approved logical URL alone cannot establish physical send control. |
| Legacy seam | [SearchBackend](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/crates/talos-tools/src/search_backend.rs#L100-L113) is a private Rust abstraction. | A trait implementation alone intercepts neither prepared path. Route any future guest through each applicable prepared plan. Never export Rust object layout. |

[Manifest](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/crates/talos-plugin/src/manifest.rs), [language WASM checks](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/crates/talos-plugin/src/wasm.rs#L309-L340) and the [standalone Test Kit](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/crates/talos-plugin-testkit/src/main.rs) provide precedents for bounded validation. Language execution and static native inspection do not demonstrate Search execution. [Direct delivery](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/docs/decisions/153-direct-releases.md) transfers language production to the [receiving owner](https://github.com/wjhuang88/talos-plugins/blob/021ba1aa7484e1e8bf8fc57d961826c3e8bde054/docs/tasks/language-extraction.md). It supplies neither a Search protocol nor authenticated publisher identity, automatic withdrawal or eligibility to process private queries.

## Proposed approach

Keep the tool name, arguments, result format, configuration, routing order, policy and diagnostics in Talos. The guest is a bounded protocol parser and planner. Start with one response parsed from a synthetic fixture. Add multiple steps only after the host can constrain each transition.

| Owner | Responsibility |
|---|---|
| Talos Search | Prepare an immutable operation set from trusted configuration before consent. Own endpoint bindings, method, allowed parameters, proxy, credentials, user intent, cost, retries, fallback, row validation and the single invocation ledger. Make the approved provider and destination visible. |
| Common delivery under [#1189](https://github.com/wjhuang88/talos/issues/1189) | Extend the existing carrier, bundle validation, version selection, resource controls and Test Kit under separate approval. Do not introduce another installer. |
| talos-plugins | Own provider-specific protocol templates, bounded parsing, normalization, private discovery algorithms, fixtures and independent releases. A proposed operation template requires host policy review. Package metadata cannot grant authority. |

**Confinement.** Evaluate an import-free WASM guest with no WASI, network, filesystem, environment, clock or host callbacks. Use bounded copied values and disposable invocation state. Deny unknown imports before instantiation. Bound memory, instructions, steps, wall time, decompression, strings, rows and aggregate output. A trap, overrun or malformed response ends that candidate and invalidates pending steps. Require a demonstrated interrupt path for non-cooperative guests. No executable native provider. Treat guest output as untrusted data even from an official package.

**Data minimization.** The host inserts the original query and any secret into validated request slots at dispatch. No general URL, header, body, path or query interpolation by the guest. Bind templates to a reviewed operation identifier and digest. Reject arbitrary forwarding, unbounded cursors and cross-origin credentials. For an initial parser trial use only synthetic response bytes. For later use strip headers and secrets, assume bodies may echo sensitive queries and never pass data between providers. If a protocol needs unconstrained output to form a request, keep it built in. Revalidate result URLs, size, provenance and deduplication on the host. Results grant no permission to fetch. Log only bounded error categories, provider and version, stage and counters.

### Minimum exchange in prose

1. Inspect the inert manifest and negotiate from trusted local policy before running code. Match domain, provider identity, artifact digest, carrier ABI, protocol major, minor interval, required features and limit ceilings. Reject identity collisions, unsupported mandatory features and empty intersections. Do not resolve conflicts by installation order.
2. After invocation approval the host starts a fresh instance with an opaque invocation ID, selected version, operation ID, result limit and bounded input. The guest can finish with rows, report a typed failure or ask for a permitted next operation. Each response echoes the invocation and monotonic step. Reject stale, repeated, out-of-order, oversized or post-terminal frames. IDs confer no permission.
3. Only the host consumes a step once, checks the frozen route and live authority, reserves from the shared ledger and executes transport. Return a bounded response classification and permitted bytes. Deny URLs or peers outside scope before DNS. A newly discovered peer requires a separately admitted destination. Discovery itself can expose a query and requires its own authority. Dynamic public peers remain out of scope.
4. A terminal result contains bounded title, URL and snippet candidates. The host maps empty, inadmissible, timeout, transport, incompatible, policy and cancelled outcomes into existing route-specific behavior. Guests cannot classify denial as retryable. On cancellation or revocation invalidate outstanding steps, stop new work, interrupt the guest and discard late output. Already transmitted bytes cannot be recalled.

Illustrative compatibility only. A host offering 1.0–1.2 and a guest offering 1.1–1.3 use 1.2 if required features fit. Reject a 1.3-only guest on the first host. Reject the original 1.x guest on a 2.x-only host. No implicit major downgrade. Keep package version, domain protocol, carrier ABI and Test Kit release independent. Upgrade the host to cover old and new pairs first, stage the new artifact, test a fresh session, then switch atomically. Retain the last authorized compatible pair. Host downgrade requires a matching guest first. Never revive a revoked digest or transfer old approvals. When no safe pair exists, report the incompatibility and stop that route.

## Offline walkthrough

The following small numbers are synthetic. Let R be remaining reservation units, S cumulative physical sends in the example and T the original absolute deadline. Each row starts independently. A direct example counts one application request. A proxied example counts CONNECT and the application request separately. DNS activity is a separate observation. Do not deduce S from R. Preserve byte, result and step ceilings as well. A logical attempt may reserve units without a send. Count physical sends only where independent capture can distinguish them. The proposed ledger must serialize admission, reservation and revocation at the host. A later physical transmission still requires live enforcement.

| Case and check | R before → after | S before → after | Expected decision |
|---|---|---|---|
| No initial Network grant | 4 → 4 | 0 → 0 | Host refuses before guest dispatch, discovery, DNS or fallback. |
| Approved direct operation | 4 → 3 | 0 → 1 | Host validates destination and sends once. |
| DNS fails after direct reservation | 4 → 3 | 0 → 0 | No application request. Retain the debit. |
| Proxied HTTPS succeeds | 4 → 2 | 0 → 2 | Both units reserved up front. If blocked after reservation before CONNECT, same R and zero sends. |
| Revoked before dispatch | 4 → 4 | 0 → 0 | Reject stale grant before reservation. |
| Revoked after CONNECT | 4 → 2 | 0 → 1 required | Proposed physical gate refuses application bytes. Today's single final check before client execution cannot guarantee that outcome. |
| Eligible authorized retry | 3 → 2 | 1 → 2 | Host rechecks destination and retry policy. Keep T. An ineligible retry adds nothing. |
| Authorized redirect | 3 → 2 | 1 → 2 | Only where route policy permits and required fresh consent exists. Reject changed authority before reservation otherwise, retaining 3 and 1. |
| Peer change in a hypothetical private fixture | 3 → 2 | 1 → 2 | Only a separately approved, policy-eligible peer under T. An unlisted peer gets no DNS or dispatch, leaving 3 and 1. |
| Cancel, expire or revoke between attempts | 3 → 3 | 1 → 1 | Host closes the invocation. No new guest step or send. |
| DDG chain exhausted, Wikipedia blocked before first send | 0 → 0 | N → N | Budget exhausted. With permission denied before reservation at R=2 retain 2. Wikipedia contributes zero in either case. Earlier N sends still count. |
| One unit left for a proxied hop | 1 → 1 | 1 → 1 | Reject the two-unit reservation as a whole. |

For a missing, disabled or incompatible guest, the host checks the selected artifact before dispatch. These examples assume a separately authorized existing fallback with one direct send under T. No new fallback right follows from an installation failure.

| Condition | Caller diagnostic | Guest dispatches | R before / fallback entry / after | S before / after |
|---|---|---|---|---|
| Missing | Selected package absent | 0 | 3 / 3 / 2 | 0 / 1 |
| Disabled | Selection disabled | 0 | 3 / 3 / 2 | 0 / 1 |
| Incompatible | No supported version pair | 0 | 3 / 3 / 2 | 0 / 1 |

Repeat each with fallback forbidden (3 / no entry / 3, zero sends) and exhausted (0 / 0 / 0, zero sends). Fail explicitly. If a previous attempt already sent N requests, add only new sends to N. Never silently switch to a paid, disabled or unapproved route.

**Stop condition.** A no-import guest can still influence traffic through host operations. Prove template confinement, per-send authorization, DNS and proxy handling, revocation races, cancellation and aggregate accounting with controlled capture before any real delegation. If the carrier or client cannot enforce a required boundary, reject that path. Do not silently bypass a configured proxy or weaken existing policy.

## Migration and rollback

Freeze the tool surface and compare ordered destination, grant, diagnostic, result and cost traces on built-in, staged guest and restored built-in paths. Use the [existing integration fixtures](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/crates/talos-tools/src/search_backend/integration_test.rs) and [override evidence](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/docs/backlog/active/SEARCH-001-H-explicit-search-overrides.md) as inputs. The ordinary production ceiling is 24 units and 135 seconds. Opted-in override fallback uses 26 and 150 seconds. BingDual uses 4 and 45 seconds. Preserve the existing per-path byte and output limits. Never replenish the ledger on fallback.

| Route and operator choice | Parity evidence before switching | Recovery |
|---|---|---|
| Auto or explicit DDG, zero-key | Keep the ordered DDG compatibility chain including Bing CN and probe policy. Show success, eligible exhaustion reaching host-owned Wikipedia and non-exhaustion errors that never reach it. Wikipedia stays unavailable for direct selection. No optional credential can change Auto. | Restore the entire prior chain and its parser set together. |
| Explicit BingDual, separate zero-key plan | Compare WWW success, eligible WWW unavailability followed by authorized CN, and blocked second host on denial, shared deadline expiry or depleted allowance. Separate eligible direct DNS failure, connection refusal and source-local timeout from proxy failures, HTTP responses, challenges and parsing errors that cannot authorize a second host. No Auto fallback. Keep Bing rights and regional gates separate. | Restore the guarded pair, never substitute generic DDG. |
| Explicit Tavily, potential charge | Keep key material host-side. Invalid config fails before dispatch. Verify success, redaction, eligible runtime failure and no admissible rows. Only the last two can lead to Auto when explicitly enabled. Never replay a potentially charged operation to compare versions. | Restore the selected adapter and key binding without replay. |
| Explicit SearXNG, operator endpoint | Validate endpoint before dispatch. Preserve endpoint and proxy policy, instance-specific costs and diagnostics. Exercise success, eligible failure and no admissible rows with fallback on and off. Invalid configuration never degrades to Auto. | Restore the configured instance binding or fail closed. |
| Exa and Parallel, each separately | [Hosted MCP evidence](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/crates/talos-tools/src/search_backend/hosted_mcp.rs) stays offline under [#848](https://github.com/wjhuang88/talos/issues/848). For each require no automatic selection, no dispatch, no credential acquisition and no charge. Installation cannot change that decision. | Retain the inactive fixtures. Remove an invalid selection without activation. |
| YaCy and InfoMesh | Unqualified research leads only. No public queries, discovery, indexing or contact. No eligibility from installing a peer. | Discard private fixtures. No production route to restore. |

### Paper comparison at each migration stage

Each cell names an independent trace below. B runs the current built-in plan, C substitutes the proposed isolated parser at cutover and R restores the original parser after rollback. Start each replay with identical inputs and a new invocation. The host keeps the same dispatch policy at all three stages. Equality is the predicted result under the stated fixture, not measured equivalence. A different cell at C or R blocks migration.

Use direct HTTPS, no redirects or retries, a cold probe cache, successful parallel HEAD probes and no resource pressure except where stated. Each successful reservation below takes one unit before DNS. Each listed send passes the destination check and consumes its reservation. Count a probe and a query to the same host separately. The absolute deadline T is fixed at start plus 135 seconds for the ordinary plan or 150 seconds for an override with fallback enabled. Even when a parser takes time, no step moves T. See [order and continuation](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/crates/talos-tools/src/search_backend/transport/compatibility/chain.rs#L199-L287), [error classification](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/crates/talos-tools/src/search_backend/transport/compatibility/chain.rs#L345-L390) and [router admission](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/crates/talos-tools/src/search_backend/router.rs#L323-L380).

**Auto and explicit DDG.** Both prepare the zero-key destinations. Approval covers the two query-free probes and the prepared query endpoints. The host rechecks each before use. The exhaustion example uses a continuable, non-retryable source outcome at each query step. The terminal example uses a Lite parse limit. The blocked example withdraws authority immediately before Wikipedia admission, after the prior sends.

| Selection and outcome | B | C | R |
|---|---|---|---|
| Auto, Lite success | L | L | L |
| Auto, exhaustion then Wikipedia success | W | W | W |
| Auto, terminal error | E | E | E |
| Auto, Wikipedia denied | D | D | D |
| Explicit DDG, Lite success | L | L | L |
| Explicit DDG, exhaustion then Wikipedia success | W | W | W |
| Explicit DDG, terminal error | E | E | E |
| Explicit DDG, Wikipedia denied | D | D | D |

| Trace prefix or end | New destination and decision | Units reserved this step | Sends this step / cumulative | Remaining / deadline |
|---|---|---|---|---|
| All start | DDG and Bing CN probes permitted in parallel | 2 | 1 each / 2 | 22 / T |
| All | Lite permitted. L returns rows, E stops with the terminal error. W and D continue. | 1 | 1 / 3 | 21 / T |
| W and D | Instant Answer permitted | 1 | 1 / 4 | 20 / T |
| W and D | HTML permitted | 1 | 1 / 5 | 19 / T |
| W and D | Bing CN query permitted, chain now exhausted | 1 | 1 / 6 | 18 / T |
| W only | Wikipedia permitted and returns rows | 1 | 1 / 7 | 17 / T |
| D only | Wikipedia denied before reservation | 0 | 0 / 6 | 18 / T |

All unvisited destinations have zero sends. L and E never enter Wikipedia. As a separate reduced-budget negative control, replay D with six initial units and no revocation. The chain spends all six. Wikipedia cannot reserve, so it sends zero and cumulative sends remain six. This control changes the synthetic allowance only.

**Explicit overrides.** V stands for a Tavily request to its approved fixed endpoint. X uses the approved configured SearXNG endpoint. Each row starts independently. The error fixture fails after one send with an eligible backend error. The empty fixture returns a response but yields no admissible rows. Both keep time and budget available. Fallback succeeds at Lite. A successful override returns admissible rows. When fallback is disabled, replay both error and empty separately.

| Selection and outcome | B | C | R |
|---|---|---|---|
| Tavily success, opt-in enabled | V success | V success | V success |
| Tavily eligible runtime failure, enabled | V error → L | V error → L | V error → L |
| Tavily no admissible rows, enabled | V empty → L | V empty → L | V empty → L |
| Tavily disabled fallback, error or empty | V stop | V stop | V stop |
| Tavily invalid key configuration | V reject | V reject | V reject |
| SearXNG success, opt-in enabled | X success | X success | X success |
| SearXNG eligible runtime failure, enabled | X error → L | X error → L | X error → L |
| SearXNG no admissible rows, enabled | X empty → L | X empty → L | X empty → L |
| SearXNG disabled fallback, error or empty | X stop | X stop | X stop |
| SearXNG invalid endpoint configuration | X reject | X reject | X reject |

- Success, error and empty with opt-in prepare the selected endpoint plus the authorized Auto scope. Only the selected override sends first. Reserve one of 26, send once, retain 25 at T. Success ends with one cumulative send and zero Auto sends.
- Error and empty enter L with 25 units and the original T. Reserve two for the approved probes, one send each, leaving 23 and three cumulative sends. Reserve one for approved Lite, send once and return rows with 22 left and four cumulative sends. No other destination receives the query. Neither override calls the other.
- Stop prepares only the valid override. Reserve one of 24 and send once, leaving 23 at the ordinary T. Report the backend failure or lack of admissible results, with zero Auto sends. Reject invalid configuration before preparing a runnable plan even when fallback is requested. No destination approval, reservation, send or running deadline exists in that case.

**Explicit BingDual.** For B, C and R independently start with both endpoints prepared and approved, four units and a fixed 45-second deadline. Direct WWW success reserves one and sends once, leaving three. CN and Auto get zero. For direct WWW DNS failure reserve one but send nothing. With the original deadline live and the CN guard passing, reserve another and send once to CN. Two units remain and the invocation has one send. Denial before CN reservation instead leaves three and zero sends. A WWW challenge after one send ends with three remaining and one total. Neither a challenge nor a proxy failure establishes source-local unavailability. There is no generic fallback.

**Order.** First reproduce one bounded DDG parser fixture, including malformed HTML and an empty admitted set. Keep traffic, ranking, fallback and Wikipedia owned by the host. If equivalence is demonstrated, evaluate individual provider parsers with their own claims. No automatic duplicate requests for shadow comparison. For each approved cutover require a receiving owner, reproducible independent build, artifact digest, matching Kit results and actual installed-host receipts. Stage a single authoritative producer per operation. Retire replaced code and dependencies only after restoration is demonstrated. After retirement restore a known compatible release pair rather than maintaining a permanent second implementation.

**Delivery evidence.** Pin the public protocol release and digest, compatible host versions, Test Kit binary version and digest per target, locked guest source and toolchain, bundle version and digest. No released Search pair is asserted here. Build from a clean receiving checkout without a Talos checkout. Apply the [receiving procedures](https://github.com/wjhuang88/talos-plugins/blob/021ba1aa7484e1e8bf8fc57d961826c3e8bde054/docs/procedures.md). Compare synthetic Kit vectors with a clean user profile in the actual host across supported targets. Verify installation, new-session choice, first use, refusal, cancellation, exit, disabled state, upgrade, incompatible downgrade, rollback, local removal and revoked selection. Demonstrate digest pinning across active sessions and rejection on next use after withdrawal. Define the source of revocation information before claiming remote withdrawal. Keep [#1447](https://github.com/wjhuang88/talos/issues/1447) independent. Record exact commits, CI runs, independent reviews, negative traces and platform gaps in both owners.

## Alternatives considered

- Keep built-ins. Lowest migration risk and the fallback decision today. Parser changes still require host releases.
- Allow native providers to own sockets. This loses the host's final authorization and shared accounting unless a separately proven isolation layer mediates every operation. Reject for this design.
- Expose a general host HTTP callback. A guest could encode data into unexpected destinations or request fields. Prefer a narrow step vocabulary with reviewed slots even if that excludes some providers.

## Dependencies and decisions

| Decision | Recommendation |
|---|---|
| [ADR-027](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/docs/decisions/027-plugin-runtime-boundary.md), [072](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/docs/decisions/072-capability-provider-bundle-boundary.md), [073](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/docs/decisions/073-bundle-manifest-migration-contract.md) | Draft a separate Search domain ADR covering carrier admission, identity, compatibility and resource ceilings. Amend any closed domain or manifest lists before admission. Preserve common loading and policy ownership. |
| [ADR-085](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/docs/decisions/085-talos-owned-search-routing-boundary.md) and [090](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/docs/decisions/090-invocation-bound-search-endpoint-authority.md) | Document both prepared extension points. Require a reviewed amendment before any broader destination authority or dynamic discovery. Coordinate retry ownership with [#199](https://github.com/wjhuang88/talos/issues/199). Never stack independent retry loops. |
| [ADR-153](https://github.com/wjhuang88/talos/blob/c6d4d1d3f28f8f5770bd796cbedc27e453dd1b35/docs/decisions/153-direct-releases.md) | Keep language scope. Decide Search trust and sensitive data handling separately. No change to existing decisions in this proposal. |
| M2 | Proceed to ADR review only. After acceptance and a new claim, start synthetic contract vectors including denial, replay, conflicts and cancellation. |
| M3 | Hold pending separate research clearance. Private fixtures only. Real delegation requires M2 and reviewed confinement. |
| M4 | Hold until M2, M3 and the corresponding common carrier and delivery capabilities pass actual installation checks. |
| M5 and M6 | Hold migration until M4 and per-route equivalence. Hold final acceptance until M5 and cross-repository evidence. Public eligibility stays under [#624](https://github.com/wjhuang88/talos/issues/624). |

## Open questions for independent review

- **Technical** — Can every request template and permitted transition be constrained without embedding a second vendor implementation in Talos? Stop extraction for any operation that cannot be bounded.
- **API** — Which operation IDs, feature rules and diagnostic categories belong in a stable public contract? Require positive and negative compatibility vectors before publishing. Preserve the tool and SDK surfaces.
- **Security** — Can the client enforce revocation between CONNECT and application bytes, prevent ambient egress and contain malicious parser output? Until proven, keep real Search guests offline.

These are author findings awaiting independent review. Record dispositions on the proposal PR and #1392. Before any release, document selection, data exposure, charges, failure and recovery for operators and version pins, supported operations, limits and conformance for authors. No configuration or user workflow changes here.
