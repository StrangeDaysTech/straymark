---
id: AILOG-2026-12-27-002
title: Charter "Files to modify" — directory rows cover their contents, multi-path cells are reported (#441, #443)
status: accepted
created: 2026-12-27
agent: claude-opus-5-6
confidence: high
review_required: false
risk_level: low
eu_ai_act_risk: not_applicable
nist_genai_risks: [information_integrity]
iso_42001_clause: []
files_modified:
  - core/src/charter_files.rs
  - core/src/drift.rs
  - cli/src/commands/charter/drift.rs
  - cli/src/validation.rs
  - cli/tests/charter_drift_test.rs
  - cli/tests/validate_test.rs
  - dist/.straymark/templates/charter/charter-template.md
  - dist/.straymark/templates/charter/i18n/es/charter-template.md
  - dist/.straymark/templates/charter/i18n/zh-CN/charter-template.md
  - docs/adopters/CLI-REFERENCE.md
  - docs/i18n/es/adopters/CLI-REFERENCE.md
  - docs/i18n/zh-CN/adopters/CLI-REFERENCE.md
observability_scope: none
tags: [core, cli, charter, drift, adopter-feedback]
related:
  - 07-ai-audit/decisions/AIDEC-2026-12-27-001-charter-files-row-grammar.md
---

# AILOG: Charter "Files to modify" table grammar (#441, #443)

## Summary

Two adopter reports about the same table. A `dir/` row now covers everything beneath the directory,
and a cell that names several paths is reported instead of being cut down to the first one in
silence.

## Context

- **#441.** `charter drift` compared `dir/` literally, and git never reports a path ending in `/`.
  The row always came out as "not modified" and every file under it as "not declared". There are 63
  such rows in the Charters of Sentinel (29) and Estoa (34).
- **#443.** Only the first path of a File cell was read. With `` `src/a.rs` and `src/b.rs` `` and only
  `a.rs` modified, CLI 3.49.2 prints "OK No drift detected" and exits 0. With the row split, it
  reports `b.rs` and exits 1.

## Actions Performed

1. `core::drift::wildcard_satisfied_by`: a declaration ending in `/` matches like `dir/*`. Everything
   that shares the matcher follows, including the "in progress" state of `status --where` and Loom.
2. `core::charter_files`: `multi_path_rows` returns the rows with unread paths and their line number.
   The section scan and the row parsing are now shared by it and `parse_files_to_modify`.
3. An exemption tag no longer reaches a neighboring path in the same cell.
4. `validate --include-charters`: new warning `CHARTER-FILES-ROW`.
5. `charter drift`: lists the unread paths and withholds the "in sync" verdict.
6. The Charter template (three locales) and `CLI-REFERENCE.md` (three locales) state the grammar.

## Decisions Made

- Report instead of guess: AIDEC-2026-12-27-001.
- A symbol such as `` `Sender.SendOne` `` passes the path heuristic. The diagnostic skips names whose
  "extension" mixes upper and lower case. What counts as a declared path is unchanged.
- **Not changed**: paths mentioned in prose inside the section are still read as declarations, the
  neighboring effect #441 describes. Reading them is the documented legacy form, so removing it needs
  its own decision.
- **Not changed**: a directory written without the trailing slash is still a literal path.
- The deprecated bash script keeps its old behavior.

## Impact

- **Functionality**: fewer false scope expansions, plus new warnings on existing multi-path rows (33
  in Sentinel, 13 in Estoa). Exit codes change only where a `dir/` row was the sole omission.
- **Performance / Security / Privacy / Environmental**: N/A.

## Verification

- [x] `cargo test --workspace`: 1055 passed (1041 before, plus the 14 new); 1061 merged with the #444 branch
- [x] The tests fail when each part of the fix is reverted: directory matching, tag scope,
      relocation target, symbol filter
- [x] Estoa's Charter 08 (identity and authorization), in a throwaway clone with its `evidencia/*`
      workaround row removed: 13660 false scope expansions with 3.49.2, none on this branch
- [x] `validate --include-charters` on Sentinel, Estoa and this repository, before and after: only
      `CHARTER-FILES-ROW` warnings are added
- [x] `charter drift` with 3.49.2 and with this branch on Sentinel's 67 Charters (`HEAD~150..HEAD`): 13
      reports change, every difference is a `dir/` row or a file beneath one, and three exit codes go
      from 1 to 0 because such a row was the only omission
