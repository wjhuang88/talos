# PLUGIN-002-H First interactive request for a language

Status: Complete

Completion Commit: aeed7cd5e660f54ca284aa9c9976ba58224d0af9

[PLUGIN-002 / #1189](PLUGIN-002-official-bundle-delivery.md#official-installation-and-language-demand) owns the installation choice. When a user requests an unavailable language in an interactive session, offer the matching official package once. The user can keep working without installing it. [I385](../../iterations/I385-language-request.md), this assignment and [ADR-133](../../decisions/133-language-request.md) took effect together when the reviewed [#1369](https://github.com/wjhuang88/talos/pull/1369) reached main. Ship an empty publisher table. Test the complete flow with isolated publishers.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-H interactive TUI request, review and confirmed inactive installation of one portable language |
| Claimed At | 2026-12-16 |
| Source Issue | #1189 |
| Governance Claim PR | #1369 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | [#1369](https://github.com/wjhuang88/talos/pull/1369) merged at [d69235b5](https://github.com/wjhuang88/talos/commit/d69235b56f81fd04c1abcc73e91a2d27860c3cc1) after [technical review](https://github.com/wjhuang88/talos/pull/1369#issuecomment-7761145212) and the [maintainer decision](https://github.com/wjhuang88/talos/pull/1369#issuecomment-7761889824). [Implementation #1372](https://github.com/wjhuang88/talos/pull/1372) passed [independent security and API review](https://github.com/wjhuang88/talos/pull/1372#issuecomment-7778171718), [native CI](https://github.com/wjhuang88/talos/actions/runs/49843254505) and [five Kit jobs](https://github.com/wjhuang88/talos/actions/runs/49843254742). The [maintainer decision](https://github.com/wjhuang88/talos/pull/1372#issuecomment-7790669008) covered `df3f06d9`. |
| Implementation PR | #1372 |
| Last Updated | 2026-12-17 |
| Handoff / Release Condition | Verify the local decision, private choices, request limits, revocation, cancellation and inactive installation. Leave production entries, first setup and session use with their respective owners. |

## What the host can establish today

On Linux x86_64 at [f19d5125](https://github.com/wjhuang88/talos/commit/f19d5125fc15c42a24a5992dce2f10d62bb91513), compare `talos diagnostics languages --json`, `talos bundle list` and actual symbol calls. The default build supports both downloadable languages. YAML has recognized extensions but no direct grammar or mapped download. Neither an empty search nor [a failed mixed scan](https://github.com/wjhuang88/talos/issues/616#issuecomment-7713023803) identifies a package to install.

A separate [build without the two grammars](https://github.com/wjhuang88/talos/issues/1189#issuecomment-7713027086) illustrates why the current session matters. Start with equivalent empty stores, with and without explicit directories declaring `rust` and `python` under different package names. Repeat with both installed and with each installation excluded. For the same store state, the build report and managed inventory agree across runs even when the language calls differ. The [session routes](../../../crates/talos-cli/src/language_routing.rs) identify the chosen provider by canonical language. Never probe guests with source to decide what to offer.

## Decision and original questions

The [proposal](../../proposals/PLUGIN-002-H-language-request.md) compares download and session previews across policy edits. [ADR-133](../../decisions/133-language-request.md) addresses the following questions for the TUI. Keep production trust and endpoint approval with [the parent](PLUGIN-002-official-bundle-delivery.md#independent-publisher-intake). The shipping build can report local facts but has no official package to offer until that separate review.

- Specify which interactive user actions count as a request on each supported surface, how long a skip lasts and how to request an external provider explicitly when a built-in works. Preserve quiet automation, ordinary startup and SDK defaults. A model request, project content, file extension or render failure cannot authorize network access.
- Establish the approved publisher, per-ID initial root, compatible version selection and direct HTTPS origins including regional mirrors. Keep the initial trust independent of the download source. A familiar ID or an operator-supplied test root cannot identify an official publisher.
- Agree how concurrent requests share a pending choice and how session replacement, revocation or a policy edit cancels it. Keep the UI responsive. Require a reviewed decision and effective claim before changing the host.

## Acceptance

| Given | When | Required result |
|---|---|---|
| A working local route, including a provider with another package name | The user requests a supported operation | Use that route without an unsolicited offer or download. |
| Unknown session state, a stopped or failing selection, no mapped target or no approved source | A local operation cannot be served | Preserve the documented fallback. Do not infer absence or contact a repository. |
| No working route and an eligible but unselected installation | The language is requested | Explain the separate [session choice](PLUGIN-002-K-managed-language-session.md). Do not fetch the same package or grant activation. |
| Disabled, removed, conflicted, damaged, expired, withdrawn or uncertain state | The user requests the language | Preserve exclusions, show relevant local recovery and suppress automatic retrieval. Treat inspection issues as uncertainty even with zero rows. |
| A missing mapped capability and approved local policy | Two requests arrive together | Offer one choice for that language. Support skip, durable disable through [J](PLUGIN-002-J-bundle-policy.md) and explicit retry. Offline or declined use retains the documented fallback. |
| The user requests a preview | Local checks still permit the offer | Reuse [F](PLUGIN-002-F-language-download.md) for authenticated metadata. Show the exact ID, version, target, source, destination, trust and digest. No payload before separate approval. |
| Approval is current | One approved package is retrieved | Recheck session, exclusions, source and local state before transfer and publication. Verify one portable TBND and preserve every other ID. Leave the package inactive. |
| The selection, policy or offer changes, or transfer fails | The user retries | Discard stale consent and late results. Retain the previous selection and authenticated trust progress. Obtain a fresh preview. |

## Verification and handoff

Run the shipped host with an empty executable search path and no development tools. Exercise signed TBND verification, inactive installation, upgrade, discovery and the [separate session choice](../../decisions/125-managed-language-session.md). Verify real Python and Rust WASM highlighting and symbol results. Repeat the interactive flow against the controlled repository. Check runtime dependencies separately from the producer's build and CI prerequisites.

Exercise `talos-cli`, `talos-tui` and the shared `talos-plugin` checks in private stores with a controlled HTTPS fixture. Assert request paths, bytes, prompt counts, unchanged unrelated files and no source, project path or model credentials sent to a distributor. Cover Rust alone, Python alone, both orders, warm offline reuse, a wrong language, simultaneous requests, interruption, withdrawal and rollback. Prove supported user interfaces directly. Keep print, pipe, RPC and non-interactive inline runs as controls. Withdraw the offer on regression and preserve manual commands and local choices.

[LANG-004 / #616](LANG-004-language-provider-composition-migration-closure.md) retains detection, routing and grammar migration. [Plugin #4](https://github.com/wjhuang88/talos-plugins/issues/4) retains packaging and publication. [First setup](PLUGIN-002-I-official-starter-installation.md) excludes languages. Keep existing built-ins until separately accepted. Update both READMEs, [download instructions](../../reference/LANGUAGE-DOWNLOAD.md) and [language selection](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md) with the implementation.

## Required Reads

Read [the iteration](../../iterations/I385-language-request.md), [interactive decision](../../decisions/133-language-request.md), [per-language revisions](../../decisions/127-managed-language-revocation.md), [ordered sites](../../decisions/129-language-mirror.md) and [host records](../../decisions/131-installed-publisher.md).

Read the [delivery contract](../../proposals/PLUGIN-002-official-delivery-contract.md#language-demand-and-first-run), [defaults](../../decisions/076-language-provider-default-distribution-policy.md), [consent](../../decisions/077-consented-on-demand-bundle-resolution.md), [transport](../../decisions/119-language-download.md), [discovery](../../decisions/120-local-bundle-discovery.md), [capabilities](../../decisions/123-language-capabilities.md), [exclusions](../../decisions/124-bundle-policy.md) and [session scope](../../decisions/125-managed-language-session.md).

## Candidate verification

On 2026-12-16, the [I385](../../iterations/I385-language-request.md#candidate-verification-on-2026-12-16) candidate ran on Linux x86_64 with Rust 1.99.0. The distribution table remained empty. An isolated host with an empty executable path, the platform libraries and system CA data ran the TUI offline. Both requests showed built-in support, absence and no approved package. The private commands and reports were absent from saved state. The store stayed absent.

Using [the producer inputs](https://github.com/wjhuang88/talos-plugins/issues/4#issuecomment-7760683911) with record SHA-256 `d48c7641302b040f8e2a9adee52cd1b415987aa393c35ae1563a58371128ee6b`, the static Linux Kit verified two directories and four TBNDs. In a network namespace without an interpreter or host utilities, the host examples checked real WASM highlighting and symbols. For both languages, the CLI verified and installed 0.3.0, upgraded to 0.3.1, checked the unknown publisher and previewed session use. Both disk selections remained eligible and inactive.

At the `1a709d50` baseline the empty-table CLI rebuilt in a clean Cargo target directory (SHA-256 `e92bda9e0bdf7e36d2bbaa5aef1b5fb8958e84d9eafc435b4c611b5f2fef0a19`) also returned mock responses in print, pipe, inline and RPC modes without opening the panel or creating the store. On private copies the TUI distinguished unselected installations from the same two packages approved with `--use-language`. It showed a Rust exclusion independently of Python, a retained removal after clearing the policy and an unfinished policy write.

A disposable source copy (debug CLI SHA-256 `fb610e6b9bd8d13289b8321eadcb018525a037e1638b2f0cca351506ac7b7b11`) added the two records and resolved the two named test hosts to loopback. The test driver waited for the interactive prompt before sending commands. In both language orders each review read five signed metadata paths with no payload. A direct install took 16 requests including the review. A regional-first HTTP 503 on the target took 22 including replay. The only successful target for each language matched the producer's portable TBND (535,922 bytes for Rust and 430,942 for Python). The driver checked the allowed paths and headers, receipt source, inactive selection, zero requests on the next inspection and absence of panel details in saved histories. Skip, explicit retry and confirmed disable remained offline. Cancelling during payload transfer preserved trust without selecting a package.

The host uses the existing platform TLS trust service. Removing all CA files exposed a separate startup failure in the general URL tools during client construction. Keep this with the network tools owner. Do not relax certificate checks. Keep test builds and normal builds in separate Cargo target directories. A shared directory reused the fixture executable when switching source copies. The clean host passed all offline controls. Temporary publisher records, test routes and signing material stay outside the distribution. First setup and official service approval remain separate.

## Acceptance on 2026-12-17

[PR #1372](https://github.com/wjhuang88/talos/pull/1372) merged at [aeed7cd5](https://github.com/wjhuang88/talos/commit/aeed7cd5e660f54ca284aa9c9976ba58224d0af9). In the normal TUI, `/language rust` and `/language python` report the session provider and local package status. The publisher table is empty. Only a separate test build exercised metadata consent and confirmed installation over HTTPS. See [I385](../../iterations/I385-language-request.md#acceptance-on-2026-12-17) for the final builds, inputs and checks.

Keep production publishers and distribution, [first setup](PLUGIN-002-I-official-starter-installation.md), automatic loading and releases open under #1189. An installed language still requires an [explicit session choice](PLUGIN-002-K-managed-language-session.md).
