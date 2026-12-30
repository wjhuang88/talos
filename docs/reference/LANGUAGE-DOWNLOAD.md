# Download one language on demand

## Add a GitHub Release

The [standalone CLI built from current source](LANGUAGE-PROVIDER-DISTRIBUTION.md#native-compatibility) starts with no built-in grammars by default. Install the languages you use for code highlighting and symbol queries. Run `talos diagnostics languages` and check the Download ID column. For example, `language.cpp` should name `talos-language-cpp`.

[Talos v0.12.0-preview.5](https://github.com/wjhuang88/talos/releases/tag/v0.12.0-preview.5) includes native grammars for the languages in the table and offers only the Rust and Python 0.3.0 previews for direct installation. Use the current source build for [0.3.2 and offline rollback](#update-or-roll-back-rust-and-python).

Each online `add` downloads one portable package. No model setup is necessary.
[Compare the disk cost](LANGUAGE-PROVIDER-DISTRIBUTION.md#compare-installed-sizes) of individual packages and native builds before choosing.

```sh
talos bundle add cpp
talos bundle list
```

Use the exact lowercase name in the command. Choose `cpp` for C++ and `c-sharp` for C#. In a C++ project with `.h` files, install C too. Each extension uses just one language.

| Command | Release | Files | Download bytes |
|---|---|---|---:|
| `talos bundle add rust` | [Rust 0.3.2](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-rust-v0.3.2) | `.rs` | 535,922 |
| `talos bundle add python` | [Python 0.3.2](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-python-v0.3.2) | `.py` | 430,942 |
| `talos bundle add go` | [Go 0.1.0](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-go-v0.1.0) | `.go` | 390,781 |
| `talos bundle add c` | [C 0.1.0](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-c-v0.1.0) | `.c`, `.h` | 413,979 |
| `talos bundle add cpp` | [C++ 0.1.0](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-cpp-v0.1.0) | `.cc`, `.cpp`, `.cxx`, `.hpp` | 649,564 |
| `talos bundle add java` | [Java 0.1.0](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-java-v0.1.0) | `.java` | 401,554 |
| `talos bundle add kotlin` | [Kotlin 0.1.0](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-kotlin-v0.1.0) | `.kt`, `.kts` | 611,286 |
| `talos bundle add c-sharp` | [C# 0.1.0](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-c-sharp-v0.1.0) | `.cs` | 571,686 |
| `talos bundle add dart` | [Dart 0.1.0](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-dart-v0.1.0) | `.dart` | 446,531 |
| `talos bundle add swift` | [Swift 0.1.0](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-swift-v0.1.0) | `.swift` | 588,516 |
| `talos bundle add bash` | [Bash 0.1.0](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-bash-v0.1.0) | `.bash`, `.sh`, `.zsh` | 516,212 |
| `talos bundle add powershell` | [PowerShell 0.1.0](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-powershell-v0.1.0) | `.ps1` | 436,449 |
| `talos bundle add lua` | [Lua 0.1.0](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-lua-v0.1.0) | `.lua` | 371,720 |
| `talos bundle add php` | [PHP 0.1.0](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-php-v0.1.0) | `.php` | 445,063 |
| `talos bundle add ruby` | [Ruby 0.1.0](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-ruby-v0.1.0) | `.rb` | 486,627 |
| `talos bundle add json` | [JSON 0.1.0](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-json-v0.1.0) | `.json` | 361,877 |
| `talos bundle add toml` | [TOML 0.1.0](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-toml-v0.1.0) | `.toml` | 366,731 |
| `talos bundle add sql` | [SQL 0.1.0](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-sql-v0.1.0) | `.sql` | 882,688 |
| `talos bundle add html` | [HTML 0.1.0](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-html-v0.1.0) | `.html` | 366,437 |
| `talos bundle add css` | [CSS 0.1.0](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-css-v0.1.0) | `.css` | 377,761 |
| `talos bundle add markdown` | [Markdown 0.1.0](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-markdown-v0.1.0) | `.md` | 409,293 |
| `talos bundle add javascript` | [JavaScript 0.1.0](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-javascript-v0.1.0) | `.js`, `.jsx`, `.mjs` | 403,965 |
| `talos bundle add typescript` | [TypeScript 0.1.0](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-typescript-v0.1.0) | `.ts`, `.tsx` | 478,895 |

For a project with both `.tsx` and `.js` files, install **both** TypeScript and JavaScript. In the TUI, use `/language typescript` and `/language javascript`. Label code fences `typescript` or `javascript`. Short labels such as `ts`, `tsx`, `js`, `jsx` and `mjs` stay plain.

Use `markdown` for installation, `/language markdown` in the TUI and `markdown` on a code fence. Files ending in `.md` use Markdown. A fence labeled `md` stays plain. Installing HTML or Markdown does not install the languages inside it. See [query and highlighting limits](LANGUAGE-PROVIDER-DISTRIBUTION.md#limits-of-the-direct-packages).

For shell scripts, use `bash` for installation, `/language bash` in the TUI and `bash` on a code fence. The file extensions `.sh` and `.zsh` select Bash analysis. Fences labeled `sh` or `zsh` stay plain. Installing a language package never runs a script or grants permission to execute commands.

For Rust and Python, use `/language rust` and `/language python` in the TUI. Label code fences `rust` or `python`. The short labels `rs` and `py` stay plain.

**No publisher verification.** Use direct releases only if you trust the delivery source and control the local profile. A selected WASM guest can process matching source across projects. It has no host imports. Tool permissions still apply. The direct path has no signed expiry, withdrawal check or automatic update.

Talos uses HTTPS and allows one bounded GitHub asset redirect. It checks the pinned length and SHA-256 digest of the entire package before unpacking it. It checks the package identity, version, ABI, contents and pinned WASM module length and digest before replacing one file atomically. A failed transfer, cancellation before replacement or a failed check preserves the previous file.

Start a new CLI or TUI session. Talos reads the files offline and initializes each guest on its first matching call. Inspect the session with `/plugins`. Existing sessions keep their checked bytes. See [local management](LOCAL-BUNDLES.md#direct-language-downloads) for priorities, exclusions and removal.

## Restore a package offline

Keep a separate copy of `~/.talos/release-languages/<id>.tbnd` before removal or moving to an offline machine. You can also save the matching asset from the [Rust and Python table](#update-or-roll-back-rust-and-python) or the [0.1.0 release list](https://github.com/wjhuang88/talos-plugins/blob/7535cd755d30e9a9dadf748322750de5853f81f0/docs/releases/languages-0.1.0.json). The list gives each archive URL and the sizes and SHA-256 digests of both the archive and its WASM module. Keep a private regular file without symbolic or hard links. On Unix, prevent other users from writing it. Use stable paths in directories you control.

```sh
talos bundle add cpp --from-file /path/to/cpp.tbnd
talos bundle list
```

Check that `cpp` is valid and enabled under `direct_languages`, then restart. Substitute the exact ID and file for another language. Recovery checks the pinned archive and local exclusions. It never fetches a replacement.
To check all 23 current packages in a disposable profile, follow the
[offline host check](LANGUAGE-PROVIDER-DISTRIBUTION.md#check-offline-copies).

To stop using C++, close affected sessions, run `talos bundle remove cpp` and restart. A standard build still recognizes the file extension. It shows plain text and reports missing analysis when no provider is available. The 0.1.0 guests accept at most 256 KiB per call. Use a [native compatibility build](LANGUAGE-PROVIDER-DISTRIBUTION.md#native-compatibility) for larger files. Older binaries ignore unfamiliar packages. Upgrading again can reactivate the files unless you removed them or opted out.

## Update or roll back Rust and Python

If you relied on built-in Rust or Python, run `talos bundle add rust` or `talos bundle add python` and start a new session. Each command replaces only that language’s direct file. You can also keep either [native grammar](LANGUAGE-PROVIDER-DISTRIBUTION.md#native-compatibility) by building with `builtin-rust` or `builtin-python`. Use the [private TUI](#ask-in-the-tui) for a first installation. A session with a bound provider shows its status. Use the CLI to replace it.

| Language | Current archive | Original preview | Bytes per version |
|---|---|---|---:|
| `rust` | [0.3.2](https://github.com/wjhuang88/talos-plugins/releases/download/bundle-talos-language-rust-v0.3.2/e92bb289b152ca83adb4cc36d50564aacb7f1a882fcd257b0252679dc6050d47.talos-language-rust-0.3.2-portable.tbnd) | [0.3.0](https://github.com/wjhuang88/talos-plugins/releases/download/bundle-talos-language-rust-v0.3.0/c1c3d33fd89709ded2a67e18caf2bff66b175f92565afb18e58c6dac91e28210.talos-language-rust-0.3.0-portable.tbnd) | 535,922 |
| `python` | [0.3.2](https://github.com/wjhuang88/talos-plugins/releases/download/bundle-talos-language-python-v0.3.2/8c92eaaaf6636b1a3062709af1c82d11f43a0ae9bfa1be334837523bf7189933.talos-language-python-0.3.2-portable.tbnd) | [0.3.0](https://github.com/wjhuang88/talos-plugins/releases/download/bundle-talos-language-python-v0.3.0/fb58f4a4f41b1cdb7b45379abe00cfcd1ad79979577e21f7a0a074a67d9ef645.talos-language-python-0.3.0-portable.tbnd) | 430,942 |

**Save a copy before updating.** Both versions of each language have the same file length and WASM module. The complete archive digests differ. Check the [0.3.2 manifest](https://github.com/wjhuang88/talos-plugins/blob/10127a8a533fd6d86bf5ecf0a44cc06b5a159bc7/docs/releases/languages-0.3.2.json) and [0.3.0 record](https://github.com/wjhuang88/talos-plugins/blob/5cb96f91d93e603fd84ef476d44d6262049ab121/docs/releases/language-0.3.0.md#published-files). A CLI upgrade leaves saved files alone. A 0.3.0 file already in the profile keeps its original structural checks. A different valid guest could run if someone changes that profile. The installer accepts only the exact public archives above.

To restore either version offline, use the corresponding file. These examples roll back Rust and install the current Python release independently.

```sh
talos bundle add rust --from-file /path/to/rust-0.3.0.tbnd
talos bundle add python --from-file /path/to/python-0.3.2.tbnd
talos bundle list
```

Check the actual version in `direct_languages` and restart. **Before switching to a CLI that only accepts 0.3.0**, use the current CLI to restore each original preview or remove the direct file with `talos bundle remove rust` or `talos bundle remove python`. A preview-only reader rejects 0.3.2 and leaves the file in place. A broken direct file also blocks the same language’s saved signed choice. Removing the file can expose that choice again. See [local management](LOCAL-BUNDLES.md#direct-language-downloads).

The [signed download](#earlier-signed-downloads) still uses 0.3.0. Neither installing 0.3.2 nor restoring a file with `--from-file` changes signed selections or publisher trust.

## Restore Go offline

Follow the [offline procedure](#restore-a-package-offline) with `go.tbnd` or the [exact portable asset](https://github.com/wjhuang88/talos-plugins/releases/download/bundle-talos-language-go-v0.1.0/da56be8159a8bdb2d9bc273544754336ab37d5d48685703b75f3e3f08c78b4f2.talos-language-go-0.1.0-portable.tbnd).

```sh
talos bundle add go --from-file /path/to/go.tbnd
talos bundle list
```

| [Pinned release](https://github.com/wjhuang88/talos-plugins/blob/7535cd755d30e9a9dadf748322750de5853f81f0/docs/releases/languages-0.1.0.json) | Bytes | SHA-256 |
|---|---:|---|
| Portable archive | 390,781 | `da56be8159a8bdb2d9bc273544754336ab37d5d48685703b75f3e3f08c78b4f2` |
| ABI 2 module | 1,396,676 | `55cbead158c7034fbcbb0cfec853ca59668119f901b6146c6d7ebd9f1c96ac6d` |

To undo the Go selection, run `talos bundle remove go` and restart. See [Go builds](LANGUAGE-PROVIDER-DISTRIBUTION.md#go-builds).

## Earlier signed downloads

Talos v0.12.0-preview.2 through v0.12.0-preview.5 can retrieve one signed, portable language package over HTTPS before you set up a model. You choose the language and review the exact offer. Installation never enables a plugin, runs a guest, changes a permission or selects a language for a session. Normal startup, help and the SDK do not download these files.

The [GitHub Releases route](#use-github-releases) supports the two 0.3.0 developer previews. The installed publisher list is empty. Authenticate the publisher and initial root independently and use a separate private preview store. The [producer’s CI files](https://github.com/wjhuang88/talos-plugins/blob/41d9ac7cee3fe34f26836d36205d5e02992ebac6/README.md#generate-a-signed-test-repository) use disposable roots. Never use those roots for published packages. v0.11.7 predates the download command.

Use [local discovery](LOCAL-BUNDLES.md) to inspect selections, exclusions and conflicts after restart. Run `talos bundle list` without model setup or a network connection.

## Ask in the TUI

Enter `/language` followed by a download name, for example `/language bash`, `/language cpp` or `/language rust`. You can also select `/language` from the slash menu. The private panel shows the provider bound to the session and the package in the current store. Press Esc to close it. Opening the panel stays offline.

With no bound provider and a clean default store, the panel can offer a direct GitHub Release. Without a built-in grammar, the panel shows the offer directly. With a built-in, press **E** to view the offer. Check the version, release URL and warning about publisher verification. Read the whole page and type the displayed six digits followed by Enter to install for **future sessions**. Press Esc to skip. Add `retry` to revisit a skipped offer, for example `/language cpp retry`. On a small terminal, use Page Down and Page Up. A late cancellation cannot undo a completed replacement.

### Signed catalog

This build has no approved publisher in the signed catalog. The [manual signed command below](#choose-the-package) remains available if you independently know the repository and root. A failed signed request never retries as a direct download.

A provider under a different package name can serve the requested language. If that provider stops, inspect `/plugins` and start a new session. If the package is already installed, [review it for a new session](LOCAL-BUNDLES.md#choose-an-installed-language). A disabled, removed, damaged, expired, withdrawn or conflicting package requires local review. A missing grammar or an empty symbol result alone cannot trigger a download.

The following choices require an approved record in the host and a clean absence in the store. They are exercised with isolated test publishers.

1. If the build includes the grammar, keep it or press **E** to consider an external package. Check the publisher, package ID, version and sites. Press **M** to put the alternate first, for example a regional site. Stay offline by pressing **Esc**. Use `/language rust retry` or `/language python retry` to revisit a skipped choice in this session.
2. To review online, read the entire page, type its six digits, then press Enter after they appear. Use Page Down and Page Up on small displays. This authorizes metadata requests only. **D** instead previews a persistent [disable decision](LOCAL-BUNDLES.md#record-exclusions) with its own confirmation. Check the warning about older clients before changing policy.
3. Check the signed version, portable ABI, publisher, sites, destination, new trust, expiry, cache status, size and hashes. A new code confirms installation. The result identifies the supplying site. The package stays inactive. The panel rejects pasted approvals. If the session changes, the terminal loses focus or a tool needs approval, the panel cancels the request and discards the preview. Press Esc to dismiss the interruption. Until then, typing cannot answer a tool prompt or enter chat.
4. Esc cancels pending work. A completed installation remains on disk. Check `talos bundle status` for the ID after an interruption. Authenticated trust can survive a failed transfer. Use the manual procedure below to resume from that state with a fresh preview.

In v0.12.0-preview.5, the GitHub address in the panel can end in `-v0.3.1/` while the package line says `0.3.0`. For example, the publisher may have renewed the index in release 0.3.1. Only the exact 0.3.0 package in the approved record can be installed. The panel checks the same release again when you confirm. It stops if the package is missing or withdrawn and never searches other tags. A GitHub source has no alternate. The [manual command](#use-github-releases) requires an explicit `--release` for different versions.

The host uses Rust libraries for transport, verification and installation. No Python interpreter, Node.js, shell command or external unpacker is required. Keep the operating system's CA certificates available for HTTPS. On Linux, v0.12.0-preview.2 can also fail during model client startup without those certificates, even with a loopback provider. Ordinary startup, highlighting, symbol searches, `/plugins` and noninteractive runs never ask for these choices.

## Choose the package

The signed commands below accept only Rust and Python. The 0.1.0 and 0.3.2 releases use the [direct path](#add-a-github-release).

| Argument | Bundle and sole guest ID | Required capability | Portable developer preview |
|---|---|---|---|
| `rust` | `talos-language-rust` | `language.rust` | 0.3.0 |
| `python` | `talos-language-python` | `language.python` | 0.3.0 |

Each language has its own signed repository, initial root and version history. Obtain the lowercase SHA-256 of its first root from a separate trusted channel. Confirm the publisher, ID and pin together. The chosen root determines which publisher you trust. Neither the URL nor a familiar package ID establishes official ownership. Never use a CI test root for production.

## Preview and approve

Use the [prebuilt CLI](https://github.com/wjhuang88/talos/releases/tag/v0.12.0-preview.5) or build with `cargo build --locked -p talos-cli`. These Bash examples use a private test directory. Set `BASE` to the direct HTTPS base of the Rust repository, `PIN` to its independently authenticated root fingerprint and `STORE` to an absolute private local path. The default without `--root` is `~/.talos/bundles`. Follow the [private store requirements](OFFLINE-BUNDLES.md#prepare-a-private-rehearsal).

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

## Use GitHub Releases

For the first developer previews use `VERSION=0.3.0`. Use the same private `STORE` and review procedure as above. Set `TALOS` to the released executable or your source build. Confirm the full initial root fingerprint for **one language** through a separate authenticated channel before setting `PIN`. The release site alone cannot establish trust.

| Preview | Portable TBND bytes | TBND SHA-256 |
|---|---:|---|
| [Rust](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-rust-v0.3.0) | 535922 | `c1c3d33fd89709ded2a67e18caf2bff66b175f92565afb18e58c6dac91e28210` |
| [Python](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-python-v0.3.0) | 430942 | `fb58f4a4f41b1cdb7b45379abe00cfcd1ad79979577e21f7a0a074a67d9ef645` |

These snapshots were published on 2026-12-21. Check for withdrawal or renewal before installing. The signed metadata expires at **2027-01-19 14:10:19 UTC**. An offline client can miss a withdrawal until expiry. Preview signing uses a single workstation. Losing it or its credential store could prevent renewal. Stop on expired or withdrawn metadata and check the publisher’s [recovery procedure](https://github.com/wjhuang88/talos-plugins/blob/41d9ac7cee3fe34f26836d36205d5e02992ebac6/docs/releases/README.md#developer-previews).

```bash
args=(rust --version "$VERSION" --source github --root-sha256 "$PIN" --root "$STORE")
"$TALOS" bundle download "${args[@]}"
```

Check that the preview names `https://github.com/wjhuang88/talos-plugins/releases/download/bundle-talos-language-rust-v<VERSION>/` with the exact version substituted. You may supply that base directly. For Python, use `python`, its own pin and version, and expect `bundle-talos-language-python-v<VERSION>`. Neither a moving `latest` alias nor a mirror is accepted. The repository address grants no publisher trust. After reviewing the offer, follow the [approval steps](#preview-and-approve) with the same arguments.

A publisher can renew the signed index in a new release while keeping an earlier package. With v0.12.0-preview.5, choose the current release separately. For example, if the 0.3.1 index still lists 0.3.0, use the following preview instead.

```bash
args=(rust --source github --release 0.3.1 --version 0.3.0 --root-sha256 "$PIN" --root "$STORE")
"$TALOS" bundle download "${args[@]}"
```

Check that `preview.source` ends in `bundle-talos-language-rust-v0.3.1/` and `preview.download.file` names the hash-prefixed `talos-language-rust-0.3.0-portable.tbnd`. Obtain the current release and root fingerprint independently. An empty store has no history to distinguish an older, unexpired signed index from the current one. The host never chooses a replacement for a withdrawn version. A blocked preview can authorize trust progress alone.

Use exact `X.Y.Z` numbers. The optional `--release` requires `--source github` without a mirror. Omitting it, specifying a GitHub URL directly or using v0.12.0-preview.2 requires the tag version to match the package version. With any of these previews you can also [install from a restored signed repository offline](OFFLINE-BUNDLES.md#verify-and-install).

After reviewing the complete preview, set `APPROVAL` to its digest and repeat the command with the same arguments. Changing the release or the package version requires a new approval.

```bash
"$TALOS" bundle download "${args[@]}" --approve "$APPROVAL"
"$TALOS" bundle status talos-language-rust --root "$STORE"
```

Talos requests [flat attachments](https://github.com/wjhuang88/talos-plugins/blob/8ed4f6087627e4bf57ad996809bb92d5a633b4d2/docs/decisions/008-github-releases.md#file-mapping) by name. It handles one validated HTTP 302 per file to `release-assets.githubusercontent.com` automatically. The temporary URL stays out of the preview and receipt. Only GitHub itself can report a missing next root. If the route changes, stop and use [signed offline installation](OFFLINE-BUNDLES.md) with the matching repository. Keep the original pin and trust history.

For a single source, `selection.json` records the release approved for this selection. On a cache hit Talos verifies the existing bytes and leaves `versions/<version>/receipt.json` unchanged. That receipt records the first installation of the version. A new selection can invalidate a saved choice even when the package bytes match.

For a renewal or withdrawal of an installed language, [refresh its signed index](OFFLINE-BUNDLES.md#refresh-an-installed-language) from the exact GitHub Release. This requires its own approval.

## Choose an alternate

For a direct regional download, set `BASE` to that repository and use the single-source commands above. To allow one switch during an outage, set `ALTERNATE` to a second HTTPS directory serving the same signed repository for the same language. For example, use a mainland site as `BASE` and a global copy as `ALTERNATE`, or reverse them. The CLI always starts with `--source`. Both addresses must be distinct after adding the trailing slash. Each site must meet the [hosting requirements](#serving-files).

```bash
pair=("${args[@]}" --mirror "$ALTERNATE")
"$TALOS" bundle download "${pair[@]}"
```

Review the new `preview`. Check `source`, `mirror.source` and the possible receipts in `proposed_selection` and `mirror.selection`. With `mirror.cached` set to true, both routes reuse the same local file after verification. The original source is retained and the alternate selection is null. A blocked preview permits trust changes alone. The approval domain is `talos.language-download.mirror.v1`. Adding, removing, editing or reordering the sites changes the approval, as does a change between fetching and reusing a file. The responding `metadata_source` appears outside the preview so a change in availability alone keeps the approval valid.

After reviewing this pair, set `PAIR_APPROVAL` manually to its displayed digest. Repeat the same command with that decision.

```bash
"$TALOS" bundle download "${pair[@]}" --approve "$PAIR_APPROVAL"
"$TALOS" bundle status talos-language-rust --root "$STORE"
```

The JSON result reports the installed ID in `selected_inactive`, the final `metadata_source` and the actual `target_source`. A cache hit reports `cache_reused: true` and a null target source. Reinstalling after uninstall can select a new supplier while preserving the original version receipt and the [removal exclusion](LOCAL-BUNDLES.md#record-exclusions).

Only a temporary DNS failure, refused connection, network timeout with time left or a valid HTTP 502, 503 or 504 can trigger the switch. The second site must reproduce the metadata already read during the current inspection, including any absent next root. An interrupted transfer restarts at byte zero. The client stays on that site for the rest of the command. A certificate error, redirect, missing required file, short response, signature or digest failure, conflicting metadata, cancellation or exhausted budget stops the command. If the first site is unreachable, signed freshness checks cannot tell you whether it has a newer release.

## Serving files

Use a direct HTTPS directory on the default port with a lowercase public DNS hostname and a simple path of ASCII letters, numbers, dots, hyphens and underscores separated by single slashes. The CLI supplies a trailing slash if missing. No user information, explicit port, IP literal, query, fragment, percent escapes, dot segments or redirects are allowed. Publish the [signed repository layout](../decisions/117-signed-offline-bundle-installation.md#signed-repository-profile) using [TBND target names and custom schema 2](../decisions/118-tbnd.md#signed-identity-and-migration). Preserve numbered roots. Return a complete 404 for the absent next root and complete 200 responses for required files. Disable content encoding. An HTML fallback for a missing root fails verification.

The command checks public addresses and TLS hostnames, uses no ambient proxy or credentials and sends only the requested repository paths. It does not send local paths, source text, project names or model credentials. DNS and connection setup each have a five-second limit within one 30-second cooperative deadline per invocation. A blocked local filesystem call can take longer. The client permits up to 64 historical roots including the first, 32 new roots per inspection, 1 MiB per metadata response, 16 MiB of metadata in total and 137 requests for one site including both checks and the single target. With an alternate, both sites share the same deadline and metadata budget, including bytes read before a timeout. Each primary request has at most half the remaining time. Replaying one inspection and restarting the file raises the request ceiling to 206. Each of at most two file attempts is bounded by the signed size of at most 128 MiB. Changing either site requires a new preview and the same initial pin. Use [offline installation](OFFLINE-BUNDLES.md) if direct access is unavailable.

For GitHub Releases, the 137 logical requests can each add one asset GET, for at most 274 GETs. Both origins share the same 30 seconds and byte limits. Each has independent public address and certificate checks. The GitHub route has no failover.

## Compatibility and recovery

Talos checks the selected package's [64 retained version directories](LOCAL-BUNDLES.md#when-the-version-history-is-full) before requesting repository metadata for a new installation. If another installer takes the last slot during review, the approved request stops on recheck. A full history for one language leaves the other language independent. An eligible [metadata refresh](OFFLINE-BUNDLES.md#refresh-an-installed-language) can still record a withdrawal.

Use Ctrl+C to cancel. After interruption, failed admission or contention, inspect status, wait for any competing writer to finish and preview again. A failed selection preserves the previous version and any authenticated trust progress. The next approved writer can reuse a fully verified version. Keep the store intact. Never delete its trust history or replace an immutable file.

Trust records stay at schema 2. Local receipts use schema 2 with an absolute `source` path. HTTPS receipts use schema 3 with a canonical `https_source` and no local source field. A selection uses schema 3 while either slot contains an HTTPS receipt. Both forms can coexist. Existing version files and receipts stay immutable. Old clients reject the new record shape. Keep a dual-reader build and use its offline commands to stop online retrieval without losing history.

For [offline rollback](OFFLINE-BUNDLES.md#upgrade-and-roll-back), supply a separate local copy of the matching signed repository metadata, its original pin, store and ID. Use the exact reviewed rollback approval. This consumes the previous slot and rechecks its stored file. It leaves the other language and trust floors intact. A normal operation with only local slots writes schema 2 again. Retained HTTPS receipts still require the dual reader.
