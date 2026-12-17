# Selecting a Bundle with native tools

Proposal for [PLUGIN-002](../backlog/active/PLUGIN-002-official-bundle-delivery.md#bundled-executable-resources) under [#1189](https://github.com/wjhuang88/talos/issues/1189). This records an option for review. [ADR-117](../decisions/117-signed-offline-bundle-installation.md) and [ADR-118](../decisions/118-tbnd.md) still allow only portable language archives for signed installation. Native packaging, admission and launch need decisions and effective claims before implementation.

[ADR-136](../decisions/136-native-tbnd-inspection.md) defines the static subset for [I387](../iterations/I387-native-tbnd-inspection.md) under [#1382](https://github.com/wjhuang88/talos/pull/1382). An explicit target assertion lets authors inspect foreign builds. Keep the running host's selection independent at installation.

[ADR-137](../decisions/137-native-offline.md) proposes the offline storage and rollback subset under [I388](../iterations/I388-native-offline.md) in [#1387](https://github.com/wjhuang88/talos/pull/1387). Use signed target metadata, the actual running build and the shared static reader. Retain this proposal for the remaining publishing and process lifecycle questions.

## One request across platforms

An operator selects a Bundle ID and version. Talos authenticates the release index and derives the target from the running build. The [plugin publisher](https://github.com/wjhuang88/talos-plugins/blob/09cd49afcd58456458e2e5bf4b00249598f40564/docs/migration.md) supplies one complete `.tbnd` per qualified target, including the component, any one-shot CLI tools, managed services, data and notices. All targets of a release share its ID and version. Rust and Python continue as independent portable files.

For example, a component could use a CLI called `inspect` and a service called `worker`. The same request for `example-tools` version `1.2.0` would select exactly one file from the authenticated index.

| Running Talos build | Logical target name for this example |
|---|---|
| Linux x86_64, GNU | `example-tools-1.2.0-x86_64-unknown-linux-gnu.tbnd` |
| Linux x86_64, musl | `example-tools-1.2.0-x86_64-unknown-linux-musl.tbnd` |
| macOS ARM64 | `example-tools-1.2.0-aarch64-apple-darwin.tbnd` |
| Windows x86_64, MSVC | `example-tools-1.2.0-x86_64-pc-windows-msvc.tbnd` |

These rows illustrate selection. Each published row needs its own build and device evidence. The host retrieves `targets/<sha256>.<logical-name>` from the selected repository. Reject a missing exact match, an unknown target, duplicate mappings or a version mixing native and portable files. Preserve the selected digest when changing mirrors. Never guess from a filename, substitute another ABI, search PATH or fetch a helper on first use.

## Contents for review

Keep the TBND v1 envelope, one TOML manifest, one Zstandard frame and the signed target naming rules. Consider a new closed manifest revision for a native archive. Schema 3 and ordinary assets stay inert with respect to native execution. A new revision would let older readers reject the entire unfamiliar archive. Assign its number and decide any signed metadata changes in an ADR.

- Bind the archive to exactly one target triple matching the authenticated index. Each native component entry and each executable resource must match that triple. A portable component using native resources still needs a target-specific archive.
- Give each resource a logical ID unique within its component, role, lifetime, target, relative entry, uncompressed size and SHA-256. For the example, `inspect` runs once per authorized request and `worker` lives within one authorized component session. A service remains under host supervision. The plugin requests the logical ID. The host resolves it within that component and installed version.
- Count every component entry, executable and asset once under ADR-118. Use the same ASCII path order, path and alias checks, file count and byte limits. Include license and notice files. Reject an undeclared or missing entry, conflicting identity, invalid role or altered digest before publishing a selection. An asset path alone cannot declare a tool.

## Handoff and recovery

[Stage 2](PLUGIN-002-official-delivery-contract.md#bundled-cli-tools-and-managed-services) would verify the complete archive and retain it inactive. Installation, discovery and static Kit checks must work without creating a helper process. Keep immutable receipts for the initial root, exact target, version and digest. Preserve the previous selection on a failed upgrade. Trust progress and withdrawals still apply.

Today the [store](../../crates/talos-plugin/src/signed/store.rs) keys a version directory by ID and version. Two builds using the same store could select different bytes for that pair. Start by rejecting a conflicting identity and directing the operator to a separate private store. Never overwrite the earlier version or reset its trust history. Recheck the running target, current signed eligibility and local bytes before rollback. A first installation has no previous selection.

[Stage 5](PLUGIN-002-official-delivery-contract.md#process-envelope-and-recovery) needs an independent decision for safe materialization, dependency resolution, process ownership, authorization, readiness, bounded shutdown and lost receipts. A signed file alone cannot establish these properties. Keep [Browser](../backlog/active/WEB-007-optional-managed-browser-tool-core.md) and [Computer](../backlog/active/COMPUTER-001-managed-computer-use.md) responsible for their domain behavior. Review [HOST-TRUST-001](../backlog/active/HOST-TRUST-001-external-native-program-trust.md) before integration.

## Acceptance and open questions

1. Use the same positive and negative archives in the plugin build, standalone Kit and host. Compare file, component and resource digests. Include two services or tools with conflicting IDs, a mixed ABI, a missing entry, changed bytes and a simulated change of host target. Confirm existing portable packages still pass and an older reader refuses the new revision.
2. Decide how the publisher proves the supported target set, system dependencies, applicable notices and platform signing requirements. Measure actual file sizes against the 64 MiB per-entry, 128 MiB archive and 256 MiB expansion limits before committing to a backend.
3. For every advertised target, install on a clean system and verify that the selected archive supplies the CLI and service. Exercise denied launch, one authorized CLI call, two authorized requests to one service, readiness failure, cancellation, shutdown, upgrade and rollback. Require independent evidence after lost write receipts. Record released bytes and both source revisions before cutover.

## Current evidence

On 2026-12-16, a Linux x86_64 GNU build of [3f654982](https://github.com/wjhuang88/talos/commit/3f65498286add0d4b50859c1edcde2fa65a74a46) checked disposable signed metadata for each of the eight [recognized targets](../../crates/talos-plugin/src/signed/target.rs). The matching triple reached the portable-only restriction. The other seven had no matching target. Overlap and an unknown target were rejected. A real portable Rust archive installed inactive and the blocked preview for a later native version preserved that selection. These were offline metadata checks on one host. There were no native payloads or launches.
