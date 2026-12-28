use assert_cmd::cargo_bin_cmd;
use predicates::prelude::*;
use tempfile::TempDir;

/// Helper to create a minimal StrayMark installation
fn setup_straymark(dir: &std::path::Path) {
    let straymark = dir.join(".straymark");
    std::fs::create_dir_all(straymark.join("00-governance")).unwrap();
    std::fs::create_dir_all(straymark.join("07-ai-audit/agent-logs")).unwrap();
    std::fs::create_dir_all(straymark.join("07-ai-audit/decisions")).unwrap();
    std::fs::create_dir_all(straymark.join("07-ai-audit/ethical-reviews")).unwrap();
    std::fs::create_dir_all(straymark.join("08-security")).unwrap();
    std::fs::create_dir_all(straymark.join("09-ai-models")).unwrap();
    std::fs::create_dir_all(straymark.join("05-operations/incidents")).unwrap();
    std::fs::create_dir_all(straymark.join("templates")).unwrap();
    std::fs::write(straymark.join("config.yml"), "language: en\n").unwrap();
    std::fs::write(
        straymark.join("dist-manifest.yml"),
        "version: \"3.0.0\"\ndescription: test\n",
    )
    .unwrap();
}

/// Helper to create a document file with frontmatter
fn create_doc(dir: &std::path::Path, subpath: &str, filename: &str, frontmatter: &str) {
    let path = dir.join(".straymark").join(subpath);
    std::fs::create_dir_all(&path).unwrap();
    std::fs::write(
        path.join(filename),
        format!("---\n{}\n---\n\n# Document\n", frontmatter),
    )
    .unwrap();
}

#[test]
fn test_metrics_not_installed() {
    let dir = TempDir::new().unwrap();

    let mut cmd = cargo_bin_cmd!("straymark");
    cmd.arg("metrics")
        .arg(dir.path().to_str().unwrap())
        .assert()
        .success()
        .stdout(predicate::str::contains("not installed"));
}

#[test]
fn test_metrics_no_documents() {
    let dir = TempDir::new().unwrap();
    setup_straymark(dir.path());

    let mut cmd = cargo_bin_cmd!("straymark");
    cmd.arg("metrics")
        .arg(dir.path().to_str().unwrap())
        .assert()
        .success()
        .stdout(
            predicate::str::contains("StrayMark Metrics")
                .and(predicate::str::contains("Total documents")),
        );
}

#[test]
fn test_metrics_with_documents() {
    let dir = TempDir::new().unwrap();
    setup_straymark(dir.path());

    // Use today's date to ensure docs fall in "last-30-days"
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let seq = "001";

    create_doc(
        dir.path(),
        "07-ai-audit/agent-logs",
        &format!("AILOG-{}-{}-test.md", today, seq),
        &format!(
            "id: AILOG-{}-{}\ntitle: Test\nstatus: accepted\ncreated: {}\nagent: claude-code\nconfidence: high\nreview_required: false\nrisk_level: low\ntags: []\nrelated: []",
            today, seq, today
        ),
    );

    create_doc(
        dir.path(),
        "07-ai-audit/ethical-reviews",
        &format!("ETH-{}-002-review.md", today),
        &format!(
            "id: ETH-{}-002\ntitle: Review\nstatus: draft\ncreated: {}\nagent: claude-code\nconfidence: medium\nreview_required: true\nrisk_level: high\ntags: []\nrelated: []",
            today, today
        ),
    );

    let mut cmd = cargo_bin_cmd!("straymark");
    cmd.arg("metrics")
        .arg("--period")
        .arg("last-30-days")
        .arg(dir.path().to_str().unwrap())
        .assert()
        .success()
        .stdout(
            predicate::str::contains("AILOG")
                .and(predicate::str::contains("ETH"))
                .and(predicate::str::contains("Total documents"))
                .and(predicate::str::contains("Review compliance")),
        );
}

#[test]
fn test_metrics_period_all() {
    let dir = TempDir::new().unwrap();
    setup_straymark(dir.path());

    create_doc(
        dir.path(),
        "07-ai-audit/agent-logs",
        "AILOG-2020-01-01-001-old.md",
        "id: AILOG-2020-01-01-001\ntitle: Old\nstatus: accepted\ncreated: 2020-01-01\nagent: test-agent\nconfidence: high\nreview_required: false\nrisk_level: low\ntags: []\nrelated: []",
    );

    let mut cmd = cargo_bin_cmd!("straymark");
    cmd.arg("metrics")
        .arg("--period")
        .arg("all")
        .arg(dir.path().to_str().unwrap())
        .assert()
        .success()
        .stdout(
            predicate::str::contains("All time")
                .and(predicate::str::contains("AILOG")),
        );
}

#[test]
fn test_metrics_output_json() {
    let dir = TempDir::new().unwrap();
    setup_straymark(dir.path());

    let mut cmd = cargo_bin_cmd!("straymark");
    let output = cmd
        .arg("metrics")
        .arg("--output")
        .arg("json")
        .arg(dir.path().to_str().unwrap())
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(parsed.is_ok(), "Output is not valid JSON: {}", stdout);
}

#[test]
fn test_metrics_output_markdown() {
    let dir = TempDir::new().unwrap();
    setup_straymark(dir.path());

    let mut cmd = cargo_bin_cmd!("straymark");
    cmd.arg("metrics")
        .arg("--output")
        .arg("markdown")
        .arg(dir.path().to_str().unwrap())
        .assert()
        .success()
        .stdout(predicate::str::contains("# StrayMark Metrics Report"));
}

#[test]
fn test_metrics_agent_activity() {
    let dir = TempDir::new().unwrap();
    setup_straymark(dir.path());

    let today = chrono::Local::now().format("%Y-%m-%d").to_string();

    create_doc(
        dir.path(),
        "07-ai-audit/agent-logs",
        &format!("AILOG-{}-001-a.md", today),
        &format!(
            "id: AILOG-{}-001\ntitle: A\nstatus: accepted\ncreated: {}\nagent: claude-code\nconfidence: high\nreview_required: false\nrisk_level: low\ntags: []\nrelated: []",
            today, today
        ),
    );

    create_doc(
        dir.path(),
        "07-ai-audit/agent-logs",
        &format!("AILOG-{}-002-b.md", today),
        &format!(
            "id: AILOG-{}-002\ntitle: B\nstatus: accepted\ncreated: {}\nagent: gemini-cli\nconfidence: high\nreview_required: false\nrisk_level: low\ntags: []\nrelated: []",
            today, today
        ),
    );

    let mut cmd = cargo_bin_cmd!("straymark");
    cmd.arg("metrics")
        .arg(dir.path().to_str().unwrap())
        .assert()
        .success()
        .stdout(
            predicate::str::contains("claude-code")
                .and(predicate::str::contains("gemini-cli"))
                .and(predicate::str::contains("Agent Activity")),
        );
}

// --- Review compliance: empty population and recorded outcomes (#444) -------

fn create_review(dir: &std::path::Path, seq: u32, required: bool, status: &str, outcome: Option<&str>) {
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let outcome = outcome
        .map(|o| format!("\nreviewed_by: ops@example.com\nreviewed_at: {today}\nreview_outcome: {o}"))
        .unwrap_or_default();
    create_doc(
        dir,
        "07-ai-audit/ethical-reviews",
        &format!("ETH-{today}-{seq:03}-review.md"),
        &format!(
            "id: ETH-{today}-{seq:03}\ntitle: Review\nstatus: {status}\ncreated: {today}\nagent: test-agent\nconfidence: high\nreview_required: {required}\nrisk_level: high\ntags: []\nrelated: []{outcome}"
        ),
    );
}

fn metrics_output(dir: &std::path::Path, format: &str) -> String {
    let output = cargo_bin_cmd!("straymark")
        .args(["metrics", "--output", format])
        .arg(dir)
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn test_metrics_no_reviews_required_is_not_full_compliance() {
    let empty = TempDir::new().unwrap();
    setup_straymark(empty.path());
    let none_required = TempDir::new().unwrap();
    setup_straymark(none_required.path());
    create_review(none_required.path(), 1, false, "accepted", None);

    for dir in [empty.path(), none_required.path()] {
        for format in ["text", "markdown"] {
            let out = metrics_output(dir, format);
            assert!(out.contains("N/A — no reviews required"), "{format}: {out}");
            assert!(!out.contains("100%"), "{format}: {out}");
        }
        // JSON clients keep the numeric value and its denominator. The new
        // field says "not applicable" by itself.
        let json: serde_json::Value = serde_json::from_str(&metrics_output(dir, "json")).unwrap();
        assert_eq!(json["review_compliance"]["rate"], 100.0);
        assert_eq!(json["review_compliance"]["total_requiring_review"], 0);
        assert_eq!(json["review_compliance"]["reviewed"], 0);
        assert!(json["review_compliance"]["outcome_rate"].is_null());
        assert!(json["review_compliance"].as_object().unwrap().contains_key("outcome_rate"));
    }
}

#[test]
fn test_metrics_required_but_none_qualify_shows_zero() {
    let dir = TempDir::new().unwrap();
    setup_straymark(dir.path());
    create_review(dir.path(), 1, true, "draft", None);

    for format in ["text", "markdown"] {
        let out = metrics_output(dir.path(), format);
        assert!(out.contains(" 0% (0/1 with a recorded review outcome)"), "{format}: {out}");
        assert!(out.contains(" 0% (0/1 accepted or superseded)"), "{format}: {out}");
        assert!(!out.contains("N/A"), "{format}: {out}");
    }
}

#[test]
fn test_metrics_leads_with_recorded_outcomes_and_keeps_the_status_rate() {
    let dir = TempDir::new().unwrap();
    setup_straymark(dir.path());
    create_review(dir.path(), 1, true, "accepted", None);
    create_review(dir.path(), 2, true, "draft", Some("rejected"));
    create_review(dir.path(), 3, true, "superseded", None);
    create_review(dir.path(), 4, true, "accepted", Some("approved"));
    create_review(dir.path(), 5, true, "accepted", Some("approved"));

    for format in ["text", "markdown"] {
        let out = metrics_output(dir.path(), format);
        // Three of the five have an outcome, four are accepted or superseded.
        let headline = out.find("60% (3/5 with a recorded review outcome)");
        let by_status = out.find("80% (4/5 accepted or superseded)");
        assert!(headline.is_some() && headline < by_status, "{format}: {out}");
        assert!(
            out.contains("2 approved, 0 revisions requested, 1 rejected, 2 missing"),
            "{format}: {out}"
        );
        assert!(!out.contains("unrecognized"), "{format}: {out}");
        // The trends name the measure they use.
        assert!(out.contains("Reviews completed (by status)"), "{format}: {out}");
        assert!(out.contains("Reviews with a recorded outcome"), "{format}: {out}");
    }

    let json: serde_json::Value =
        serde_json::from_str(&metrics_output(dir.path(), "json")).unwrap();
    let rc = &json["review_compliance"];
    assert_eq!(rc["total_requiring_review"], 5);
    assert_eq!(rc["reviewed"], 4);
    assert_eq!(rc["rate"], 80.0);
    assert_eq!(rc["outcome_rate"], 60.0);
    assert_eq!(
        rc["outcomes"],
        serde_json::json!({
            "approved": 2, "revisions_requested": 0, "rejected": 1,
            "missing": 2, "unrecognized": 0
        })
    );

    // Existing trends keep their name, position and value; the new one is last.
    let trends: Vec<_> = json["trends"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| (t["metric"].as_str().unwrap(), t["current"].as_u64().unwrap()))
        .collect();
    assert_eq!(
        trends,
        [
            ("Total documents", 5),
            ("Reviews completed", 4),
            ("High/critical risk", 5),
            ("Reviews with a recorded outcome", 3),
        ]
    );
}

/// A re-reviewed document counts once, by its latest outcome: the frontmatter
/// holds the current state and `## Approval` keeps the earlier rounds.
#[test]
fn test_metrics_counts_a_re_reviewed_document_once() {
    let dir = TempDir::new().unwrap();
    setup_straymark(dir.path());
    create_review(dir.path(), 1, true, "draft", None);
    let id = format!("ETH-{}-001", chrono::Local::now().format("%Y-%m-%d"));

    for outcome in ["revisions_requested", "approved"] {
        cargo_bin_cmd!("straymark")
            .args(["approve", &id, "--outcome", outcome, "--reviewer", "ops@example.com", "--force", "--path"])
            .arg(dir.path())
            .assert()
            .success();
    }

    let out = metrics_output(dir.path(), "markdown");
    assert!(
        out.contains("1 approved, 0 revisions requested, 0 rejected, 0 missing"),
        "{out}"
    );
}
