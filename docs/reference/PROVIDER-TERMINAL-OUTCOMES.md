# Provider Terminal Outcomes

Talos treats the provider protocol's explicit terminal signal as authoritative. It does not infer a
successful response from prose shape or from the transport simply closing.

## User-visible outcomes

| Outcome | TUI | `--print` | Exit behavior |
|---|---|---|---|
| Explicit normal completion | Response completes quietly | Response completes quietly | Success |
| Output token limit (`MaxTokens`) without pending Chat Completions tools | Partial response remains visible with a truncation notice | Partial stdout remains visible and stderr reports that the response was truncated | Success, but explicitly truncated |
| Known filtered/refused/paused/deprecated reason | Explicit bounded policy result | Partial stdout may remain visible; stderr names the known policy outcome | Failure unless the known reason is normal (`stop_sequence`) |
| Truly unknown finish/stop reason | Bounded provider failure | Partial stdout may remain visible; stderr names the bounded unsupported reason | Failure |
| Stream closes without terminal frame | Bounded provider/stream failure | Partial stdout may remain visible; stderr explains the missing explicit terminal signal | Failure |
| Invalid UTF-8 or transport read failure | Bounded provider/transport failure | stderr identifies decode or transport category | Failure |

A truncation notice means the visible partial answer is retained intentionally; it must not be
mistaken for a complete answer. Retry or continuation is a user decision—Talos does not silently
continue, fail over, or infer intent.

## Tool continuation failures

When a tool call and result completed successfully but the following provider continuation fails,
Talos preserves the completed tool exchange under SESSION-006. A half-streamed continuation
fragment is not committed as a completed assistant fact, and the provider failure is reported
separately rather than being described as a tool failure.

For [Chat Completions](PROVIDER-PROTOCOLS.md#chat-completions-tool-calls), these diagnostics
identify a gateway error without exposing the frame, IDs, names or arguments.

| Diagnostic | What to check |
|---|---|
| `conflicting tool call identity: id` | A single index received two different nonempty IDs. Keep the same ID on continuations. |
| `conflicting tool call identity: name` | A single index received two different nonempty names. Send the full name once or repeat it unchanged. |
| `missing tool call index for parallel calls` | A fragment omitted its index in a response with multiple calls. Include an index on every parallel fragment. |

These failures stop the current response without dispatching its pending calls or replaying
the turn. Check the completed tool results before retrying a request that may have written data.

### Streamed tool arguments

A successful [native correction](PROVIDER-PROTOCOLS.md#chat-completions-tool-calls) can
finish the current turn. Talos never guesses the missing JSON. For an unsuccessful turn,
check the [SDK diagnostic](RUNTIME-SDK-CONTRACT.md#streamed-tool-diagnostics) before retrying.

| Evidence | Operator action |
|---|---|
| `invalid_json` on a complete stream | Check the parser category and position. A parser EOF alone cannot explain why the arguments ended there. |
| `length` with pending calls | Check the output limit. Even a valid-looking prefix remains undispatched and the CLI returns failure. |
| `missing_terminal` | Check that the gateway sends an explicit end frame. |
| `transport` | Check the connection and stream timeouts. A broken read cannot establish that the model generated bad JSON. |
| `unknown` | Inspect the bounded terminal reason. Do not assume a provider cause. |
| `verify_outcome` | Check the target for an earlier effect before continuing. A tool that returned an error after admission may already have acted. |
| `exhausted` or `rejected_correction` | Review the completed results and supply a narrower request for outstanding work. |

## Diagnostic evidence

Interactive sessions retain one bounded terminal diagnostic per provider-response boundary. The
record contains normalized outcome, source, bounded reason/category, provider/model identity,
`turn_id`, and response ordinal. It does not contain credentials, headers, raw request/response
bodies, hidden reasoning, or raw tool output.

Terminal diagnostics survive supported TLOG reopen and recent-entry compaction, but are excluded
from conversation messages, provider history, transcript hydration, copy, and export.

## Deterministic verification

No paid provider credentials are needed:

```bash
cargo build --locked -p talos-cli
RUST_LOG=error scripts/verify_i168_provider_terminal.sh target/debug/talos
cargo test --locked -p talos-provider --test openai_chat_tool_calls
python3 -B scripts/verify_i448_tool_recovery.py target/debug/talos
```

The Chat Completions tests replay local HTTP streams and verify that two approved mock tools
each run once. Their results remain in the saved session after a later identity conflict or
an interrupted stream.

The I168 CLI fixture covers OpenAI-compatible and Anthropic-compatible normal completion, MaxTokens,
known filtered/refused/paused/deprecated reasons, a synthetic unknown reason, terminal-frame-less
EOF, invalid UTF-8, transport failure, and a successful tool result followed by continuation EOF.
The OpenAI case splits the arguments across two frames, sends empty ID and name placeholders
in the second frame, and checks for the original `call_fixture` ID in the follow-up request.
OpenAI `content_filter` is a known filtered failure and deprecated `function_call` is rejected with
migration guidance. Anthropic `stop_sequence` is normal completion; `pause_turn` and `refusal` are
explicit bounded non-success outcomes because Talos does not automatically resume server-tool
pauses.

The strengthened assertions require normal completion to keep stderr empty, MaxTokens to emit
exactly one truncation notice, known policy outcomes to avoid the unknown classification, and every
error path to exclude a stale truncation warning. A merged stdout/stderr run additionally proves the
partial answer is newline-terminated before the warning.

The initial I168 completion packet used workflow `30552762936`. Maintainer review then exposed
known-reason policy and merged-terminal-output gaps. Correction revalidation workflow `30558757429`
(job `90925992796`) passed all focused tests, 2681 workspace tests, fmt/check/Clippy, governance, build,
and the strengthened rebuilt-binary fixture. Completion Commit `86262d02` owns the clean corrected
implementation and contains no workflow logs, cache files, patch scripts, or CI permission changes.
The final reviewed PR state is additionally covered by the repository's standard release preflight
and Windows installer fixture.

## Troubleshooting

- A normal provider gateway must emit the compatible protocol's documented terminal signal.
- A gateway that closes after content without `[DONE]`, `finish_reason`, or Anthropic
  `message_delta.stop_reason` is treated as malformed rather than successful.
- For post-incident inspection, use the retained session/TLOG evidence; do not copy raw provider
  payloads or credentials into logs.
