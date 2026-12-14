# Inspect installed Bundles offline

Use a source build after [single-language download](LANGUAGE-DOWNLOAD.md) or [offline installation](OFFLINE-BUNDLES.md). The v0.11.7 release predates discovery. The following commands work before model setup.

```sh
talos bundle list
talos bundle list --root "$STORE"
talos bundle status talos-language-rust --root "$STORE"
```

Use an absolute, operator-controlled directory for `STORE`. The default is `~/.talos/bundles`. Keep the root and its managed subdirectories private. On Unix remove group and other access. On Windows restrict the ACL to the operator. Ownership and protection against an adversary with write access remain operator responsibilities. A workspace-local directory or a model request cannot redirect discovery. Avoid links, aliases, shared stores, special files and network filesystems.

## Read the report

`list` prints JSON for managed sources only. It includes Rust and Python even when absent, plus any other local IDs and operator exclusions. A combined test package keeps its own ID. The TUI adds current session observations to `/plugins` alongside the existing loaded package and MCP sections. Open **Settings** in [Desktop live mode](../../crates/talos-desktop/README.md) to check the default managed store. Choose **Refresh** after changing it. The [SDK](RUNTIME-SDK-CONTRACT.md#local-bundle-discovery) requires an explicit feature and root.

| Field | Interpretation |
|---|---|
| `managed_only` | True when no session observations were supplied. No inference about a running provider is possible. |
| `issues` | An empty array means the requested inventory completed. On any issue, treat eligibility and absence as unknown. The process can return a valid diagnostic report containing issues. |
| `bundle_id`, `component_id`, `version`, `carrier` | Managed identity and statically checked selection, or a host observation. Unavailable values are null. A familiar ID does not prove official origin. |
| `source` | `managed`, `explicit` or `built_in`. The inspector never opens an explicit guest module. |
| `evidence` | Local state described below. `reported` denotes a host-supplied registration or directory. |
| `exclusion` | The operator's `disabled` or `removed` intent. Null means no observed entry. Check for policy errors before interpreting it. |
| `conflict` | Different sources with the same component ID. Identical canonical directory and component pairs count once. A shared language name alone does not cause a collision. No source wins by order. |
| `eligible` | True only for a verified managed selection with a complete inventory, no exclusion and no conflict. Null indicates uncertainty or a source outside managed eligibility. |
| `loaded` | True only for actual host observations of use. Without session evidence this is null. Managed installations remain inactive. |

No command here activates a provider, executes a helper, probes a WASM function, downloads metadata, modifies a lock file or grants permission. The check uses cached roles and cannot see subsequent remote withdrawals. A future operation must revalidate its own inputs.

## Record exclusions

The operator can place an optional UTF-8 `discovery.json` in the private root. Neither inspection nor the installer writes it. For example, the following policy disables Python and remembers a prior Rust removal.

```json
{
  "schema_version": 1,
  "exclusions": {
    "talos-language-python": "disabled",
    "talos-language-rust": "removed"
  }
}
```

A removed entry never deletes files. Both choices persist across restart, explicit reinstall and rollback. Remove an entry deliberately to clear it. The policy cannot authorize a download, change a running provider or supply keys. Use at most 16 KiB and 64 distinct [Bundle IDs](../decisions/118-tbnd.md). Duplicate keys, unknown fields, unsupported versions, unsafe paths and invalid values invalidate the policy. Correct the file before relying on the inventory.

## Diagnose and recover

| Evidence | Action |
|---|---|
| `verified` | Compare the version, eligibility, exclusion and loaded fields separately. |
| `missing` | No directory was found in a complete inventory. Check the selected root and any prior exclusion. |
| `busy` | Wait for the writer or policy change to finish and inspect again. Never remove a lock to clear contention. |
| `incomplete` | Preserve the store. Check the selection and trust history with `bundle status`. Follow the [recovery procedure](OFFLINE-BUNDLES.md#interpret-status-and-recover) for interrupted operations. |
| `invalid` | Verify local paths, receipts, signatures and file integrity. Preserve evidence before recovery. A changed digest or length under the same signed ID, version and target is an integrity conflict. The older `bundle status` eligibility field groups that case with withdrawn selections. |
| `unsupported` | Check host protocol, TBND profile, carrier, target and static ABI compatibility. |
| `expired` or `withdrawn` | Review the publisher and current signed repository independently. Recovery requires a fresh explicit decision. |
| `unknown` | Resolve inventory errors or limits before drawing conclusions. |

If the TUI inspection times out, retry `/plugins` after resolving any local contention. Results requested by an earlier session are discarded.

After a successful session switch, run `/plugins` again. The WASM package list and the explicit source rows use the packages registered by the current runtime. If preparing a replacement fails because a directory disappeared, the previous runtime can still hold the original package. The local inspection reports an incomplete source inventory in that case. The TUI hides unsafe or oversized package labels as `[hidden]`.

When session evidence is unavailable, the WASM summary reports `unknown` and retains the MCP and hook counts. An open session can still show managed files alone. A closed command channel cannot receive a fresh inventory. Resume a session and retry.

A package registration does not establish which provider handled an operation. The TUI selects the [explicit language provider](LANGUAGE-PROVIDER-DISTRIBUTION.md#explicit-tui-language-selection) by canonical language. Highlighting and symbol tools switch together on successful publication. Duplicate explicit language assignments prevent setup even if the component IDs differ. If a switch fails after the old runtime stops, resume or start a new session before using language tools again. Managed packages remain inactive.

The inventory stops at 64 candidates plus the optional policy file, 64 combined host records, 256 rows, 256 MiB of cumulative reads, 512 MiB of declared expansion or a cooperative 30-second deadline. Invalid entries count. A failed package leaves other verified observations visible. Missing evidence, a changed store, partial inventory, invalid policy or cancellation prevents positive decisions. Use `bundle status` for one known ID when a scan exceeds these limits. That command checks the selected file and cached metadata independently of discovery exclusions and conflicts. Its detailed output may contain private origins. Avoid posting it publicly.

If inspection fails, retain the private store and operator choices. Continue using the existing explicit commands and providers. No migration of receipts or trust history is required. See [ADR-120](../decisions/120-local-bundle-discovery.md).
