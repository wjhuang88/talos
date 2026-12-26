# I295 Browser Host Migration

Status: [I295](../iterations/I295-web007f-frame-aware-browser-contract.md) completed the host contract in [#683](https://github.com/wjhuang88/talos/pull/683). [I420](../iterations/I420-browser-session.md) adds an [isolated Browser session](#isolated-browser-session). Wider browser integration remains open under [#452](https://github.com/wjhuang88/talos/issues/452).
Decision: [ADR-086](../decisions/086-frame-aware-browser-invocation-boundary.md).
Acceptance owner: [I295](../iterations/I295-web007f-frame-aware-browser-contract.md).

## Explicit composition

Existing Runtime and tool consumers need no migration unless they opt into browser v2.
`RuntimeBuilder::new()` does not install a browser. V1 is not silently upgraded.
The host implementation currently lives in `talos_tools::browser_executor`, enabled by
the `network` feature. Embedded products use `talos-runtime` for Runtime composition and
explicitly depend on `talos-tools` for this optional adapter. The existing single-direct-Talos-
dependency SDK fixture still tests the core facade, not browser adapter dependency closure.

A host implements `BrowserExecutor`, constructs `BrowserHost`, and populates trusted lifecycle
state through `context_mut()` before transferring ownership to `ManagedBrowserTool::new(host)`.
Register the resulting tool through `RuntimeBuilder::tool`. Registration alone grants nothing:
install an explicit `BrowserPermissionResolver` using `with_permission_resolver` to bridge a
browser-aware policy or one-invocation human approval. Generic `ApprovalHandler`, Network rules,
workspace trust and session grants cannot approve browser operations.

`ExactBrowserPermissionEvaluator::for_resource` is a trusted authority primitive, not a policy
engine. Call it only after approving that exact resource; blindly accepting every resource is
not an appropriate production policy. The normalized payload digest binds fill/select values
without exposing them through approval metadata. Authorization cannot be reused for another
invocation even when operation and origins match.

## Provider and tool adapters

`LanguageModel::stream_with_invocation_integrity` has a default legacy implementation, so
existing provider implementations continue to compile. Its legacy events cannot authorize an
original-only tool. Providers supporting v2 return `ProviderInvocationStream::original` with
`ProviderInvocationEvent::BrowserToolCall`, constructed from the actual original argument bytes
using `BrowserRawArguments::parse_original`. Reserializing a parsed JSON value loses duplicate-key
evidence and must never be used to manufacture this proof. The carrier is transient and separate
from serializable conversation events.

`AgentTool` adds default-denying prepared methods and `requires_original_invocation`. Wrappers
around original-only tools must forward this capability and the prepared path, or refuse the
tool. They must not translate it into legacy parsed-value execution. The owned
`PreparedToolInvocation` and `AuthorizedToolInvocation` traits separate admission/authorization
from execution; the Agent retains its final permission hook before consuming execution.
The Runtime facade exports these generic types and the provider invocation types. Browser
resource, evaluator, executor and host types remain in `talos-tools`.

Standalone MCP lacks the required original-byte ingress proof and therefore hides/refuses these
tools. Adding v2 to MCP requires a separately proven ingress path, not a registration switch.

### Request-only screenshot attachments

`ContentPart` and the existing `ToolExecutionOutput` structure remain unchanged. Screenshot
bytes travel through the separate `PreparedExecutionOutput` and `EphemeralImage` carriers;
they are not serializable history events. The Runtime facade reexports both carriers and
`PreparedFailureCode`. Existing `AuthorizedToolInvocation` implementations can retain only
`execute`: the default `execute_with_attachments` produces no images.

Providers opt in through `LanguageModel::stream_with_ephemeral_images`. Its default refuses
nonempty images before dispatch and delegates empty requests to the legacy path. The Agent
requires image-input capability and reserves image cost, including the configured safety
margin, in the sealed request budget before dispatch. Attachments move into the immediately
following provider request once; hook previews, display summaries and persisted messages do
not receive their bytes. OpenAI and Anthropic wire adapters preserve existing text when
appending PNG blocks. The attachment deadline bounds the whole request setup, including
error-body reads and retry backoff; expired attachments cannot start a later attempt.

## Lifecycle, output and cancellation

Trusted host lifecycle state is not model input. Navigation, frame replacement, detachment,
tab lifecycle changes and session replacement invalidate affected references and approvals.
After rejection, perform fresh authorized discovery; do not retarget an old reference or retry
an ambiguous mutation. Backend support must attest document-bound action/capture semantics;
global keyboard focus or coordinate fallbacks are not equivalent.

After composition, retain `ManagedBrowserTool::lifecycle_handle()` for lifecycle subscriptions.
`invalidate_pending()` is lock-independent: it revokes pending approvals, wakes a parked dispatch,
and prevents subsequent admission against the old context. Restore trusted discovery using
`ManagedBrowserTool::synchronize_context`; this replaces the session and all references. A
concurrent invalidation during rebuilding requires another refresh. A panicking rebuild fails
closed, and an exhausted generation cannot wrap into an earlier identity.

Dispatch checks lifecycle generation before each backend poll and again after output validation
and projection. The last successful generation load is the result-release linearization point:
invalidation observed before it suppresses the result. This does not make arbitrary backend
effects atomic. The executor must still bind each actual action to the selected document and
reject identity changes at its own effect boundary; dropping its future cannot undo an effect
that already occurred. Such interrupted calls have indeterminate outcomes and must not replay.

Direct host callers pass their business cancellation future to `execute_prepared`. In the
Agent/Runtime route cancellation drops the owned execution future; the dispatch guard invalidates
context if execution had begun without a confirmed completion. Executors must cooperate with
future cancellation and must not detach work or replay it. Re-establish trusted lifecycle state
before admitting further context-dependent work after an indeterminate outcome.

Only validated typed results enter model projection. Display and persistence use content-free
summaries. Executors remain responsible for redacting sensitive fields and excluding descendant
frame content before constructing output; structural validation cannot infer confidentiality.
Native screenshot containment and action atomicity require real-backend evidence.

## Isolated Browser session

[I420](../iterations/I420-browser-session.md) lets you test an approved click on
one of three disposable documents. The [talos-plugins backend](https://github.com/wjhuang88/talos-plugins/tree/a6564cfe1b9aa87a63021e5eb7950aa9cee9db9a/browser)
runs Chromium, creates the test documents and performs the DOM operations.
Talos verifies the package, supervises the helper, checks each permission and
shows only the allowed results. This entry does not register an agent tool,
read provider settings, accept a URL or attach to a running browser.

### Select the build

Use an interactive terminal under a non-root account on Linux x86_64 GNU or
musl. You need a trusted, root-owned `/usr/bin/bwrap`, working user namespaces,
the browser sandbox and a root-owned browser ELF at `/opt/google/chrome/chrome`
or `/usr/lib/chromium/chromium`. Wrappers and symlinks are rejected.
Keep the inherited address-space limit large enough for the browser.
See the [trust and platform assumptions](../decisions/160-browser-session.md#operator-and-trust).

Build the CLI from this checkout with `cargo build --locked -p talos-cli`.
Use the resulting `talos` executable for the following commands. Select a
trusted local build of `talos-browser` 0.1.0. The native helper runs with your
account privileges. Check the source and compare the entire package with a
digest obtained independently. Static inspection reports an unverified publisher.

For the [reviewed producer revision](https://github.com/wjhuang88/talos-plugins/commit/a6564cfe1b9aa87a63021e5eb7950aa9cee9db9a),
the regular build has the digest below. Substitute your private absolute path
and the actual browser ELF. Use a regular file on a trusted local filesystem.

```sh
package=/absolute/build/talos-browser-0.1.0-x86_64-unknown-linux-musl.tbnd
digest=3acdfc651254bed054868e5444893be3ca4b8c434533ccd2e1ea27d38dc637a7
talos bundle inspect-native --target x86_64-unknown-linux-musl "$package"
```

Check the digest, component `talos-browser`, capability `browser 2.0.0 ABI 1`,
license and third-party notices. Stop on any mismatch. For a matching build run

```sh
talos browser session --bundle "$package" --sha256 "$digest" --chromium /opt/google/chrome/chrome
```

Type the displayed eight-character code to approve setup once. Press
Enter alone to decline. Setup starts only the verified helper. Approving
the first tab list starts one Chromium with a fresh profile, private
DevTools pipe and isolated test pages. Use the terminal directly. Redirected
streams and top-level provider options are refused. Use the full
`browser session` command. A single word such as `talos -p browser`
continues to send an ordinary prompt to the configured provider.

### Click and verify

At `browser >`, enter **one line at a time**. Substitute references from
this session as you go. Review each new challenge before typing its code.
For example, to test the cross-origin child follow these steps.

1. Enter `{"protocolVersion":2,"operation":"tab-list"}`. Copy the returned
   `tabRef` in place of `TAB`.
2. Enter `{"protocolVersion":2,"operation":"frame-tree","tabRef":"TAB"}`.
   The root and first child share `http://127.0.0.1:18080`. Choose the
   third entry at `http://127.0.0.1:18081` and use its `frameRef` for
   `FRAME`. Both children must name the root as their parent.
3. Enter `{"protocolVersion":2,"operation":"read","tabRef":"TAB","frameRef":"FRAME"}`.
   A fresh document reads `Counter: 0`.
4. Enter `{"protocolVersion":2,"operation":"snapshot","tabRef":"TAB","frameRef":"FRAME"}`.
   Copy `snapshotRef` and the `elementRef` of the single `Increment` button.
5. Enter `{"protocolVersion":2,"operation":"click","tabRef":"TAB","frameRef":"FRAME","snapshotRef":"SNAPSHOT","elementRef":"ELEMENT"}`
   with both replacements. Check the top and frame origins, references
   and button in the challenge. Pressing Enter alone leaves the counter
   unchanged. Approving once consumes the tuple.
6. After an `Ack`, repeat step 3. Expect `Counter: 1`. Read the other
   two frames using their own references. Each should still show zero.
   Enter `quit` and wait for `Browser session stopped.`

A new snapshot supersedes the previous one in just that frame.
Wrong-frame, stale, reused, malformed and unsupported requests receive
no challenge. There are at most 32 dispatches. Setup, each approval and
each idle prompt expire after 120 seconds. If you suspend the terminal
and resume it after the deadline, queued input is rejected. A request
has at most 30 seconds. A request timeout ends the session even when
the approval also expires.
Ctrl+C interrupts the session. A changed document can produce
`ContextUnavailable` with `notExecuted`. If the outcome is `unknown`,
the click may have happened. **Do not retry it.**

Wait for shutdown. On unconfirmed cleanup or abrupt host death, verify that
the selected helper and its isolated processes have stopped before checking
for a leftover private `/tmp/talos-browser-*` directory belonging to that run.
Leave other sessions alone. The profile and references are disposable.
Withdrawing the local file prevents new sessions. Restoring it still requires
a fresh setup and new approvals.

### Embed the isolated session

Enable `talos-tools/browser-helper` and use
[`browser_executor::local::LocalBrowser`](../../crates/talos-tools/src/browser_executor/local.rs)
with Tokio I/O and time enabled. Prevent concurrent creation of inheritable
descriptors and external reaping of the helper. Leave SIGCHLD stable
and disable automatic child reaping (SIG_IGN and SA_NOCLDWAIT). Selection
refuses an ignored SIGCHLD. The host must exclude competing waiters
and SA_NOCLDWAIT throughout the session. After setup consent, call
`select` with the trusted paths, digest and a cancellation token. Pass the
original JSON string to `prepare` and inspect the returned resource.
The version must equal 2 exactly. The spellings `2.0` and `2e0` are valid.
A fractional number that would round to 2 receives no challenge.
Monitor `disconnected()` during approval. Call `discard` on refusal. Only
after exact approval use `ExactBrowserPermissionEvaluator::for_resource`
and `evaluate` for this invocation, then await `execute_prepared` once.
Dropping an in-flight exchange ends the session. Always await `shutdown`
before stopping the runtime and handle `SessionError::Cleanup` separately.
The [I295 example](#runnable-local-example) continues to exercise the
general executor contract without a browser.

## Runnable local example

```sh
cargo run -p talos-tools --locked --features network --example i295_browser_host
cargo test -p talos-runtime --locked --test i295_browser_host
```

The example discovers a cross-origin child, authorizes one exact press, and rejects its reference
after invalidation. The Runtime integration tests cover opt-in registration, default denial,
explicit approval and shutdown of an in-flight executor.

To check the public adapter from a [separate Cargo workspace](../../tests/fixtures/browser-host-external/Cargo.toml),
run these commands from the repository root with the pinned toolchain. The offline commands
require the registry index and packages in the local Cargo cache. For a fresh cache, run
`cargo fetch --locked --manifest-path tests/fixtures/browser-host-external/Cargo.toml` first.

```sh
cargo metadata --locked --offline --format-version 1 --manifest-path tests/fixtures/browser-host-external/Cargo.toml
cargo run --locked --offline --manifest-path tests/fixtures/browser-host-external/Cargo.toml
```

The [external example](../../tests/fixtures/browser-host-external/src/main.rs) uses a deterministic
executor. It checks default denial, exactly one authorized wait and denial through the managed
adapter without a second dispatch. A successful run prints
`external browser host: explicit authorization and default denial passed`.
These checks require no browser process. The [fixture lock](../backlog/active/WEB-007-F1-browser-host-lock.md)
is independent of the application lock.
