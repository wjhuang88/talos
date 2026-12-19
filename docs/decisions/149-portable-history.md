# ADR-149 Bound portable version history before installation

Status: Proposed for [I400](../iterations/I400-portable-history.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189). Takes effect on merge of [#1432](https://github.com/wjhuang88/talos/pull/1432).

## Problem

[ADR-126](126-managed-bundle-uninstall.md) limits an uninstall to 64 retained directories and requires a complete inventory. A portable upgrade can add a 65th directory, leaving the operator without a valid removal preview. [Native storage](137-native-offline.md) already checks capacity. Removing payloads retains receipts for continuity, including after an interrupted install or removal.

## Decision

Use the existing per-ID directory limit for new portable versions in the [shared installer](../../crates/talos-plugin/src/signed/store.rs). Check before consulting the repository and again under the writer lock before any trust or payload publication. The same rule applies to verification of an installation request, offline installation and explicit downloads. At capacity return the existing resource limit error for another directory. The refused operation must leave the prior selection, trust, policy, receipts, payloads and staging intact.

Use bounded, cancellable enumeration. Count directory entries without reading each historical payload. Check filesystem errors and link rules. Preserve the existing stronger native and interrupted-first-install receipt checks. A version that already occupies a directory still requires all ordinary identity, authorization and integrity checks. Continue to allow explicit rollback and metadata refresh under their existing rules. Leave other IDs independent.

## Consequences and recovery

No format change. Operators using older clients could still exceed this limit. Preserve any overfull store, block additional growth and retain the existing uninstall refusal. Keep using eligible selections under the original rules. Never delete receipts to make room. Reclaiming slots or recovering an already overfull store needs a separate history design and decision. No automatic deletion or relaxation of inspection budgets. Even below 64, the aggregate byte and time limits still apply.

On regression revert the admission check before shipping. Preserve persistent state and keep the existing removal and integrity checks.
