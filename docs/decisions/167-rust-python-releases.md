# ADR-167 Direct updates for Rust and Python

Accepted on merge of [#1578](https://github.com/wjhuang88/talos/pull/1578) for [LANG-004-E3](../backlog/active/LANG-004-E3-rust-python-releases.md) and
[I432](../iterations/I432-rust-python-releases.md) under [#616](https://github.com/wjhuang88/talos/issues/616).

## Context

The [0.3.2 release list](https://github.com/wjhuang88/talos-plugins/blob/10127a8a533fd6d86bf5ecf0a44cc06b5a159bc7/docs/releases/languages-0.3.2.json)
identifies two ordinary portable archives. Each has the same length
and module as its [0.3.0 preview](https://github.com/wjhuang88/talos-plugins/blob/5cb96f91d93e603fd84ef476d44d6262049ab121/docs/releases/language-0.3.0.md).
The archive digests differ. The [earlier CLI](https://github.com/wjhuang88/talos/issues/616#issuecomment-8156830437) rejects a saved
0.3.2 choice on startup. Its existing direct reader checks structure and
version without a separate module pin.

## Decision

Refine [ADR-153](153-direct-releases.md) for Rust and Python.
Offer only the respective 0.3.2 package from GitHub on explicit add or
private terminal confirmation. Follow [ADR-163](163-go-language-distribution.md)
for exact package and module pins. Require one portable schema 3
language guest, ABI 2, host and symbol protocols 1 and capability
version 1.0.0. Accept a local copy of either reviewed public version
by exact bytes for the chosen ID. Report the actual restored version.
Both changes require a new session. Preserve the final cancellation
and exclusion checks and the previous file on failure.

Read a saved 0.3.0 choice under its existing admission rules without
rewriting it. Bound input and preserve all local path checks. Reject
unpinned 0.3.2 files before expanding the payload, including on restart.
Never retry a damaged new file as an unchecked selection. A broken
direct file still blocks the saved signed choice for the same language.
An operator exclusion applies to either version.

## Consequences

A local preview retains the existing risk of another structurally valid
guest in a compromised profile. New installs require reviewed bytes.
Neither form authenticates a publisher. The signed 0.3.0 channel,
policy schemas, explicitly selected providers, API signatures and
native defaults stay unchanged. A running session keeps its checked
bytes. Before switching back to an older CLI, restore the original
public preview or remove the file and restart. Preserve user data.
No moving index, new trust, background update or startup network call.
Decide native retirement separately under #616.
