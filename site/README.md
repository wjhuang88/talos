# site/

This directory is the public Talos product site. It is published via
[GitHub Pages](https://docs.github.com/en/pages) and is intentionally kept
separate from the internal engineering docs in `docs/`.

## Layout

| Path | Purpose |
| --- | --- |
| `index.html` | Product overview and current release callout. |
| `docs.html` | Complete getting-started, operation, extension, safety, and troubleshooting hub. |
| `install.html` | Install, verify, upgrade and uninstall the CLI. |
| `capabilities.html` | Tool and command reference, images, Skills, MCP, language packages and Computer. |
| `safety.html` | Data sharing, permissions, credentials, extensions and local dashboard settings. |
| `roadmap.html` | Available capabilities, planned improvements and research. |
| `releases.html` | Stable, preview and main builds, compatibility and rollback. |
| `404.html` | Static 404. |
| `assets/styles.css` | Single shared stylesheet. No build step. |
| `assets/site.js` | Footer year, localized copy buttons and language links that retain the current section. |
| `assets/talos-mark.svg` | Branded wordmark (matches TUI-005 scrollback mark). |
| `assets/favicon.svg` | Inline-friendly favicon. |
| `CNAME` | Public host for the site. |
| `zh/` | Chinese (zh-CN) mirror of all eight pages. Keep section IDs identical in both languages. The root serves English. |

## Local preview

The site is plain static HTML/CSS/JS, so any of these work without a build
step:

```sh
# macOS, using the system Python
cd site && python3 -m http.server 8000

# macOS, using the system Ruby
cd site && ruby -run -e httpd . -p 8000

# or just open index.html in a browser
open site/index.html
```

## Publishing

GitHub Pages does not support `/site` as a branch-deployment folder (only `/`
and `/docs` are available). This repository uses a lightweight
[GitHub Actions workflow](../.github/workflows/pages.yml) to deploy the site
instead.

### One-time setup

1. Repository settings &rarr; Pages &rarr; Build and deployment &rarr; Source:
   "GitHub Actions". The workflow is already committed; it takes effect after
   one push to `main` that touches `site/`.
2. (Optional, when a domain is selected) Custom domain: enter the bare domain
   in the Pages settings UI. The `site/CNAME` file must also contain the same
   domain on a single line.
3. (Optional) Enforce HTTPS once the certificate is provisioned.

After setup, every push to `main` that changes files under `site/` triggers
`pages.yml`, which uploads `site/` as an artifact and deploys it.

## What does not belong here

- Internal governance: `docs/BOARD.md`, `docs/backlog/**`, `docs/iterations/**`,
  `docs/tasks/**`, `docs/proposals/**`, `docs/sop/**`, `docs/roadmap/**`,
  `docs/decisions/**` (except when a decision is part of the public boundary,
  such as ADR-023 for the API-key masking story).
- Internal task notes and per-iteration checkpoints.
- Anything that depends on a network call (analytics, fonts, CDNs,
  third-party scripts).
- Anything that requires a build tool, package manager, or framework.

## Updating the shared stylesheet

Browsers can keep a cached stylesheet longer than the HTML. After editing
`site/assets/styles.css`, run this from the repository root and use the first
number as the `?v=` value in every stylesheet link in both languages.

```sh
tr -d '\r' < site/assets/styles.css | cksum
```

`sh scripts/validate_public_site.sh` checks every page against that value.

## Updating the site after a release

For each release, check the latest stable tag and the latest preview separately.
Keep the default installer path clear when the workspace targets a preview.

1. Update `README.md` and `README.zh-CN.md` with the new tag, install
   changes, and capability boundary.
2. Update both languages across the homepage, installation, guide, features,
   safety, roadmap and releases. Check the commands against each build.
3. Run `sh scripts/validate_public_site.sh` and
   `bash scripts/validate_installers.sh`. Check desktop and mobile layouts and
   keyboard focus in both languages. Switching the system between light and
   dark mode should leave every page dark.
4. Open a PR titled `docs(site): sync vX.Y.Z release notes` referencing the
   iteration or release that produced the change.
5. After the PR merges, GitHub Pages publishes on its normal schedule;
   no separate release action is required for the site.

## Source of truth and rollback

The root READMEs describe `main`. Verify shipped behavior against the matching
tag, the command registry, the configuration reference and the actual GitHub
Release assets. Do not publish internal Board,
backlog, iteration, or task content. If a site update must be rolled back,
revert the site/docs/CSS change as one release-scoped patch and re-run the
static validator; deployment observation is a separate Pages workflow handoff.

## Owned by

- Backlog item: `docs/backlog/active/WEB-002-github-pages-product-site.md`
- Two-month plan: `docs/tasks/2026-06-29-delegable-product-site-docs-two-month-plan.md`
- Brand: TUI-005 (`docs/backlog/active/TUI-005-logo-splash.md`).
