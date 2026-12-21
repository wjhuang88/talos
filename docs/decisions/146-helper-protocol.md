# ADR-146 Inspect recorded helper exchanges offline

Status: Accepted under [#1189](https://github.com/wjhuang88/talos/issues/1189) for [I397](../iterations/I397-helper-protocol.md). Effective for offline fixtures since [#1421](https://github.com/wjhuang88/talos/pull/1421) at `00742f59`.

## Why

An author can inspect an executable in a [native TBND](136-native-tbnd-inspection.md) today. That inspection says nothing about the messages the helper and host would exchange. Check the same bytes with Talos and the standalone Kit before introducing a child process. Use [the shared envelope](../proposals/PLUGIN-002-official-delivery-contract.md#process-envelope-and-recovery) and [existing domain fixtures](111-computer-executor-domain-contract.md).

## Boundary

Add `talos bundle check-protocol --capability NAME FILE` and `talos-plugin-testkit check-protocol --capability NAME FILE`. Both use one offline checker in `talos-plugin` with its existing archive feature. Read one explicitly named regular file from an operator-controlled local directory. Refuse links at the final component and special files. Require stable inputs, cooperative cancellation and deadline checks between reads and frames. Limit the whole recording to 1 MiB before parsing. Refuse excess bytes even if the file grows.

Each record contains the original frames in time order, with no additional headers. The message type identifies which peer sent it. A single explicit capability argument binds the recording to a test expectation. A record demonstrates structural compatibility. It cannot establish sender identity, real elapsed time, a permission grant or evidence of an external effect. Keep recordings synthetic and private. Local filesystem calls can block, so use a trusted local filesystem. Never echo peer data, payloads or parser details. Do not open a store, spawn a helper, load a plugin or read configuration.

## Recording format for the trial

Use a four-byte unsigned big-endian length followed by exactly that many bytes of UTF-8 JSON. This is the default prefix in [Tokio's length-delimited codec](https://docs.rs/tokio-util/0.7.19/tokio_util/codec/length_delimited/index.html). A bounded slice reader is enough for offline input. Reject zero, truncated or oversized frames before decoding. No separator, padding outside a frame or trailing bytes. Require one closed object per frame. Allow arbitrary field order. Decode field names before duplicate detection, including escaped aliases. Refuse duplicate, missing or unknown fields and wrong JSON types. Use Serde and schemars. Validate the original bytes before any conversion that can merge duplicate keys.

Every message has a string `type` and an identical `session` of 32 lowercase hexadecimal digits, excluding all zeroes. This nonce correlates frames only. Each row lists all additional fields.

| Type | Sender | Fields and order |
|---|---|---|
| `hello` | Host | `major` 1, `minor` 0, `capability` equal to the expected native capability and `max_frame` from 1,024 through 65,536 bytes |
| `ready` | Helper | Repeat version and capability, select a `max_frame` in the same range at most the offer |
| `request` | Host | `id` starting at 1, `timeout_ms` from 1 through 60,000 and `payload` |
| `result` or `error` | Helper | Matching `id` and `payload` |
| `cancel` | Host | Matching outstanding `id` and `reason` of `cancelled` or `timeout` |
| `stop` | Host | No additional fields |
| `stopped` | Helper | No additional fields, end of recording |

Use unsigned JSON integers for numbers. Measure frame bodies in bytes. Cap both handshake frames at 1,024 bytes. Thereafter apply the negotiated bound. Use [the native capability syntax](136-native-tbnd-inspection.md). Every request, result and error payload is a nonempty UTF-8 string carrying original domain text, up to 16 KiB after unescaping. Preserve the decoded text byte for byte for the domain parser. The outer checker treats it as opaque, including an error such as the Computer v1 JSON string `"stale_target"`. The domain owns validity and duplicate checks inside the payload. This limit covers the existing Computer v1 and Browser v2 request budgets. Large disclosures and image transfer need separate decisions.

## Outcomes

Allow one handshake and 1 to 32 successive request and reply pairs before stop and stopped. IDs advance by exactly one. Each valid request creates one pending operation. Only a matching result or error clears it. Count both kinds of reply separately. Repeating a payload with a new sequential ID is permitted. The checker cannot infer a business retry from two different IDs. Validate the timeout range only. No timestamps are recorded.

Apply these outcomes in order.

1. A failed read or file limit violation invalidates the whole recording before frame checks. Interruption of the checker itself returns an interrupted check.
2. While awaiting a reply, any other frame, bad length, decoding error, wrong session or ID, cancellation, timeout or EOF ends the check as `indeterminate`. A later reply cannot change it. Never replay a request.
3. Otherwise reject malformed frames, wrong order, cancellation with no pending operation, duplicate IDs, missing shutdown and trailing bytes as invalid. A completed exchange with an error reply passes the envelope check.

All failures return nonzero and no success report.

The file limit, frame range, invocation bound and timeout field are trial choices for small metadata exchanges. A future transport needs independently reviewed peer authentication, origin and target authorization, actual timers and cancellation, durable recovery, process supervision and platform isolation under [HOST-TRUST-001](../backlog/active/HOST-TRUST-001-external-native-program-trust.md). Preserve existing TBND and domain protocols. Withdraw the new commands on regression.
