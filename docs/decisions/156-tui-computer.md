# ADR-156 Select Computer from ordinary TUI chat

Status: Accepted for [I412](../iterations/I412-tui-computer.md) in [#1488](https://github.com/wjhuang88/talos/pull/1488).

## Context

The operator requested application selection and natural language control inside an existing conversation. [ADR-155](155-computer-session.md) qualified a local native backend. [ADR-153](153-direct-releases.md) limited ordinary downloads to portable languages. This decision extends them only for the explicit Computer flow described below. It grants no execution rights to the signed store, a workspace or an arbitrary release.

## Decision

Keep Computer off on entry. The user opens `/computer enable`. A matching private copy can be used offline after verification. On a miss, offer the exact versioned GitHub Release asset for the host target, applying the existing HTTPS, redirect and resource limits. Bind the official file to the independently reviewed whole-file SHA-256 and size in the consumer, plus the full native schema, version, target and capability checks from ADR-155. Only admit qualified bytes. Use a private atomic cache and recheck on reuse. Reject tampering without changing sources. No latest lookup, generic URL, signing algorithm, update service or implicit launch. Allow a separately chosen absolute local file with a checked digest. Keep that choice separate from the official cache.

Display source, native-code risk and the selected application locally. Use bounded same-user Linux process information for selection. A process name is a hint. The operator must identify the application and the plugin must still bind a unique accessible owner. Check liveness across selection and dispatch. Keep OS accessibility access inside the plugin. The helper runs with the user's privileges and is not a sandbox. The trusted OS, profile, operator, terminal, application, native build and library assumptions of ADR-155 remain. A digest binds bytes but cannot prove publisher identity. Keep source and release evidence with [plugin #10](https://github.com/wjhuang88/talos-plugins/issues/10).

Bind the managed tool to the live conversation only after explicit confirmation. Use the original request and an independent one-use grant per operation. Keep approval private, complete, unambiguous, expiring and fail-closed. Never treat paste, model output, permission preferences, restored state or a previous answer as consent. Keep native identities, selection, prompts and grants out of model input and durable history. Ordinary user messages and model replies retain normal chat semantics. Do not promise secrecy for text deliberately sent to a model.

Revoke on disable, session replacement and exit. Never reuse outstanding requests on a new target. Terminate and verify cleanup before reuse. Preserve pending writes through cancellation, failure and restart. Retain independent recovery via `talos computer recover`. If these guarantees cannot be met, keep the tool unavailable. Disabling this entry point leaves the standalone command and other TUI tools available.
