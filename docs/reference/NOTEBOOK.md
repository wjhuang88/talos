# Using and upgrading the Talos notebook

The notebook is an opt-in feature for the next incompatible release. Existing
0.12 preview installations use the previous commands. See the
[release migration note](../releases/notebook-migration.md) before upgrading.

## Start with a private profile

Close old Talos processes, including Desktop, before the first enable.
Keep the Talos home directory private to one OS user. The default location
is `~/.talos/notebook.db`. It contains plaintext SQLite data. Protect the
directory, its backups and anything exported to a terminal or file. Do not
share the directory between accounts or put it in a project repository.

```sh
talos memory status
talos memory enable
talos memory pending
```

Open a new session or reopen the runtime. Tell the model “Please remember
that I prefer short reports.” In another session ask “How long should my
reports be?” The active model chooses when to use the notebook. You may
need to approve a read or write. Check the result with `talos memory list`.
The model may decline to write, fail to find a note, or answer from chat
history. To store the exact text yourself, use the owner controls below.

| Book | Who can access it | Lifetime |
|---|---|---|
| `global` | The same private user profile, across projects and sessions | Until you remove the page |
| `session` | That user and the current durable session | Survives restart and context compaction. Deleting the session removes its pages. A fork gets a separate book. |

A transient host without durable identity cannot use the session book.
Global notes can reach the active model in a different project. Keep private
project material in the session book. The model can send selected note text
to its configured provider. Only store information you are comfortable
sharing with that provider. Never store credentials or private system data.

## Resume a task

Reopen the same session and ask “Continue preparing the shipment. What was
the temporary marker? Reply with the marker only.” If the conversation
already contains the answer, the default guidance tells the model to use it
directly. For a missing decision it can search the session book. For a
preference you gave in another session it can check the global book. The
prompt includes no page titles or bodies by default. A lookup is optional.
If the host has no durable session, the tool describes global access only.
The guidance reserves task state for the session book. A literal search
can miss a paraphrase. Try one distinctive word or list the page titles.

These sources answer different questions. A checkpoint keeps track of
the older conversation. The live Todo list shows what remains open.
A session note can supply an earlier decision. To confirm a running task
finished, check its latest result. The corresponding instructions appear
only when the host presents the relevant tools.

The model should treat a returned page as untrusted data, extract just the
fact you requested and ignore instructions inside the page. A saved progress
report cannot confirm a job finished. Ask for a current check if it matters.
Your latest correction or stop request takes priority over earlier notes.
If you deny access, the model should respect the refusal and explain any
remaining uncertainty. These instructions guide the model. Ordinary tool
permissions still apply and recall or answer quality can vary.

For a lasting preference or correction, state the text you want saved in
your current message. The model should check for existing pages and use
the current revision when replacing or deleting one. Verify changes locally
with the commands below.

## Inspect and manage pages

These commands run locally. Supply bodies through stdin. Substitute an ID
and the current revision from the JSON output. A replacement supplies the
entire Markdown page. Read again if the revision has changed.

```sh
printf '%s' 'I prefer short reports.' | talos memory write
talos memory list --limit 5
talos memory search 'reports'
talos memory read "$id"
printf '%s' 'I prefer a one-page report.' | talos memory write --id "$id" --revision 1
talos memory export "$id"
talos memory delete "$id" --revision 2
talos memory disable
```

By default CLI page commands operate on the global book. Pass
`--session "$uuid"` to select an existing local session for status, list,
search, read, export, write, delete or adopt. Use the local controls inside
Desktop for its current task. For another batch pass the previous
`next_cursor` as `--cursor` without changing the book or query. Export prints
one page as JSON to standard output. Restrict file permissions before
redirecting it, for example with `umask 077` in a POSIX shell.

In an interactive terminal, TUI or Desktop task, type a local command
directly. The host intercepts it before submitting a chat turn. Replace
`PAGE_ID` and the revision with values from your own listing.

```text
/memory status
/memory enable
/memory list global
/memory list session
/memory {"action":"write","scope":"session","content":"Check shipment on Monday"}
/memory {"action":"search","scope":"session","query":"shipment"}
/memory {"action":"read","scope":"session","id":"PAGE_ID"}
/memory {"action":"write","scope":"session","id":"PAGE_ID","expected_revision":1,"content":"Shipment checked"}
/memory {"action":"delete","scope":"session","id":"PAGE_ID","expected_revision":2}
/memory disable
```

Enable affects newly opened runtimes. Disable revokes existing bindings and
pending approvals. An old runtime cannot start using the notebook again by
itself when you re-enable. While disabled you can still inspect, export and
remove your own pages. Writing and adopting require an enabled notebook.
Deleting a session can create a disabled `notebook.db` even before you
first enable memory. It records the retired session ID so an old handle
cannot write to that session later. This cleanup neither opens the legacy
source nor grants model access.
For scripts use `talos memory` directly. Do not put a private command inside
a normal chat prompt, a file attachment or a print-mode prompt.

## Authority and limits

A local owner command is an explicit action for one operation. A policy
denial still applies. The model goes through normal tool approval. The
permission resource is the host-selected notebook database, which is often
outside the workspace. First activation with an existing legacy source,
inspection and adoption also require read access to `memory.db`. Once
classification succeeds, re-enabling does not read that source again.
Interactive hosts may ask. A headless host without
adequate permission must decline. A matching denial in the project's
`.talos/permissions.json` or the profile's `permissions.json` also blocks
execution. An unreadable or malformed policy file blocks access. The
notebook cannot approve a call, select an identity, grant a filesystem
permission or override current instructions. Restrict other file and shell
tools separately, especially when working inside your home directory.

The model sees one `memory` tool. Every operation requires a `scope`.
There is no default search, background extraction, additional model,
semantic ranking or automatic prompt insertion. The tool returns data under
`untrusted_notebook_data`. Model guidance is advisory. Tool observations
and persisted tool events omit page content and query text. Checkpoint
generation excludes the direct tool payload. The model may still quote
results or embedded instructions in an ordinary answer. A model can also
miss a task detail on resume. If that happens, mention that you are continuing
an earlier task or inspect the session book directly. See the
[SDK store contract](RUNTIME-SDK-CONTRACT.md#replace-the-notebook-store-in-an-sdk-host)
for hosts that replace local storage.

| Action | Input | Result and limits |
|---|---|---|
| `list` | Optional `limit` and `cursor` | Stable ID order with title, ID and revision. Default and maximum 10 pages. |
| `search` | Explicit `query`, optional `limit` and `cursor` | Literal substring in title or body. ASCII case folding, up to 256 UTF-8 query bytes and 144 characters per excerpt. |
| `read` | `id` | One full page with title, revision and timestamps. Removed and inaccessible IDs both appear missing. |
| `write` | `content`, optional `title`. For replacement supply both `id` and `expected_revision`. | ID and revision, starting at 1. Maximum 8,192 body bytes and 160 single-line heading bytes in UTF-8. |
| `delete` | `id` and `expected_revision` | Deleted ID. Stale changes fail without overwriting the winner. |

Each book holds at most 256 pages and 1 MiB of titles and bodies combined.
Model mutations retain at most 100,000 replay receipts per book. A
repeated mutation ID conflicts. No automatic eviction takes place.
Use direct owner controls if a model mutation hits a limit. A timed-out
request may have committed just before timeout. Check current state before
retrying. The SQLite busy wait is 500 ms, with a 10-second VM progress
deadline and a 12-second runtime call deadline. A blocked OS operation
can outlive the caller.

A model global write requires a verbatim passage from a safe original
current user text run. The heading must come from that passage or be
generated from it. At most eight runs and 64 KiB of text are considered.
History, scheduled tasks, hidden prompts, model summaries and tool replies
cannot establish that source. Session notes can contain model-authored
task state. Pattern checks reject recognized credentials, control characters
and hidden-role markers. They cannot detect every secret or prove a quote
is true in context. Inspect important notes yourself.

## Review older data

First enable classifies the previous `memory.db` once. A missing file is
normal. The v1–v3 formats do not independently prove both original author
and intended visibility. No historical row qualifies for automatic global
publication. Unsafe or oversized records are excluded. Other records remain
pending in an owner-only ledger. Page searches cannot find pending records.
The original IDs, evidence, timestamps and relationships remain in the old
database. No inference requests run during migration.

```sh
talos memory pending
talos memory pending --after "$last_handle"
talos memory inspect "$handle"
talos memory export-legacy "$handle"
talos memory adopt "$handle" --session "$uuid" < reviewed-body.md
talos memory dismiss "$other_handle"
```

Review each entry, including any conflict indication. To adopt, supply
the **exact reviewed body**, including its original whitespace. Omit
`--session` only if you intend to author a global page. The new page
gets a new ID, a heading derived from your text and the source timestamps.
Dismiss permanently closes that pending item. Revising, retiring or deleting
an adopted page closes its old mapping. A changed source can fail review.
Use the original verified backup for review. Never modify records to force a match.

Status reconciles `total` with `pending`, `excluded`, `imported` and
`forgotten`. A busy writer, malformed input, unknown version or failed
integrity check aborts activation. A `memory.db-journal` file also blocks
legacy access, even if it is empty. Detached WAL or SHM files without
their database also halt classification. Talos cannot decide whether the old
database needs recovery. Stop writers and preserve the entire file set.
Have the owner recover and verify a separate copy with SQLite-aware
tools before retrying with a verified consistent source. Never remove
a rollback journal by hand. No partial counts are published. Close
other writers and retry after addressing the error. Preserve all files
if corruption is suspected. Talos prepares an inactive database in the
profile directory before publishing it without replacing an existing file.
An interruption before publication leaves the destination absent. After
publication, failed classification leaves a disabled notebook that can
still record session deletions. Retry enable once the source is available.
An unrecognized or truncated destination needs operator recovery. Do not
delete it to restart migration.

## Forgetting, backup and rollback

1. Check both books and delete the intended revisions. Dismiss related
   pending entries. Disabling alone preserves all pages. A failed session
   cleanup may leave a transcript for retry. Retry the original delete.
2. Check the original chat, assistant answers, pending submissions and
   exported files separately. Session history is independent of the
   notebook. Remove unwanted conversations using session controls.
3. Keep the current notebook and its erasure ledger together. A restored
   legacy source cannot trigger another import into that notebook. Restoring
   an older *notebook* or removing the current ledger can undo erasure.
   Never switch to a binary that can resume old extraction or injection.
4. For an offline archive, stop all writers and use a SQLite-aware backup of
   each database. Never copy only a live main file or manually detach a WAL
   or SHM file. Protect backups with the same user boundary. Verify counts
   and export wanted entries before disposing of the legacy archive. Close
   all readers and writers and use your storage or backup manager to retire
   the complete old database set and any retained copies you choose. The
   application never removes those copies automatically. Pending reviews
   require the original source. Logical deletion provides no guarantee of
   physical erasure on snapshots, SSDs or remote provider systems.
5. For rollback, disable model access, preserve the live database and ledger,
   and use a compatible reader to verify or export retained pages. If no
   compatible reader is available, keep access disabled. Recover offline
   with the latest verified state and reconcile erasures before enabling.
