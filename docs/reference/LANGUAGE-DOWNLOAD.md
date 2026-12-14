# Download one language on demand

A source build of Talos can retrieve one signed, portable language package over HTTPS before you set up a model. You choose the language and review the exact offer. Installation never enables a plugin, runs a guest, changes a permission or selects a language for a session. Normal startup, help and the SDK do not download these files.

The published v0.11.7 binary predates this command. This candidate has no built-in production root or official download endpoint. The [independent producer](https://github.com/wjhuang88/talos-plugins/blob/3ea1bc614da455b9dce06159c68f9f0a60c232d5/README.md#generate-a-signed-test-repository) creates short-lived signed test repositories. Its CI artifact wrapper is for manual extraction. A release page, a redirect or a URL for a single file cannot serve as a repository base.

Use [local discovery](LOCAL-BUNDLES.md) to inspect selections, exclusions and conflicts after restart. Run `talos bundle list` without model setup or a network connection.

## Choose the package

| Argument | Bundle and sole guest ID | Required capability | Portable test release |
|---|---|---|---|
| `rust` | `talos-language-rust` | `language.rust` | 0.3.0 |
| `python` | `talos-language-python` | `language.python` | 0.3.0 |

Each language has its own signed repository, initial root and version history. Obtain the lowercase SHA-256 of its first root from a separate trusted channel. Confirm the publisher, ID and pin together. The chosen root determines which publisher you trust. Neither the URL nor a familiar package ID establishes official ownership. Never use a CI test root for production.

## Preview and approve

Build with `cargo build --locked -p talos-cli`. These Bash examples use a private test directory. Set `BASE` to the direct HTTPS base of the Rust repository, `PIN` to its independently authenticated root fingerprint and `STORE` to an absolute private local path. The default without `--root` is `~/.talos/bundles`. Follow the [private store requirements](OFFLINE-BUNDLES.md#prepare-a-private-rehearsal).

```bash
TALOS=./target/debug/talos
args=(rust --version 0.3.0 --source "$BASE" --root-sha256 "$PIN" --root "$STORE")
"$TALOS" bundle download "${args[@]}"
```

The first command contacts only the selected repository for signed metadata. It requests no TBND file and writes no installation state. Stop here to decline. Check the language, expected component, repository, destination, root, verified chain, signers, earliest expiry, previous state, proposed version, file, size and digest in `preview`. The value `archive_verified: false` is expected. The executable bytes have yet to be checked.

The online preview includes the consent domain `talos.language-download.v1`. You can [recompute its SHA-256](OFFLINE-BUNDLES.md#verify-and-install) over the sorted compact preview. After review, set `APPROVAL` manually to the displayed `approval_sha256`. Never pipe a generated digest into an install command. An approval for another language, local directory, mirror, version, operation or changed trust or selection state will fail.

```bash
"$TALOS" bundle download "${args[@]}" --approve "$APPROVAL"
"$TALOS" bundle status talos-language-rust --root "$STORE"
```

An approved command retrieves fresh metadata twice and compares both offers with the reviewed preview. With an existing lock file, the second check runs under the package lock. For a new store, both offers must match before Talos creates a lock file or directory. Talos then rechecks the local trust record, selection and initial directory under the lock. A competing installation can invalidate the approval. The host records authenticated trust changes before retrieving the single hash-prefixed target. It checks the signed size and SHA-256, the whole [TBND](../decisions/118-tbnd.md), exactly one ABI 2 WASM guest, license and third-party notices. An eligible, identical local file passes the same checks without another file request. No automatic update or activation follows. To install Python, repeat the review with `python`, its own base, version and pin. You may use the same store.

A non-null `blocked` means the requested selection cannot be made. You may explicitly accept the verified trust changes alone. The command then returns an error and never requests the file. A withdrawal can invalidate an existing selection even if a subsequent file transfer fails. Use offline status to inspect the result.

## Serving files

Use a direct HTTPS directory on the default port with a lowercase public DNS hostname and a simple path of ASCII letters, numbers, dots, hyphens and underscores separated by single slashes. The CLI supplies a trailing slash if missing. No user information, explicit port, IP literal, query, fragment, percent escapes, dot segments or redirects are allowed. Publish the [signed repository layout](../decisions/117-signed-offline-bundle-installation.md#signed-repository-profile) using [TBND target names and custom schema 2](../decisions/118-tbnd.md#signed-identity-and-migration). Preserve numbered roots. Return a complete 404 for the absent next root and complete 200 responses for required files. Disable content encoding. An HTML fallback for a missing root fails verification.

The command checks public addresses and TLS hostnames, uses no ambient proxy or credentials and sends only the requested repository paths. It does not send local paths, source text, project names or model credentials. DNS and connection setup each have a five-second limit within one 30-second cooperative deadline per invocation. A blocked local filesystem call can take longer. The client permits up to 64 historical roots including the first, 32 new roots per inspection, 1 MiB per metadata response, 16 MiB of metadata in total and 137 requests including both checks and the single target. The signed size can be at most 128 MiB. A mirror change requires a new preview and the same initial pin. Use [offline installation](OFFLINE-BUNDLES.md) if direct access is unavailable.

## Compatibility and recovery

Use Ctrl+C to cancel. After interruption, failed admission or contention, inspect status, wait for any competing writer to finish and preview again. A failed selection preserves the previous version and any authenticated trust progress. The next approved writer can reuse a fully verified version. Keep the store intact. Never delete its trust history or replace an immutable file.

Trust records stay at schema 2. Local receipts use schema 2 with an absolute `source` path. HTTPS receipts use schema 3 with a canonical `https_source` and no local source field. A selection uses schema 3 while either slot contains an HTTPS receipt. Both forms can coexist. Existing version files and receipts stay immutable. Old clients reject the new record shape. Keep a dual-reader build and use its offline commands to stop online retrieval without losing history.

For [offline rollback](OFFLINE-BUNDLES.md#upgrade-and-roll-back), supply a separate local copy of the matching signed repository metadata, its original pin, store and ID. Use the exact reviewed rollback approval. This consumes the previous slot and rechecks its stored file. It leaves the other language and trust floors intact. A normal operation with only local slots writes schema 2 again. Retained HTTPS receipts still require the dual reader.
