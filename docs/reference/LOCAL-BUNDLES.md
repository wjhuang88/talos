# Manage local Bundles offline

You can inspect [direct downloads](LANGUAGE-DOWNLOAD.md) and [offline installations](OFFLINE-BUNDLES.md) before setting up a model. Use a current source build for 0.1.0 and 0.3.2 direct packages. Talos v0.12.0-preview.5 supports direct downloads of Rust and Python 0.3.0. The v0.11.7 release predates discovery and policy editing.

```sh
talos bundle list
talos bundle list --root "$STORE"
talos bundle status talos-language-rust --root "$STORE"
```

Use an absolute, operator-controlled directory for `STORE`. The default is `~/.talos/bundles`. Keep the root and its managed subdirectories private. On Unix remove group and other access. On Windows restrict the ACL to the operator. Ownership and protection against an adversary with write access remain operator responsibilities. A workspace-local directory or a model request cannot redirect discovery. Avoid links, aliases, shared stores, special files and network filesystems.

In a running TUI, use [`/language` with a canonical download name, such as `/language cpp`](LANGUAGE-DOWNLOAD.md#ask-in-the-tui) for a private view of one language. It follows the session's store and checks the active provider independently of the installed selection. This build has an empty publisher list. Use `/plugins` for the full inventory.

## Direct language downloads

After [adding a language](LANGUAGE-DOWNLOAD.md#add-a-github-release), `talos bundle list` includes a separate `direct_languages` array when direct files are present or unreadable. Inspect the language, version, `valid` (static checks), `enabled` (valid and clear of local exclusions) and `publisher_verified` (always false). This does not prove a successful guest call. The managed rows, `status` and any explicit `list --root` describe the separate signed store.

Talos stores one file per language under `~/.talos/release-languages/`, for example `cpp.tbnd` or `c-sharp.tbnd`. Direct releases at 0.1.0 and 0.3.2 require their exact archive and WASM digests and sizes on restart.

The same `bash.tbnd` serves `.sh`, `.bash` and `.zsh`. For `.md` files use `markdown.tbnd`. Manage `javascript.tbnd` and `typescript.tbnd` independently. Removing TypeScript leaves the JavaScript selection intact. The HTML and Markdown packages do not select a guest for embedded source.

The current standalone CLI has no native grammars by default. Run `talos diagnostics languages` to check your build and `/plugins` in the TUI to check the running session. A CLI upgrade leaves `rust.tbnd` and `python.tbnd` in place. Existing Rust and Python 0.3.0 files retain their previous structural checks without automatic upgrades. Use the [update and rollback guide](LANGUAGE-DOWNLOAD.md#update-or-roll-back-rust-and-python) to switch versions explicitly.

Keep the profile private and free of links. Only one writer per language can replace or remove a file at a time. A remaining lock file is normal. No startup operation downloads a replacement.

- Use `--no-saved-languages` for one invocation. Any explicit `--plugin` or `--use-language` also bypasses all direct and saved selections. For example, selecting only an explicit Rust provider leaves Python unavailable unless the build includes [native Python](LANGUAGE-PROVIDER-DISTRIBUTION.md#native-compatibility).
- Otherwise a direct selection takes precedence over a saved signed choice of that language. A broken direct file reports an error and suppresses that signed choice. Reinstall the affected language with `talos bundle add <id>`, for example `talos bundle add kotlin`. You can also [restore a pinned package offline](LANGUAGE-DOWNLOAD.md#restore-a-package-offline). Existing operator exclusions block installation and selection of that package in new sessions. Resolve unclear policy before retrying.
- To stop using a direct file, close affected sessions and run `talos bundle remove <id>`, for example `talos bundle remove kotlin`. Other files and the signed store stay intact. For Rust or Python, a previously saved signed choice may resume on the next startup. For a language without a built-in grammar or another selection, the standalone build returns to plain text and [reports incomplete directory queries](LANGUAGE-PROVIDER-DISTRIBUTION.md#partial-directory-results). Clearing an exclusion can also make an existing direct file usable again. Remove it first if that is unwanted.

## Inspect a native file

Use a regular local file in a directory you control. Keep the file and directory stable while checking. Choose the expected target from the build record, even when inspecting a different platform. For example, to check a Windows x64 package from Linux, run

```sh
talos bundle inspect-native --target x86_64-pc-windows-msvc demo.tbnd
talos-plugin-testkit inspect-native --target x86_64-pc-windows-msvc demo.tbnd
```

Either command works independently. Both print the same report for the same bytes. The first line starts with `static-only publisher=unverified` and gives the Bundle ID, version, target and SHA-256 of the whole file. Compare these with the expected build. Each remaining line identifies a component, one of its resources or an inert asset and ends with the path, byte count and SHA-256. The service lifetime describes a future session. Nothing starts during inspection.

The commands reject a different target, final symlink, wrong suffix, inconsistent executable header or damaged payload. A failure returns nonzero without a success report. Check the build and [manifest](../decisions/136-native-tbnd-inspection.md#manifest) before retrying. Use the [Kit guide](../../crates/talos-plugin-testkit/README.md#inspect-a-native-archive) for the target list and limits. Static checks cannot establish publisher trust or runtime compatibility. Native packages cannot be installed with the language installer. Inspection bypasses the store and works offline before model setup.

The [Computer session](COMPUTER.md) in this preview accepts one trusted local package on Linux, Windows x64 MSVC and both Mac architectures. The standalone command requires the matching package, an independent digest and an application PID. In TUI chat, `/computer enable` also offers a [matching Linux download](COMPUTER.md#linux-downloads) on x86_64 and ARM64 musl and on x86_64 GNU. Inspection, storage and download leave Computer disabled. Choose an application, confirm setup and approve each operation separately.

To keep an archive from a signed repository, follow [Store a native Bundle](OFFLINE-BUNDLES.md#store-a-native-bundle).
Only `inspect-native` lets you specify a different target. Installation chooses the running build automatically.

## Check recorded helper messages

Use `talos bundle check-protocol --capability test.computer exchange.bin` with v0.12.0-preview.5. Follow the [recording example](HELPER-PROTOCOL.md) to compare the same bytes with the standalone Kit. A missing reply after a request yields `helper reply indeterminate`. Preserve the original evidence and investigate the outcome before any further action. This command only reads the named recording.

## Read the report

The following fields describe the managed inventory in `list`. It includes Rust and Python even when absent, plus any other local IDs and operator exclusions. A combined test package keeps its own ID. The TUI adds current session observations to `/plugins` alongside the existing loaded package and MCP sections. Open **Settings** in [Desktop live mode](../../crates/talos-desktop/README.md) to check the default managed store. Choose **Refresh** after changing it. The [SDK](RUNTIME-SDK-CONTRACT.md#local-bundle-discovery) requires an explicit feature and root.

| Field | Interpretation |
|---|---|
| `managed_only` | True when no session observations were supplied. No inference about a running provider is possible. |
| `issues` | An empty array means the requested inventory completed. On any issue, treat eligibility and absence as unknown. The process can return a valid diagnostic report containing issues. |
| `bundle_id`, `component_id`, `version`, `carrier` | Managed identity and statically checked selection, or a host observation. Unavailable values are null. A familiar ID does not prove official origin. |
| `source` | `managed`, `explicit` or `built_in`. The inspector never opens an explicit guest module. |
| `evidence` | Local state described below. `reported` denotes a host-supplied registration or directory. |
| `exclusion` | The operator's `disabled` or `removed` intent. Null means no observed entry. Check for policy errors before interpreting it. |
| `conflict` | Different sources with the same component ID. Identical canonical directory and component pairs count once. A shared language name alone does not cause a collision. No source wins by order. |
| `eligible` | True only for a verified managed WASM selection with a complete inventory, no exclusion and no conflict. Null indicates uncertainty or a source outside managed eligibility. |
| `loaded` | Null without session evidence. In the TUI a managed row matches a bound package ID and version. The next operation still requires local admission. |

An intact, signed native selection can have `eligibility=eligible` in `status` and `carrier=helper`, `eligible=false` in a complete `list` report. The first describes the signed release. The second rules out session use. Helper IDs still participate in component conflict checks.

No command here activates a provider, executes a helper, probes a WASM function, downloads metadata, modifies a lock file or grants permission. The check uses cached roles and cannot see subsequent remote withdrawals. A future operation must revalidate its own inputs.

## Check the publisher offline

Use the exact ID of an installed language. Add `--root "$STORE"` if you used a custom store.

```sh
talos bundle status talos-language-rust --publisher
talos bundle status talos-language-python --publisher
```

Read `comparison` in the JSON. A successful exit means the comparison ran. **This build ships with an empty publisher table.** For an eligible installation it returns `no_record`. The other outcomes are covered by internal tests with disposable records.

| `comparison` | Meaning |
|---|---|
| `no_record` | This copy of Talos has no approved record for the ID. Verify the publisher independently. |
| `different_root` | The initial fingerprint differs from the host record, even if the files are identical. |
| `different_release` | The initial fingerprint agrees but the selected release differs. An upgrade requires a new comparison. |
| `exact_match` | The initial fingerprint and the entire release match. Only this result includes `publisher`. |

Ask the author through an independently authenticated channel for the package ID, SHA-256 of the complete initial `metadata/1.root.json`, version, TBND byte count and SHA-256, and module SHA-256. Compare these with `bundle_id`, `initial_root_sha256`, `version`, `archive_bytes`, `archive_sha256` and `module_sha256`. Check the component, language capability and version, portable target, WASM carrier and ABI together. Two publishers can sign identical files. Two releases can contain the same module. A mirror cannot establish who owns a name.

The view uses the original pin across authorized rotations. It relies on a trusted host build, the operator's protected installation history and an accurate clock. `earliest_expiry` is the earliest expiry of the cached roles. A later withdrawal may still be unknown. A missing selection, exclusion, conflict, interrupted write, incomplete inventory, invalid or expired evidence, withdrawal or cancellation fails without a comparison. Inspect `bundle list` and preserve the store for [recovery](OFFLINE-BUNDLES.md#interpret-status-and-recover).

This check covers managed packages only. It keeps paths, origins and approval digests private. It grants no approval to download or run a guest. Recheck the same pin and release in the session preview before choosing a language.

## Embedded applications

Use [installed languages in one runtime](RUNTIME-SDK-CONTRACT.md#installed-languages-in-one-runtime)
to select Rust, Python or both in an application with its own approval UI. The host must
supply an absolute private store and show the publisher, package, application, workspace,
session and matching source exposure privately. Check the initial pin independently.
The application needs a new choice for each runtime, even if you used `bundle remember`.
The SDK reads local state. Use the operator commands below for changes and restart the
application after approving a new version.

## Use a package in Desktop

In [live mode](../../crates/talos-desktop/README.md#choose-installed-languages-for-a-task),
select Rust, Python or both before sending the first message or resuming a task.
Desktop checks the default private store and asks once per selected package. Verify the
initial fingerprint independently. The task shows the pinned versions and the last
observed guest state. Settings shows the current installation, which can change during
the task. Close or switch tasks to release the pinned versions and choose again.

## Choose an installed language

Use v0.12.0-preview.5 or a source build with a trusted clock, private local storage, working advisory locks and atomic rename. Install the [single-language packages](LANGUAGE-DOWNLOAD.md#use-github-releases) first. Run these read-only commands for the languages you want. They need no model, network or repository checkout.

```sh
talos bundle session rust
talos bundle session python
```

Check the publisher's initial root fingerprint through an independent trusted channel. A familiar package ID can belong to a different publisher. Review the exact private store, source, language, component, ABI, release, current root, expiry, trust, selection, receipt, archive and module hashes. Keep the preview private. The selected guest can receive matching source text for highlighting and symbol queries. Do not copy an approval from a model or use the digest from an installation.

If you agree, set `RUST_SHA` and `PYTHON_SHA` to the respective reviewed `approval_sha256` values. Choose either package or both. Each value binds the complete session preview. For a custom private directory add `--root "$STORE"` to each preview and `--bundle-root "$STORE"` to the invocation.

```sh
talos --tui --use-language rust="$RUST_SHA" --use-language python="$PYTHON_SHA"
talos --print --use-language python="$PYTHON_SHA" "List imports in main.py"
```

Use only `rust` and `python`, once each, with 64 lowercase hexadecimal digits. Talos loads the approved bytes from memory without extracting them or installing anything. The invocation keeps the choices in memory. Each replacement runtime must verify the same choices again. A changed preview requires a new explicit decision. Any `--plugin` or `--use-language` skips saved choices for every language in that invocation. Omit both and add `--no-saved-languages` for built-in defaults.

In the TUI, `/plugins` shows a `Session` line with the pinned version and a separate `Managed` row for the current disk selection. After an upgrade these versions can differ. A `bound` guest still needs to pass the next check. A `retired` guest cannot run again in that runtime. An upgrade or rollback never redirects a live guest to new code.

Each operation checks the local policy, private paths, retained release and current trust after waiting for the provider. A busy installer may make one call unavailable. Retry after it finishes. A missing file, changed retained bytes, invalid policy, observed exclusion, expired trust, withdrawal or unverifiable root transition retires the binding. Refresh the signed evidence through a separately approved installation if needed, verify the publisher and preview again. Keep the existing store for diagnosis. See [language recovery](LANGUAGE-PROVIDER-DISTRIBUTION.md#installed-languages) for failed queries.

When you disable a language or mark it removed, even clearing the entry before the next check leaves the old approval invalid. Queued requests and prepared replacement runtimes check the revision before sending source to the guest. An already admitted call may finish under its existing limits. There is no background refresh or immediate notice of a remote withdrawal.

To use that language again, check eligibility and run `talos bundle session rust` or `talos bundle session python` again. Review the new `policy_revision` and digest. Start a new invocation with the new approval. The other language retains its approval if its own preview is unchanged. One stale digest rejects the entire requested batch before any managed guest runs.

## Remember an installed language

Use this only if you want future sessions in **every workspace**, including noninteractive CLI runs, to send matching highlight and symbol inputs to a particular WASM guest. The default private `~/.talos/bundles` store is the only choice. Keep the preview and its digest private. Check the initial root fingerprint independently. Only approve the exact publisher, version, origin, expiry, operation and file hashes you reviewed.

Upgrade every client sharing this store before the first step. Older clients reject the new schema 6 selection and may reject the whole inventory. For an existing Rust installation, run the following commands one at a time. Replace each placeholder with that command's own reviewed `approval_sha256`.

```sh
talos bundle prepare-choice rust
talos bundle prepare-choice rust --approve "$PREPARE_SHA"
talos bundle remember rust
talos bundle remember rust --approve "$REMEMBER_SHA"
```

Preparation migrates one legacy record and leaves it inactive. Skip preparation if the record already has a generation. It cannot approve a guest. Use `python` for an independent Python choice. Neither command reads approvals from a workspace, a model or session history. A saved choice never grants a tool permission.

Restart the TUI, print, pipe, inline or RPC session. Talos verifies the local store without a download. An uncertain inventory blocks all saved use. A conflict, exclusion or expired choice with conclusive inventory leaves the other eligible language available. Talos initializes each selected guest only for its first matching operation. If it fails, the assigned route yields plain text or an unavailable result. Built-ins continue to serve unassigned languages. The TUI paints a code block immediately and may leave it plain when its background queue is full. Replaying history never starts a saved guest.

`talos bundle list` reports `saved_languages` for the inspected store. A saved entry records a past decision. It can be excluded, expired or superseded. A null result means the scan could not establish the list. Use the TUI's `/plugins` to distinguish the installed version from the session's pinned version, how it was chosen, whether it initialized and whether it has retired. `/language rust` and `/language python` show individual details.

Use `--no-saved-languages` for a one-time bypass. To forget future use, run `talos bundle forget rust`, review the preview, then repeat with its own `--approve SHA256`. A missing guest or expired evidence still allows withdrawal if the local records are intact. This preserves both receipts, the generation history and existing sessions. To stop their next calls, [disable the package](#record-exclusions).

A different installation, rollback or uninstall clears the choice. A changed trust record or a disable followed by clear invalidates it even when the same bytes are available. Review a fresh `remember` preview before enabling it again. After uninstall and reinstall, also clear the exclusion and prepare the new record. An identical reinstall with unchanged trust preserves an existing choice. See [recovery](OFFLINE-BUNDLES.md#recover-a-language-choice) if a write was interrupted.

## Record exclusions

Use `bundle policy` to change the preference for one managed ID, even if the package is missing or damaged. Choose `disabled` to exclude the package, `removed` to remember a removal decision, or `clear` to forget that choice. All three leave installed files, selected versions and trust history alone. Managed sessions check the policy before use and during local diagnostics. A change leaves active direct sessions alone. Clearing an exclusion allows an existing direct file to be selected on restart. A direct add or offline restore requires a clear policy. Explicit managed installations still work. These choices have no effect on a built-in provider or a directory passed with `--plugin`.

First preview the change. This example excludes Python in the default private store. For a different store, pass the same absolute `--root` to every command.

```sh
talos bundle policy talos-language-python disabled
```

Review the entire JSON preview locally. Check the private destination, Bundle ID, previous and requested exclusions, both file digests and `will_write`. A null exclusion means no entry. A null file digest means no file. The preview exposes the path, so keep it private. To approve this exact change, replace `SHA256` with the displayed `approval_sha256` and check the result.

```sh
talos bundle policy talos-language-python disabled --approve SHA256
talos bundle list
```

An approval binds the operation and the whole prior file, including other entries and whitespace. The digest does not authenticate the user. A changed file or different request requires a fresh preview. A matching choice keeps the exact bytes and modification time. Clearing an absent entry creates nothing. Clearing the last recorded exclusion leaves an empty map. To undo an edit, preview and approve the earlier choice again.

**Upgrade every client using this store before approving migration.** The first approved change to the exclusion for `talos-language-rust` or `talos-language-python` writes schema 2. This includes clearing an existing entry or changing it during uninstall. Check `revision.before`, `revision.after` and the first migration warning in the policy preview. Uninstall nests this preview under `policy`. Older clients reject the entire document, including decisions for other packages.

Each change advances just that language's counter. An unchanged choice, unrelated ID, inspection, startup, installation or rollback cannot trigger migration. Schema 2 keeps both counters even with no exclusions. For example, disabling Rust and then clearing it in an empty store leaves this file.

```json
{"schema_version":2,"exclusions":{},"revisions":{"talos-language-python":0,"talos-language-rust":2}}
```

An absent policy or a valid schema 1 file starts both revisions at zero. The session preview and digest for a language at zero retain their previous format. A nonzero revision appears in a schema 2 session preview. Each counter ranges from 0 to 4294967295. On exhaustion, stop using the affected language and preserve the store for recovery. Talos rejects a change that would wrap the counter.

Before migration you can maintain a schema 1 file manually with all clients stopped. Manual edits cannot record changes between checks. The following legacy example disables Python and remembers a prior Rust removal.

```json
{
  "schema_version": 1,
  "exclusions": {
    "talos-language-python": "disabled",
    "talos-language-rust": "removed"
  }
}
```

Both exclusions survive restart, reinstall, upgrade and rollback. Clearing an entry grants no permission. Use at most 16 KiB and 64 distinct [Bundle IDs](../decisions/118-tbnd.md). Duplicate keys, unknown fields, unsupported versions, unsafe paths and invalid values invalidate the policy. The editor refuses to overwrite invalid data. Preserve it and correct the problem before relying on the inventory.

### Recover an interrupted edit

After migration use the approved editor. Stop all clients before maintenance. Keep the latest complete `discovery.json` and both counters. Deleting the file, recreating it from exclusions, reducing counters or restoring an older copy can erase revocations. If the writer fails, keep a compatible reader and preserve the installed files and trust history. If you cannot establish which policy is current, suspend managed execution until you can restore independently verified state and obtain fresh approvals.

An approved change stages one complete file at `discovery.pending` and renames it to `discovery.json` in the same directory. All IDs share this writer slot. An overlapping inspection can report an incomplete inventory, including a candidate limit at 64 directories. A blocked filesystem call can outlast cancellation. There is no guarantee against power loss.

1. Wait for all writers to finish. Never remove a pending file to force a retry.
2. If the file remains after all writers have stopped, inspect it and move it outside the store for diagnosis. Keep `discovery.json` in place. Never promote pending bytes manually.
3. Run `talos bundle list` again. Check the current exclusion and any issues. An interrupted command may have already published the change. Preview again before approving any outstanding edit.

## Uninstall one Bundle

Close older Talos processes first. Hosts that predate [version leases](../decisions/126-managed-bundle-uninstall.md#ownership-and-ordering) cannot advertise a running guest. Keep one generation of writers per private local store. Reliable file locks and atomic rename are required.

Preview the removal offline. To use a custom absolute store, pass the same `--root "$STORE"` to every command.

```sh
talos bundle uninstall talos-language-rust
```

Read the private JSON preview. Check the destination, ID, initial root, selection, policy change and the sorted `versions` list. Each entry shows the receipt hash, TBND hash and original length. Only `present: true` entries count toward `bytes_to_remove`. That total measures file lengths. Actual free space can differ. The command removes **all present versions of this ID**, including rollback. To keep the files, use [policy](#record-exclusions) instead.

If you accept the loss of these payloads, replace `SHA256` below with this preview's `approval_sha256`. A policy, installation or session digest cannot approve the removal.

```sh
talos bundle uninstall talos-language-rust --approve SHA256
talos bundle status talos-language-rust
talos bundle list
talos bundle uninstall talos-language-rust
```

Check for `selection: null`, `eligibility: "removed"`, list evidence `removed`, an exclusion of `removed` and zero remaining bytes in the last preview. These are separate facts. A policy edit alone leaves the installation intact. A complete repeat with the same exclusion makes no writes. The command keeps trust, receipts, the installation lock and the last release identity. It leaves other IDs, development directories, downloaded source repositories and built-ins alone. There is no secure erase or background collection.

### Recover an interrupted uninstall

1. If the operation reports contention, close sessions and release every retained handle to this package, including old versions. Wait for competing writers to finish. A busy receipt stops removal before the policy changes. Never remove locks or receipts to force it.
2. Preserve unexpected files. With all writers stopped, follow [policy recovery](#recover-an-interrupted-edit) for `discovery.pending`. Inspect an abandoned `ID/selection.pending` and move it outside the store for diagnosis. Keep `selection.json` in place. Never promote staging files. For an interrupted install, follow [installer recovery](OFFLINE-BUNDLES.md#interpret-status-and-recover).
3. Inspect the current status, list and a fresh uninstall preview. The exclusion can be committed while a version is still selected. After deselection some files may remain. The interruption count covers this attempt only. Review the remaining files and the latest policy before explicitly approving a retry. Cancellation cannot undo a committed change. A later policy edit can supersede the exclusion.
4. Preserve the store on conflicting identities, missing selected or rollback files, invalid evidence, unsupported locks or exceeded limits. The operation checks at most 64 version directories with a cumulative 256 MiB read budget, 512 MiB expansion budget and cooperative 30-second deadline. A stalled filesystem call may take longer. It never chooses a subset to fit a limit. Expired or withdrawn signed evidence can support removal after verification. It grants no new eligibility.

To restore a package, request an [offline install](OFFLINE-BUNDLES.md) or [HTTPS download](LANGUAGE-DOWNLOAD.md) with fresh approval. The signed release must be at least as new as the last selection and agree with any retained receipt. Reinstall starts without a rollback slot. Review and clear the exclusion separately, then [choose the installed language](#choose-an-installed-language) if needed. Clearing alone restores no files.

Older readers reject the schema 4 removal record. Before downgrading the host, finish recovery and reinstall each affected ID using a compatible new host, or keep the store offline. Do not edit schema versions or discard trust history.

### When the version history is full

Each Bundle ID has room for 64 version directories. Removing the payload retains its receipt and still uses the slot. A new version beyond the limit returns `bundle operation exceeded its resource limits`. Repeating the same approval cannot make room. Reinstalling a retained version still requires matching signed evidence and approval. An eligible rollback consumes the previous selection as usual.

If an older host already created more than 64 directories, uninstall cannot inspect the whole history and will stop. Preserve the entire store, including receipts and trust records. Avoid further upgrades with older hosts. Use `bundle status` to check eligibility or [disable the ID](#record-exclusions) while waiting for recovery support. Talos has no automatic pruning or migration for this case. Separate read, expansion and time limits still apply at or below 64.

## Diagnose and recover

| Evidence | Action |
|---|---|
| `verified` | Compare the version, eligibility, exclusion and loaded fields separately. |
| `missing` | No directory was found in a complete inventory. Check the selected root and any prior exclusion. |
| `removed` | No selected release or rollback slot. Check remaining bytes with the [uninstall preview](#uninstall-one-bundle). The exclusion can change separately. Desktop may display unknown evidence for this state. |
| `busy` | Wait for the writer or policy change to finish and inspect again. Never remove a lock to clear contention. |
| `incomplete` | Preserve the store. Check the selection and trust history with `bundle status`. Follow the [recovery procedure](OFFLINE-BUNDLES.md#interpret-status-and-recover) for interrupted operations. |
| `invalid` | Verify local paths, receipts, signatures and file integrity. Preserve evidence before recovery. A changed digest or length under the same signed ID, version and target is an integrity conflict. The older `bundle status` eligibility field groups that case with withdrawn selections. |
| `unsupported` | Check host protocol, TBND profile, carrier, target and static ABI compatibility. |
| `expired` or `withdrawn` | Review the publisher and current signed repository independently. Recovery requires a fresh explicit decision. |
| `unknown` | Resolve inventory errors or limits before drawing conclusions. |

If the TUI inspection times out, retry `/plugins` after resolving any local contention. Results requested by an earlier session are discarded.

After a successful session switch, run `/plugins` again. The WASM package list and the explicit source rows use the packages registered by the current runtime. If preparing a replacement fails because a directory disappeared, the previous runtime can still hold the original package. The local inspection reports an incomplete source inventory in that case. The TUI hides unsafe or oversized package labels as `[hidden]`.

When session evidence is unavailable, the WASM summary reports `unknown` and retains the MCP and hook counts. An open session can still show managed files alone. A closed command channel cannot receive a fresh inventory. Resume a session and retry.

A package registration does not establish which provider handled an operation. The TUI selects the [explicit language provider](LANGUAGE-PROVIDER-DISTRIBUTION.md#explicit-tui-language-selection) by canonical language. Highlighting and symbol tools switch together on successful publication. Duplicate explicit language assignments prevent setup even if the component IDs differ. If a switch fails after the old runtime stops, resume or start a new session before using language tools again.

The inventory stops at 64 candidates plus the optional policy file, 64 combined host records, 256 rows, 256 MiB of cumulative reads, 512 MiB of declared expansion or a cooperative 30-second deadline. Invalid entries count. A failed package leaves other verified observations visible. Missing evidence, a changed store, partial inventory, invalid policy or cancellation prevents positive decisions. Use `bundle status` for one known ID when a scan exceeds these limits. That command checks the selected file and cached metadata independently of discovery exclusions and conflicts. Its detailed output may contain private origins. Avoid posting it publicly.

If inspection fails, retain the private store and operator choices. Continue using the existing explicit commands and providers. No migration of receipts or trust history is required. See [ADR-120](../decisions/120-local-bundle-discovery.md).
