---
id: AIDEC-2026-12-27-001
title: Charter "Files to modify" — one path per row, reported rather than guessed
status: accepted
created: 2026-12-27
agent: claude-opus-5-6
confidence: high
review_required: false
risk_level: low
eu_ai_act_risk: not_applicable
nist_genai_risks: [information_integrity]
iso_42001_clause: []
tags: [cli, core, charter, drift, adopter-feedback]
related:
  - 07-ai-audit/agent-logs/AILOG-2026-12-27-002-charter-files-table-grammar-443-441.md
---

# AIDEC: Charter "Files to modify" — one path per row

## Context

A table row of `## Files to modify` declares the first backtick path of its File cell. When the cell
names several, the others are dropped without a word (#443). `charter drift` then reports
"OK No drift detected" for a declared file that was never modified, and `validate` does not notice
that it does not exist. The issue accepts either reading every path or a line-specific diagnostic.

## Problem

What should StrayMark do with the paths it does not read today?

## Alternatives Considered

1. **Read every path in the cell.** Bullets already work this way, and it needs nothing from the
   author. But of the 33 such rows in Sentinel's Charters, 15 use a bare name for a file that is not
   at the project root, as in `` `cmd/sentinel/wire.go` + `wire_gen.go` ``, and one of those is a
   rename (`` `readonly_invariant_test.go` → `mutation_gated_test.go` ``). Read literally, both
   checks would report false problems.
2. **Read every path and resolve bare names against the first path's directory.** It fits
   `wire_gen.go`, but not `` `.straymark/dist-manifest.yml`, `STRAYMARK.md` `` (Sentinel), whose second
   file is at the root, nor a rename. A wrong guess would be as silent as today's omission.
3. **Declare the first path only, and report the rest with their line number.**

## Decision

**Chosen**: alternative 3, which the maintainer approved on 2026-12-27.

- `validate --include-charters` emits `CHARTER-FILES-ROW`, a warning like its sibling
  `CHARTER-FILES-EXIST`: Charters written before the rule have such rows.
- `charter drift` lists the unread paths and does not print "in sync" when there are any. **The exit
  code does not change.** What drift should return when it cannot check something is the open
  question of #424, and it should be answered once for every case.
- An exemption tag applies to the path it follows. `` `a.rs` and `b.rs` (new) `` used to exempt
  `a.rs`; it no longer does.
- A `(relocated: …)` target is metadata, never a second path.

## Consequences

### Positive

- No declared path is ignored silently, and nothing is declared that the author did not write.

### Negative

- Existing Charters get new warnings: 33 rows in Sentinel and 13 in Estoa.
- An author has to split the row to get the check.

## Related Finding

A `dir/` row matched nothing (#441), because git never reports a path ending in `/`. It now covers
the directory's contents, like `dir/*`. This needed no choice between alternatives: the row had no
other possible meaning.
