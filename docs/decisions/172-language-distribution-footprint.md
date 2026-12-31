# ADR-172 Language distribution and size comparisons

Accepted on merge of [#1601](https://github.com/wjhuang88/talos/pull/1601) for [LANG-004-F](../backlog/active/LANG-004-F-language-distribution-footprint.md)
and [I439](../iterations/I439-language-distribution-footprint.md) under [#616](https://github.com/wjhuang88/talos/issues/616).

## Context

The language decisions for [Go](163-go-language-distribution.md),
[compiled languages](165-compiled-languages.md), [scripts](166-script-languages.md),
[data and markup](168-data-markup-languages.md), [JavaScript and TypeScript](170-javascript-typescript-languages.md)
and [Rust and Python](171-rust-python-native-options.md) used different
host revisions. Shared parsers and link-time optimization also change
how much one more language costs.

## Decision

Use the standalone release CLI and its TUI as the default distribution
for the [ADR-076 comparison](076-language-provider-default-distribution-policy.md).
Ship no native grammar or guest by default. Each of the 23 reviewed
languages is available as an explicit direct release or a native build
option. YAML has recognition only. Preserve [preview recovery](167-rust-python-releases.md).
Desktop and existing SDK compatibility features keep native support.
The default SDK has its own feature set. CLI consent stays local to
that host.

Use [diagnostics](123-language-capabilities.md) for compiled support,
the [direct pins](../../crates/talos-plugin/src/signed/download/direct.rs)
for offers and the installed profile for actual storage. Keep selection
and first use separate. Without a provider, show plain code and report
unavailable analysis or partial directory results. Never retry a failed
request with a different provider. Keep [explicit installation](153-direct-releases.md)
and offline startup. No new lookup, release channel or publisher trust.

## Measurement

Compare stripped executables from the same source, toolchain, release
profile and target. Measure each native increment against the standalone
baseline with no native grammars. This includes related code, data and
linker effects. Measure combined sets directly. Report file lengths in
bytes. Show downloaded TBND and installed files separately, counting
only the installed copy in the combined total. A decoded module is
already represented in its archive. Exclude temporary fixtures, build
artifacts, allocation overhead and RAM.

I439 assessed the [original TOOL-008 criteria](https://github.com/wjhuang88/talos/blob/d7895c1e35dcec6c7a5b7dea924fb09ca6c3e5dc/docs/backlog/active/TOOL-008-tree-sitter-on-demand.md#acceptance-criteria-phase-2)
without changing them. A smaller executable alone cannot justify changing
defaults, claiming query parity or closing that work.

## CLI size amendment

The [2026-12-31 amendment](https://github.com/wjhuang88/talos/pull/1628) withdraws the 35 MB acceptance limit for the
default release CLI. [I439](../iterations/I439-language-distribution-footprint.md#a-build-and-storage-measurements)
measured 62,676,344 bytes on GNU and 62,789,552 on musl without native
grammars. Parser selection alone could not meet the original estimate.

Continue reporting comparable sizes in bytes. The [other five criteria](../backlog/active/TOOL-008-tree-sitter-on-demand.md#acceptance-criteria-phase-2)
and the distribution decision above stand. Any future limit requires
a new decision with a measured baseline, build profile and target.
See [the scope review](https://github.com/wjhuang88/talos/pull/1624#issuecomment-8226472520)
and the [owner decision](../backlog/active/TOOL-008-tree-sitter-on-demand.md#cli-size-decision).
