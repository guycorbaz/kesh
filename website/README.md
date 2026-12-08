# Kesh marketing website

Static HTML site published to GitHub Pages from `website/` on every push to `main`.

## Stack

- **HTML5** — no framework, no build step, no JavaScript.
- **One stylesheet**, `css/style.css`, light theme only (the application has no dark theme).
- System font stack (no external font, no third-party request).

## Pages

French at the root, English under `en/`. Every page has a language switch to its counterpart.

| French | English | Purpose |
|--------|---------|---------|
| `index.html` | `en/index.html` | Home — what Kesh does, screenshots, who it is for, calls to install and to download the brochure |
| `installer.html` | `en/install.html` | Installation in five steps, links to the README procedure and the manuals (URLs pinned to the release tag) |
| `roadmap.html` | `en/roadmap.html` | Upcoming features only — no dates, no version numbers, no fixes; links to the release notes |
| `about.html` | `en/about.html` | Why Kesh, licence, data sovereignty, what Kesh does not do |
| `issues.html` | `en/issues.html` | Report a problem, suggest a feature; links by GitHub label |
| `404.html` | — | Bilingual; served at any path, so every link in it is absolute |

The old addresses (`index.html`, `about.html`, `roadmap.html`, `issues.html`, `404.html`) still answer: the README and external sites link to them.

## What the site may say

Only what the latest release does (CLAUDE.md, *Une promesse fausse dans la documentation est un défaut*). At each release: the raw-file URLs of the repository and the `releases/download/…` URLs move to the new tag, never `main`; the roadmap loses what shipped. Also at each release (refs #1941): replace every previous version number (`X.Y.Z` / `vX.Y.Z`) left in `website/` by the release version (raw links, `releases/download`, `blob`, the image tag `gcorbaz/kesh:X.Y.Z`); the English site links to `kesh-brochure-en-X.Y.Z.pdf` (`make brochure-en`), attached to the release. Screenshots come from `img/vitrine/` (demonstration data only).

## Local preview

Any static server works:

```sh
cd website
python3 -m http.server 8000
# → http://localhost:8000
```

## Deployment

Triggered by `.github/workflows/deploy-pages.yml` on every push to `main` that touches `website/**`. The workflow uploads `website/` as a Pages artifact via `actions/upload-pages-artifact@v3`.

### One-time setup (repo admin)

In **Settings → Pages** of the GitHub repository:

1. **Source**: select **GitHub Actions** (not the legacy "Deploy from a branch").
2. The first successful workflow run publishes the site to `https://guycorbaz.github.io/kesh/`.

A custom domain can be configured later by adding a `CNAME` file with the domain inside this `website/` directory, plus a DNS record at the registrar.

## Editing

- **Copy / wording** → edit the relevant `.html` file directly.
- **Visual tweaks** → edit `css/style.css`.
- **New page** → copy an existing page of the same language (keeps header, language switch and footer), and add its counterpart in the other language.

The `.nojekyll` file disables Jekyll preprocessing so file paths starting with `_` work as expected.
