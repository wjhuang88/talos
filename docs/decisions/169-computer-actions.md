# ADR-169 Window observation and actions for a Computer task

Status: Accepted on merge of [#1590](https://github.com/wjhuang88/talos/pull/1590) for [I436](../iterations/I436-computer-actions.md).
Effective only on independently reviewed claim merge for
[#1583](https://github.com/wjhuang88/talos/issues/1583).

## Boundary

Amend [ADR-164](164-computer-task-access.md) only for explicit action
setup. An opaque list of editable references cannot distinguish two
buttons or confirm a resulting status. Keep the ordinary and manual
0.1.0 selections, strict v1 parser and results, package target checks
and default-off behavior. Never broaden a remembered grant. Add an SDK
entry point and an explicit TUI command for a trusted local Windows x64
MSVC 0.2.0 package and independent digest. No inferred mode, download,
fallback, host shell or new native dependency. No breaking change to
existing Rust implementations or exhaustive enums.

Use [ADR-158](158-computer-platforms.md) supervision. Only the reviewed
action selector may pass `--actions PID` to the verified executable.
Keep schema 4, protocol 1, computer 1.0.0, ABI 1 and the original framing,
limits and v1 requests. In this mode alone, negotiate capabilities after
local application consent. Validate extended receipts separately. Reject
unmatched, duplicate, ambiguous, malformed or excess metadata. The
[wire proposal](https://github.com/wjhuang88/talos-plugins/issues/210#issuecomment-8184557024)
needs producer conformance before device acceptance. Record changes on
both Issues. Retain `--session PID` and six exact capabilities for legacy
tasks. Roll back by disabling action setup and reselecting the old build.

## Authority

One explicit user turn, exact application and verified package, bounded
deadline, one current window and one consumable observation. Reject
ambiguous windows. At every step intersect the approved intent, capability
receipt, current observation, per-control eligibility and model support.
Apply this to model tools and admission. Do not let a model argument,
screen text, saved preference or permission hook grant authority. Allow
fresh one-shot grants for low-risk inventory and checks within scope.
Use separate private review of the actual target, effect and complete
literal or gesture for each potentially consequential action, including
invocation, sending, deletion and overwrite. Decline indistinguishable
targets. Escape untrusted strings. Do not guess the safety of an action
from a label. A task or application change retires old authority before
new approval.

Observe again after each action and require effect verification before
continuing. A completion receipt alone cannot prove the application state.
Consume references before dispatch. On stale references require fresh
location, including after geometry, scale, focus or owner changes. Require
the helper to recheck them at delivery and refuse uncertain targeting.
Forbid global injection, clipboard, drag, chords and automated cross-app
navigation. Preserve interruption and exact grants through final dispatch.
Journal every effect before sending. Stop on refusal, timeout, takeover,
correction, lost binding or recipient, or session change. Reconcile a
possible effect independently without replay. Never retry a different tool.

## Data

Review disclosure of minimal, untrusted role, label, state and allowed
actions locally. Exclude protected controls and editable values. Never
forward paths, native identities or review details. Preserve separate
model, display and persistence projections. Keep local capture permission
distinct from permission to send the window to this turn's model. Require
both and a capable model before requesting pixels. Declining an optional
visual scope removes that scope while leaving approved semantics usable.
Never infer a pixel grant from a click or from access to metadata.

Only a matched observation can carry a length-bounded PNG on the private
pipe under the same exchange deadline. Validate pixel dimensions, scale,
snapshot, transport bounds and PNG decoding. Bind coordinates to the
unscaled image. Do not expose raw bytes in normal JSON, logs, diagnostics,
audit or history. Move a live image into at most the next eligible model
request. Withhold expired or withdrawn content and invalidate corresponding
input. Provider-side handling is outside local retention guarantees.
Disable the affected route on regression. Preserve pending recovery.
