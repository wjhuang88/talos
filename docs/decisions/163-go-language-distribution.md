# ADR-163 Distribute Go separately for the CLI and TUI

Accepted on merge of [#1549](https://github.com/wjhuang88/talos/pull/1549) for [LANG-004-D](../backlog/active/LANG-004-D-go.md) under
[#616](https://github.com/wjhuang88/talos/issues/616). Effective only on
merge of the reviewed [I425](../iterations/I425-go.md) claim.

## Decision and evidence

Select Go first. No other grammar depends on it. The
[producer](https://github.com/wjhuang88/talos-plugins/issues/197#issuecomment-8140082511)
published a portable 0.1.0 release and the
[host comparison](https://github.com/wjhuang88/talos/issues/616#issuecomment-8138584311)
matched 60 selected queries. Removing only the grammar saved 226,816 bytes
in a Linux GNU release CLI. Adding the 390,781-byte archive increased the
combined length by 163,965 bytes before installer changes. The reason to
separate it is independent delivery and explicit selection. Measure the
actual candidate again. Keep TOOL-008 open.

Change [ADR-076](076-language-provider-default-distribution-policy.md)
for Go alone. Remove the static grammar from the standard standalone
`talos-cli` build, including its TUI, after verifying the gates below.
Keep `.go` recognition and canonical fences. Without a provider show
plain text and report unavailable analysis. No network on startup, file
detection or inspection. No implicit source transfer or in-request retry.
Keep all other grammar defaults. Preserve a build-time compatibility
option for consumers that need native Go, including Desktop and SDK
hosts without CLI consent. Test independent and combined Cargo builds.
Document feature unification and identify what actually ships.

## Acquisition and recovery

Extend [ADR-153](153-direct-releases.md) and the download field in
[ADR-123](123-language-capabilities.md) to the exact Go direct target.
Keep the signed selector and policy schemas unchanged. Use the plugin
library for direct identity, the existing profile, operator exclusions,
bounded GitHub transport, validation, atomic replacement, lazy loading
and session priority. Make the source, future source exposure and absence
of publisher authentication clear. Installation requires explicit CLI
selection or private TUI confirmation. Support offline recovery from a
local copy of the same pinned Go release with the same checks. Never use
an arbitrary guest, import trust, or authorize Desktop or SDK use via CLI
preferences. Preserve the existing Rust and Python preview behavior.

Pin [talos-language-go 0.1.0](https://github.com/wjhuang88/talos-plugins/releases/tag/bundle-talos-language-go-v0.1.0),
portable TBND 1, schema 3, language.go 1.0.0, ABI 2, host and symbol
protocols 1. Check archive and module against the
[release manifest](https://github.com/wjhuang88/talos-plugins/blob/7535cd755d30e9a9dadf748322750de5853f81f0/docs/releases/languages-0.1.0.json).
The 1,396,676-byte WASM module remains subject to all execution limits.
A future version needs a reviewed pin. Preserve the previous usable file
on refusal. Restart to change selection. Restore via the checked archive
or a reviewed earlier host. There is no prior public Go package.

## Incomplete symbol results

Refine the [traversal contract](../backlog/active/ARCH-034-R04-AG4-symbol-traversal-containment.md)
for recognized files without an available provider. Preserve every
successful result, original order, admission and byte limits, five
existing counters, and the single final notice. Report provider omissions
separately by canonical language only when they occur. Never report a
normal miss as a failed file. Preserve existing public lookup signatures.
Allow an additive, object-safe, fallible lookup with a default for existing
implementers. Propagate explicit failures through the built-in, WASM and
routed paths. Do not re-read source to classify an ambiguous null.
Keep permission denials, file errors and invalid paths distinct.

The 0.1.0 guest rejects inputs above 256 KiB and may return null for
exhausted parsing as well as absent definitions. Existing syntax misses
and Markdown embedded captures need separate work. Do not relax validation
or claim visual parity. If the [acceptance checks](../backlog/active/LANG-004-D-go.md#acceptance)
fail, retain or restore the previous build through review. Preserve local
files, disabled choices and the option to return to the older host.
