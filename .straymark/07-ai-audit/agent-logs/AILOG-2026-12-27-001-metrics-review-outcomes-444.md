---
id: AILOG-2026-12-27-001
title: metrics — an empty review population is not 100%, and recorded outcomes are shown apart (#444)
status: accepted
created: 2026-12-27
agent: claude-opus-5-6
confidence: high
review_required: false
risk_level: low
eu_ai_act_risk: not_applicable
nist_genai_risks: [information_integrity]
iso_42001_clause: [9]
files_modified:
  - cli/src/metrics_engine.rs
  - cli/src/commands/metrics.rs
  - cli/tests/metrics_test.rs
  - docs/adopters/CLI-REFERENCE.md
  - docs/i18n/es/adopters/CLI-REFERENCE.md
  - docs/i18n/zh-CN/adopters/CLI-REFERENCE.md
observability_scope: none
tags: [cli, metrics, review, adopter-feedback]
related: []
---

# AILOG: metrics — empty review population and recorded outcomes (#444)

## Summary

`straymark metrics` now shows `N/A — no reviews required` when a period has nothing to review, and
prints the recorded `review_outcome` counts next to the existing rate, which is labelled as
status-based. The existing JSON fields keep their names, types and values.

## Context

Adopter report from Estoa (#444), confirmed by running CLI 3.49.2:

- **0 of 0 was shown as 100%.** It happens today with the default period in this repository and in
  Sentinel: `Rate: 100% (0/0 reviewed)`.
- **"Reviewed" meant `accepted` or `superseded`**, while `DOCUMENTATION-POLICY.md` defines the
  presence of `review_outcome` as the closure signal, and `validate --check-pending-reviews` uses
  that. On the same 221 Sentinel documents, `metrics` said 207 reviewed (94%) and `validate` listed
  171 as pending. Only 50 carry an outcome. 145 of the 157 accepted documents without one are dated
  after the field was introduced (2026-05-02), so this is not only historical data.

## Actions Performed

1. `ReviewOutcomes` counts the latest `review_outcome` of the documents that require review:
   `approved`, `revisions_requested`, `rejected`, `missing`, `unrecognized`. The five add up to
   `total_requiring_review`.
2. `ReviewCompliance::applicable_rate()` returns `None` for an empty population. Text and Markdown
   go through it. A numeric `0%` is preserved when reviews are required and none qualifies.
3. Text and Markdown label the rate "by status" and its counts "accepted or superseded".
4. `CLI-REFERENCE.md` in the three locales documents both measures and the denominator guard.
5. Tests: two in the engine and four through the CLI, covering the fixtures the issue lists plus a
   document reviewed twice through `straymark approve`.

## Decisions Made

- **`outcomes` is an added JSON field, not an opt-in format.** The issue allows either. Adding a
  field does not change any existing one, and a separate format would be a second thing to maintain.
- **The headline rate stays status-based.** Switching it to `review_outcome` would move Sentinel
  from 94% to 23% in one release, and that figure feeds KPI-02. Showing both first lets adopters see
  the gap. Whether to switch is the maintainer's decision, and it is not taken here.
- **`rate: 100.0` for an empty population is kept in JSON**, as the issue asks, and documented.
- **`missing` means what `validate` means**: no `review_outcome` at all. A present but unknown value
  is `unrecognized`, so the two commands agree on what is pending.

## Impact

- **Functionality**: human-readable output changes. Scripts that parse the text `(N/M reviewed)`
  need the JSON output or the new wording.
- **Performance / Security / Privacy / Environmental**: N/A.

## Verification

- [x] `cargo test --workspace`: 1047 passed (1041 before, plus the 6 new)
- [x] JSON of 3.49.2 and of this branch compared on Sentinel, Estoa and this repository, for
      `last-30-days` and `all`: identical once `outcomes` is removed, and `outcomes` adds up to the
      denominator in the six cases. The repositories were only read.
