# ADR-115: Independent semantic and pixel observations

Status: Proposed for COMPUTER-001-G / #1192.

## Context

ADR-111's v1 Observe returns source-pixel dimensions. A Linux GTK window measured 160 × 100 accessibility units at both scales while its 2× X11 capture measured 320 × 200 source pixels. Semantic observation must also work for an empty window when screen capture is denied.

## Decision

Retain the existing Observe request, Observed response and image receipt. Introduce an independently advertised ObserveSemantic request with a distinct SemanticObserved response carrying the window-scoped observation identity and zero or more element identities. This response carries no geometry or pixels. The selected executor invokes only its accessibility adapter for this request. The host rejects an unexpected image or mismatched receipt. An exact semantic grant authorizes no capture. SetValue accepts only an element bound to a current observation. A metadata-only pixel receipt supplies no input basis. The host validates the supplied live PNG against the receipt dimensions even when model disclosure is denied. Pixel operations require a current pixel observation for the same session and window at dispatch; inability to prove that binding results in refusal.

## Compatibility and migration

Existing JSON requests and receipts retain their representations. Advertise the new operation only on backends that demonstrate it; an older peer can reject the new operation or unknown capability. Negotiate the extension before advertising it to such a peer. Adding variants to the existing exhaustive public Rust enums requires downstream exhaustive matches to be updated. Coordinate that source migration and compatible release version before publication. Keep existing pixel fixtures and test 1× and 2× separately. Test semantic observation with capture denied for both editable and empty windows, count screenshot calls, and reject pixel input against semantic identities before dispatch.

## Delivery evidence

The accepted operation and SDK migration require independent API and security review. Native adapter evidence, host fixtures and provider round trips are recorded separately in the G owner.

The I362 Linux candidate passed the isolated GTK replay on X11 and nested niri with the same AT-SPI probe (SHA-256 8d08c3999032d6d1965541756195f4a89ec65ff116113d7d5d3f5d019a75bcb8). Both runs checked the semantic receipt against the inventoried window and editable element count, including an empty snapshot. GTK readback confirmed Unicode replacement and refusal after target recreation. These runs use the standalone adapter. The managed-host fixture separately checked capture denial, zero pixel dispatch from semantic identities and pixel bounds at 160×100 and 320×200.
