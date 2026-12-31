# ADR-179 Standalone automation traces

Status: Accepted on merge of #1649 for [I449](../iterations/I449-automation-traces.md) / [#1632](https://github.com/wjhuang88/talos/issues/1632)

## Context

After pressing Submit, a timeout may leave the outcome unknown. The host
knows which operation ran, what counts as confirmation and when a retry
or navigation will erase evidence. A chat event cannot supply that
information for an application with no model or chat session. A tool
proposal does not establish dispatch. Even an observed result can be a
local refusal. The caller must keep control of these judgments.

## Decision

Expose a single-run recorder in the Rust SDK. Use existing Rust types,
Tokio and explicit local capabilities. A host owns its own run, one
attempt at a time. Independent runs can execute concurrently. Direct
calls and an opt-in adapter for a matched tool proposal and result
produce the same typed facts. Use a bounded, nonblocking local receiver
for optional event delivery. No global registry, new dispatch path,
automatic hook subscription, chat storage or side effect. The host can
link a session and turn using opaque identifiers.

Keep events versioned. Preserve step, parent, attempt and update order
alongside duration, dispatch, cancellation, original cause and evidence
state. Reject invalid lifecycle transitions. The host marks dispatch
before an irreversible handoff and reports success or definite rejection
only on independent evidence. A lost reply remains uncertain. Preserve
the original error object for the caller. Record only a closed cause
and optional numeric application code. Do not format the caller's error
or copy the request, response or tool fields into an event.

Record the original failure before starting authorized collection.
Wait for a bounded result before returning control to the caller. Keep
the collector separate from the host runtime so a blocked poll cannot
stall its shutdown. Bound outstanding jobs and decline excess work.
A denied, unsafe, absent, failed, interrupted or late capture records
a gap. Never use evidence to dispatch, replay, authorize or retry.
In-process extensions must be trusted. Enforcing physical termination
of arbitrary native code requires host process isolation. A collector
runs on a dedicated thread with a cancellable Tokio future. A blocked
poll must never hold the host runtime open at shutdown. Eight collection
slots and sixteen separate I/O slots bound outstanding work. Five
seconds is the ceiling on failure waits, including persistence. Normal
storage waits are capped at two seconds. These limits trade the chance
of losing an update on a slow system for a bounded wait before cleanup.
On a missed commit stop writing this run and report the gap in memory.
The checkpoint may lag the last business action.

Use closed, small evidence types and opaque references to host-controlled
objects. Require explicit authorization for the requested kind and
a safe projection before accepting the reference. The host owns the
object, its access control, redaction and disposal. Do not open object
paths, follow URLs, store raw pixels, collect page text, copy credentials
or message bodies, upload, log or submit evidence to a model.

## Retention and recovery

Keep memory as the default. Limit retained steps, encoded bytes and age.
Prefer recent failure context under pressure, preserving the current
attempt and reporting evictions. Never exempt failures from the limits.
A clean run releases temporary storage. Keep the failed attempt distinct
from a later successful retry. Keep one revision per attempt on disk.
Incremental byte accounting keeps the in-memory barrier independent of
the cost of serializing the entire history. Use the wall clock for age
across processes and monotonic time for duration. Discard records dated
in the future if the wall clock moves backwards. A live cursor can
report a later result independently of retained evidence. Inspection
removes expired rows and checkpoints the change under the writer lease.
Check sequence deltas against required hook, delivery and collection
updates, including earlier evicted attempts. A recovery projection
increments the last committed revision once and carries its origin.
It cannot establish which later updates a receiver saw before the crash.

Durable use requires a host-approved private directory on a local
filesystem. Bind storage to the account and run with opaque identifiers.
Use a pinned directory, safe file opens and a single writer. Commit
a complete bounded snapshot with same-directory replacement. Ignore
uncommitted data. Recover only validated snapshots in the requested
scope. Treat a live writer as busy. Surface incomplete work and interrupted
collection, keeping the last known delivery and error. Refuse unknown
formats and inconsistent state. Do not infer that a missing receipt
proves non-dispatch. Remove the per-run lock last during successful
cleanup. Each contender checks its locked handle against the current
name so an open handle to an unlinked lock cannot admit a second writer.

This is process interruption recovery. Power loss and malicious edits by
a principal controlling the directory are outside the contract. Private
storage needs OS access control. Account scoping protects against routing
mistakes within a trusted host. The host also controls when an inactive
archive is revisited for expiry and cleanup. Storage errors remain local
to the recorder and never change application outcomes.

## Compatibility and rollback

The SDK entry point is additive. Existing hook dispatch, permissions,
session protocols and defaults stay unchanged. To roll back, stop creating
recorders and retain any needed evidence under host policy. Do not replay
business operations or feed recovered state into authorization.
