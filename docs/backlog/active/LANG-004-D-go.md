# LANG-004-D Use a separate Go language package

Status: Complete

Product Story · P1 · [LANG-004](LANG-004-language-provider-composition-migration-closure.md)
· [#616](https://github.com/wjhuang88/talos/issues/616) · [I425](../../iterations/I425-go.md)

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Closed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex / GPT-6 |
| Work Slice | LANG-004-D direct Go installation, recovery, partial directory results and standalone CLI grammar retirement |
| Claimed At | 2026-12-28 |
| Source Issue | #616 |
| Governance Claim PR | #1549 |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | The sole maintainer authorized the Go pilot. See the [independent Agent review](https://github.com/wjhuang88/talos/pull/1556#issuecomment-8143659368), [integration review](https://github.com/wjhuang88/talos/pull/1556#issuecomment-8144797802) and separate [delegated merge decision](https://github.com/wjhuang88/talos/pull/1556#issuecomment-8144985363). |
| Implementation PR | #1556 |
| Last Updated | 2026-12-28 |
| Handoff / Release Condition | Go delivery verified on main. Further grammar decisions stay with #616 and plugin #197. No Talos release. |

The claim and activation took effect when [#1549](https://github.com/wjhuang88/talos/pull/1549) merged into main.

## User outcome

A CLI or TUI user can choose the public Go package once, use it offline
and restore it from a verified copy. A mixed project retains useful
results when Go is missing. The standard CLI stops shipping its static Go
parser only after the installation and compatibility checks pass.

## Required Reads

- [Distribution decision](../../decisions/163-go-language-distribution.md),
  [direct delivery](../../decisions/153-direct-releases.md) and
  [capabilities](../../decisions/123-language-capabilities.md).
- [TUI routing](../../decisions/121-explicit-language-routing.md),
  [other CLI modes](../../decisions/122-cli-language-routing.md) and
  [directory traversal](ARCH-034-R04-AG4-symbol-traversal-containment.md).
- [Producer receipt](https://github.com/wjhuang88/talos-plugins/issues/197#issuecomment-8140082511)
  and [host evidence and limitations](https://github.com/wjhuang88/talos/issues/616#issuecomment-8138584311).

## Acceptance

1. In an empty profile, inspect languages and local packages offline.
   Only explicit Go installation may fetch the pinned asset. Verify
   `talos bundle add go`, list, remove, private `/language go` review,
   skip, retry and cancellation. Reject aliases and signed Go requests.
   A wrong digest, identity, ABI, size, link, exclusion, invalid policy,
   cancelled or competing update leaves usable files intact.
2. Restart offline. Prove lazy selection, real Go highlighting and all
   four symbol operations in a mixed project. Exercise print, pipe,
   inline, RPC and a real terminal. Preserve unrelated built-ins, Rust
   and Python selections, bypass and explicit precedence, denial with
   zero dispatch, and no provider switch after failure or retirement.
3. Without a usable Go provider, preserve text and distinguish a failed
   query from a successful miss when the provider exposes the difference.
   In a directory keep other files and report omissions once. Cover
   absent Go, YAML, oversized Go, large peers, normal misses and lifecycle
   failure. Preserve traversal safety, old external implementations,
   resource limits and the documented null and embedded-code limitations.
4. Verify a real host upgrade and downgrade on one isolated profile.
   Restore Go offline after removal, reject a bad replacement, keep
   existing previews and verify no network on restart. Compare default,
   reduced and optimized CLI builds, dependency trees, static parser
   delta, installed and downloaded bytes, first use and unrelated hosts.
   Demonstrate the compatibility build and document combined builds.
5. Update [language downloads](../../reference/LANGUAGE-DOWNLOAD.md),
   [local management](../../reference/LOCAL-BUNDLES.md) and affected
   API references. Report the tested distribution and remaining limits.
   Keep other migrations with #616 and plugin production with #197.

## Delivery evidence

[Host verification](../../iterations/I425-go.md#host-verification-on-2026-12-28)
records the public package, real terminal, directory queries, build
comparisons and rollback. See [Go builds](../../reference/LANGUAGE-PROVIDER-DISTRIBUTION.md#go-builds)
for the native compatibility option and [offline recovery](../../reference/LANGUAGE-DOWNLOAD.md#restore-go-offline)
for the exact download. The standalone CLI keeps 22 built-in grammars.
One unassigned Go file can now produce an omission alongside successful
directory results. Keep embedded captures and ambiguous nulls with #616.

## Acceptance on main

Completion Commit: 731b9f468c5592ab14bcbfc41a705f00bd3c8c49

[Implementation #1556](https://github.com/wjhuang88/talos/pull/1556) and the
[verified merge](../../iterations/I425-go.md#verified-merge) cover all
five rows for Go. Users can install or restore the pinned guest and
restart to change providers. Without a Go provider, standalone builds
retain source text and successful results from other languages.
The download adds more bytes than the CLI saves. The measured first-use
cost, query limits and rollback paths are in I425.
