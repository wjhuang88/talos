# Install a signed Bundle offline

Talos v0.12.0-preview.5 accepts an [ADR-117](../decisions/117-signed-offline-bundle-installation.md) repository containing [portable language files](../decisions/118-tbnd.md) or, with `--native`, [platform-specific helpers](#store-a-native-bundle). Talos v0.11.7 predates these commands. No production trust root is distributed. Installation leaves the TBND file inactive. It grants no permission and runs no guest, helper or model. Existing explicit directory loading is unchanged.

For a single Rust or Python repository over HTTPS, see [Download one language](LANGUAGE-DOWNLOAD.md). These offline commands never need network access. The combined repository below remains a historical rehearsal. Use the actual language ID, pin, repository and package version for a split candidate.

The only file format is TBND v1. Each signed target has custom schema 2. Its SHA-256 covers the header, manifest and complete Zstandard frame. Talos keeps the exact file at `<store>/<id>/versions/<version>/bundle.tbnd`. Portable packages such as `talos-languages-0.2.0-portable.tbnd` use manifest schema 3 and retain schema 2 for local-only records and approvals. The [HTTPS record rules](LANGUAGE-DOWNLOAD.md#compatibility-and-recovery) apply to shared stores with online installations.

For a previous ZIP rehearsal, preserve the original directory. Rebuild from source, sign the new version with fresh disposable keys and select a new empty test store. There is no conversion, trust reset, ZIP reader or rollback across stores. Renaming a file cannot change its format.

Use [local discovery](LOCAL-BUNDLES.md) to inspect selections, exclusions and conflicts after restart. Run `talos bundle list` without model setup or a network connection.

After installing a separate language, run `talos bundle status talos-language-rust --publisher` or use `talos-language-python`. Supply the same `--root` for a custom store. [Compare the initial fingerprint and exact file with the author](LOCAL-BUNDLES.md#check-the-publisher-offline). The host table is empty. A successful comparison with `no_record` leaves publisher identification to you. Ordinary `status` includes private details and checks the selected file even when policy excludes it. The publisher view requires a complete inventory and an eligible, conflict-free selection.

Only the separate `talos-language-rust` and `talos-language-python` packages with the matching ABI 2 component, license and notices support [explicit session use](LOCAL-BUNDLES.md#choose-an-installed-language). Review the publisher and selection with `talos bundle session rust` or `talos bundle session python` after installation. The combined historical package below cannot be selected this way. An already bound session keeps its admitted version across upgrades and rollback while local trust, retained bytes and operator policy permit it.

To [change one exclusion](LOCAL-BUNDLES.md#record-exclusions), preview `talos bundle policy talos-language-rust disabled` and repeat with the reviewed `--approve SHA256`. Use `removed` to retain a removal decision without deleting the package or `clear` to clear the entry. Installation and rollback preserve exclusions. A locally verified version can appear as eligible in `status` while `list` excludes it from consideration.

## Recover a language choice

Only a separately approved [saved choice](LOCAL-BUNDLES.md#remember-an-installed-language) can request future use. The schema 6 selection keeps both receipt slots and a generation. A changed selection increments the generation and clears saved use. Forgetting also preserves schema 6. Pre-migration clients may reject the entire inventory.

Start with `--no-saved-languages` if a saved route causes problems. Disable the affected package if possible and stop clients using the store. Inspect `selection.pending`, `discovery.pending` and the last published records under the interruption rules below. Keep receipts, signed trust, generation counters and revocation history. A read-only inspection never repairs an interrupted write. Use a compatible reader. Never remove fields, copy an earlier selection back or downgrade the policy to force acceptance. When verified state is uncertain, withhold use until independent recovery.

## What the signature establishes

The public `metadata/1.root.json` contains Ed25519 verification keys and the signature threshold for each role. The independently authenticated fingerprint pins that file. The root authorizes the timestamp, snapshot and targets roles. Talos checks their signatures, versions, expiry and linked digests. The targets role binds the entire TBND file to a Bundle ID, version and platform. A trusted signature establishes origin and integrity within that trust policy. It cannot guarantee safe code or grant permission to execute it.

Anyone can build the open-source producer and sign the same bytes with new keys. A fresh store accepts those signatures only if the operator trusts their root. After initialization, supplying a different initial fingerprint fails. A root rotation must advance one version at a time and meet both the previous and new thresholds. A mirror may carry public metadata and files. Never let it select the initial fingerprint.

The test producer generates one disposable key per role, each with threshold one. A CI log and its artifacts share a trust boundary. Use them together only for this test. Production key custody, the trusted host bootstrap and the release process still need separate approval. Keep all production root private keys out of source, ordinary build jobs and distribution.

## Store a native Bundle

Use a signed repository with one Bundle ID and a separate [schema 4 archive](../decisions/136-native-tbnd-inspection.md) for each supported platform. The [Computer test packages](https://github.com/wjhuang88/talos-plugins/pull/78) alone are unsigned. A bare file is suitable for [static inspection](LOCAL-BUNDLES.md#inspect-a-native-file). To install, obtain the signed metadata and authenticate the initial root fingerprint separately.

For this Bash example, set `SOURCE` to the absolute local repository path, `STORE` to a separate absolute private directory and `PIN` to the 64 lowercase hexadecimal digits of the `metadata/1.root.json` SHA-256. Replace `example-tools` and `1.2.0` with the publisher's ID and version.

```bash
native=(example-tools --native --source "$SOURCE" --root-sha256 "$PIN" --root "$STORE")
talos bundle verify "${native[@]}" --version 1.2.0
talos bundle install "${native[@]}" --version 1.2.0
```

Both commands are read-only. Only `verify` opens the new archive. Check `archive_verified` there. The running Talos build selects the OS, CPU and ABI automatically. For example, Linux x86_64 GNU selects `example-tools-1.2.0-x86_64-unknown-linux-gnu.tbnd` even if a musl file is also signed. There is no target override or fallback. Enter the two language IDs only in the portable workflow.

Review the entire install preview, especially the prior selection, source, destination, root chain, signing keys, expiry and proposed target, length and SHA-256. If `blocked` is set, approval can only record the indicated trust progress. Even a failed install can preserve an authenticated withdrawal. For an accepted offer, put its `approval_sha256` in `APPROVAL` and run

```bash
talos bundle install "${native[@]}" --version 1.2.0 --approve "$APPROVAL"
talos bundle status example-tools --root "$STORE"
talos bundle list --root "$STORE"
```

Talos keeps the archive and receipt together. It never extracts or starts a tool or service. An `eligible` status confirms local signed evidence. [Discovery](LOCAL-BUNDLES.md#read-the-report) reports `carrier=helper` and `eligible=false` for a verified helper because it cannot serve a session.

To upgrade, verify and approve the higher version separately. To return once, preview `talos bundle rollback "${native[@]}"` and repeat with `--approve "$ROLLBACK_APPROVAL"` using the fresh rollback digest. The lower version must still be signed, eligible and intact locally. A failed rollback keeps the current selection. After interruption check status, preserve the files and review a new preview. [Removal](#remove-installed-files) retains the exclusion and history. Reinstallation requires fresh consent.

Talos checks retained receipts before changing the store, including a version left by an interrupted first install. Keep a native ID within the [removal limit](../decisions/126-managed-bundle-uninstall.md) of 64 version directories, including receipts left after uninstall. At that limit Talos refuses a new version. Existing versions remain subject to the usual checks.

[ADR-137](../decisions/137-native-offline.md) assigns schema 5 to native approvals, receipts and selections. A schema 4 removal record can retain a schema 5 receipt. Earlier hosts reject these records. Keep a compatible build for recovery and a separate private store per target. Before downgrading, switch to a separate store or restore the previous host with its matching untouched store. Never edit schema numbers, erase history or change a stored ID between native and portable packages.

## Independent publishers

An independent author can supply the same [TBND v1](../decisions/118-tbnd.md) file and [signed repository](../decisions/117-signed-offline-bundle-installation.md) using their own root. No Talos signing key or project membership is needed. The current `sign-candidate` example is specific to the two official language guests. It creates temporary keys on every invocation. It cannot maintain a third-party repository across releases.

1. Choose a stable ID such as `example-solo` and a numeric three-part release such as `1.0.0`. Keep one Bundle ID per repository. Use lowercase ASCII letters, digits, hyphens and underscores for the ID, starting with a letter or digit, at most 64 bytes, excluding device names. Prepare one or more supported portable language WASM modules and their license files. Check the file with the [standalone Kit](../../crates/talos-plugin-testkit/README.md).
2. Create separate Ed25519 keys for root, targets, snapshot and timestamp under your own custody. Sign the canonical `signed` value of each role. Sort the final `signatures` array by strictly increasing lowercase `keyid`. Canonical object key sorting alone does not sort that array. Encode the entire envelope as canonical printable ASCII JSON without a trailing newline. Use UTC expirations with whole seconds such as `YYYY-MM-DDTHH:MM:SSZ`.
3. For this example the targets key is `example-solo-1.0.0-portable.tbnd`. Bind the complete file length, SHA-256 and `custom` object `{"bundle_id":"example-solo","schema_version":2,"target":"portable","version":"1.0.0"}`. Store the exact file as `targets/<sha256>.example-solo-1.0.0-portable.tbnd`. Sign targets, link its version, length and digest in snapshot, then link snapshot in timestamp. Publish timestamp last. Preserve every numbered root and retain the previous eligible release for rollback.
4. Give operators the initial root fingerprint over an independently authenticated channel. Have them confirm the publisher, ID and fingerprint together. A display name, download URL or matching digest alone cannot establish that association. Keep private keys off mirrors. Reuse the trust history across updates and follow the root rotation rules above.

With the author's repository already downloaded, set `SOURCE`, `STORE` and `PIN` as described below. Run these commands from the host checkout with source-built binaries. Replace the example ID and version consistently.

```bash
./target/debug/talos-plugin-testkit validate "$SOURCE"/targets/*.example-solo-1.0.0-portable.tbnd
./target/debug/talos bundle verify example-solo --version 1.0.0 \
  --source "$SOURCE" --root "$STORE" --root-sha256 "$PIN"
```

Use the same ID, source and root in the approval procedure below. Different IDs can coexist under independently pinned roots. One store cannot switch an initialized ID to an unrelated root. At first use the caller chooses the fingerprint. This offline candidate provides no global name reservation, official badge, registry search or implicit trust for other IDs from the same author. Verify permission and capability conflicts separately before any execution.

## Review a preview publisher offline

[ADR-150](../decisions/150-preview-publisher-review.md) covers two initial developer applications. This optional source tool is for the Talos maintainer. It handles public data only. A verified applicant may ask for a separate decision. A grant permits review of a preview for one ID. Installation, runtime permissions, release approval and the [empty publisher table](LOCAL-BUNDLES.md#check-the-publisher-offline) are independent.

Authenticate GitHub user `wjhuang88` (6157210), repository `wjhuang88/talos-plugins` (1492908369) and the developer's authority over the exact Bundle ID before issuing a challenge. Confirm the full SHA-256 of the canonical `1.root.json` through a separate authenticated channel. Repeat these checks before granting. The developer retains all private keys, unlock values and signing history.

Use one authoritative private directory for both IDs on a trusted local clock and filesystem with reliable locks. Use owner-only permissions (0700 on Unix or a private ACL on Windows). Keep the input directory separate. Use absolute physical paths without links. Keep review receipts, decisions and a copy of the current head separately under operator control. Never let the applicant choose the journal or the head.

```sh
cargo build --locked -p talos-plugin --features publisher-review --example review_language_publisher
REVIEW="${CARGO_TARGET_DIR:-target}/debug/examples/review_language_publisher"
ID=talos-language-rust
# Use empty only for the very first challenge in a new private directory.
"$REVIEW" "$DIR" empty "$ID" challenge "$INPUT/1.root.json" "$PIN"
```

Use `talos-language-python` for Python. The root must be self-signed version 1, valid for the whole 30-minute challenge and at most 16 KiB. Each of root and targets requires two of three distinct keys. Snapshot and timestamp each use one dedicated key. All eight keys must be distinct from those of the other ID.

Each success prints a JSON receipt. Before the next operation set `HEAD` to the independently retained `head` from the latest successful write **across both IDs**. It hashes the exact latest numbered file, including the preceding digest. A status read preserves it. Keep the receipt private. Give the developer just the `challenge` object and `challenge_sha256`.

### Developer response

Independently reconstruct the challenge with these exact values. Verify the actual nonce, time, identity, purpose, ID, origin and complete root fingerprint before signing.

| Field | Value |
|---|---|
| `purpose`, `audience` | `language-developer-preview`, `Talos` |
| `applicant`, `repository_id` | `github:user:6157210`, integer `1492908369` |
| `origin` | `https://github.com/wjhuang88/talos-plugins/releases/download/` |
| `bundle_id` | The single approved application ID |
| `initial_root_sha256`, `current_root_sha256`, `current_root_version` | The same initial file digest twice and integer `1` |
| `nonce` | 32 random bytes in lowercase hex |
| `issued_at`, `expires_at` | Integer UTC Unix seconds exactly 1,800 seconds apart |

The message is ASCII `TALOS-PREVIEW-PUBLISHER-V1`, one LF byte, then the canonical compact challenge JSON (recursive sorted object keys, no trailing newline). Check its SHA-256 against `challenge_sha256`. Sign this exact message with at least two current targets keys. Never sign arbitrary received bytes. Encode the detached response as canonical JSON up to 4 KiB without a trailing newline. The only fields are `bundle_id`, `challenge_sha256`, `root_sha256` (complete initial file digest) and `signatures`. Each signature object contains exactly `keyid` and `sig` (64 signature bytes). Use lowercase hex for all digests and signatures. Sort the array by strictly increasing key ID. Every supplied signature must verify.

### Operator decisions

Use the current `HEAD` at each step. Do not run these as a batch.

```sh
"$REVIEW" "$DIR" "$HEAD" "$ID" prove "$INPUT/proof.json"
```

Check for `verified`. An invalid signature leaves the challenge pending. An expired pending challenge can be replaced with another `challenge` command using the latest head and the same original root. Maintain a single history. After 32 challenges per ID, stop for recovery review. The journal reserves space for verification, grant and revocation even at this limit.

After explicit maintainer authorization, use the SHA-256 of the retained grant record as `GRANT`. Include the identity, origin, ID, initial fingerprint, predecessor, preview scope and deadline in that evidence. Set `UNTIL` to an exclusive UTC Unix second at most 30 days away and no later than root expiry.

```sh
"$REVIEW" "$DIR" "$HEAD" "$ID" grant "$UNTIL" "$GRANT"
```

Check current status before relying on a decision. Only `granted` permits further **preview review**. A successful read can also report `pending`, `verified`, `expired` or `revoked`. Verify the exact identity, pin, evidence and deadline every time.

```sh
"$REVIEW" "$DIR" "$HEAD" "$ID" status
```

With a separately approved revocation record use its digest as `REVOCATION`. This permanently closes a verified or granted application. It cannot reassign an ID, reach installed clients or withdraw published bytes.

```sh
"$REVIEW" "$DIR" "$HEAD" "$ID" revoke "$REVOCATION"
```

Each update creates one new numbered record under the writer lock. A stale head, conflicting update, unknown file, partial record or broken chain stops review. If a write or receipt is uncertain, suspend decisions. Preserve the entire directory, including `review.lock`. Compare the records and digests with independent operator evidence before recovery. Never reset the directory, trust a digest taken only from the directory or substitute an earlier copy. An operator who loses both the journal and the latest independent receipt cannot prove current authorization. Root changes, later grants and distributing revocations remain deferred under [#1447](https://github.com/wjhuang88/talos/issues/1447).

## Repeat host checks from public previews

The [I403 maintainer check](../../scripts/validate_released_languages.sh) uses only the Talos checkout and the [ten public files](https://github.com/wjhuang88/talos-plugins/blob/ef1a2b454adc4f75ae1180ba837c9941e0781192/docs/releases/language-0.3.0.md#published-files). It exercises the host under test even if the original CI build has expired. It works with the entire `plugins/` directory absent.

1. Before **each** run, independently confirm both initial root fingerprints and both [current grants](#operator-decisions) for `wjhuang88`. Check for withdrawals, superseding metadata or new release instructions. Verify the immutable GitHub previews, their tags and all five attachments per release against the linked record. Stop if either review is missing, uncertain, revoked or stale. The offline check compares the pinned public bytes. It cannot query the private decision journal, authenticate a GitHub release ID from a file or detect an early withdrawal.
2. In an operator-controlled local directory put just the [Rust 490553890](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-rust-v0.3.0) files under `rust/` and the [Python 490556453](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-python-v0.3.0) files under `python/`. Each contains `1.root.json`, `timestamp.json`, `1.snapshot.json`, `1.targets.json` and the digest-prefixed `.tbnd`. Preserve the exact filenames and bytes. Exclude generated source archives. Use an absolute path without links, including its ancestors. Keep inputs read-only and stop concurrent writers.
3. Use a trusted Unix build machine and clock, Bash, the pinned Rust toolchain, cached locked dependencies, a writable build target and a trusted local temporary parent outside the inputs. The test uses Unix link counts and `timeout` or `gtimeout` with `-k` to enforce the review deadline. Allow at most an hour per stage, including compilation. The wrapper sets a temporary home and keeps the build tool caches separate. These are test prerequisites only. Missing tools or cached dependencies fail the check. Disconnect the network and run from the Talos checkout.

```sh
bash scripts/validate_released_languages.sh --reviewed-previews /absolute/pair
```

The flag confirms the preceding operator review for this invocation. The test uses the [pinned inputs](../../crates/talos-plugin/examples/verify_released_languages.rs) for Rust and Python 0.3.0. It checks both signatures and TBND identities before installing either in a private disposable store. Installation leaves both inactive. Separate test choices exercise deferred symbol queries, revocation and independent stop. The [six host checks](../../scripts/validate_language_consumers.sh) then use transient schema 1 directories made from the same verified modules and fixed test descriptors. Only the signed TBND files are distributed.

Require a zero exit and the final six-check confirmation. Keep approval values and local paths out of reports. A missing result, timeout or failed check stops acceptance. Use a fresh private run after correcting the cause. After an interrupted run check the temporary parent for an abandoned `talos-released.*` directory and verify ownership before cleaning it. Stop before **2027-01-19 14:10:00 UTC**, even though the original metadata lasts another 19 seconds. Replacing a pin, release or deadline requires [fresh review](../decisions/151-released-language-check.md). The [plugin repository](https://github.com/wjhuang88/talos-plugins) owns the producer and CI after the [direct download migration](../decisions/153-direct-releases.md).

## Prepare a private rehearsal

Build from the Talos checkout with `cargo build --locked -p talos-cli`. Run the resulting `target/debug/talos` executable. The examples use Bash. On Windows use the matching executable and absolute local drive paths. Check the system clock before starting.

Obtain a signed repository and authenticate the SHA-256 fingerprint of its initial root through an independent trusted channel. Never derive the trust choice from the downloaded directory, TBND file or a file next to them. Anyone who chooses the root can choose the publisher.

For an isolated test only, use the [TBND producer at 6be78797](https://github.com/wjhuang88/talos-plugins/blob/6be7879737da62fc6743b17159b10293dced8171/README.md#generate-a-signed-test-repository) or its matching `language-signed-candidate` CI artifact. Record the producer revision and fingerprint printed by the trusted run. Extract only the CI wrapper. Keep the four files under `metadata/` and both hash-prefixed `.tbnd` files under `targets/`. Each signing run uses a new disposable root and expires after seven days. Use a separate empty store for each rehearsal. Never use these roots for production.

The default store is `~/.talos/bundles`. An explicit `--root` selects an isolated private directory. Use separate local paths without links, reparse points or parent traversal. On Unix use mode 0700 for an existing store. On Windows use a private user directory with restricted inherited ACLs. Use local filesystems supporting advisory locks and atomic rename. Keep the parent directories under your control. No project configuration is consulted.

## Verify and install

Set `SOURCE` to the absolute signed repository path, `STORE` to a fresh absolute destination, and `PIN` to the independently obtained 64 lowercase hexadecimal digits. Use the same source, pin and store throughout.

```bash
TALOS=./target/debug/talos
args=(talos-languages --source "$SOURCE" --root "$STORE" --root-sha256 "$PIN")
"$TALOS" bundle verify "${args[@]}" --version 0.2.0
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
"$TALOS" bundle install "${args[@]}" --version 0.2.0 --approve "$APPROVAL"
"$TALOS" bundle status talos-languages --root "$STORE"
```

Without `--approve`, install and rollback show read-only metadata previews. They do not check candidate bytes at that stage. A non-null `blocked` field means the selection cannot be changed. Only approve such a preview to retain the listed verified trust progress. That command returns an error for the requested selection. A wrong or outdated approval fails before applying it. A consented operation takes a per-Bundle lock, checks the preview again and saves each authenticated update before validating the requested TBND file. If validation fails, the previous selection remains in place. Newer revocations and version constraints can still take effect.

## Refresh an installed language

Use `bundle refresh` in v0.12.0-preview.5. When a publisher renews or withdraws a language, set `RELEASE` to the exact three-part version of the [GitHub Release](LANGUAGE-DOWNLOAD.md#use-github-releases) that carries the signed index. Your installed version can differ. Set `PIN` to the independently authenticated initial root fingerprint used for this installation. Keep it across root rotations. Use your absolute private `STORE` or omit `--root` throughout for the default. The initial [0.3.0 developer previews](LANGUAGE-DOWNLOAD.md#use-github-releases) have separate pins. v0.12.0-preview.2 requires an offline snapshot for a same-version renewal or withdrawal under a different tag.

```bash
talos bundle refresh rust --source github --release "$RELEASE" --root-sha256 "$PIN" --root "$STORE"
```

Substitute `python` and its own release and pin to refresh Python. The command checks the existing selection and local file first. A missing or removed package, a removal marker or a different initial pin stops the request before network access. A disabled package stays disabled. Talos retrieves only the numbered roots, timestamp, snapshot and targets metadata. It handles the validated GitHub asset redirect for each file. This first command writes nothing.

Review the exact release URL, private destination, ID, initial fingerprint, prior selection and trust digest, exclusion, verified roles, signers and earliest expiry. Compare `prior_eligibility` and `eligibility`. A signed empty index or a change in the signed identity of your version means `withdrawn`. The next managed use will be denied. A renewal can make a saved choice usable again on a later launch, subject to policy. A retired session stays retired.

To accept this effect, set `APPROVAL` to the reviewed refresh digest. An installation or session approval cannot authorize this operation.

```bash
talos bundle refresh rust --source github --release "$RELEASE" --root-sha256 "$PIN" --root "$STORE" --approve "$APPROVAL"
talos bundle status talos-language-rust --root "$STORE"
```

The command verifies the offer again before and under the installation lock. Success returns the reviewed evidence in `refreshed`, including a withdrawal when no versions remain. Only trusted metadata advances. The selected and retained files, policy and saved choices stay in place. The command never runs the guest. Use `bundle list` to check local restrictions.

After interruption, inspect offline status. A verified prefix can survive a failed write. Repeat the preview and review the new digest. Preserve the latest trust record even if eligibility is incomplete. Never copy an older trust file back into the store.

## Upgrade and roll back

A Bundle ID can retain up to 64 version directories. This includes directories that contain only receipts after uninstall. Talos refuses a new 65th directory during preview and checks capacity again under the installation lock. At the limit you can still reinstall matching versions or roll back when eligible. Follow [history recovery](LOCAL-BUNDLES.md#when-the-version-history-is-full) if an older host exceeded the limit.

Repeat verification for the synthetic 0.2.1 candidate. After reviewing the new digest, set `UPGRADE_APPROVAL` and install. Reinstalling identical bytes preserves the prior release. Normal installation refuses a downgrade.

```bash
"$TALOS" bundle verify "${args[@]}" --version 0.2.1
"$TALOS" bundle install "${args[@]}" --version 0.2.1 --approve "$UPGRADE_APPROVAL"
"$TALOS" bundle rollback "${args[@]}"
```

Check that the proposed selection is the retained 0.2.0. Set `ROLLBACK_APPROVAL` to the reviewed rollback digest.

```bash
"$TALOS" bundle rollback "${args[@]}" --approve "$ROLLBACK_APPROVAL"
"$TALOS" bundle status talos-languages --root "$STORE"
```

Rollback verifies the retained local TBND file against fresh signed metadata. It consumes the previous selection and keeps the trust versions. Installed bytes remain on disk. Never edit the selection, replace an immutable version or reset trust to recover from a failed request.

### Remove installed files

Use [`bundle uninstall`](LOCAL-BUNDLES.md#uninstall-one-bundle) to review and confirm removal of the managed TBND files for one ID. Close older hosts first. Active references to any version block removal. Talos retains the trust chain's latest state and immutable receipts. It records the last selection as the minimum version for a fresh install. An explicit reinstall verifies fresh metadata, restores only matching bytes and preserves policy. Rollback becomes available again after a subsequent upgrade. Finish [removal recovery](LOCAL-BUNDLES.md#recover-an-interrupted-uninstall) before using an older reader.

## Interpret status and recover

For an active selection, status checks the local TBND file and the stored evidence at the displayed UTC time. It cannot learn about an update absent from both the local evidence and supplied repository. Inspection alone records no revocations.

| Eligibility | Meaning and next action |
|---|---|
| `removed` | The operator deselected the package. Check the uninstall preview for any remaining payloads and inspect the exclusion separately. |
| `unselected` | No committed selection. Trust may already have advanced. Inspect the recorded root before retrying. |
| `eligible` | The selected TBND file matches the locally known, unexpired signed record. Only supported languages can be chosen separately for a session. |
| `withdrawn` | Current metadata omits or no longer matches this release. Select an eligible upgrade. |
| `expired` | Check the clock and obtain renewed metadata under the trusted chain. |
| `incomplete` | An update stopped before the full chain was verified or the evidence is inconsistent. Obtain a complete current copy. |

Use an empty directory for a first installation. Talos checks the per-Bundle directory before accepting approval and again under the lock. Until a verified `trust.json` exists, the only recognized entries are the empty installer lock and an interrupted initialization file named for the digest of the exact first trust record. Talos can resume a matching prefix. Unexpected contents block installation and are left in place. Preserve them for inspection.

After an interrupted installation, run status, verify the request again and review a fresh approval. The next approved installer removes its reserved staging files and reuses a matching complete version. Leave `discovery.pending` alone and follow [policy recovery](LOCAL-BUNDLES.md#recover-an-interrupted-edit) separately. Corrupt storage or a conflicting identity fails closed. Preserve the store for diagnosis. Use the existing explicit directory workflow if needed. A mirror change requires fresh approval and the same root binding.

For a missing or conflicting root, retrieve the contiguous versioned history from a trusted publisher. A single request can advance by 32 roots. If more remain, inspect the verified prefix and explicitly approve that progress, then start again from the newly recorded root. Never skip intermediate versions. Ordinary renewal keeps rollback protection. Authorized replacement of timestamp or snapshot keys invalidates the old online chain until all roles verify again.

The operation has a 30-second cooperative deadline. A blocked filesystem call may take longer. For lock contention let the other writer finish, then inspect current state. Process interruption is covered by the recovery protocol. Hardware failure and filesystem loss require separate recovery evidence.
