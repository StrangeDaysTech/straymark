# Documentation

This directory contains StrayMark's user-facing documentation, organized by audience.

## Structure

```
docs/
├── intro.md            # Home page of the documentation site
├── adopters/           # For teams adopting StrayMark
│   ├── ADOPTION-GUIDE.md
│   ├── CLI-REFERENCE.md
│   ├── WORKFLOWS.md
│   ├── LOOM.md
│   ├── BATON.md
│   └── ADOPTER-FEEDBACK.md
├── contributors/       # For developers contributing to StrayMark
│   ├── DESIGN-PRINCIPLES.md
│   ├── WHAT-IS-A-CHARTER.md
│   ├── PR-AND-COMMIT-DOCUMENTATION.md
│   └── TRANSLATION-GUIDE.md
├── decisions/          # Historical proposals
└── i18n/               # Translations: es/ and zh-CN/, with the same structure
```

## Versioning

StrayMark uses independent version tags: `fw-*` for the framework, `cli-*` for the CLI, and `loom-*` and `baton-*` for the experimental components. See the [CLI Reference](adopters/CLI-REFERENCE.md#versioning) for details.

## For Adopters

| Document | Description |
|----------|-------------|
| [ADOPTION-GUIDE.md](adopters/ADOPTION-GUIDE.md) | Step-by-step guide for adopting StrayMark in new or existing projects |
| [CLI-REFERENCE.md](adopters/CLI-REFERENCE.md) | Complete CLI command reference with flags, arguments, and examples |
| [WORKFLOWS.md](adopters/WORKFLOWS.md) | Recommended daily workflows, update cadences, and team patterns |
| [LOOM.md](adopters/LOOM.md) | Loom and the architecture map (experimental) |
| [BATON.md](adopters/BATON.md) | Baton, cost-aware routing advice (experimental) |
| [ADOPTER-FEEDBACK.md](adopters/ADOPTER-FEEDBACK.md) | How to announce your adoption and send findings |

## For Contributors

| Document | Description |
|----------|-------------|
| [CONTRIBUTING.md](../CONTRIBUTING.md) | Development setup, PR process, style guidelines |
| [DESIGN-PRINCIPLES.md](contributors/DESIGN-PRINCIPLES.md) | The principles behind product decisions |
| [WHAT-IS-A-CHARTER.md](contributors/WHAT-IS-A-CHARTER.md) | What a Charter is and what it is not |
| [PR-AND-COMMIT-DOCUMENTATION.md](contributors/PR-AND-COMMIT-DOCUMENTATION.md) | How to write commits and pull requests |
| [TRANSLATION-GUIDE.md](contributors/TRANSLATION-GUIDE.md) | Rules and guidelines for translating StrayMark documentation |

## Key References

| Document | Description |
|----------|-------------|
| [QUICK-REFERENCE.md](../dist/.straymark/QUICK-REFERENCE.md) | One-page cheat sheet: document types, naming, metadata |
| [STRAYMARK.md](../dist/STRAYMARK.md) | Unified governance rules (source of truth) |

## Translations

| Language | Documents |
|----------|-----------|
| [Español](i18n/es/README.md) | All, except TRANSLATION-GUIDE and PR-AND-COMMIT-DOCUMENTATION |
| [简体中文](i18n/zh-CN/README.md) | All, except TRANSLATION-GUIDE and PR-AND-COMMIT-DOCUMENTATION |

---

> **Note**: Development governance documentation (policies, templates, agent rules) lives in [`dist/.straymark/`](../dist/.straymark/) — not in this directory. See [QUICK-REFERENCE.md](../dist/.straymark/QUICK-REFERENCE.md) for an overview.
