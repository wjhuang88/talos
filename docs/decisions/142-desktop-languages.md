# ADR-142 Choose installed languages in a live Desktop task

Status: Accepted for [PLUGIN-002-U](../backlog/active/PLUGIN-002-U-desktop-languages.md) and [I394](../iterations/I394-desktop-languages.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189). Effective at `664dc8fe` on the reviewed merge of [#1407](https://github.com/wjhuang88/talos/pull/1407).

## Why the task owns the decision

[Settings inspection](120-local-bundle-discovery.md) can show what is installed. It cannot identify a future task or authorize sharing its source. The [saved choices](140-saved-languages.md) cover CLI and TUI only. [Embedded sessions](141-sdk-languages.md) require the application to obtain fresh consent. Desktop already starts one host when sending the first prompt in a new task, and starts one immediately when resuming a durable task. Recovery can restore a transcript without restoring permission to use a language.

## Interaction

In live mode, make installed Rust and Python optional before the first submission or when choosing a saved task to resume. Default to neither. Keep ordinary startup, unselected languages and Settings inspection intact. Do not infer consent from the installation, project files, transcript, another task, model, tool permissions, automatic mode or CLI defaults.

For each requested language show the operator a private preview with the application, absolute workspace, exact task, package, version, publisher evidence, initial pin, expiration, source exposure, digest and full [signed preview](125-managed-language-session.md). Require an explicit decision per package before starting with any. Use readable English and Chinese, including a narrow layout. Treat paths and publisher details as data. Keep controls distinct from ordinary tool approvals. The operator checks the initial fingerprint through an independent channel. A digest cannot authenticate its publisher.

Bind each decision to this host generation, task, workspace, private store, preview and a single pending request. Cancel stale or timed-out reviews and discard late events. A change of workspace, task, reviewed inputs or session requires fresh choices. Declining, closing, interrupting or losing the prompt must withhold the queued submission and leave the user able to retry deliberately. Never replay a failed selection as an ordinary submission. Preserve durable tasks, including when restoration fails.

## Host and runtime

Keep [GPUI](059-desktop-renderer-host-motion-boundary.md) responsible for presentation. Reuse the existing Desktop host's Tokio executor for asynchronous preview and SDK startup. Do no file work in render. Keep bounded queues, startup interruption and shutdown. Reject missing or non-private stores, incomplete evidence, duplicates, stale reviews and invalid selections through the [SDK](../reference/RUNTIME-SDK-CONTRACT.md#installed-languages-in-one-runtime). Pass the one-use decisions as a batch to the existing builder with the same tools, permissions, sandbox and durable history. Do not duplicate guest loading or authorization in Desktop.

Report selected versions, observed first use and retirement locally. Keep private previews and choices out of ordinary Debug output, transcript, saves, model requests, errors and logs. Only a permitted matching symbol call may initialize a guest. A disabled or retired route cannot fall back to a different provider. Other languages keep their routes. Stop the host and retire its leases on switch and close. Keep explicit shutdown failure visible.

## Limits and recovery

No automatic download, persistent language preference, native executable, production trust or change to the mock prototype. Keep [the existing CLI](../reference/LOCAL-BUNDLES.md) as the installation and recovery surface. A user may stop the task, inspect or repair local evidence and start a new host with new choices or with built-ins. Offline checks observe a withdrawal only after local evidence changes. Disable the affected selection path on regression. Verify both live entry paths with actual signed packages and keep manual device, production and release claims separate.
