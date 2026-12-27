# Notebook migration for the next incompatible Talos release

This is a source migration notice for **0.13 or later** under
[ADR-161](../decisions/161-model-managed-notebook.md). It does not authorize
a release. Do not publish the API removals in a 0.12 patch. Consumers that
need the old source interfaces must pin the previous version until migrated.

Read the [owner guide](../reference/NOTEBOOK.md) for opt-in, backup, data
review, recovery, limits and erasure. Stop old writers before activation.
An older binary can reveal old data. Downgrading against the same profile
is unsupported.

| Previous interface | How to migrate |
|---|---|
| `[memory_prompt]` with either value of `enabled`, `max_items` or `max_chars` | The parser ignores these fields. They are absent from the new schema and disappear on save. Use explicit `talos memory enable`. |
| `talos memory consolidate` and `retention` | Retired commands return guidance and perform no work. Review pending records, write pages explicitly or delete by revision. |
| CLI storage status and maintenance | Use `notebook.db` presence, bytes and global page counts. Checkpoint and vacuum only the live store. |
| `talos-memory` item, store, retrieval, graph, ranking, benchmark and persistence APIs | For local owner controls use `notebook::{Notebook, Scope, Action}`. Replace implementations of `MemoryPersistence` with `NotebookStore` and `NotebookPersistence` in the SDK facade. The generic lexical adapter and cognitive algorithms are removed. The isolated legacy reader remains with MEM-011 until a published export window and separate removal review. |
| `MemoryStoreError::Database` | SQLite errors now convert to the content-free `notebook::Error::Storage`. The independent SQLite consumer verifies the conversion. |
| Agent memory callback, setter, dynamic section, formatter and prompt configuration | Remove registrations. Bind the built-in through the [Runtime SDK](../reference/RUNTIME-SDK-CONTRACT.md). Only the static guidance accompanies the tool. |
| `LocalStorageProfile` memory path, read and write helpers | Use `notebook_db`, `notebook`, `notebook_for_durable` and explicit owner consent. Use the profile session manager or attach retirement on every external open. |

The default SDK no longer receives a transitive memory dependency via Agent.
Enable `talos-runtime/notebook` to [supply a store](../reference/RUNTIME-SDK-CONTRACT.md#replace-the-notebook-store-in-an-sdk-host). CLI and Desktop select `talos-runtime/local-storage` for the bundled adapter. Their users still choose whether to enable the notebook.
The storage crate drops the former `talos-core` adapter and tracing
dependency. SQLite remains bundled under ADR-008. No extra storage service,
provider, embedding model or background extraction is required.
