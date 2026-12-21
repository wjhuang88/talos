# PLUGIN-002-AE Direct GitHub Releases delivery and producer cutover

Status: Planned

[PLUGIN-002](PLUGIN-002-official-bundle-delivery.md) / [#1189](https://github.com/wjhuang88/talos/issues/1189). The maintainer requested a direct, usable installation path on 2026-12-21. This assignment and [I406](../../iterations/I406-direct-releases.md) take effect together only on main.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | PLUGIN-002-AE direct GitHub language delivery and migration of duplicate plugin producers |
| Claimed At | 2026-12-21 |
| Source Issue | #1189 |
| Governance Claim PR | Pending |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested this scope and authorized verified merges after independent Agent review. Record that decision separately from technical, API and security review. |
| Implementation PR | Not started |
| Last Updated | 2026-12-21 |
| Handoff / Release Condition | Verify direct download, offline use, recovery and equivalent producer coverage. Keep host contracts and independent product work with their owners. |

## Acceptance

- A user requests Rust or Python. Talos fetches only that GitHub Release asset and saves the selected language under the user profile. No extra runtime tool, developer key, signed metadata, publisher enrollment or separate approval token is needed. A new offline CLI or TUI session uses the language on demand.
- Verify both installation orders, concurrent use of both languages in one session, explicit overrides, opt-out, independent removal and recovery. A missing, invalid, incompatible or interrupted input must not replace a working selection or start native code. Test replacement with the plain 0.3.2 builds and restoration of public 0.3.0. Report the origin of each version accurately.
- Keep host conformance, permission and lifecycle tests. Replace the duplicate producer jobs with consumer checks and retire their sources only after checking the corresponding plugin builds and the actual host inputs. Hand off the Computer implementation and probes to [#10](https://github.com/wjhuang88/talos-plugins/issues/10). Leave domain acceptance under [#1192](https://github.com/wjhuang88/talos/issues/1192). [#9](https://github.com/wjhuang88/talos-plugins/issues/9) owns the future Browser backend.
- A contributor can start in the plugin repository and build and test independently. Document the user path, the two repository revisions and the remaining independent owners. No release or real device operation is implied.

## Required reads

[ADR-153](../../decisions/153-direct-releases.md), [TBND](../../decisions/118-tbnd.md), [GitHub transport](../../decisions/138-github-bundle-delivery.md), [saved language choices](../../decisions/140-saved-languages.md), [handoff](PLUGIN-002-official-bundle-delivery.md#current-migration-scope) and [verification](../../iterations/I406-direct-releases.md#verification). Preserve existing signed clients. Route all future trust and key work to [PLUGIN-003](PLUGIN-003-publisher-trust.md).
