# I358 Standalone computer helper

Status: Complete

Completion Commit: 294d0e7d94175bbdf05c88fabc10f5e8bce35040

Validation: exported locked build and tests, SDK round trip, cancellation after acceptance and bounded fixture cleanup. Independent review and all 12 CI checks passed in [#1219](https://github.com/wjhuang88/talos/pull/1219).

[COMPUTER-001-D](../backlog/active/COMPUTER-001-D-standalone-helper.md) owns the independently buildable exported subtree and mock backend adapter. Its acceptance commands must work after copying the subtree outside Talos. Publish the commands in the helper README and preserve the default workspace graph.

## Selection

Carry forward the I356 inventory and the I357 host candidate #1215. B implementation #1214 is the activation prerequisite for D. C controls host authorization and projection, D controls the standalone mock helper. The slices consume the same domain fixtures. I334, I339 and I340 retain their existing owners. E/F require additional native approvals and PLUGIN-002 retains production carrier and release ownership.
