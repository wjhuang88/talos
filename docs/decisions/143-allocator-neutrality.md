# ADR-143: Memory Allocator Neutrality and Ownership Boundary

- Status: Accepted on reviewed #1414 merge
- Acceptance: maintainer authorization 2026-12-18; decision content Head `3fae3e1b5f5329e1555a04948b511757b9ff4ec6`, CI #5989 (50232996654) successful, Copilot review PRR_kwDOSrj_LM8AAAABfciOcQ recommends approval with no open issues. Final status-only Head CI, review and CAS remain mandatory before merge.
- Date: 2026-12-18
- Decision PR: #1414
- Related: ADR-072, ADR-079, ADR-137, #1189

## Context

Talos is both an executable and an embeddable Rust runtime. A reusable crate
that selects a global allocator can conflict with its downstream host. Separately
linked native modules may use different allocation domains, and matching allocator
names alone do not prove compatible deallocation. Plugin distribution must not
imply a shared heap or authorize native execution.

## Decision

Allocator selection is a deployment decision, not a library or protocol contract.

- Reusable crates must not declare or force a global allocator, directly or via
  dependency features. Final executables and embedding hosts own that choice.
- Pair allocation and release in the originating domain or an explicitly
  compatible contract, preserving layout, alignment and lifetime.
- Native ABI boundaries use caller-owned buffers, opaque handles with owner
  release operations, or explicit allocator contracts. Do not transfer Rust-owned
  String, Vec or Box across an unstable native ABI.
- Release outstanding allocations and handles before unloading their owner.
  Process and Wasm boundaries retain their existing transport and guest-memory
  contracts, including ADR-079. No native execution is authorized by this ADR.
- Native dependencies, global symbol interposition and unsafe code remain subject
  to existing ADR and review gates.

## Alternatives and consequences

Mandating one allocator across all consumers would constrain downstream hosts and
would not prove cross-module ownership safety. Allowing unrestricted allocator
selection in libraries would introduce final-link conflicts. The selected boundary
preserves host choice while requiring explicit ownership at native interfaces.

## Validation and acceptance

This is a decision-only PR: review the documentation diff, existing ADR compatibility,
governance validators and exact-head CI before acceptance and merge. No runtime
conformance is claimed. Future allocator changes require locked feature/link analysis,
downstream SDK consumer tests with its own supported allocator, affected platform
validation and, where applicable, heterogeneous module ownership, alignment,
error/cancellation cleanup and lifetime tests. Unsupported or unexecuted combinations
must be recorded. No new dependency, CI matrix, ABI or production change is authorized.

## Reversal triggers

If a supported host or native integration cannot satisfy the contract, stop the
affected change and propose an ADR amendment with reproducible evidence, alternatives,
migration and safety review. Do not silently relax ownership or Rust-first rules.
