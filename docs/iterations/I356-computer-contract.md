# I356 Desktop executor contract

Status: Complete

Completion Commit: f7da92e72326eeafc3a47d4d4c81d86dfa2d0f2c

Validation: independently reviewed implementation and passing CI in [#1214](https://github.com/wjhuang88/talos/pull/1214).

[COMPUTER-001-B](../backlog/active/COMPUTER-001-B-domain-contract.md) owns the domain ADR, external mock deliverable and acceptance matrix. Publish versioned fixtures and an SDK reference with a runnable host-injection example. Run the example and locked tests for public consumer use and default composition. Record the conformance and documentation commits before closeout.

## Selection

Carry forward the [I355 inventory](I355-computer-feasibility.md). Its research was delivered by #1211. #1212 records its closeout. I334, I339 and I340 retain their existing scopes under #1208, #1059 and #1089. Select B because the reviewed feasibility findings are available and both C host admission and D standalone helper depend on the domain contract. PLUGIN-002 retains shared carrier ownership.
