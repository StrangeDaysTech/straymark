---
id: AILOG-2026-12-29-001
title: CLI — seven bugs found in the documentation review (#454-#459, #466)
status: accepted
created: 2026-12-29
agent: claude-opus-5-6
confidence: high
review_required: false
risk_level: medium
eu_ai_act_risk: not_applicable
nist_genai_risks: [information_integrity]
iso_42001_clause: [8]
files_modified:
  - cli/src/commands/remove.rs
  - cli/src/commands/repair.rs
  - cli/src/commands/analyze.rs
  - cli/src/commands/new.rs
  - cli/src/commands/charter/audit.rs
  - cli/src/commands/charter/batch_complete.rs
  - cli/src/commands/charter/drift.rs
  - cli/src/framework_files.rs
  - cli/src/framework-files.txt
  - cli/src/config.rs
  - cli/src/validation.rs
observability_scope: none
tags: [cli, remove, repair, analyze, charter, new]
related: []
---

# AILOG: CLI — seven bugs found in the documentation review (#454-#459, #466)

## Summary

Comparing the documentation with the real behavior of the CLI turned up seven bugs. Two of them could
lose work without warning. All were fixed in PR #462. This log was written after that PR was merged,
because it went in without one.

## Actions Performed

| Issue | Fix |
|---|---|
| #454 `remove` | Deletes only the paths a release has shipped, not whole folders |
| #455 `repair` | Keeps the original hash of edited files, and notices a single missing file |
| #456 `analyze` | Accepts files and folders; a missing path is an error |
| #457 `charter` | `drift`, `audit` and `batch-complete` read `execution_ailogs` too |
| #458 pipes | A closed pipe no longer panics |
| #459 `new` | `--title` works in every type and language |
| #466 `repair` | Rewrites damaged StrayMark markers in the agent files |

## Decisions Made

- **A list of shipped paths decides what `remove` may delete.** A folder name does not say who wrote
  its files, and neither does `.checksums.json`, which also records project documents. A test fails when
  `dist/` has a file that is not in `cli/src/framework-files.txt`.
- **An unknown file is kept.** With a framework newer than the CLI, a leftover file is better than a
  deleted document.
- **`repair` does not change the recorded version.** It restores files; it does not update.

## Impact

- **Functionality**: `analyze` on a path that does not exist now exits 1. `charter drift` can fail in
  Charters whose `execution_ailogs` have a pending batch, which it did not read before.
- **Performance / Security / Privacy / Environmental**: N/A.

## Verification

- [x] `cargo test --workspace`: 1090 passed, 23 of them new
- [x] 13 of the 14 new integration tests fail against the previous code
- [x] #454, #455, #459 and #466 repeated on a real install
- [ ] Not tested on a Windows machine: the reading of checksums saved with `\`
