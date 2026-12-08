# I353 Session context provenance and SDK admission

Status: Complete

Completion Commit: 24c64e98f21e2dd832e20b286bf7f129620e05ff, 1f7cf730c713373933dd60114ce31be17b1a6696

## Scope and acceptance

Build on #1188, #1191, #1194 and the I351 tracked SDK APIs. SESSION-011-A (I353-A, @wjhuang88 / Codex) owns the context change and RUNTIME-009 owns the SDK admission change. Submit separate implementation candidates for each independently reviewable migration.

1. Model context item origin and loss explicitly through request construction. Bind the sealed request plan to the selected snapshot with stable identity and bounded diagnostics. Verify original, transformed, synthetic and omitted history against actual dispatch. Preserve TLOG v1, independent archive/fork recovery, permissions and existing provider payload handling.
2. Use the structured admission path for convenience submission while preserving send-only acknowledgement. Cover tracked receipts, lost acknowledgements, stale generation, conflicts, restart, shutdown fencing and interrupted custody writes. Count tool side effects and transcript entries. Exercise convenience and tracked operations through the external talos-runtime-only fixture.
3. Reconcile legacy control and event compatibility owners, update the public Runtime SDK contract and session architecture docs. Validate using locked workspace preflight, external SDK fixture and independent review. Record existing implementation SHAs before owner-first closeout and verify main before closing either issue.

## Coordination

I351 delivered tracked start and steering. I334 shutdown tests in #1186, I339 search in #1059, I340 authorization in #1089, I352 MCP supervision in #1195 and TUI acceptance in #1074 retain separate ownership. Reconcile concurrent changes at candidate preparation.

Audit every in-tree runtime submission producer, migrate normal callers off legacy admission semantics and record a retention or removal decision for each remaining compatibility SessionOp. Verify the final inventory against production call sites before closing #614.
