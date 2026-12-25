# OHOS-001 HarmonyOS and OpenHarmony build support proposal

Status: Intake / Unclaimed

Source: [GitHub Issue #1514](https://github.com/wjhuang88/talos/issues/1514)

A downstream desktop application requests standard Cargo builds for
`x86_64-unknown-linux-ohos` and `aarch64-unknown-linux-ohos`. The reporter
used an SDK and local patches with preview.5. Official compatibility,
minimum SDK and API versions, build coverage and runtime tests remain open.
The requested smoke tests cover text, runtime startup and shutdown, streaming,
cancellation and session recovery.

Registration only. The OHOS environment is outside the GNU Computer
selection in [#1512](COMPUTER-005-gnu-musl-helper.md). No implementation,
CI matrix, supported target or release commitment.

## Collaboration Claim

| Field | Value |
|---|---|
| Claim State | Unclaimed |
| Responsible Actor | Not assigned |
| Executing Agent | Not assigned |
| Work Slice | Assess a reproducible OHOS build and verification path for Talos |
| Claimed At | Not applicable |
| Source Issue | #1514 |
| Governance Claim PR | Not applicable |
| Authorization Mode | Not applicable |
| Authorization Evidence | Not applicable |
| Implementation PR | Not started |
| Last Updated | 2026-12-25 |
| Handoff / Release Condition | Refine scope and verify the SDK baseline before a separate claim. |

## Required reads

Review the [downstream report](https://github.com/wjhuang88/talos/issues/1514),
[toolchain](../../../rust-toolchain.toml) and [CI](../../../.github/workflows/ci.yml).
