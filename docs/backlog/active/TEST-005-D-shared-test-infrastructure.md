# TEST-005-D: Shared deterministic test infrastructure

**Status**: Intake / Unclaimed
**Source Issue**: [#1103](https://github.com/wjhuang88/talos/issues/1103)
**Parent Epic**: [TEST-005](TEST-005-deterministic-testing-ci-reliability.md)

Inventory existing test helpers and dependency boundaries. Identify real duplicate consumers
before selecting shared clock, synchronization, isolation, cleanup or diagnostic fixtures.
Verify each selected helper with named tests. Preserve existing owners for #316 and #717.
The proposed claim and iteration are tracked in #1104. Implementation starts after publication
of an effective claim.
