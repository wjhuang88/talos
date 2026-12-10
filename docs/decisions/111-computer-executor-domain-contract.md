# ADR-111 Computer executor domain contract

Status: Accepted for the I356 domain contract on maintainer merge of #1220. Public API and security review covered #1214 at f7da92e72326eeafc3a47d4d4c81d86dfa2d0f2c. Native backend qualification and PLUGIN-002 transport have separate acceptance gates.

## Context

[I355](../proposals/I355-desktop-backend-feasibility.md) found that window resolution and actual input delivery can be separated by a focus change. macOS permission prompts can occur on startup. Linux capability depends on the graphical session. A host needs an explicit executor contract before it can safely expose a model tool.

## Decision

Parse bounded original JSON bytes into a closed, versioned domain request. Reject unknown and duplicate fields, unknown operations and unsupported versions before any delegation. A session-scoped observation identifies its target, generation and geometry. Element and pixel actions refer to that observation. A stale observation requires a fresh observation and authorization. A backend unable to bind the target at delivery reports unsupported. Background delivery failure never authorizes a foreground retry.

An explicit host supplies the executor. Loading the domain types performs no discovery or platform initialization. Return unsupported, denied, stale target, cancelled-before-effect, partial effect and indeterminate as distinct outcomes. A timeout or disconnect after dispatch must preserve uncertainty. Request-only image disclosure and one-use authorization remain host responsibilities under C.

## Compatibility and validation

Versioned request, success and typed-error fixtures belong to the domain; process authentication, framing, negotiated message size and child supervision belong to PLUGIN-002. Compare the same fixture revision in both owners before freezing v1. Existing Browser executors and default compositions retain their current APIs. An external consumer must compile and execute a mock with the published signature. Include malformed original bytes and duplicate nested keys in conformance tests. Any incompatible future change needs a new version and migration guidance.
