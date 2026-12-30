---
id: AILOG-2026-12-29-004
title: Updates renew the agent rules nobody edited
status: accepted
created: 2026-12-29
agent: claude-opus-5-6
confidence: high
review_required: false
risk_level: medium
eu_ai_act_risk: not_applicable
nist_genai_risks: [human_ai_config]
iso_42001_clause: [8]
files_modified:
  - cli/src/inject.rs
  - dist/STRAYMARK.md
  - docs/adopters/CLI-REFERENCE.md
  - docs/i18n/es/adopters/CLI-REFERENCE.md
  - docs/i18n/zh-CN/adopters/CLI-REFERENCE.md
observability_scope: none
tags: [cli, update, agents]
related: [AILOG-2026-12-29-002]
---

# AILOG: Updates renew the agent rules nobody edited

## Summary

`update-framework` now rewrites the whole agent file (`CLAUDE.md`, `AGENTS.md`…) when the text around
the StrayMark block is still what a release wrote. Until now only the block was renewed.

## Context

`init` writes the rules around the block and nothing touched them again. A project kept the rules of
the day it was installed, whatever later releases corrected. The user approved this follow-up of #461.

## Actions Performed

1. `inject_directive` compares the text around the block with `cli/src/agent-rules.txt`, the list that
   `remove` uses since #461. If it matches, it writes the full template.
2. The same path serves `init`, `update-framework` and `repair`.

## Decisions Made

- **An edited file is not touched outside the block**, not even to add new rules. That text belongs to
  the project.
- **The text must belong to that same file.** If `CLAUDE.md` is a link to `AGENTS.md`, the Claude
  template would otherwise replace the contents of `AGENTS.md`. `remove` does not need this check.
- **No question before renewing.** Nobody edited the text, so there is nothing to lose.

## Impact

- **Functionality**: `straymark update` renews the framework before the CLI. A project that comes from
  an earlier CLI has to run `update-cli` first, or wait for the next framework release. The reference
  says so.
- **Performance / Security / Privacy / Environmental**: N/A.

## Verification

- [x] `cargo test --workspace`: 1099 passed (1096 before, plus the 3 new)
- [x] The agent files of the six template versions, updated to the current one: 37 files, all identical
      to a new installation
- [ ] Not run: `update-framework` against a published release that contains new rules
