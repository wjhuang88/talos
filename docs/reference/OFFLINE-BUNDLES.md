# Install a signed language Bundle offline

This source-build candidate accepts an [ADR-117](../decisions/117-signed-offline-bundle-installation.md) repository containing [portable language ZIPs](../decisions/116-portable-language-archives.md). Talos v0.11.7 predates these commands. No production trust root is distributed. Installation leaves the ZIP inactive. It grants no permission and runs no guest or model. Existing explicit directory loading is unchanged.

## Prepare a private rehearsal

Build from the Talos checkout with `cargo build --locked -p talos-cli`. Run the resulting `target/debug/talos` executable. The examples use Bash. On Windows use the matching executable and absolute local drive paths. Check the system clock before starting.

Obtain a signed repository and authenticate the SHA-256 fingerprint of its initial root through an independent trusted channel. Never derive the trust choice from the downloaded directory, ZIP or a file next to them. Anyone who chooses the root can choose the publisher.

For an isolated test only, use the [plugin producer](https://github.com/wjhuang88/talos-plugins/blob/3529df6fe4c0eaf0077fd626bd3375d0249909bf/README.md#generate-a-signed-test-repository) or its `language-signed-candidate` CI artifact. Record the producer revision and fingerprint printed by the trusted run. Extract only the CI wrapper. Keep the four files under `metadata/` and both hash-prefixed ZIPs under `targets/`. Each signing run uses a new disposable root and expires after seven days. Use a separate empty store for each rehearsal. Never use these roots for production.

The default store is `~/.talos/bundles`. An explicit `--root` selects an isolated private directory. Use separate local paths without links, reparse points or parent traversal. On Unix use mode 0700 for an existing store. On Windows use a private user directory with restricted inherited ACLs. Use local filesystems supporting advisory locks and atomic rename. Keep the parent directories under your control. No project configuration is consulted.

## Verify and install

Set `SOURCE` to the absolute signed repository path, `STORE` to a fresh absolute destination, and `PIN` to the independently obtained 64 lowercase hexadecimal digits. Use the same source, pin and store throughout.

```bash
TALOS=./target/debug/talos
args=(talos-languages --source "$SOURCE" --root "$STORE" --root-sha256 "$PIN")
"$TALOS" bundle verify "${args[@]}" --version 0.1.0
```

Check that `archive_verified` is true. Read the entire preview. Confirm the operation, paths, Bundle ID, version, target, prior and proposed selections, root chain, signing keys, earliest expiry, byte length and archive SHA-256. The separate `approval_sha256` binds this decision to the verified metadata and prior local state. Inspect the values manually before placing the digest in `APPROVAL`. Never automatically pipe an unreviewed digest into a write.

To check the digest independently, select only the JSON value at `preview`. Sort object keys recursively in ascending order and preserve array order. Encode compact JSON as UTF-8 with literal non-ASCII characters, no extra spaces and no trailing newline. Compute the lowercase hexadecimal SHA-256 of those bytes. The outer `archive_verified` and `approval_sha256` fields are excluded. For example, with the CLI's JSON output in `preview.json`, this read-only check prints the recomputed digest.

```bash
python3 -c 'import hashlib, json, sys
preview = json.load(sys.stdin)["preview"]
data = json.dumps(preview, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
print(hashlib.sha256(data.encode("utf-8")).hexdigest())' < preview.json
```

Python is optional for this independent check. The Talos commands require no Python interpreter.

```bash
"$TALOS" bundle install "${args[@]}" --version 0.1.0 --approve "$APPROVAL"
"$TALOS" bundle status talos-languages --root "$STORE"
```

Without `--approve`, install and rollback show read-only metadata previews. They do not check candidate bytes at that stage. A non-null `blocked` field means the selection cannot be changed. Only approve such a preview to retain the listed verified trust progress. That command returns an error for the requested selection. A wrong or outdated approval fails before applying it. A consented operation takes a per-Bundle lock, checks the preview again and saves each authenticated update before validating the requested ZIP. If validation fails, the previous selection remains in place. Newer revocations and version constraints can still take effect.

## Upgrade and roll back

Repeat verification for the synthetic 0.1.1 candidate. After reviewing the new digest, set `UPGRADE_APPROVAL` and install. Reinstalling identical bytes preserves the prior release. Normal installation refuses a downgrade.

```bash
"$TALOS" bundle verify "${args[@]}" --version 0.1.1
"$TALOS" bundle install "${args[@]}" --version 0.1.1 --approve "$UPGRADE_APPROVAL"
"$TALOS" bundle rollback "${args[@]}"
```

Check that the proposed selection is the retained 0.1.0. Set `ROLLBACK_APPROVAL` to the reviewed rollback digest.

```bash
"$TALOS" bundle rollback "${args[@]}" --approve "$ROLLBACK_APPROVAL"
"$TALOS" bundle status talos-languages --root "$STORE"
```

Rollback verifies the retained local ZIP against fresh signed metadata. It consumes the previous selection and keeps the trust versions. Installed bytes remain on disk. Never edit the selection, replace an immutable version or reset trust to recover from a failed request.

## Interpret status and recover

Status checks the local ZIP and the stored evidence at the displayed UTC time. It cannot learn about an update absent from both the local evidence and supplied repository. Inspection alone records no revocations.

| Eligibility | Meaning and next action |
|---|---|
| `unselected` | No committed selection. Trust may already have advanced. Inspect the recorded root before retrying. |
| `eligible` | The selected inactive ZIP matches the locally known, unexpired signed record. |
| `withdrawn` | Current metadata omits or no longer matches this release. Select an eligible upgrade. |
| `expired` | Check the clock and obtain renewed metadata under the trusted chain. |
| `incomplete` | An update stopped before the full chain was verified or the evidence is inconsistent. Obtain a complete current copy. |

Use an empty directory for a first installation. Talos checks the per-Bundle directory before accepting approval and again under the lock. Until a verified `trust.json` exists, the only recognized entries are the empty installer lock and an interrupted initialization file named for the digest of the exact first trust record. Talos can resume a matching prefix. Unexpected contents block installation and are left in place. Preserve them for inspection.

After an interruption, run status, verify the request again and review a fresh approval. The next approved writer removes abandoned staging and reuses a matching complete version. Corrupt storage or a conflicting identity fails closed. Preserve the store for diagnosis. Use the existing explicit directory workflow if needed. A mirror change requires fresh approval and the same root binding.

For a missing or conflicting root, retrieve the contiguous versioned history from a trusted publisher. A single request can advance by 32 roots. If more remain, inspect the verified prefix and explicitly approve that progress, then start again from the newly recorded root. Never skip intermediate versions. Ordinary renewal keeps rollback protection. Authorized replacement of timestamp or snapshot keys invalidates the old online chain until all roles verify again.

The operation has a 30-second cooperative deadline. A blocked filesystem call may take longer. For lock contention let the other writer finish, then inspect current state. Process interruption is covered by the recovery protocol. Hardware failure and filesystem loss require separate recovery evidence.
