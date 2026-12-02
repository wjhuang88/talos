# MacOS sandbox command cleanup during pipe draining

**Status**: Active on claim publication

Sandbox owns the pipe-drain investigation for [TEST-005-E](../backlog/active/TEST-005-E-prioritized-test-remediation.md). The historical Desktop test returned ShutdownIncomplete before it inspected the descendant. Its report omitted the failing phase. [Original macOS job](https://github.com/wjhuang88/talos/actions/runs/46601089209/job/142483839017)

Initial group termination rechecks a transient Darwin EPERM. The later pipe-drain poll propagates the first error. Qualify that path with controlled transient and persistent outcomes. Preserve process ownership checks, immediate refusal after ownership loss and the outer cleanup deadline. Run the strict Desktop shutdown case and applicable sandbox tests on macOS. Record the independent security review, implementation commit and native job here. The historical cause remains open pending causal evidence. This internal repair has no user-facing configuration or API changes.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Claimed |
| Responsible Actor | @wjhuang88 |
| Executing Agent | Codex |
| Work Slice | TEST-005-E / #1143 Darwin sandbox pipe-drain termination |
| Claimed At | 2026-12-02 |
| Source Issue | #1143 |
| Governance Claim PR | Pending |
| Authorization Mode | Single-maintainer merge |
| Authorization Evidence | Maintainer requested completion of #1069 and authorized reviewed merges after CI. |
| Implementation PR | Pending |
| Last Updated | 2026-12-02 |
| Handoff / Release Condition | Effective on claim merge. Return native sandbox and Desktop evidence to #1106. |
