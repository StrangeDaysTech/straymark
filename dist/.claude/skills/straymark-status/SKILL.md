---
name: straymark-status
description: Show StrayMark documentation status. Use to verify if AI agents properly documented their changes.
allowed-tools: Read, Glob, Bash(git diff *, git log *, git status *, date *, straymark analyze *)
---

# StrayMark Status Skill

This skill checks the documentation status of the StrayMark in the current project.

## Instructions

When invoked, perform the following checks and display the results:

### 1. Find Recent StrayMark Documents

Search for StrayMark documents created or modified in the last hour:

```bash
# Committed in the last hour
git log --since="1 hour ago" --name-only --pretty=format: -- ".straymark/**/*.md" | sort -u | grep -v "^$"

# PLUS uncommitted StrayMark docs (staged + unstaged + untracked) — this skill runs
# pre-commit, so newly created docs are usually NOT in the git log yet.
git status --porcelain -- ".straymark" | grep '\.md$'
```

If git is not available or the directory is not a git repo, use file modification times.
Check these directories for each document type:

| Type | Prefix | Directory |
|------|--------|-----------|
| AILOG | `AILOG-` | `.straymark/07-ai-audit/agent-logs/` |
| AIDEC | `AIDEC-` | `.straymark/07-ai-audit/decisions/` |
| ADR | `ADR-` | `.straymark/02-design/decisions/` |
| ETH | `ETH-` | `.straymark/07-ai-audit/ethical-reviews/` |
| REQ | `REQ-` | `.straymark/01-requirements/` |
| TES | `TES-` | `.straymark/04-testing/` |
| INC | `INC-` | `.straymark/05-operations/incidents/` |
| TDE | `TDE-` | `.straymark/06-evolution/technical-debt/` |
| SEC | `SEC-` | `.straymark/08-security/` |
| MCARD | `MCARD-` | `.straymark/09-ai-models/` |
| SBOM | `SBOM-` | `.straymark/07-ai-audit/` |
| DPIA | `DPIA-` | `.straymark/07-ai-audit/ethical-reviews/` |
| PIPIA | `PIPIA-` | `.straymark/07-ai-audit/ethical-reviews/` |
| CACFILE | `CACFILE-` | `.straymark/07-ai-audit/regulatory-filings/` |
| TC260RA | `TC260RA-` | `.straymark/07-ai-audit/risk-assessments/` |
| AILABEL | `AILABEL-` | `.straymark/09-ai-models/labeling/` |

The last four exist only when `regional_scope` in `.straymark/config.yml` includes `china`.

Also enumerate **Charters** (bounded units of work — distinct from doc types; see STRAYMARK.md §15):

```bash
# Charters list with status counts (declared / in-progress / closed)
straymark charter list 2>/dev/null
```

If the project has no Charters yet but the work clearly fits the trigger (multi-session implementation block, >5 tasks across phases, audit value), surface that as a gap in the Display Results step and recommend `/straymark-charter-new`.

### 2. Find Modified Source Files

Identify source files that were modified and might need documentation:

```bash
# Modified source files in the CURRENT work — label each block.
# Avoid `HEAD~1..HEAD`: it lists the previous commit's files, not current work.
git diff --cached --name-only           # staged
git diff --name-only                    # unstaged
git status --porcelain | awk '/^\?\?/ {print $2}'   # untracked
```

Filter to show only files that might need documentation:
- Exclude: `*.md`, `*.json`, `*.yml`, `*.yaml`, `*.lock`, `package-lock.json`
- Include: `*.ts`, `*.js`, `*.tsx`, `*.jsx`, `*.py`, `*.go`, `*.rs`, `*.java`, `*.cs`, `*.rb`, `*.php`

Run complexity analysis on modified source files:

```bash
# Analyze complexity of changed files (primary method for AILOG trigger)
# Pass the files found above: without a path it analyzes the whole project.
# Leave out deleted files, a path that does not exist is an error.
straymark analyze <changed-files> --output json
# If CLI unavailable, fall back to line count heuristic in step 3
```

### 3. Analyze Documentation Gaps

For each modified source file, check if there's a corresponding StrayMark document. These are the triggers of `AGENT-RULES.md` §2, which is the authority:
- Complex code (`straymark analyze` reports `summary.above_threshold > 0`; **fallback** if CLI unavailable: >20 lines of business logic) should have an AILOG
- Changes in auth, authorization or personal data should have an AILOG (`risk_level: high`) and an ETH draft
- Changes in a public API or the database schema should have an AILOG, and maybe an ADR
- Changes in ML models or AI prompts should have an AILOG with human review
- Security-critical dependency changes should have an AILOG with human review
- OpenTelemetry instrumentation changes should have an AILOG tagged `observabilidad`
- A choice between technical alternatives should have an AIDEC
- Multi-session implementation blocks (>1 day, >5 tasks, multi-phase) should have an open or closed **Charter** at `.straymark/charters/`

### 4. Display Results

Format the output as follows:

```
StrayMark Status
================================================================================

Recent Documents (last hour):
  [checkmark] AILOG-2025-01-27-001-implement-auth.md
  [checkmark] AIDEC-2025-01-27-001-auth-strategy.md

Modified Files Without Documentation:
  [warning] src/auth/login.ts (cognitive: 12, threshold: 8)
  [warning] src/api/users.ts (cognitive: 9, threshold: 8)

Summary:
  Documents created: 2
  Files needing review: 2

Use /straymark-status after making changes to verify documentation compliance.
```

### Symbol Legend

- `[checkmark]` = Documentation exists (use checkmark symbol)
- `[warning]` = May need documentation (use warning symbol)
- `[info]` = Informational (use info symbol)

### Edge Cases

1. **No git repository**: Show message explaining git is required for full functionality
2. **No recent documents**: Show "No StrayMark documents created in the last hour (committed or in the working tree)"
3. **No modified files**: Show "No source files modified recently"
4. **Empty .straymark directory**: Show warning that StrayMark may not be properly set up

### Additional Notes

- This skill is read-only and does not create or modify files
- Run this after completing development tasks to verify documentation compliance
- If files need documentation, remind the user of the StrayMark rules
