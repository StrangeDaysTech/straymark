---
id: AILOG-2026-12-27-001
title: metrics — the review rate counts recorded outcomes, and an empty population is not 100% (#444)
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

# AILOG: metrics — review rate from recorded outcomes, and the empty population (#444)

## Summary

In text and Markdown, the review rate of `straymark metrics` now counts documents with a recorded
`review_outcome`. The former status-based rate is still shown, as a secondary line, and a period with
nothing to review shows `N/A — no reviews required`. The existing JSON fields keep their names, types
and values; the new figures are added next to them.

## Context

Adopter report from Estoa (#444), confirmed by running CLI 3.49.2:

- **0 of 0 was shown as 100%.** It happens today with the default period in this repository and in
  Sentinel: `Rate: 100% (0/0 reviewed)`.
- **"Reviewed" meant `accepted` or `superseded`**, while `DOCUMENTATION-POLICY.md` defines the
  presence of `review_outcome` as the closure signal, and `validate --check-pending-reviews` uses
  that. On the same 221 Sentinel documents, `metrics` said 207 reviewed (94%) and `validate` listed
  171 as pending. Only 50 carry an outcome. 145 of the 157 accepted documents without one are dated
  after the field was introduced (2026-05-02), so this is not only historical data.
- **For most of them `accepted` is only the initial state.** 144 of those 157 are AILOG or AIDEC,
  whose templates start as `accepted`, so the rate counted them from the day they were written.

## Actions Performed

1. `ReviewOutcomes` counts the latest `review_outcome` of the documents that require review:
   `approved`, `revisions_requested`, `rejected`, `missing`, `unrecognized`. The five add up to
   `total_requiring_review`.
2. `ReviewCompliance::outcome_rate` is the percentage with a recorded outcome, or `None` (`null` in
   JSON) for an empty population. Text and Markdown lead with it. A numeric `0%` is preserved when
   reviews are required and none is recorded.
3. The status-based rate moves to a "By document status" line, and its trend is labelled
   "Reviews completed (by status)". A trend for recorded outcomes is added at the end of the list.
4. The current and the previous period are measured by the same function, `ReviewCompliance::measure`.
5. `CLI-REFERENCE.md` in the three locales documents both measures, what JSON keeps and adds, and the
   drop adopters may see on upgrade.
6. Tests: two in the engine and four through the CLI, covering the fixtures the issue lists plus a
   document reviewed twice through `straymark approve`.

## Decisions Made

- **`outcomes` is an added JSON field, not an opt-in format.** The issue allows either. Adding a
  field does not change any existing one, and a separate format would be a second thing to maintain.
- **The headline rate counts recorded outcomes, in text and Markdown only.** Decided by the maintainer
  on 2026-12-28 among three options: keep the status-based headline, change only what people read, or
  change the JSON as well. It matches the closure signal in `DOCUMENTATION-POLICY.md` and KPI-02
  ("reviewed documents to documents flagged for review"). Changing the meaning of `rate` in JSON was
  rejected because its clients would get a different number without notice.
- **Any of the three outcomes counts as reviewed**, not only `approved`: the policy makes the presence
  of `review_outcome` the signal. An unrecognized value does not count.
- **The status-based trend is labelled, not renamed, in JSON.** Without the label, the
  rate and the trend would give two different counts of reviews in the same report.
- **`rate: 100.0` for an empty population is kept in JSON**, as the issue asks, and documented.
- **`missing` means what `validate` means**: no `review_outcome` at all. A present but unknown value
  is `unrecognized`, so the two commands agree on what is pending.

## Impact

- **Functionality**: the rate people read drops where reviews were not recorded. Over all time,
  Sentinel goes from 94% to 23%; Estoa stays at 23%. Scripts that parse the text `(N/M reviewed)`
  need the JSON output or the new wording.
- **Performance / Security / Privacy / Environmental**: N/A.

## Verification

- [x] `cargo test --workspace`: 1047 passed (1041 before, plus the 6 new)
- [x] JSON of 3.49.2 and of this branch compared on Sentinel, Estoa and this repository, for
      `last-30-days` and `all`: identical once `outcomes`, `outcome_rate` and the last trend are
      removed, and `outcomes` adds up to the denominator in the six cases. The repositories were only
      read.
- [x] Counting the unrecognized value, feeding the headline from the status, or dropping the trend
      label each makes a test fail
- [x] Merged with the #441/#443 and #447 branches: 1067 passed, no conflicts
