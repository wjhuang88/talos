# PLUGIN-002-G Local Bundle discovery and diagnostics

Status: In Progress upon #1304 merge for [I369](../../iterations/I369-local-discovery.md) under [PLUGIN-002 / #1189](PLUGIN-002-official-bundle-delivery.md). Claim and activation take effect only on the reviewed governance merge.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-5 |
| Work Slice | PLUGIN-002-G shared read-only local discovery and diagnostics for managed inactive Bundles |
| Claimed At | 2026-12-13 |
| Source Issue | #1189 |
| Governance Claim PR | #1304 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested independent language downloads and first-run delivery under #1189. Require independent security and API review, exact-head checks and a separate maintainer decision. No activation or release. |
| Implementation PR | Not started |
| Last Updated | 2026-12-13 |
| Handoff / Release Condition | Record the independent language inputs, verified local diagnostics across applications, SDK opt-in, and no-execution evidence. Leave first-use prompts, bootstrap and routing with their respective owners. |

## User outcome

After installing one or both language packages and restarting Talos, a user can tell which versions were found without passing `--plugin`. They can distinguish inactive selections from providers in use, see why a package is unavailable and preserve a decision to exclude a package even when its files are absent. The session stays usable offline. A missing or invalid plugin does not trigger a network request.

## Inputs and ownership

Read [ADR-120](../../decisions/120-local-bundle-discovery.md), [the delivery proposal](../../proposals/PLUGIN-002-official-delivery-contract.md), the [offline guide](../../reference/OFFLINE-BUNDLES.md), [I368](PLUGIN-002-F-language-download.md) and [the language guide](../../reference/LANGUAGE-DOWNLOAD.md). Use the same verifier for each entry point. The [independent producer](https://github.com/wjhuang88/talos-plugins/issues/4) owns guest source, tests, packaging and signing. Qualify freshly downloaded CI files separately from committed fixtures. Keep normal builds and tests independent of other checkouts and unreleased dependencies.

## Acceptance

- Exercise a clean private root, a single Rust or Python install, both orders, an upgrade, offline rollback and an offline restart. Show actual selected versions, IDs, carrier, source kind and reasons consistently in `talos bundle list`, TUI `/plugins`, live Desktop Settings and the opt-in runtime SDK. Intercept the slash command locally without sending a model message. Navigate to `live-settings-page` in `--live` mode. Check both locales, restart, cancellation, window closure and rejection of late results after a root or session switch. A fixture screenshot cannot establish that live mode read an installed package. Give the SDK a custom-root and a disabled path. Verify SDK defaults, print, inline and administrative behavior. No extra output in scripts or model requests.
- Preserve previous exclusions across restart. Test exclusions with and without retained files and after an explicit reinstall. Test absent, disabled, removed, incomplete, busy, corrupt, incompatible, withdrawn and expired states separately. Keep policy and verified bytes distinct. A broken package must leave the other one identifiable. For an invalid policy or partial inventory, report uncertainty and suppress positive decisions.
- Check identical and conflicting sources in opposite orders, including caller-provided built-ins and explicit directories. Verify the same ID from different sources remains visible as a conflict. Never select by enumeration order. Retain the current explicit provider contract and unrelated built-ins.
- Exercise changed selections, competing writers, timeouts, cancellation, entry and policy limits, single-file and aggregate read and decompression limits, symlinks and platform-specific aliases, malformed names and a project-local decoy store. Compare the store before and after, including lock files. Assert no payload or metadata traffic, guest instantiation, tool registration, helper process or filesystem mutation from inspection. Bound and redact diagnostics.
- Document the operator policy, recovery, public API and compatibility before shipping. Run the [iteration checks](../../iterations/I369-local-discovery.md#verification) and record local, native and independent review evidence separately.

## Boundaries and recovery

On regression disable the inspector. Retain explicit commands, user choices, signed history and installed files. No activation, production trust, release, first-run download, provider routing, actual deletion, permission change or source removal. The [parent](PLUGIN-002-official-bundle-delivery.md#official-installation-and-language-demand) retains H for first interactive language use and I for an approved non-language starter set. [LANG-004 / #616](LANG-004-language-provider-composition-migration-closure.md) owns actual simultaneous language dispatch. Keep the remaining stage 3 and release acceptance visible in #1189.
