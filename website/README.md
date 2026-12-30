# Website

This website is built using [Docusaurus](https://docusaurus.io/), a modern static website generator.

## Installation

```bash
npm ci
```

Requires Node.js 20 or later.

## Local development

```bash
npm run dev
```

This command starts the Docusaurus hot-reload development server for one locale.

To preview language switching locally, use:

```bash
npm run start
```

`npm run start` builds all locales and serves the production build, so the locale dropdown routes (`/es`, `/zh-CN`) resolve the same way they do on the deployed site.

## Build

```bash
npm run build
```

This command generates the static site in the `build` directory. Never run two builds at the same time: both write to that directory.

## Where the content lives

| Content | English | Translations |
|---|---|---|
| Documentation | `../docs/` | `../docs/i18n/{es,zh-CN}/`, copied here by `npm run sync:docs` |
| Feature pages | `features/` | `i18n/{locale}/docusaurus-plugin-content-docs-features/current/` |
| Quickstart and privacy | `src/pages/` | `i18n/{locale}/docusaurus-plugin-content-pages/` |
| Blog | `blog/` | `i18n/{locale}/docusaurus-plugin-content-docs-blog/current/` |
| Landing texts | `src/components/` | `i18n/{locale}/code.json` |

`i18n/{locale}/docusaurus-plugin-content-docs/current/` is generated on every build. Edit the files in `../docs/i18n/` instead.

## Deployment

The site deploys by itself. `.github/workflows/deploy-website.yml` builds it and publishes it to GitHub Pages when a change under `website/` or `docs/` reaches `main`, or when the framework version changes.
