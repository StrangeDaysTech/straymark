---
id: AILOG-2026-12-28-001
title: Charter "Files to modify" — with a table, only the table declares files (#447)
status: accepted
created: 2026-12-28
agent: claude-opus-5-6
confidence: high
review_required: false
risk_level: low
eu_ai_act_risk: not_applicable
nist_genai_risks: [information_integrity]
iso_42001_clause: [8]
files_modified:
  - core/src/charter_files.rs
  - cli/tests/charter_drift_test.rs
  - cli/tests/validate_test.rs
  - dist/.straymark/templates/charter/charter-template.md
  - dist/.straymark/templates/charter/i18n/es/charter-template.md
  - dist/.straymark/templates/charter/i18n/zh-CN/charter-template.md
  - docs/adopters/CLI-REFERENCE.md
  - docs/i18n/es/adopters/CLI-REFERENCE.md
  - docs/i18n/zh-CN/adopters/CLI-REFERENCE.md
observability_scope: none
tags: [cli, core, charter, drift, adopter-feedback]
related: []
---

# AILOG: Charter "Files to modify" — only the table declares files (#447)

## Summary

When the `## Files to modify` section of a Charter has a table, the text around the table no longer
declares files. A section with no table is read as before.

## Context

The parser took every backtick path in the section as declared, so "`src/keep.rs` is not modified"
declared `src/keep.rs`. The drift check then worked backwards. Reproduced with CLI 3.49.2:

- **File left alone, as promised:** `Declared in Charter but NOT modified`, exit 1.
- **File changed, against the promise:** `OK No drift detected`, exit 0.

First noted as a side effect in #441. Measured with the parser on Sentinel, Estoa and this repository:
106 Charters have the section and all of them have a table. 18 paths in 8 Charters were declared only
by surrounding text, 13 of them in sentences saying the file is not modified.

## Actions Performed

1. `section_has_table` in `core/src/charter_files.rs`; `parse_files_to_modify` skips lines outside the
   table when it returns true.
2. Core tests for text before, after and between tables, for a table that declares nothing, and for a
   section with no table. CLI tests for `charter drift` (promise kept, promise broken) and `validate`.
3. The rule is documented in the Charter template and `CLI-REFERENCE.md`, in the three locales.

## Decisions Made

- **The presence of a table decides, not the wording.** Detecting the negation ("no se modifica", "not
  touched", "不修改") depends on language and phrasing.
- **A table that declares nothing does not fall back to the text.** Falling back would bring the
  inverted result back for a Charter whose table is not filled in. Drift says that it extracted no
  files instead.
- **The section with no table keeps the old reading**, which is what the bullet form exists for.
- **The deprecated bash script was not changed.** It is unmaintained since fw-4.26.0.

## Impact

- **Functionality**: a Charter that combines a table with bullets declaring more files stops checking
  those bullets. None of the 106 Charters does. `CLI-REFERENCE.md` says to move them into the table.
- **Other readers of the parser**: `status --where`, Loom and Baton follow the same rule once they are
  built with this `core`.
- **Performance / Security / Privacy / Environmental**: N/A.

## Verification

- [x] `cargo test --workspace`: 1047 passed (1041 before, plus the 6 new)
- [x] Merged with the #441/#443 and #444 branches: 1067 passed, no conflicts
- [x] Reading the text again makes five of the new tests fail; looking for the table outside the
      section makes the sixth fail
- [x] `charter drift` before and after on the 104 Charters of Sentinel and Estoa: 8 reports change, all
      because of the 18 paths, and no exit code changes
- [x] `validate --include-charters` before and after on the three repositories: one false
      `CHARTER-FILES-EXIST` disappears in Sentinel; nothing else changes
