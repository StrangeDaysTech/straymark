use chrono::NaiveDate;
use serde::Serialize;

use straymark_core::document::{StrayMarkDocument, DocType};

/// Time period for metrics calculation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Period {
    Last7Days,
    Last30Days,
    Last90Days,
    All,
}

impl Period {
    pub fn label(&self) -> &'static str {
        match self {
            Period::Last7Days => "Last 7 days",
            Period::Last30Days => "Last 30 days",
            Period::Last90Days => "Last 90 days",
            Period::All => "All time",
        }
    }

    pub fn days(&self) -> Option<i64> {
        match self {
            Period::Last7Days => Some(7),
            Period::Last30Days => Some(30),
            Period::Last90Days => Some(90),
            Period::All => None,
        }
    }

    pub fn from_str(s: &str) -> Period {
        match s {
            "last-7-days" => Period::Last7Days,
            "last-30-days" => Period::Last30Days,
            "last-90-days" => Period::Last90Days,
            "all" => Period::All,
            _ => Period::Last30Days,
        }
    }
}

/// Direction of a trend
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum TrendDirection {
    Up,
    Down,
    Stable,
}

impl TrendDirection {
    pub fn symbol(&self) -> &'static str {
        match self {
            TrendDirection::Up => "↑",
            TrendDirection::Down => "↓",
            TrendDirection::Stable => "→",
        }
    }
}

/// Name of the status-based review trend. JSON clients know it by this name;
/// reports add "(by status)" to it.
pub const STATUS_REVIEW_TREND: &str = "Reviews completed";

/// A single trend comparison
#[derive(Debug, Clone, Serialize)]
pub struct Trend {
    pub metric: String,
    pub current: usize,
    pub previous: usize,
    pub direction: TrendDirection,
}

/// Review compliance stats.
///
/// Two measures over the same `review_required` documents (#444):
///
/// - `outcomes` and `outcome_rate` look at `review_outcome`, the closure signal
///   DOCUMENTATION-POLICY §4.5 defines. Reports lead with this one.
/// - `reviewed` and `rate` are **status-based**: they count documents that are
///   `accepted` or `superseded`, whether or not anyone recorded a review.
///   AILOG and AIDEC templates start as `accepted`, so those count from the day
///   they are written. Kept as they were for existing JSON clients.
#[derive(Debug, Clone, Serialize)]
pub struct ReviewCompliance {
    /// The denominator of both rates. Check it before rendering `rate`.
    pub total_requiring_review: usize,
    pub reviewed: usize,
    /// `100.0` when nothing requires review.
    pub rate: f64,
    pub outcomes: ReviewOutcomes,
    /// Percentage with a recorded outcome. `None` (`null` in JSON) when nothing
    /// requires review: 0 of 0 is not full compliance.
    pub outcome_rate: Option<f64>,
}

impl ReviewCompliance {
    fn measure(docs: &[&StrayMarkDocument]) -> Self {
        let requiring_review: Vec<&StrayMarkDocument> = docs
            .iter()
            .copied()
            .filter(|d| d.frontmatter.review_required == Some(true))
            .collect();
        let total = requiring_review.len();
        let percent = |count: usize| (total > 0).then(|| count as f64 / total as f64 * 100.0);

        let reviewed = requiring_review
            .iter()
            .filter(|d| matches!(d.frontmatter.status.as_deref(), Some("accepted" | "superseded")))
            .count();
        let outcomes = ReviewOutcomes::tally(
            requiring_review
                .iter()
                .map(|d| d.frontmatter.review_outcome.as_deref()),
        );

        Self {
            total_requiring_review: total,
            reviewed,
            rate: percent(reviewed).unwrap_or(100.0),
            outcome_rate: percent(outcomes.recorded()),
            outcomes,
        }
    }
}

/// Latest `review_outcome` recorded in the frontmatter of each document that
/// requires review. The five counts add up to `total_requiring_review`.
///
/// This summarises metadata. It does not verify who signed off, and earlier
/// rounds kept in a document's `## Approval` history are not counted.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ReviewOutcomes {
    pub approved: usize,
    pub revisions_requested: usize,
    pub rejected: usize,
    /// No `review_outcome`: pending review, as `validate
    /// --check-pending-reviews` defines it.
    pub missing: usize,
    /// A value outside the three DOCUMENTATION-POLICY defines.
    pub unrecognized: usize,
}

impl ReviewOutcomes {
    fn tally<'a>(outcomes: impl Iterator<Item = Option<&'a str>>) -> Self {
        let mut tally = Self::default();
        for outcome in outcomes {
            let count = match outcome.map(str::trim) {
                Some("approved") => &mut tally.approved,
                Some("revisions_requested") => &mut tally.revisions_requested,
                Some("rejected") => &mut tally.rejected,
                Some(_) => &mut tally.unrecognized,
                None => &mut tally.missing,
            };
            *count += 1;
        }
        tally
    }

    /// Documents with a recorded review, whatever its result. An unrecognized
    /// value is not evidence of one.
    pub fn recorded(&self) -> usize {
        self.approved + self.revisions_requested + self.rejected
    }

    /// One-line summary for the text and Markdown reports. `unrecognized` is
    /// shown only when there is something to fix.
    pub fn summary(&self) -> String {
        let mut line = format!(
            "{} approved, {} revisions requested, {} rejected, {} missing",
            self.approved, self.revisions_requested, self.rejected, self.missing
        );
        if self.unrecognized > 0 {
            line.push_str(&format!(", {} unrecognized", self.unrecognized));
        }
        line
    }
}

/// Complete metrics report
#[derive(Debug, Serialize)]
pub struct MetricsReport {
    pub period: Period,
    pub period_label: String,
    pub period_start: String,
    pub period_end: String,
    pub doc_counts: Vec<(String, usize)>,
    pub total_docs: usize,
    pub review_compliance: ReviewCompliance,
    pub risk_distribution: Vec<(String, usize)>,
    pub agent_activity: Vec<(String, usize)>,
    pub trends: Vec<Trend>,
}

/// Parse a date string in YYYY-MM-DD format
fn parse_date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()
}

/// Check if a document falls within a date range
fn is_in_range(doc: &StrayMarkDocument, start: NaiveDate, end: NaiveDate) -> bool {
    doc.frontmatter
        .created
        .as_deref()
        .and_then(parse_date)
        .is_some_and(|d| d >= start && d <= end)
}

/// Filter documents by date range
fn filter_by_range(docs: &[StrayMarkDocument], start: NaiveDate, end: NaiveDate) -> Vec<&StrayMarkDocument> {
    docs.iter().filter(|d| is_in_range(d, start, end)).collect()
}

/// Calculate metrics for a set of documents.
/// `now` is injectable for testing determinism.
pub fn calculate_metrics(
    docs: &[StrayMarkDocument],
    period: Period,
    now: NaiveDate,
) -> MetricsReport {
    // Determine date range
    let (start, end) = match period.days() {
        Some(days) => {
            let start = now - chrono::Duration::days(days);
            (start, now)
        }
        None => {
            // All time: find earliest doc date, or use a very old date
            let earliest = docs
                .iter()
                .filter_map(|d| d.frontmatter.created.as_deref())
                .filter_map(parse_date)
                .min()
                .unwrap_or(now);
            (earliest, now)
        }
    };

    let filtered = filter_by_range(docs, start, end);

    // Document counts by type (16 types: 12 base + 4 China-specific)
    let type_names = [
        "AILOG", "AIDEC", "ADR", "ETH", "REQ", "TES", "INC", "TDE", "SEC", "MCARD", "SBOM",
        "DPIA",
        // China regulatory artifacts (only present when regional_scope: china)
        "PIPIA", "CACFILE", "TC260RA", "AILABEL",
    ];
    let doc_counts: Vec<(String, usize)> = type_names
        .iter()
        .map(|name| {
            let dt = DocType::from_prefix(name).unwrap();
            let count = filtered.iter().filter(|d| d.doc_type == dt).count();
            (name.to_string(), count)
        })
        .collect();

    let total_docs = filtered.len();

    let review_compliance = ReviewCompliance::measure(&filtered);

    // Risk distribution
    let risk_levels = ["low", "medium", "high", "critical"];
    let risk_distribution: Vec<(String, usize)> = risk_levels
        .iter()
        .map(|level| {
            let count = filtered
                .iter()
                .filter(|d| d.frontmatter.risk_level.as_deref() == Some(level))
                .count();
            (level.to_string(), count)
        })
        .collect();

    // Agent activity
    let mut agent_map: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for doc in &filtered {
        if let Some(agent) = &doc.frontmatter.agent {
            *agent_map.entry(agent.clone()).or_insert(0) += 1;
        }
    }
    let agent_activity: Vec<(String, usize)> = agent_map.into_iter().collect();

    // Trends: compare current vs previous period
    let trends = if let Some(days) = period.days() {
        let prev_end = start - chrono::Duration::days(1);
        let prev_start = prev_end - chrono::Duration::days(days);
        let prev_filtered = filter_by_range(docs, prev_start, prev_end);

        let current_total = filtered.len();
        let prev_total = prev_filtered.len();

        let mut trends = vec![Trend {
            metric: "Total documents".into(),
            current: current_total,
            previous: prev_total,
            direction: trend_direction(current_total, prev_total),
        }];

        let prev_compliance = ReviewCompliance::measure(&prev_filtered);
        trends.push(Trend {
            metric: STATUS_REVIEW_TREND.into(),
            current: review_compliance.reviewed,
            previous: prev_compliance.reviewed,
            direction: trend_direction(review_compliance.reviewed, prev_compliance.reviewed),
        });

        // High risk docs trend
        let current_high = filtered
            .iter()
            .filter(|d| {
                d.frontmatter
                    .risk_level
                    .as_deref()
                    .is_some_and(|r| r == "high" || r == "critical")
            })
            .count();
        let prev_high = prev_filtered
            .iter()
            .filter(|d| {
                d.frontmatter
                    .risk_level
                    .as_deref()
                    .is_some_and(|r| r == "high" || r == "critical")
            })
            .count();

        trends.push(Trend {
            metric: "High/critical risk".into(),
            current: current_high,
            previous: prev_high,
            direction: trend_direction(current_high, prev_high),
        });

        // Last, so the position of the existing entries does not change in JSON.
        let recorded = review_compliance.outcomes.recorded();
        let prev_recorded = prev_compliance.outcomes.recorded();
        trends.push(Trend {
            metric: "Reviews with a recorded outcome".into(),
            current: recorded,
            previous: prev_recorded,
            direction: trend_direction(recorded, prev_recorded),
        });

        trends
    } else {
        vec![]
    };

    MetricsReport {
        period,
        period_label: period.label().into(),
        period_start: start.format("%Y-%m-%d").to_string(),
        period_end: end.format("%Y-%m-%d").to_string(),
        doc_counts,
        total_docs,
        review_compliance,
        risk_distribution,
        agent_activity,
        trends,
    }
}

fn trend_direction(current: usize, previous: usize) -> TrendDirection {
    if current > previous {
        TrendDirection::Up
    } else if current < previous {
        TrendDirection::Down
    } else {
        TrendDirection::Stable
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use straymark_core::document::Frontmatter;
    use std::path::PathBuf;

    fn make_doc(
        filename: &str,
        doc_type: DocType,
        fm: Frontmatter,
    ) -> StrayMarkDocument {
        StrayMarkDocument {
            path: PathBuf::from(format!(".straymark/test/{}", filename)),
            filename: filename.to_string(),
            doc_type,
            frontmatter: fm,
            body: String::new(),
        }
    }

    #[test]
    fn test_empty_docs() {
        let now = NaiveDate::from_ymd_opt(2026, 3, 26).unwrap();
        let report = calculate_metrics(&[], Period::Last30Days, now);
        assert_eq!(report.total_docs, 0);
        // The status-based field keeps its value; reports must not show it as 100%.
        assert_eq!(report.review_compliance.rate, 100.0);
        assert_eq!(report.review_compliance.outcome_rate, None);
        assert_eq!(report.review_compliance.outcomes, ReviewOutcomes::default());
    }

    #[test]
    fn test_doc_counts() {
        let now = NaiveDate::from_ymd_opt(2026, 3, 26).unwrap();
        let docs = vec![
            make_doc("AILOG-2026-03-20-001-test.md", DocType::Ailog, Frontmatter {
                created: Some("2026-03-20".into()),
                ..Default::default()
            }),
            make_doc("AILOG-2026-03-21-002-test2.md", DocType::Ailog, Frontmatter {
                created: Some("2026-03-21".into()),
                ..Default::default()
            }),
            make_doc("ETH-2026-03-22-001-review.md", DocType::Eth, Frontmatter {
                created: Some("2026-03-22".into()),
                ..Default::default()
            }),
        ];
        let report = calculate_metrics(&docs, Period::Last30Days, now);
        assert_eq!(report.total_docs, 3);
        let ailog_count = report.doc_counts.iter().find(|(t, _)| t == "AILOG").unwrap().1;
        assert_eq!(ailog_count, 2);
    }

    #[test]
    fn test_review_compliance() {
        let now = NaiveDate::from_ymd_opt(2026, 3, 26).unwrap();
        let docs = vec![
            make_doc("ETH-2026-03-20-001-review.md", DocType::Eth, Frontmatter {
                created: Some("2026-03-20".into()),
                review_required: Some(true),
                status: Some("accepted".into()),
                ..Default::default()
            }),
            make_doc("SEC-2026-03-21-001-assess.md", DocType::Sec, Frontmatter {
                created: Some("2026-03-21".into()),
                review_required: Some(true),
                status: Some("draft".into()),
                ..Default::default()
            }),
        ];
        let report = calculate_metrics(&docs, Period::Last30Days, now);
        assert_eq!(report.review_compliance.total_requiring_review, 2);
        assert_eq!(report.review_compliance.reviewed, 1);
        assert!((report.review_compliance.rate - 50.0).abs() < 0.01);
    }

    /// #444: the status-based rate and the recorded outcomes answer different
    /// questions, and the outcomes add up to the denominator.
    #[test]
    fn test_review_outcomes_are_counted_apart_from_status() {
        let now = NaiveDate::from_ymd_opt(2026, 3, 26).unwrap();
        let review = |n: u32, required: bool, status: &str, outcome: Option<&str>| {
            make_doc(&format!("ETH-2026-03-20-{n:03}-r.md"), DocType::Eth, Frontmatter {
                created: Some("2026-03-20".into()),
                review_required: Some(required),
                status: Some(status.into()),
                review_outcome: outcome.map(String::from),
                ..Default::default()
            })
        };
        let docs = vec![
            review(1, true, "accepted", Some("approved")),
            review(2, true, "accepted", Some("approved")),
            review(3, true, "accepted", None), // accepted, nobody recorded a review
            review(4, true, "draft", Some("rejected")), // reviewed, not accepted
            review(5, true, "superseded", None),
            review(6, true, "draft", Some("revisions_requested")),
            review(7, true, "draft", Some("lgtm")),
            review(8, false, "accepted", Some("approved")), // review not required
        ];
        let rc = calculate_metrics(&docs, Period::Last30Days, now).review_compliance;

        // Status-based measure, unchanged: 4 of 7 are accepted or superseded.
        assert_eq!((rc.total_requiring_review, rc.reviewed), (7, 4));
        assert!((rc.rate - 400.0 / 7.0).abs() < 0.01);

        // Recorded outcomes: 2 approved, 1 revisions requested, 1 rejected. The
        // unrecognized value is not one of them.
        assert_eq!(rc.outcomes.recorded(), 4);
        assert!((rc.outcome_rate.unwrap() - 400.0 / 7.0).abs() < 0.01);

        assert_eq!(
            rc.outcomes,
            ReviewOutcomes {
                approved: 2,
                revisions_requested: 1,
                rejected: 1,
                missing: 2,
                unrecognized: 1,
            }
        );
        let o = &rc.outcomes;
        assert_eq!(
            o.approved + o.revisions_requested + o.rejected + o.missing + o.unrecognized,
            rc.total_requiring_review
        );
    }

    #[test]
    fn test_zero_rate_is_still_a_rate() {
        let now = NaiveDate::from_ymd_opt(2026, 3, 26).unwrap();
        let docs = vec![make_doc("ETH-2026-03-20-001-r.md", DocType::Eth, Frontmatter {
            created: Some("2026-03-20".into()),
            review_required: Some(true),
            status: Some("draft".into()),
            ..Default::default()
        })];
        let rc = calculate_metrics(&docs, Period::Last30Days, now).review_compliance;
        assert_eq!((rc.rate, rc.outcome_rate), (0.0, Some(0.0)));
    }

    #[test]
    fn test_period_filtering() {
        let now = NaiveDate::from_ymd_opt(2026, 3, 26).unwrap();
        let docs = vec![
            make_doc("AILOG-2026-03-25-001-recent.md", DocType::Ailog, Frontmatter {
                created: Some("2026-03-25".into()),
                ..Default::default()
            }),
            make_doc("AILOG-2025-01-01-001-old.md", DocType::Ailog, Frontmatter {
                created: Some("2025-01-01".into()),
                ..Default::default()
            }),
        ];
        let report = calculate_metrics(&docs, Period::Last7Days, now);
        assert_eq!(report.total_docs, 1);
    }

    #[test]
    fn test_trend_direction() {
        assert_eq!(trend_direction(5, 3), TrendDirection::Up);
        assert_eq!(trend_direction(2, 4), TrendDirection::Down);
        assert_eq!(trend_direction(3, 3), TrendDirection::Stable);
    }
}
