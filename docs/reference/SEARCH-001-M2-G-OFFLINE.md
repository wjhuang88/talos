# I441 Offline parser adapter evidence

[Design](../proposals/search-offline-parser-adapter.md) · [Iteration](../iterations/I441-search-parser-adapter.md)

Focused run against selected files from d7895c1e. Rust 1.99.0, edition 2024. Each integration source was compiled directly with rustc --test. This local run does not verify Cargo workspace resolution.

| Target | Passed | Coverage |
|---|---:|---|
| talos-tools i441_search_adapter | 2 | 39 cases and spent ID after malformed reply |
| talos-plugin-testkit i441_search_adapter | 2 | 39 cases and terminal payload rejection |
| I414 host and Kit | 4 each | Existing controls |
| I423 dispatch | 14 | Existing offline model |

Both new targets passed rustfmt --check and clippy-driver --test -D warnings. They use one shared driver and frozen expectations independent of the adapter. The candidate does not call the I414 model. Both consumers inspect requests without logging raw titles or URLs.

Two temporary mutations were tested separately. Accepting an incorrect reply token for ID 7 failed wrong-id in both targets. Mapping a prohibited operation to a parse error failed next-step in both targets. Clean sources passed again. Neither mutation is included.

Use the locked Cargo commands in the design for workspace verification. These checks establish only private fixture behavior. They do not prove production integration, confinement, interruption during a callback or actual transport revocation. Live delegation stays NO-GO.

## Repository verification

Review identified an ambiguity in comma-joined titles. The final comparison checks the version and each row separately. A third temporary mutation replaced two titles with one containing a comma. Both targets rejected it at row-limit.

[CI #6521](https://github.com/wjhuang88/talos/actions/runs/52785313249) passed on `0d32d829`. [Windows workspace validation](https://github.com/wjhuang88/talos/actions/runs/52785313249/job/163386048740) ran all four I441 tests. The two consumers share one private implementation. This evidence does not establish interoperability with a released guest.
