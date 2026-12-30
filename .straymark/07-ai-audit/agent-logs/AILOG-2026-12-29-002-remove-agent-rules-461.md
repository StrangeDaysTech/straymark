---
id: AILOG-2026-12-29-002
title: remove deletes the agent files nobody edited (#461)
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
  - cli/src/agent-rules.txt
  - cli/src/commands/remove.rs
  - cli/tests/remove_test.rs
  - docs/adopters/CLI-REFERENCE.md
  - docs/i18n/es/adopters/CLI-REFERENCE.md
  - docs/i18n/zh-CN/adopters/CLI-REFERENCE.md
observability_scope: none
tags: [cli, remove, agents]
related: [AILOG-2026-12-29-001]
---

# AILOG: remove deletes the agent files nobody edited (#461)

## Summary

`straymark remove` now deletes `CLAUDE.md`, `AGENTS.md` and the other agent files when they hold only
StrayMark's text. If somebody edited one, it stays and the command names it.

## Context

`init` writes the whole template when the file does not exist, and `remove` only took out the block
between the markers. The rules around the block stayed, so agents went on creating AILOGs in a project
that no longer used StrayMark.

## Actions Performed

1. `cli/src/agent-rules.txt`: one hash per agent file and template version since the StrayMark name.
2. `remove_injection` takes the block out and compares the rest with that list. It reports whether the
   file was deleted, cleaned, or cleaned but still mentions StrayMark.
3. `remove` prints the files that still mention StrayMark. It also deletes an agent file that is a link
   to one it has just deleted.

## Decisions Made

- **A list in the CLI, not a hash saved by `init`.** The user chose to delete the rules only when they
  are identical to what StrayMark installed. A hash saved at install time would not help the projects
  that already have StrayMark.
- **Blank lines, trailing spaces and line endings do not count as edits.** Earlier updates and Windows
  checkouts change them.
- **An edited file is never trimmed.** Taking out only StrayMark's paragraphs would mean guessing which
  lines are still wanted.

## Impact

- **Functionality**: `remove` deletes files it used to leave.
- **Maintenance**: a change in `dist/dist-templates/directives/` needs a line in the list. A test fails
  and prints it, but CI does not run the tests.
- **Not covered**: `update-framework` still does not refresh the rules outside the markers.
- **Performance / Security / Privacy / Environmental**: N/A.

## Verification

- [x] `cargo test --workspace`: 1096 passed (1090 before, plus the 6 new)
- [x] Real install of fw-4.45.1, then `remove`: only the project's own file is left
- [x] The agent files of the six template versions: all deleted
- [x] Copies of the agent files of four real projects: unedited files deleted, edited files kept
