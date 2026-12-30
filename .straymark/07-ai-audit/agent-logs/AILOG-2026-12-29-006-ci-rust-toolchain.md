---
id: AILOG-2026-12-29-006
title: CI — install Rust with rustup instead of a third-party action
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
  - .github/workflows/ci.yml
  - .github/workflows/release-baton.yml
  - .github/workflows/release-cli.yml
  - .github/workflows/release-loom.yml
observability_scope: none
tags: [ci, security, supply-chain, release]
related: []
---

# AILOG: CI — install Rust with rustup instead of a third-party action

## Summary

The four workflows that used `dtolnay/rust-toolchain@stable` now call `rustup` directly. The
repository's workflows only use GitHub's own actions.

## Context

`@stable` is a branch, so the code behind it can change at any time. In `release-cli.yml` that code ran
in the job that publishes to crates.io, and in the jobs that build the binaries users download. There is
no sign that the action was ever compromised.

## Actions Performed

Six steps replaced by `rustup toolchain install stable --profile minimal --no-self-update`, with
`--target` where the job builds for a platform, and `rustup default stable`.

## Decisions Made

- **`rustup` instead of pinning the action by SHA.** GitHub's runners already include it, so there is
  no third-party code left to review and update.

## Impact

- **Security**: the publishing jobs run no third-party actions. The person who merges the pull request
  is the required reviewer.
- **Functionality**: the action also turned off incremental compilation, which only makes the two CI
  jobs write some extra files.
- **Performance / Privacy / Environmental**: N/A.

## Verification

- [x] `actionlint` on every workflow
- [x] A temporary workflow ran the same step and built a small program on the four release platforms
- [ ] The release workflows were not run: that would publish a version
