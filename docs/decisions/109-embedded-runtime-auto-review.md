# ADR-109: Host-configured embedded Runtime Auto review

Status: Proposed for INTEGRATION-002 / #623

## Current implementation

RuntimeBuilder::auto_assistance installs the agent AutoPermissionResolver only with a
human fallback. It selects the conversation provider, creates a private enabled control,
and supplies Duration::MAX to the resolver constructor. A failed workspace lease retains
the human handler. The existing report callback carries string fields and a request digest.

## Proposed public contract

Add an opt-in RuntimeBuilder configuration carrying a host-supplied LanguageModel,
a finite assessment timeout, a bounded assessment count and a risk allowlist. Validate
configuration before building the Runtime. The allowlist can narrow only the existing
resolver's eligible classes. Use the shared assessor's closed schema, restricted evidence
and tool-free invocation. Keep existing builder calls source compatible and retain the
default headless behavior. Document ambiguous simultaneous use of old and new settings
as a build error.

Expose session status and enable/disable operations on RuntimeHandle. Each configuration
belongs to one Runtime instance and session generation. Disable, identity or policy
replacement, session rebind and shutdown invalidate prior generations. Host account changes
must synchronously revoke the old binding before exposing the replacement. Revocation and final permission admission share one linearization point. Within the
same critical section, admission validates the session, identity, policy generation
and exact invocation, consumes its one-shot permit and commits admission. Revocation
ordered first prevents execution. Admission ordered first permits at most that one
execution. No lock is held across tool execution or model or human callbacks.
Never convert a stale model response into execution. Charge budget at dispatch, including
timeouts, using the same session binding across concurrent requests.

Keep explicit Deny and human-only Ask in the existing permission pipeline. Uncertain,
invalid, unavailable, cancelled or timed-out assessment delegates to the existing
ApprovalHandler only for a still-live invocation. Without a human channel deny. Never
revive a cancelled invocation. Auto may issue only an invocation-bound ApproveOnce.

Expose typed review events with opaque session and call identifiers, decision source
and outcome. Distinguish fallback from the subsequent human decision. Exclude arguments,
paths, credentials, evaluator text and model reasoning. Preserve the legacy sink.

## Acceptance and migration

Keep talos-agent responsible for evaluation and talos-permission responsible for final
admission. Export supported configuration, control and event types from talos-runtime.
Exercise the public builder and a counting mock tool with a scripted model. Cover the
successful single execution, duplicate responses, policy denial, forced Ask, missing
human handler, budget exhaustion and invalid output. Synchronize concurrency tests at
assessment and admission to cover disable/re-enable, session/account replacement and
shutdown. Run shared fixtures through interactive and embedded adapters. Ship an SDK
example with typed events and human fallback. Record the first verified published
talos-runtime version in the SDK contract after release.

Use deterministic barriers to exercise both orderings. Assert zero tool executions when revocation wins and at most one when admission wins, including duplicate delivery.
