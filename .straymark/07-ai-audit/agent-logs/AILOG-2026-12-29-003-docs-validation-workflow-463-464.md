---
id: AILOG-2026-12-29-003
title: docs-validation.yml without third-party actions (#463, #464)
status: draft
created: 2026-12-29
agent: claude-opus-5-6
confidence: high
review_required: true
risk_level: medium
eu_ai_act_risk: not_applicable
nist_genai_risks: [value_chain, information_security]
iso_42001_clause: [8]
files_modified:
  - dist/.github/workflows/docs-validation.yml
observability_scope: none
tags: [framework, ci, security, supply-chain]
related: []
---

# AILOG: docs-validation.yml without third-party actions (#463, #464)

## Summary

The workflow StrayMark installs in every adopter's repository no longer uses `tj-actions/changed-files`,
runs with a read-only token, and no longer has the `generate-index` job.

## Context

- The action was pinned by the tag `v44`. In March 2025 someone moved its tags to code that printed
  secrets (CVE-2025-30066).
- `generate-index` never saved `INDEX.md`: `git diff --quiet` ignores untracked files.

## Actions Performed

1. A `git diff` step lists the changed files. In a pull request it compares with the base branch. In a
   push, with the previous commit of the branch, or with the parent commit when there is none.
2. The seven loops and markdownlint read the names from a file.
3. `permissions: contents: read` for the whole workflow.
4. The `generate-index` job is gone.

## Decisions Made

- **`git diff` instead of pinning the action by SHA.** It covers what the workflow needs and leaves no
  third-party code to keep up to date.
- **File names never go into a script as an expression.** The old action escaped them. Without it, a
  file called `$(command).md` in a pull request would run that command.
- **Remove `generate-index` instead of repairing it.** A repaired job would start committing to every
  adopter's `main`. The user approved the removal.

## Impact

- **Security**: no third-party code and no write access in the adopter's CI. The person who merges the
  pull request is the required reviewer.
- **Functionality**: file names with spaces are now read whole.
- **Adopters**: `update-framework` replaces the file without asking.
- **Performance / Privacy / Environmental**: N/A.

## Verification

- [x] `actionlint`: no findings
- [x] The steps of both validation jobs run on test repositories: first push, pull request with `main`
      ahead, several commits, no documents, accents, Chinese characters, spaces, and a name with shell
      commands, which did not run
- [ ] Not run on GitHub Actions: this repository does not use the workflow
