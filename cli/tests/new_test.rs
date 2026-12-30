use assert_cmd::cargo_bin_cmd;
use predicates::prelude::*;
use tempfile::TempDir;

/// Set up a minimal StrayMark installation with a template for the given type
fn setup_straymark_with_template(dir: &std::path::Path, doc_type: &str) {
    let straymark = dir.join(".straymark");
    std::fs::create_dir_all(straymark.join("templates")).unwrap();
    std::fs::write(
        straymark.join("config.yml"),
        "language: en\n",
    )
    .unwrap();

    let template_name = format!("TEMPLATE-{}.md", doc_type.to_uppercase());
    let template_content = format!(
        "---\nid: {}-YYYY-MM-DD-NNN\ntitle: \"[Title]\"\nstatus: draft\ncreated: YYYY-MM-DD\nagent: \"[agent-name-v1.0]\"\nconfidence: medium\nreview_required: false\nrisk_level: low\n---\n\n# [Title]\n",
        doc_type.to_uppercase()
    );
    std::fs::write(
        straymark.join("templates").join(&template_name),
        template_content,
    )
    .unwrap();
}

#[test]
fn test_new_requires_straymark_installed() {
    let dir = TempDir::new().unwrap();

    let mut cmd = cargo_bin_cmd!("straymark");
    cmd.arg("new")
        .arg("--doc-type")
        .arg("ailog")
        .arg("--title")
        .arg("Test")
        .arg(dir.path().to_str().unwrap())
        .assert()
        .failure()
        .stderr(predicate::str::contains("not installed"));
}

#[test]
fn test_new_with_type_and_title_args() {
    let dir = TempDir::new().unwrap();
    setup_straymark_with_template(dir.path(), "AILOG");

    let mut cmd = cargo_bin_cmd!("straymark");
    cmd.arg("new")
        .arg("--doc-type")
        .arg("ailog")
        .arg("--title")
        .arg("Test Document")
        .arg(dir.path().to_str().unwrap())
        .assert()
        .success()
        .stdout(predicate::str::contains("Created:"));

    // Verify file was created in the correct directory
    let agent_logs_dir = dir.path().join(".straymark/07-ai-audit/agent-logs");
    assert!(agent_logs_dir.exists(), "agent-logs directory should exist");

    let entries: Vec<_> = std::fs::read_dir(&agent_logs_dir)
        .unwrap()
        .flatten()
        .collect();
    assert_eq!(entries.len(), 1, "should have exactly one file");

    let filename = entries[0].file_name();
    let filename = filename.to_str().unwrap();
    assert!(filename.starts_with("AILOG-"), "filename should start with AILOG-");
    assert!(filename.ends_with("-test-document.md"), "filename should end with slug");
    assert!(filename.contains("-001-"), "filename should contain sequence 001");
}

#[test]
fn test_new_sequence_increments() {
    let dir = TempDir::new().unwrap();
    setup_straymark_with_template(dir.path(), "AILOG");

    // Create first document
    cargo_bin_cmd!("straymark")
        .arg("new")
        .arg("--doc-type")
        .arg("ailog")
        .arg("--title")
        .arg("First")
        .arg(dir.path().to_str().unwrap())
        .assert()
        .success();

    // Create second document
    cargo_bin_cmd!("straymark")
        .arg("new")
        .arg("--doc-type")
        .arg("ailog")
        .arg("--title")
        .arg("Second")
        .arg(dir.path().to_str().unwrap())
        .assert()
        .success();

    let agent_logs_dir = dir.path().join(".straymark/07-ai-audit/agent-logs");
    let entries: Vec<String> = std::fs::read_dir(&agent_logs_dir)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_str().unwrap().to_string())
        .collect();

    assert_eq!(entries.len(), 2);
    assert!(entries.iter().any(|f| f.contains("-001-")), "should have seq 001");
    assert!(entries.iter().any(|f| f.contains("-002-")), "should have seq 002");
}

#[test]
fn test_new_unknown_type() {
    let dir = TempDir::new().unwrap();
    setup_straymark_with_template(dir.path(), "AILOG");

    let mut cmd = cargo_bin_cmd!("straymark");
    cmd.arg("new")
        .arg("--doc-type")
        .arg("invalid")
        .arg("--title")
        .arg("Test")
        .arg(dir.path().to_str().unwrap())
        .assert()
        .failure()
        .stderr(predicate::str::contains("Unknown document type"));
}

/// Every type in every language has to come out readable, with the title given
/// (#459). An unreadable document drops out of `compliance`, `metrics` and
/// `audit` without a word, so this runs on the templates that really ship.
#[test]
fn new_creates_a_readable_document_for_every_type_and_language() {
    let templates =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../dist/.straymark/templates");
    // A colon and quotes are what breaks a title pasted into YAML as is.
    let title = "Fix: the \"login\" [beta] flow #2";

    for (lang, subdir) in [("en", ""), ("es", "i18n/es"), ("zh-CN", "i18n/zh-CN")] {
        let dir = TempDir::new().unwrap();
        let straymark = dir.path().join(".straymark");
        let target = straymark.join("templates").join(subdir);
        std::fs::create_dir_all(&target).unwrap();
        for entry in std::fs::read_dir(templates.join(subdir)).unwrap().flatten() {
            if entry.path().is_file() {
                std::fs::copy(entry.path(), target.join(entry.file_name())).unwrap();
            }
        }
        std::fs::write(
            straymark.join("config.yml"),
            format!("language: {lang}\nregional_scope:\n  - global\n  - china\n"),
        )
        .unwrap();

        for doc_type in straymark_core::document::DocType::ALL {
            let prefix = doc_type.prefix();
            cargo_bin_cmd!("straymark")
                .args(["new", "--doc-type", &prefix.to_lowercase(), "--title", title])
                .arg(dir.path())
                .assert()
                .success();

            let created = std::fs::read_dir(straymark.join(doc_type.directory()))
                .unwrap()
                .flatten()
                .map(|e| e.path())
                .find(|p| {
                    p.file_name()
                        .unwrap()
                        .to_string_lossy()
                        .starts_with(&format!("{prefix}-"))
                })
                .unwrap_or_else(|| panic!("{prefix} ({lang}): no file"));
            let doc = straymark_core::document::parse_document(&created)
                .unwrap_or_else(|e| panic!("{prefix} ({lang}): {e:#}"));

            assert_eq!(doc.frontmatter.title.as_deref(), Some(title), "{prefix} ({lang})");
            assert_eq!(
                doc.frontmatter.agent.as_deref(),
                Some("manual-user"),
                "{prefix} ({lang})"
            );
            assert!(
                doc.body.contains(&format!("# {prefix}: {title}\n")),
                "{prefix} ({lang}): heading not filled"
            );
        }
    }
}
