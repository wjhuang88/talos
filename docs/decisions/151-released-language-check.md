# ADR-151 Use the two published previews as offline host test inputs

Status: Accepted for [I403](../iterations/I403-released-language-check.md) under [#1189](https://github.com/wjhuang88/talos/issues/1189). Effective after independent review and merge of [#1441](https://github.com/wjhuang88/talos/pull/1441) at `e2da26a4`.

## Reason

The [six consumer checks](../../scripts/validate_language_consumers.sh) take development directories from a build. Those CI downloads expire. The durable [public releases](https://github.com/wjhuang88/talos-plugins/blob/ef1a2b454adc4f75ae1180ba837c9941e0781192/docs/releases/language-0.3.0.md) contain signed archives and metadata. The [five-target run](https://github.com/wjhuang88/talos-plugins/actions/runs/50718339172) checks installed sessions through the published CLI. A host change still needs to exercise the prospective host against those same modules without a second checkout.

## Decision

Use a separate, explicitly requested test command. An operator checks the two current grants, immutable releases, independent root fingerprints and withdrawal state before providing both sets of public files. This offline command cannot discover an early withdrawal or authenticate a developer. Stop at the earlier permission deadline of 2027-01-19 14:10:00 UTC or on any failed check. Changing a pin, publisher, target or deadline requires new review. Keep the check out of automatic startup, release builds and ordinary PR workflows. No package download or signing service is required at test time.

Use the reviewed Rust and Python 0.3.0 release files only. Check bounded regular inputs under operator control, refuse links and unexpected entries, and move only verified bytes into a fresh private test area under fixed paths. Keep the inputs read-only and assume the local temporary parent, clock and build tools are trusted. Verify the complete pair with the existing [signed installation](117-signed-offline-bundle-installation.md) and [archive reader](118-tbnd.md) before running any code from the pair. Use distinct test-only installation and [session](125-managed-language-session.md) decisions. Never consult a user's profile, trust records, signing keys or publisher journal from the test. The [operator decision](150-preview-publisher-review.md) is separate from client trust.

Reuse the existing six checks with ephemeral schema 1 fixtures containing only the verified modules and host test descriptors. Use the exact module bytes and fixed host filenames. Never interpret publisher paths as destinations or create a second distribution format. The test can use Bash and Cargo like the existing host checks. Missing tools fail the test. Keep all new code outside normal runtime paths and use the current Rust dependency lock.

A failed, revoked or stale pair stops this procedure. Retain the existing host producer and its CI until full replacement, real predecessor rollback and a separate cutover decision. This check cannot authorize production admission, source removal, parser retirement or a new release.
