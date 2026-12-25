# I360 Windows and macOS computer backend

Status: Complete

Completion Commit: 7931158160d86da7aabd21302d12e2234ba3da16

[COMPUTER-001-E](../backlog/active/COMPUTER-001-E-cua-backend.md) owns the optional Windows/macOS adapters and their native conformance evidence. Publish operator prerequisites and measured platform support in the exported helper README. I355 and I358 have merged. Activate on target-branch merge of the claim. Carry forward I359's selection inventory: I334, I339 and I340 retain their existing owners. I359 continues Linux qualification in #1223; the two children own separate platform implementations. G–I remain pending with common delivery under #1189.

## Post-merge acceptance, 2026-12-11

Standalone AX and UIA helpers merged in #1264. See the [Story evidence and remaining acceptance](../backlog/active/COMPUTER-001-E-cua-backend.md#post-merge-acceptance-2026-12-11).

## Host scope on 2026-12-23

Standalone Windows and macOS evidence accepted for the measured cases. Plugin #10 owns integrated device checks. [Story closeout](../backlog/active/COMPUTER-001-E-cua-backend.md#host-scope-on-2026-12-23) excluded the deferred Windows logoff check.

## Windows logoff on 2026-12-25

The [session 0 observer](../backlog/active/COMPUTER-001-E-cua-backend.md#windows-logoff-on-2026-12-25) confirmed real logoff of guest session 1 in #1267. The standalone helper, driver and fixture had all exited at the five-second check. Managed host logoff remains unverified.
