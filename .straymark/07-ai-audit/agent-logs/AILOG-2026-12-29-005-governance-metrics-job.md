---
id: AILOG-2026-12-29-005
title: docs-validation.yml — the metrics job counts the right documents
status: accepted
created: 2026-12-29
agent: claude-opus-5-6
confidence: high
review_required: false
risk_level: low
eu_ai_act_risk: not_applicable
nist_genai_risks: [information_integrity]
iso_42001_clause: [9]
files_modified:
  - dist/.github/workflows/docs-validation.yml
observability_scope: none
tags: [framework, ci, metrics]
related: [AILOG-2026-12-29-003]
---

# AILOG: docs-validation.yml — the metrics job counts the right documents

## Summary

The `governance-metrics` job of the workflow that adopters receive had three errors in its report. All
three are fixed.

## Context

| Error | Cause |
|---|---|
| A risk level with no documents broke the table | `grep -c` prints `0` and exits 1, so `\|\| echo 0` printed a second zero |
| Recent documents were always 0 | It compared file dates with a pipe created at that moment |
| The framework's guides counted as project documents | The search covered every file with a `risk_level:` line |

## Actions Performed

1. The job builds one list of typed documents and takes every figure from it.
2. Recent documents come from the git history of the last 7 days, so the checkout fetches it.

## Impact

- **Functionality**: the figures of an adopter can go down. In Sentinel, the risk levels added up to 367
  with 331 documents; now they add up to 331.
- **Performance**: the checkout downloads the full history, as the other jobs already do.
- **Security / Privacy / Environmental**: N/A.

## Verification

- [x] `actionlint`: no findings
- [x] The step run before and after on copies of Sentinel and this repository, and on an empty project
- [ ] Not run on GitHub Actions: this repository does not use the workflow
