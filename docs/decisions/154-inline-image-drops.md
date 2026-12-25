# ADR-154 Inline image drops in the terminal

Status: Accepted for [I410](../iterations/I410-inline-attachment-markers.md) in [#1480](https://github.com/wjhuang88/talos/pull/1480).

## Input and authority

Crossterm 0.29 [Event](https://docs.rs/crossterm/0.29.0/crossterm/event/enum.Event.html) reports a bracketed paste as a string and provides no separate native drop event. On 2026-12-23 the maintainer chose to treat an entire, standalone local image path paste in the chat composer as an attach gesture. This includes a terminal forwarding a file drop in that form. No extra Tab step. Key-by-key input is ordinary text. A terminal that sends only keystrokes needs the existing `/attach` fallback.

Limit recognition to unambiguous local path forms. Treat quoted paths, shell-escaped spaces and local file URIs as data. Do not run a shell, fetch URLs, expand variables, probe arbitrary text or interpret path fragments in prose. Exclude commands and modal fields. Explain unsupported drops. This narrows the text-paste rule for this gesture only. [Native clipboard](100-native-clipboard-image-input.md) acquisition still requires its own explicit action.

Keep [ADR-047](047-external-path-tool-authorization.md) and [ADR-050](050-multimodal-image-input-architecture.md) for exact-path approval, model support, canonical identity, content digest, bounds and provider adaptation. The CLI owns authorized files. A TUI token, a typed label and a historical summary grant no read authority. Preserve existing request-time replacement checks. Never include dropped paths in user text, history markers or ordinary error output. The approval surface still identifies the requested resource.

## Order, custody and display

The TUI anchors each request at the insertion point. Validation success binds an opaque identity to an atomic marker. Deletion retires that identity even if validation is pending. The visible number is the current left-to-right ordinal within this draft. Rejected or stale input cannot become an attachment. Keep editing independent of the CLI performing admission, and guard submission while a decision is outstanding.

Keep one [ADR-056](056-transactional-steering-submission-boundary.md) item per message. Preserve the leading text and allow bounded text continuations only after images in its typed content. Count all text against item, queue, batch and journal limits and retain the original text for the memory query. Preserve image counts and bytes. The provider receives ordered text and real image parts. Delimiter parsing could grant meaning to a typed label or corrupt repeated images.

Use safe numbered summaries in user transcript order, including newly written [compact logs](037-compact-text-session-log-format.md) and JSONL. This changes the visible summary in place of the prior filename summary. Keep old logs readable. The current writer flattens images to text. Reopening a transcript must never reattach a file from a marker. No storage migration, binary persistence in the transcript or new provider format.

The host checks the original canonical path and validated content again before enqueue. On failure it stops submission and returns the text and any surviving placements to an empty composer. Keep a newer draft intact and release the returned images in that case. The request-time check in ADR-050 also applies after queue delays. Explicitly attached images without inline positions follow the dropped content. Input recall copies the original text alone.

Bind a drop to the observed model and session route. Reserve that exact sender before enqueuing one inline item. A busy sender leaves the draft editable. A different session or model retires the dropped images. After send, keep the frozen item for receipt reconciliation on the original route. On a matching refusal, return the text to the composer and require a new attachment gesture. A later plain message must never retry those images.

## Compatibility

Release with the next pre-1.0 minor series (currently 0.12 previews). Downstream exhaustive matches on `UserInput` must handle `DropImage`, `RemoveImage` and `SubmitImages`. Consumers of `UiOutput` must handle `ImageDrop`, `RestoreImageDraft` and `UserImages`. Hosts without this composer may reject the gesture explicitly. No new runtime dependency.

Use `SubmissionItem::text_runs()` to recover all text and `text_bytes()` for its size. The `text` field ends at the first image. An image in `attachments` may be followed by one nonempty `ContentPart::Text`. Legacy text and image-only attachment lists remain valid. An older validator can reject a pending item containing text continuations. Finish those submissions before downgrading. Revert the producer and consumer together if validation fails.
