# Contributing to StrayMark

Thank you for your interest in contributing to StrayMark! This document provides guidelines and information for contributors.

**Languages**: English | [Español](docs/i18n/es/CONTRIBUTING.md) | [简体中文](docs/i18n/zh-CN/CONTRIBUTING.md)

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Contributor License Agreement (CLA)](#contributor-license-agreement-cla)
- [How Can I Contribute?](#how-can-i-contribute)
- [Development Setup](#development-setup)
- [Pull Request Process](#pull-request-process)
- [Style Guidelines](#style-guidelines)
- [Documentation Standards](#documentation-standards)

---

## Code of Conduct

This project is governed by our [Contributor Covenant Code of Conduct](CODE_OF_CONDUCT.md). By participating, you are expected to uphold this code.

In short: be respectful, inclusive, and constructive in all interactions. Harassment, discrimination, and trolling are not tolerated. Please read the [full Code of Conduct](CODE_OF_CONDUCT.md) before contributing.

---

## Contributor License Agreement (CLA)

This project requires all contributors to sign a **Contributor License Agreement (CLA)** before their pull requests can be merged. We use [CLA Assistant](https://cla-assistant.io/) to manage this process.

### How it works

1. When you open your first pull request, CLA Assistant will automatically post a comment asking you to sign the CLA.
2. Click the link in the comment to review and sign the agreement.
3. The CLA only needs to be signed once — it covers all future contributions to this project.
4. Once signed, CLA Assistant will update the PR check status and your contribution can proceed to review.

If you have questions about the CLA, please open a [Discussion](https://github.com/StrangeDaysTech/straymark/discussions).

---

## How Can I Contribute?

### Reporting Bugs

Before creating a bug report, please check existing issues to avoid duplicates.

**When reporting a bug, include:**

- A clear, descriptive title
- Steps to reproduce the behavior
- Expected behavior
- Actual behavior
- Screenshots (if applicable)
- Environment details (OS, AI platform, etc.)

### Suggesting Features

Feature suggestions are welcome! Please include:

- A clear description of the feature
- The problem it solves
- Potential implementation approaches
- Any alternatives you've considered

### Improving Documentation

Documentation improvements are highly valued:

- Fix typos or unclear wording
- Add examples
- Improve explanations
- Translate to other languages

### Submitting Code

Code contributions should:

- Fix a bug or implement a feature
- Include appropriate tests (if applicable)
- Follow the project's style guidelines
- Update documentation as needed

---

## Development Setup

### Prerequisites

- **Git**
- **A text editor** (VS Code recommended)
- **Rust toolchain** (for CLI development — install via [rustup.rs](https://rustup.rs/))
- **Node.js 20+** (optional, for markdownlint)

### Setup Steps

1. **Fork the repository**

   Click "Fork" on the [GitHub repository page](https://github.com/StrangeDaysTech/straymark).

2. **Clone your fork**
   ```bash
   git clone https://github.com/your-username/straymark.git
   cd straymark
   ```

3. **Install the pre-commit hook**
   ```bash
   printf '#!/bin/sh\nstraymark validate --staged\n' > .git/hooks/pre-commit
   chmod +x .git/hooks/pre-commit
   ```

4. **Wire the follow-ups merge driver**
   ```bash
   straymark followups install-merge-driver
   ```

   This repo commits a `.gitattributes` line binding
   `.straymark/follow-ups-backlog.md` to a structural merge driver, because the
   registry is otherwise a guaranteed conflict between parallel PRs whose
   "obvious" resolution silently reverts closures ([#391](https://github.com/StrangeDaysTech/straymark/issues/391)).

   The other half of the wiring lives in `.git/config`, which is never
   committed — so **you must run this once per clone**. If you skip it, git
   merges the registry as plain text and the conflicts come back.

5. **Install development tools (optional)**
   ```bash
   # Markdown linting
   npm install -g markdownlint-cli
   ```

6. **Create a branch**
   ```bash
   git checkout -b feat/your-feature-name
   # or
   git checkout -b fix/your-bug-fix
   ```

7. **Make your changes and validate**
   ```bash
   straymark validate
   ```

---

## Pull Request Process

### Before Submitting

- [ ] Run `straymark validate` successfully
- [ ] If you changed Rust code, run `cargo test` at the repository root. CI builds the code but does not run the tests
- [ ] Update documentation if needed
- [ ] Add yourself to CONTRIBUTORS.md (if applicable)
- [ ] Write a clear PR description

### PR Title Format

Use conventional commit format:

```
type(scope): description

Examples:
feat(templates): add template for security reviews
fix(validation): correct regex for file naming
docs(readme): clarify installation steps
chore(ci): update GitHub Actions workflow
```

**Types:**
- `feat` - New feature
- `fix` - Bug fix
- `docs` - Documentation changes
- `chore` - Maintenance tasks
- `refactor` - Code refactoring
- `test` - Test additions or fixes

### PR Description Template

```markdown
## Summary
Brief description of changes

## Motivation
Why is this change needed?

## Changes
- Change 1
- Change 2

## Testing
How were these changes tested?

## Checklist
- [ ] `straymark validate` passes
- [ ] Documentation updated
- [ ] No sensitive information included
```

### Review Process

1. A maintainer will review your PR
2. Address any requested changes
3. Once approved, a maintainer will merge

---

## Style Guidelines

### Markdown

- Use ATX-style headers (`#`, `##`, etc.)
- Use fenced code blocks with language identifiers
- Use tables for structured data
- Keep lines under 120 characters when practical
- Use blank lines to separate sections

### YAML Front-matter

```yaml
---
id: TYPE-YYYY-MM-DD-NNN
title: Clear, descriptive title
status: draft | accepted | deprecated
created: YYYY-MM-DD
# Additional fields as needed
---
```

### File Naming

StrayMark documents:
```
[TYPE]-[YYYY-MM-DD]-[NNN]-[description].md
```

- Use lowercase for description
- Use hyphens to separate words
- Keep descriptions concise but clear

### Code in Scripts

- Use clear variable names
- Add comments for complex logic
- Follow shell/PowerShell best practices

---

## Documentation Standards

### Adding a New Document Type

If you're proposing a new document type:

1. **Create the template**
   - Add `TEMPLATE-NEWTYPE.md` to `dist/.straymark/templates/`
   - Follow existing template patterns

2. **Update governance docs**
   - `dist/.straymark/00-governance/DOCUMENTATION-POLICY.md`
   - `dist/.straymark/00-governance/AGENT-RULES.md`
   - `dist/.straymark/QUICK-REFERENCE.md`

3. **Update agent configs**
   - `dist/dist-templates/directives/` (distribution templates)

4. **Update validation**
   - Add the type to `core/src/document.rs`
   - Add its rules to `cli/src/validation.rs`
   - `dist/.github/workflows/docs-validation.yml`

5. **Document the change**
   - Create an ADR explaining the new type
   - Update the README if needed

### Writing Templates

Templates should include:

- Complete YAML front-matter with all fields
- Clear section headers
- Placeholder text explaining what goes in each section
- Examples where helpful

### Writing Governance Documents

- Be clear and unambiguous
- Use tables for reference information
- Include examples
- Keep rules actionable

---

## CLI Development

The Rust code is a Cargo workspace with four crates. Run the commands from the repository root.

| Folder | Crate | What it is |
|---|---|---|
| `core/` | `straymark-core` | Document model and knowledge graph, shared by the others |
| `cli/` | `straymark-cli` | The `straymark` command |
| `experiment-loom/` | `straymark-loom` | Loom, the web view (experimental) |
| `experiment-baton/` | `straymark-baton` | Baton, the routing adviser (experimental) |

### Building

```bash
cargo build
```

### Running Tests

```bash
cargo test --workspace        # everything
cargo test -p straymark-cli   # only the CLI
```

### Release Build

```bash
cargo build --release
```

The release binary is optimized with LTO and stripped for minimal size.

### Architecture

```
cli/src/
├── main.rs              # Entry point and command definitions
├── commands/            # One file or folder per command
├── validation.rs        # Rules of `straymark validate`
├── compliance.rs        # Checks of `straymark compliance`
├── followups.rs         # Follow-ups registry
├── analysis_engine.rs   # Code complexity
├── metrics_engine.rs    # Governance metrics
├── audit_engine.rs      # Audit reports
├── config.rs            # Checksums of installed files
├── download.rs          # GitHub Releases API
├── inject.rs            # Rules inside CLAUDE.md, AGENTS.md and others
├── manifest.rs          # dist-manifest.yml
├── self_update.rs       # CLI update
└── tui/                 # `straymark explore`
```

### Skills

The skills in `dist/.claude/skills/` are the source. After editing one:

1. Regenerate the Codex and Antigravity versions: `cd cli && cargo run --bin gen_minimal_skills --features dev-tools`. CI checks that they match.
2. Copy the file without changes to `dist/.qoder/skills/` and `dist/.qwen/skills/`.

> **Note**: Each component has its own version and tags (`fw-*`, `cli-*`, `loom-*`, `baton-*`). See [CLI Reference](docs/adopters/CLI-REFERENCE.md#versioning) for details.

---

## Questions?

If you have questions about contributing:

1. Check existing [Issues](https://github.com/StrangeDaysTech/straymark/issues)
2. Check [Discussions](https://github.com/StrangeDaysTech/straymark/discussions)
3. Open a new Discussion for general questions
4. Open an Issue for specific bugs or features

### Adopting StrayMark?

If you're using StrayMark on a real project and want to send telemetry and findings upstream:

1. **Announce it** in the [Adopters discussion category](https://github.com/StrangeDaysTech/straymark/discussions/new?category=adopters) — this records your adoption and what you commit to share.
2. **File findings** as Issues using the *Adopter feedback / upstream finding* template, cross-linked to your adoption discussion.
3. See the [Adopter Feedback guide](docs/adopters/ADOPTER-FEEDBACK.md) for the full flow and the [adopters registry](ADOPTERS.md).

---

## Recognition

Contributors are recognized in:

- GitHub's contributor graph
- Release notes for significant contributions
- CONTRIBUTORS.md (for recurring contributors)

Thank you for helping make StrayMark better!

---

*StrayMark — Because every change tells a story.*

[Strange Days Tech](https://strangedays.tech)
