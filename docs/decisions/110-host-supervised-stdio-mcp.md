# ADR-110: Host-owned stdio MCP process supervision

## Status

Accepted for [MCP-002 / #1033](../backlog/active/MCP-002-stdio-process-supervision.md)
through [#1198](https://github.com/wjhuang88/talos/pull/1198). [I352](../iterations/I352-supervised-stdio-mcp.md) records the review and native acceptance.

## Decision

Add an opt-in, initialized stdio constructor for embedders in `talos-mcp`. The host starts an
authorized service, takes its stdio handles, and passes the two async I/O halves together with an
owned cleanup guard. The host establishes supervision before starting the service, including
cleanup on partial launch or failed handoff. The host owns the service exit observer and initiates
cleanup on direct service exit independently of stdio EOF and of Talos reference counts.

The constructor takes the guard by value. Dropping its future before or during initialize, an
initialization timeout, and a terminal handshake error all release the guard. Preserve the existing
stdio compatibility case for JSON-RPC MethodNotFound. A successful handshake transfers the guard
to the shared logical connection. The final connection owner releases it, including when the last
owner is a retained dispatcher or tool adapter. The background protocol task must not hold a
strong reference to the guard or require the service to close its pipes before cleanup can start.
Reuse the current rmcp transport and dispatcher. Existing unmanaged entry points, default launches,
remote transports, config, and permission behavior retain their contracts.

The guard's destructor must signal cleanup promptly without blocking or panicking. The host
supervisor makes the service-exit and guard-drop triggers converge on one idempotent cleanup,
including simultaneous triggers and failures. The host owns confirmation, deadlines, reaping and
observable cleanup errors. Dropping a connection requests cleanup. It cannot synchronously confirm
that host cleanup finished. The host keeps its supervisor alive until completion if confirmation is
required before application or runtime shutdown.

## macOS ownership and limits

A process group can only account for its own members. Talos will not enumerate processes or
issue signals using PIDs, parent PIDs or group IDs provided by a service. Adding macOS process
discovery or an OS-specific fallback would require a separate ownership and safety decision.
[ADR-060](060-supervised-background-command-jobs.md) governs a different runtime and process
ownership boundary.

A host can use a connection-private lifetime channel with cooperative children. The service and
each helper must acquire the channel before exposing durable resources, close resources and exit
on loss of the channel, and avoid retaining any host endpoint that would prevent EOF. A service
that launches a helper in a different group must still arrange its enrollment in that same
connection. The host must prevent cross-connection enrollment, seal enrollment on cleanup, and
reject unauthenticated registrations. The acceptance fixture uses a separate private Unix socket
for each connection and two cooperative listeners. It is not a containment mechanism for
uncooperative programs. A deployment supporting unmodified executables must provide a supervisor
whose ownership mechanism actually covers those executables and their descendants, including a
helper that leaves the service's group. No privilege, sandbox, dependency or unsafe-code change is
required in Talos for the host integration.

## Verification and compatibility

A disposable std-only probe on arm64 macOS 26.5.2 used two private per-connection Unix sockets.
It confirmed different process groups, four reachable loopback ports, shutdown of one pair inside
the two-second limit with the sibling pair still reachable, and an orphaned helper remaining
reachable after normal service exit until the host closed its lifetime channel. The probe isolated
the host mechanism. It did not exercise Talos, rmcp, handshake rejection or startup cancellation.
The tracked native integration fixture and acceptance are defined by
[I352](../iterations/I352-supervised-stdio-mcp.md).
