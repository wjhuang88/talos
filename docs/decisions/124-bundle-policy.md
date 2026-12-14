# ADR-124 Operator changes to Bundle exclusions

Status: Proposed for [PLUGIN-002-J](../backlog/active/PLUGIN-002-J-bundle-policy.md) in [I373](../iterations/I373-bundle-policy.md). Effective only after review and merge of [#1316](https://github.com/wjhuang88/talos/pull/1316) to main.

## Decision

An operator can already maintain [schema 1](120-local-bundle-discovery.md#operator-policy) by hand. Add an explicit local editor to reduce mistakes when changing one choice. Only this administration path may write the policy on the operator's behalf. Keep inspection, installation, rollback, startup and recovery read-only with respect to the policy. No change to the wire format or to [installation consent](077-consented-on-demand-bundle-resolution.md).

Use the existing Bundle ID rules, private root and CLI default. Allow an explicit absolute `--root`. Reject unsafe paths, ambiguous policy names, malformed documents and unknown fields without replacing them. Keep the 16 KiB input and output limit, the 64 distinct exclusion limit and duplicate-key rejection before conversion to a map. Read no package content to change an exclusion. An operator may exclude an ID even when its package is missing or damaged.

| Requested choice | Effect on one managed ID |
|---|---|
| `disabled` | Exclude it from consideration, including after a future installation. |
| `removed` | Record a removal decision even when files remain. Do not delete anything or infer a successful uninstall. |
| `clear` | Remove this exclusion only. Leave an empty schema 1 map after clearing the last entry. Do not grant consent. |

## Approval and ownership

Expose a typed preview and an approved operation under `talos-plugin`'s existing signed feature. Use the same ID validation, guarded execution and policy decoder as discovery. The CLI renders the preview as JSON before configuration, model or plugin initialization. Bind the approval digest to a versioned policy operation, exact absolute root, ID, prior and requested choices, input and output SHA-256 values or explicit absence. Show whether a write is needed. Never include unrelated IDs or raw policy bytes in the preview. An unchanged request preserves the exact original bytes, including whitespace, or absence. Changed documents use deterministic JSON and preserve all other entries.

Require the operator to review the full preview and supply its digest to the same command via `--approve`. Compare it before creating anything. A digest binds inputs and does not authenticate a user. The explicit administrative caller owns consent. A previous approval cannot authorize a different store, operation or prior file, including edits to a different entry. No model tool, configuration source, project file or downloaded catalog can trigger this path. Do not log private paths outside the explicit local preview.

## Publication and recovery

Apply the [private local filesystem assumptions](117-signed-offline-bundle-installation.md#authority-and-threats). Only cooperative writers can be serialized. Coordinate manual edits separately. Require a private root, reject links and special files under the existing local rules, and preserve operator responsibility for Windows ACLs. Use a single deadline with cancellation checks before commit. A blocked filesystem call can exceed that deadline.

The shared map needs one writer across IDs. A per-ID install lock would permit lost updates. A persistent new root entry would also [consume a discovery slot](120-local-bundle-discovery.md#bounded-inspection). Use one temporary sibling `discovery.pending` for both exclusion of competing writers and staging. Acquire it only by [exclusive creation](https://doc.rust-lang.org/std/fs/struct.OpenOptions.html#method.create_new) with private permissions. Never call the installer replacement helper that removes an earlier pending file. Reject an existing path even if it looks like a previous attempt.

After acquisition recheck the approved state under writer ownership. Write and sync the complete document, verify that the prior policy still matches before committing, then [rename](https://doc.rust-lang.org/std/fs/fn.rename.html) within the same root. Successful rename both publishes the policy and releases the name. Never remove the pending path after success because another writer may already own it. On precommit failure preserve the old document and clean up only the file created by this attempt. A newly created private root may remain. There is no promise of power-loss durability or protection against a hostile local writer.

An overlapping read can observe a complete old or new policy or an incomplete inventory. Preserve the reader's treatment of a pending entry as invalid, including at capacity. Never treat pending bytes as policy. If interrupted, leave an unrecognized or abandoned file alone. After all writers stop, the operator should inspect and move it outside the store, verify `discovery.json` with `bundle list` and preview again. Withdraw the editor on regression. The existing reader and manual policy remain usable after recovery. Installation, runtime authorization, live revocation, deletion and publication each retain their own gates.
