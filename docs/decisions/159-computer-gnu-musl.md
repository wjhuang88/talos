# ADR-159 Select a static musl Computer helper from a Linux GNU host

Status: Accepted on merge of [#1513](https://github.com/wjhuang88/talos/pull/1513) for [I418](../iterations/I418-computer-gnu-musl.md).

## Context

[#1512](https://github.com/wjhuang88/talos/issues/1512) concerns a GNU desktop
that embeds Talos. It can supervise a separate static executable without
sharing a C runtime. A caller cannot currently request the matching musl
package without also changing the host build. The exact default in
[ADR-155](155-computer-session.md) protects existing callers from accidental
substitution. Keep that default and the [TUI policy](156-tui-computer.md).

## Decision

Add `ComputerPackageTarget` with default `Host` and explicit `StaticMusl`.
Expose `read_computer_package_for` in `talos-plugin` and
`LocalComputer::select_application_for` in `talos-tools`. Both take the
host's choice for one selection. The latter retains the reviewed application
snapshot. Expose host and package triples separately on the result and the
selection. `computer_target()` always describes the build. Existing APIs
retain their signatures and strict behavior. No migration or new dependency.

Only little-endian Linux GNU x86_64 and aarch64 64-bit hosts may request
`StaticMusl`. Derive one same-CPU Linux musl triple from the host. Require
that exact triple on the bundle and component. Never take a target from a
filename, environment variable, guest or model. Never try a second triple.
Keep [ADR-136](136-native-tbnd-inspection.md) inspection, signed storage,
[other platforms](158-computer-platforms.md) and release mappings unchanged.

Validate the same bounded bytes once under the existing digest, schema,
identity, capability, ABI, protocol, cancellation and deadline checks.
Use the existing Rust `object` reader to require a matching ELF64 executable
and a file-backed executable entry point. In the new mode reject
`PT_INTERP` and dependence on other objects, including `DT_NEEDED`,
filter, auxiliary and audit entries. Reject malformed tables. A static PIE
can contain `PT_DYNAMIC` for its own relocations. Keep the existing
`DF_1_PIE` requirement for an interpreter-free `ET_DYN` image.
See the ELF ABI on [program headers](https://gabi.xinuos.com/elf/07-pheader.html)
and [dynamic linking](https://gabi.xinuos.com/elf/08-dynamic.html).

## Trust and recovery

Headers cannot prove the libc used to compile a static program or predict
arbitrary native behavior. Require an independently trusted build and a
separately checked whole-file SHA-256. Preserve the selected bytes through
launch, private transport, process supervision, operator consent, exact
grants, revocation, shutdown and pending-write reconciliation. This grants
no in-process ABI compatibility. No shell, loader probe, new runtime tool,
publisher trust, automatic installation or activation.

Exercise both architectures with local builds from the pinned producer,
separately from public asset inspection. Disable the opt-in to return to
exact matching. Preserve pending records even on failure.
