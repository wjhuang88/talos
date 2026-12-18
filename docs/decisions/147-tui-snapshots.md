# ADR-147 Use the reviewed GitHub snapshot for interactive language requests

Status: Proposed in [#1424](https://github.com/wjhuang88/talos/pull/1424) under [#1189](https://github.com/wjhuang88/talos/issues/1189). Effective on merge for [I398](../iterations/I398-tui-snapshots.md).

## Context

[Renewing metadata](https://github.com/wjhuang88/talos-plugins/blob/a14dd70d239852af68c92fb33faa24aa71080e8b/docs/proposals/language-releases.md#renew-or-withdraw-without-a-new-package) can give a new tag to an index listing the same package. The [manual CLI](145-snapshot-download.md) takes two explicit versions. The [interactive offer](133-language-request.md) already holds an exact reviewed site and a package version. Passing that version as the tag rejects a renewed site before preview.

## Decision

Use only the URL in the reviewed offer. For GitHub, read the candidate numeric tag from that URL and compare the entire original string with the canonical base reconstructed by [Language::github_base](../../crates/talos-plugin/src/signed/download.rs) for the requested language. Enforce [ADR-138](138-github-bundle-delivery.md) for both steps. Reject mismatches and any GitHub mirror pairing before network access. Continue direct HTTPS handling for ordinary sites.

Show the requested package and stable site before review. Require the signed target and module to match the reviewed identity. Bind installation to the same review, session, policy and site, including the exact tag. A newer tag cannot authorize a different version. Never probe other tags, infer the newest release, accept a new source from the conversation or transfer approval. The compiled publisher table stays empty pending independent enrollment. A public tag alone grants no trust.

Use the existing host record to avoid a second source of truth for the tag. Keep the manual CLI argument checks. No external runtime, receipt change, new installer API or startup request is required.
