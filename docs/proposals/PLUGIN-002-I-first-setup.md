# Installing official packages during initial setup

Proposal for [PLUGIN-002-I](../backlog/active/PLUGIN-002-I-official-starter-installation.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189). The approved set is empty. This proposal leaves I unclaimed and authorizes no installation, publisher or change to [ADR-077](../decisions/077-consented-on-demand-bundle-resolution.md).

## What the user would see

Offer a local **Official packages** step once in the interactive TUI when an approved set is available. Let the user enter the session immediately. Show eligible packages, capabilities, publisher, versions, download sizes and sites using the host distribution's reviewed list. Only a live **Review downloads** action permits a bounded metadata check for the selected items. Show the authenticated details and digest of each file before **Install selected** downloads and installs those files automatically. Report each outcome and leave installed packages inactive. No permission or authorization to run a plugin follows from installation.

If the set is empty, the user is offline or setup is disabled, skip the step without a prompt, network request or setup write. Leave help, administration, [model setup](../../crates/talos-cli/src/init_wizard.rs), scripted calls, SDK defaults and other clients alone. Project files, prompts, model output, terminal paste, restored history and automation cannot choose packages or authorize a request.

## When to offer the step

Use an explicit first interactive setup event for the current user. Record its outcome separately from model settings, project trust and [installed package records](../reference/LOCAL-BUNDLES.md). Only a host that can establish a fresh setup locally may show the offer automatically. Agree on the event, history format and recovery across host versions before implementation. The [model picker](../../crates/talos-cli/src/mode_runners.rs) also opens after a credential goes missing. Reopening it must never restart package setup.

| Local observation or action | Proposed result |
|---|---|
| A confirmed new setup with a nonempty set | Offer eligible missing items once. Keep the session usable throughout. |
| Existing user upgrading, missing or unreadable history, or uncertainty about first use | Offer a manual entry in settings. Suppress any automatic prompt or retry. |
| **Skip** | Skip this setup. Keep manual review available and allow another offer only during a user-requested setup. |
| **Do not offer again** | Preserve the user's opt-out across releases until they explicitly change it. |
| A complete set, or a later release adds an item | Show the current state on demand. No automatic upgrade or expansion of consent. |
| An installed, disabled or removed item, including removal followed by clearing its exclusion | Preserve the user's choice. Never infer eligibility to reinstall from missing bytes. |
| Incomplete inventory, conflicting identity, withdrawal, expiry or damage | Suppress affected offers and show local recovery. Suppress the whole offer when the scope of uncertainty is unknown. |
| Partial success, cancellation or interruption | Keep successful selections and verified trust progress. Require a new review for any explicit retry. |

A single per-user setup operation should coordinate simultaneous clients. Never hold a package lock while waiting for input. Recheck consent, local policy revisions, removal history and the verified selection for each item under its publication lock. A competing change invalidates stale consent even if later cleared. If an install already committed, show the actual result. Recover from local receipts after a crash without replaying approval.

## Handoff before activation

Use [GitHub Releases](../decisions/138-github-bundle-delivery.md) first for official starter packages. The application owns validated asset redirects within the approved request. Preserve package review and opt-out. No extra tool prompt applies. Additional channel selection is [deferred](https://github.com/wjhuang88/talos-plugins/issues/81).

- Talos must name each eligible first-party capability and bind its exact ID, version, target, compatible host range, publisher, independently authenticated initial root, allowed HTTPS origins, byte length and SHA-256. Require live confirmation for the exact selected set, including ordered alternatives when supported. Stop on identity or integrity failure. Separate [language requests](../backlog/active/PLUGIN-002-H-interactive-language-demand.md), independent authors and native helpers remain outside this set.
- The [TBND reader](../../crates/talos-plugin/src/archive.rs) and [download selector](../../crates/talos-plugin/src/signed/download.rs) support language delivery today. Qualify a non-language profile in the [single format](../decisions/118-tbnd.md) with the host, standalone Test Kit and producer. Preserve the exact language checks.
- The [plugin project](https://github.com/wjhuang88/talos-plugins/blob/1d6771d5c9341f9c7c9b2ff3854747a28256f875/docs/migration.md) needs a receiving owner for each selected package, signed files and independently verified copies. Verify a nonempty set, interrupted transfers and two concurrent starts against the [owner's acceptance](../backlog/active/PLUGIN-002-I-official-starter-installation.md#acceptance) before shipping.

## Reproduce the empty-set control

On Linux x86_64, use a fresh private home and isolated network namespace with the local [#1350](https://github.com/wjhuang88/talos/pull/1350) CLI (SHA-256 `744d3df2bec30e5a5bf023ef819b940dc79af4e3689a7c969b4f9b1d0c25b1bd`) and [producer run 49505566794](https://github.com/wjhuang88/talos-plugins/actions/runs/49505566794). Authenticate each disposable root separately. Use new fixtures after expiry. Compare outbound calls and the managed store before and after each start.

1. Check help, version, language diagnostics, inventory, model setup instructions, cancel, save, keep, and `--tui --no-init` without a model. Exercise print, pipe, inline and RPC with the mock provider.
2. Start and exit the TUI twice in the same home. Test a model reset, a missing credential, dashboard disabled, exclusions alone, both languages installed and both excluded. Repeat print with installed packages and pipe with exclusions.
3. In a separate home, explicitly install and then uninstall Rust and Python 0.3.0. Restart the TUI, clear both exclusions and start it again. Save a model using an unset test variable, run `talos --init` and inspect `talos bundle list`.

Across 28 starts including 11 terminal sessions, no outbound connection or managed file change was observed. Ten sessions listened on loopback for the dashboard. The final inventory showed `removed` for both languages with no exclusion. These controls exercise existing behavior only. First installation of an approved nonempty starter set remains unverified.
