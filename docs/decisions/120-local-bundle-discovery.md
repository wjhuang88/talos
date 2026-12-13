# ADR-120 Read-only discovery of installed Bundles

Status: Proposed under [PLUGIN-002-G](../backlog/active/PLUGIN-002-G-local-discovery.md). Effective only when [#1304](https://github.com/wjhuang88/talos/pull/1304) merges after review.

## Decision

A user who installed Rust or Python must be able to tell which version Talos found after restart, why a package is unavailable and whether it is in use. Extend [ADR-027](027-plugin-runtime-boundary.md) for local inspection only. Keep [ADR-076](076-language-provider-default-distribution-policy.md), [ADR-077](077-consented-on-demand-bundle-resolution.md) and explicit directory loading unchanged. Discovering a managed package grants no permission, creates no provider and cannot initiate installation.

Use one bounded inspector in `talos-plugin` behind `signed-bundles`. The CLI, interactive clients and opt-in runtime SDK share its typed report. Keep the Kit independent. Follow [ADR-104](104-host-composition-ownership-boundary.md) for host assembly. The CLI and Desktop own scheduling and local paths. UI components render the report. The shared runtime exposes the opt-in SDK path without changing session persistence or the default builder. The runtime feature is optional and off by default. An SDK caller must supply an absolute private root or disable inspection entirely. A disabled request performs no filesystem access. The interactive host defaults to the same user root as `talos bundle status`. Never choose that root from the working directory, a project config, a model response or a downloaded index.

## Evidence and user choices

Inspect the managed root, its immediate Bundle IDs and current selections only. Include a missing row for each absent [known language ID](119-language-download.md). Keep other eligible IDs visible, including combined test packages, without translating them into single-language installations. Reject aliases, links, unsafe directories, special files and invalid names using the [existing local rules](117-signed-offline-bundle-installation.md). Apply limits to the entire scan, including invalid inputs. Never infer absence or a lack of conflicts from an incomplete inventory. Preserve independently verified observations when a package fails.

### Bounded inspection

Inspect at most 64 candidate directories and a combined total of 64 explicit and built-in source records. Stop root enumeration on the first entry beyond 64 candidates plus the one optional policy file. Count invalid entries against that budget. On overflow return an incomplete inventory without using an arbitrary prefix as the set of installed IDs. Sort by stable IDs before inspecting any candidates. Cap the report at 256 component rows. A truncated report must say what could not be checked without exposing the untrusted input.

Use one cooperative deadline of at most 30 seconds and support earlier cancellation. Check it between entries, reads, decode blocks and validation steps. Stop publishing late results even if a filesystem call or dependency outlasts cancellation. Limit all reads together to 256 MiB and all declared expanded data together to 512 MiB, counting failed attempts and repeated reads. Charge the relevant budget before allocation or decoding. Keep every existing stricter single-file, entry, trust and [TBND limit](118-tbnd.md). Reuse a single validated view of the current bytes per ID. Do not collect whole archives in the report. These initial limits allow both language packages and their records with room for growth. An otherwise valid large store may require a narrower explicit status check. A timed-out, cancelled or over-budget scan cannot support an installation prompt or an eligibility decision.

Use the existing trust, receipt and [TBND](118-tbnd.md) validators against the immutable bytes. Keep local selection, eligibility, exclusion and actual session use separate. An eligible managed selection is installed and inactive. Missing evidence, a partial install, expired metadata, a withdrawn target, invalid bytes, unsupported content and a concurrent change are distinct from a clean absence. Do not convert a read failure to a download suggestion. For a present selection, open the existing regular lock file for reading and try a nonblocking shared lock. Never use the creating writer helper. Report uncertainty for a missing lock on a populated ID, contention or changed evidence. The private store still requires operator control. Unix mode checks do not establish ownership. On Windows the operator remains responsible for ACLs. Never run recovery, refresh trust, instantiate WASM, invoke exported functions, spawn a helper or contact a service. Inspecting declared WASM export types in the static validator remains necessary. Offline evidence cannot show revocations outside the cached roles.

### Local evidence

| Observation | Report |
|---|---|
| Root or known ID absent in a safe and complete inventory | Missing, with any policy choice still visible |
| ID present with no selection, interrupted state, missing records or incomplete trust | Incomplete, without an offer |
| Another writer, a changed selection or a changed policy during the scan | Busy or changed, retry locally |
| Malformed, unsafe or mismatched records, signatures, paths, archives or digests | Invalid, with no verified version inferred from untrusted bytes |
| Intact signed evidence with an unsupported profile, carrier, target or statically incompatible ABI | Unsupported only when the validator can establish that distinction |
| Expired cached evidence or a selected release absent from a current authenticated index | Expired or withdrawn respectively |
| Verified current release with no conflicts or exclusions | Eligible locally and inactive unless separately observed in use |
| Unreadable state, failed budget, cancelled scan or ambiguous diagnosis | Unknown or incomplete, without a positive inference |

Use typed evidence to distinguish unsupported content from corruption. Never classify by parsing display strings. Preserve the whole-version rejection rules in ADR-118. A component's live compatibility or actual ABI response cannot be established by this inspection. An observation cannot authorize future operations. Later consumers must revalidate state when taking an action.

### Operator policy

Read an optional `discovery.json` at the root. Only the operator or their administrator maintains it. Discovery, install, rollback and recovery must never create, rewrite or remove it. This versioned, schema-checked file records only exclusions by stable Bundle ID. The value `disabled` suppresses consideration until deliberately cleared. The value `removed` records a prior removal decision even if the directory is gone. It cannot delete files or assert that bytes are gone. Report retained selections independently. Never infer removal from a missing directory or selection. Absence of the policy means no recorded exclusions. A malformed, ambiguous or unreadable policy prevents any positive eligibility decision. Do not take source URLs, keys, approvals or activation preferences from it. A future uninstall operation must preserve this intent separately from trust history.

The following schema 1 policy excludes both languages for different reasons.

```json
{
  "schema_version": 1,
  "exclusions": {
    "talos-language-python": "disabled",
    "talos-language-rust": "removed"
  }
}
```

Allow at most 16 KiB and 64 exclusions. Reject duplicate keys before decoding to a map, unknown fields, unsupported versions, invalid TBND IDs, invalid values and unsafe paths. Reinstalling an ID does not clear an exclusion. This file cannot change an already loaded provider or instruct the installer.

## Identities and diagnostics

The application supplies explicit source identities and actual built-in registrations from the host. Use the validated Bundle ID and component ID for managed sources. For legacy explicit packages use the exact declared package name as the component ID and canonical package directory as the source key. Link already loaded evidence through the host's original inputs. Avoid the loading path during inspection. Deduplicate the same canonical source and component. Keep distinct paths separate even for identical bytes. If different available sources declare the same component ID, show the conflict for all participants regardless of input order. An identical language name alone does not establish an identity collision. Preserve the current provider and explicit loading behavior. Leave multi-provider choice and fallback to [LANG-004](../backlog/active/LANG-004-language-provider-composition-migration-closure.md).

Return stable Bundle and component IDs, selected version, source kind, carrier, local eligibility and policy, conflict and diagnostic reasons. Distinguish a live provider known to the caller from an inactive file. When no session is attached, report live use as unknown. The standalone list checks managed sources only and declares this scope. Interactive hosts can also report their actual explicit and built-in evidence. Preserve the existing loaded-plugin and MCP sections of the conversation command. Never add local discovery to the model extension snapshot, transcript or outbound requests. Show no official badge based on an ID or a caller-supplied root. Do not expose paths, private origins, untrusted file names or raw errors to the terminal or UI. Refresh outside the UI render loop. Bind each result to its requesting root and discard stale results. Keep non-interactive output free of unsolicited diagnostics.

## Recovery

Disable inspection on regression. Preserve all existing store and receipt formats, explicit paths, the operator policy and prior trust. Older readers ignore the new policy and retain their existing inactive installation behavior. The signing and network commands remain explicit. Production roots, activation, live revocation, deletion, version leases, language routing, bootstrap, distribution and publishing require their own decisions and owners.
