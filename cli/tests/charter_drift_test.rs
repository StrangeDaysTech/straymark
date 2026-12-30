//! Integration tests for `straymark charter drift`. Requires a real git repo.
//! Native Rust since cli-3.23.0 (#237) — no bash dependency; runs on every
//! platform (these fixtures double as the script-equivalence guarantee).

use assert_cmd::cargo_bin_cmd;
use predicates::prelude::*;
use std::path::Path;
use std::process::Command as StdCommand;
use tempfile::TempDir;

const CHARTER_TEMPLATE: &str = r#"---
charter_id: CHARTER-NN
status: declared
effort_estimate: M
trigger: "[1-line]"
---

# Charter: [BRIEF TITLE]

## Files to modify

| File | Change |
|---|---|

## Tasks

1. Sync.
"#;

fn setup_straymark(dir: &Path) {
    let straymark = dir.join(".straymark");
    std::fs::create_dir_all(straymark.join("templates").join("charter")).unwrap();
    std::fs::create_dir_all(straymark.join("07-ai-audit/agent-logs")).unwrap();
    std::fs::write(straymark.join("config.yml"), "language: en\n").unwrap();
    std::fs::write(
        straymark
            .join("templates")
            .join("charter")
            .join("charter-template.md"),
        CHARTER_TEMPLATE,
    )
    .unwrap();
    // No drift script is written: `charter drift` is native Rust since
    // cli-3.23.0 (#237) and no longer delegates to bash.
}

fn git(dir: &Path, args: &[&str]) {
    let status = StdCommand::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .status()
        .expect("git invocation failed");
    assert!(status.success(), "git {} failed", args.join(" "));
}

fn write_charter_with_files(dir: &Path, declared: &[&str], originating_ailog: Option<&str>) {
    let charters_dir = dir.join(".straymark").join("charters");
    std::fs::create_dir_all(&charters_dir).unwrap();
    let mut content = String::from("---\ncharter_id: CHARTER-01\nstatus: declared\neffort_estimate: M\ntrigger: \"test trigger\"\n");
    if let Some(ailog) = originating_ailog {
        content.push_str(&format!("originating_ailogs:\n  - {}\n", ailog));
    }
    content.push_str("---\n\n# Charter: Drift Test\n\n## Files to modify\n\n| File | Change |\n|---|---|\n");
    for f in declared {
        content.push_str(&format!("| `{}` | edit |\n", f));
    }
    content.push_str("\n## Tasks\n\n1. Run.\n");
    std::fs::write(charters_dir.join("01-drift-test.md"), content).unwrap();
}

#[test]
fn charter_drift_clean_when_declared_matches_modified() {
    let dir = TempDir::new().unwrap();
    setup_straymark(dir.path());
    write_charter_with_files(dir.path(), &["src/foo.rs"], None);
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::write(dir.path().join("src/foo.rs"), "// initial\n").unwrap();

    git(dir.path(), &["init", "-q", "-b", "main"]);
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "initial"]);
    std::fs::write(dir.path().join("src/foo.rs"), "// edited\n").unwrap();
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "edit foo"]);

    cargo_bin_cmd!("straymark")
        .args(["charter", "drift", "CHARTER-01", "--path"])
        .arg(dir.path().to_str().unwrap())
        .assert()
        .success()
        .stdout(predicate::str::contains("OK No drift detected"));
}

#[test]
fn charter_drift_detects_declared_but_not_modified() {
    let dir = TempDir::new().unwrap();
    setup_straymark(dir.path());
    write_charter_with_files(dir.path(), &["src/foo.rs", "src/bar.rs"], None);
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::write(dir.path().join("src/foo.rs"), "// initial\n").unwrap();
    std::fs::write(dir.path().join("src/bar.rs"), "// initial\n").unwrap();

    git(dir.path(), &["init", "-q", "-b", "main"]);
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "initial"]);
    // Only modify foo, not bar — bar is the drift.
    std::fs::write(dir.path().join("src/foo.rs"), "// edited\n").unwrap();
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "edit foo only"]);

    cargo_bin_cmd!("straymark")
        .args(["charter", "drift", "CHARTER-01", "--path"])
        .arg(dir.path().to_str().unwrap())
        .assert()
        .failure() // exit 1
        .stdout(predicate::str::contains("Declared in Charter but NOT modified"))
        .stdout(predicate::str::contains("src/bar.rs"));
}

/// Run `charter drift` over one commit that modifies `modified`, on a Charter
/// whose table declares `src/a.rs` and which has `note` below the table.
fn drift_with_note(note: &str, modified: &[&str]) -> assert_cmd::assert::Assert {
    let dir = TempDir::new().unwrap();
    setup_straymark(dir.path());
    write_charter_with_files(dir.path(), &["src/a.rs"], None);
    let charter = dir.path().join(".straymark/charters/01-drift-test.md");
    let text = std::fs::read_to_string(&charter).unwrap();
    std::fs::write(&charter, text.replace("\n## Tasks", &format!("\n{note}\n\n## Tasks"))).unwrap();
    std::fs::create_dir_all(dir.path().join("src/infra")).unwrap();
    for file in ["src/a.rs", "src/keep.rs", "src/infra/db.rs"] {
        std::fs::write(dir.path().join(file), "// initial\n").unwrap();
    }
    git(dir.path(), &["init", "-q", "-b", "main"]);
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "initial"]);
    for file in modified {
        std::fs::write(dir.path().join(file), "// edited\n").unwrap();
    }
    git(dir.path(), &["commit", "-q", "-a", "-m", "edit"]);

    cargo_bin_cmd!("straymark")
        .args(["charter", "drift", "CHARTER-01", "--path"])
        .arg(dir.path())
        .assert()
}

/// #447: "X is not modified" declared X, so a kept promise was reported.
#[test]
fn charter_drift_is_clean_when_a_file_named_as_untouched_is_untouched() {
    drift_with_note("`src/keep.rs` is not modified.", &["src/a.rs"])
        .success()
        .stdout(predicate::str::contains("Declared: 1 files"))
        .stdout(predicate::str::contains("OK No drift detected"));
}

/// #447, the half that matters: a broken promise was reported as in sync.
#[test]
fn charter_drift_reports_a_change_to_a_file_named_as_untouched() {
    for (note, file) in [
        ("`src/keep.rs` is not modified.", "src/keep.rs"),
        ("No se modifica `src/infra/*`.", "src/infra/db.rs"),
        ("No se modifica `src/infra/`.", "src/infra/db.rs"),
    ] {
        drift_with_note(note, &["src/a.rs", file])
            .stdout(predicate::str::contains("Modified but NOT declared (1 files"))
            .stdout(predicate::str::contains(format!("- {file}")))
            .stdout(predicate::str::contains("OK No drift detected").not());
    }
}

/// Separation guard for finding #210.3: `charter drift` reports OMISSION
/// (declared-but-not-modified) and must NOT emit the `CHARTER-FILES-EXIST`
/// rule — that authoring check lives in `validate`, a different command. The
/// two concerns ("Charter mis-declared" vs "implementation drifted") stay in
/// separate commands with separate rule codes.
#[test]
fn charter_drift_does_not_emit_charter_files_exist_rule() {
    let dir = TempDir::new().unwrap();
    setup_straymark(dir.path());
    // Declare a path that never exists on disk — drift's concern is the git
    // range, not disk existence, so it must NOT borrow validate's rule.
    write_charter_with_files(dir.path(), &["src/never-existed.rs"], None);
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::write(dir.path().join("src/other.rs"), "// x\n").unwrap();

    git(dir.path(), &["init", "-q", "-b", "main"]);
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "initial"]);
    std::fs::write(dir.path().join("src/other.rs"), "// edited\n").unwrap();
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "edit"]);

    cargo_bin_cmd!("straymark")
        .args(["charter", "drift", "CHARTER-01", "--path"])
        .arg(dir.path().to_str().unwrap())
        .assert()
        .failure()
        .stdout(predicate::str::contains("CHARTER-FILES-EXIST").not());
}

#[test]
fn charter_drift_ailog_suppression_clears_documented_paths() {
    let dir = TempDir::new().unwrap();
    setup_straymark(dir.path());

    // Write an AILOG that documents the drift path under ## Risk.
    let ailog_path = dir
        .path()
        .join(".straymark/07-ai-audit/agent-logs/AILOG-2026-05-02-001-document-bar.md");
    std::fs::write(
        &ailog_path,
        r#"---
id: AILOG-2026-05-02-001
title: Document bar
agent: test
confidence: high
risk_level: low
review_required: false
---

# AILOG: Document bar

## Context

Some context.

## Risk

- **R3 (new, not in Charter)**: `src/bar.rs` was declared but not touched
  because the implementation simplified scope mid-flight.

## Outcome

Done.
"#,
    )
    .unwrap();

    write_charter_with_files(
        dir.path(),
        &["src/foo.rs", "src/bar.rs"],
        Some("AILOG-2026-05-02-001"),
    );
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::write(dir.path().join("src/foo.rs"), "// initial\n").unwrap();
    std::fs::write(dir.path().join("src/bar.rs"), "// initial\n").unwrap();

    git(dir.path(), &["init", "-q", "-b", "main"]);
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "initial"]);
    std::fs::write(dir.path().join("src/foo.rs"), "// edited\n").unwrap();
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "edit foo only"]);

    // Default behavior: AILOG suppression kicks in, drift is cleared.
    cargo_bin_cmd!("straymark")
        .args(["charter", "drift", "CHARTER-01", "--path"])
        .arg(dir.path().to_str().unwrap())
        .assert()
        .success()
        .stdout(predicate::str::contains("AILOG-suppressed"))
        .stdout(predicate::str::contains("AILOG-2026-05-02-001"));
}

#[test]
fn charter_drift_no_ailog_suppress_disables_suppression() {
    let dir = TempDir::new().unwrap();
    setup_straymark(dir.path());

    let ailog_path = dir
        .path()
        .join(".straymark/07-ai-audit/agent-logs/AILOG-2026-05-02-001-document-bar.md");
    std::fs::write(
        &ailog_path,
        r#"---
id: AILOG-2026-05-02-001
title: Document bar
agent: test
confidence: high
risk_level: low
review_required: false
---

## Risk

- **R3**: `src/bar.rs` documented.
"#,
    )
    .unwrap();

    write_charter_with_files(
        dir.path(),
        &["src/foo.rs", "src/bar.rs"],
        Some("AILOG-2026-05-02-001"),
    );
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::write(dir.path().join("src/foo.rs"), "// initial\n").unwrap();
    std::fs::write(dir.path().join("src/bar.rs"), "// initial\n").unwrap();

    git(dir.path(), &["init", "-q", "-b", "main"]);
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "initial"]);
    std::fs::write(dir.path().join("src/foo.rs"), "// edited\n").unwrap();
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "edit foo only"]);

    // With --no-ailog-suppress, drift is reported even though it's documented.
    cargo_bin_cmd!("straymark")
        .args([
            "charter",
            "drift",
            "CHARTER-01",
            "--no-ailog-suppress",
            "--path",
        ])
        .arg(dir.path().to_str().unwrap())
        .assert()
        .failure()
        .stdout(predicate::str::contains("src/bar.rs"))
        .stdout(predicate::str::contains("Declared in Charter but NOT modified"));
}

// ── O3 (cli-3.8.1): --no-ailog-suppress always emits INFO line ──────

#[test]
fn charter_drift_no_ailog_suppress_emits_info_line_when_n_zero() {
    // O3 (issue #91): when --no-ailog-suppress is passed AND there's
    // nothing the AILOG-aware filter would have suppressed (N=0), we
    // still emit one INFO line confirming the flag was honored. Closes
    // the byte-identical-output ambiguity Sentinel CHARTER-02 reported.
    let dir = TempDir::new().unwrap();
    setup_straymark(dir.path());
    write_charter_with_files(dir.path(), &["src/foo.rs"], None);
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::write(dir.path().join("src/foo.rs"), "// initial\n").unwrap();
    git(dir.path(), &["init", "-q", "-b", "main"]);
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "initial"]);
    std::fs::write(dir.path().join("src/foo.rs"), "// edited\n").unwrap();
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "edit foo"]);

    cargo_bin_cmd!("straymark")
        .args([
            "charter",
            "drift",
            "CHARTER-01",
            "--no-ailog-suppress",
            "--path",
        ])
        .arg(dir.path().to_str().unwrap())
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "AILOG-aware suppression bypassed (would have suppressed: 0 paths)",
        ));
}

#[test]
fn charter_drift_no_ailog_suppress_emits_info_line_when_n_nonzero() {
    // When --no-ailog-suppress is passed AND there's something the filter
    // would have suppressed (N>0), the INFO line names the count and
    // lists each path that was bypassed (with the AILOG ID that documents
    // the risk). The drift itself is still surfaced as failure exit.
    let dir = TempDir::new().unwrap();
    setup_straymark(dir.path());

    let ailog_path = dir
        .path()
        .join(".straymark/07-ai-audit/agent-logs/AILOG-2026-05-03-001-document-bar.md");
    std::fs::write(
        &ailog_path,
        r#"---
id: AILOG-2026-05-03-001
title: Document bar
agent: test
confidence: high
risk_level: low
review_required: false
---

## Risk

- **R3**: `src/bar.rs` documented as scope-simplified.
"#,
    )
    .unwrap();

    write_charter_with_files(
        dir.path(),
        &["src/foo.rs", "src/bar.rs"],
        Some("AILOG-2026-05-03-001"),
    );
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::write(dir.path().join("src/foo.rs"), "// initial\n").unwrap();
    std::fs::write(dir.path().join("src/bar.rs"), "// initial\n").unwrap();
    git(dir.path(), &["init", "-q", "-b", "main"]);
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "initial"]);
    std::fs::write(dir.path().join("src/foo.rs"), "// edited\n").unwrap();
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "edit foo only"]);

    cargo_bin_cmd!("straymark")
        .args([
            "charter",
            "drift",
            "CHARTER-01",
            "--no-ailog-suppress",
            "--path",
        ])
        .arg(dir.path().to_str().unwrap())
        .assert()
        .failure()
        // INFO line names the count.
        .stdout(predicate::str::contains(
            "AILOG-aware suppression bypassed (would have suppressed: 1 path(s)",
        ))
        // And lists each would-have-been-suppressed path.
        .stdout(predicate::str::contains("src/bar.rs"))
        .stdout(predicate::str::contains("would suppress: AILOG-2026-05-03-001"));
}

#[test]
fn charter_drift_default_stays_silent_when_n_zero() {
    // The flip side of O3: the DEFAULT (suppression on) must NOT emit
    // an INFO line when there's nothing to suppress. The common-case
    // output stays minimal — adding ceremony there is what (a)
    // "always-on" would have done, which we explicitly rejected per
    // the Sentinel CHARTER-06 vote.
    let dir = TempDir::new().unwrap();
    setup_straymark(dir.path());
    write_charter_with_files(dir.path(), &["src/foo.rs"], None);
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::write(dir.path().join("src/foo.rs"), "// initial\n").unwrap();
    git(dir.path(), &["init", "-q", "-b", "main"]);
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "initial"]);
    std::fs::write(dir.path().join("src/foo.rs"), "// edited\n").unwrap();
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "edit foo"]);

    cargo_bin_cmd!("straymark")
        .args(["charter", "drift", "CHARTER-01", "--path"])
        .arg(dir.path().to_str().unwrap())
        .assert()
        .success()
        .stdout(predicate::str::contains("OK No drift detected"))
        // No INFO line in default mode at N=0.
        .stdout(predicate::str::contains("AILOG-aware suppression bypassed").not());
}

#[test]
fn charter_drift_resolves_glob_wildcards_in_declared_paths() {
    // fw-4.6.2: bulk Charters can declare `prefix*suffix` glob patterns
    // (e.g. `AILOG-*.md` for parameterized sets). Pre-fix the script
    // extracted the literal "AILOG-*.md" and reported it as drift; now
    // it expands `*` to a regex match against the modified files.
    let dir = TempDir::new().unwrap();
    setup_straymark(dir.path());

    // Build a Charter that declares a glob.
    let charters_dir = dir.path().join(".straymark").join("charters");
    std::fs::create_dir_all(&charters_dir).unwrap();
    let charter = r#"---
charter_id: CHARTER-01
status: declared
effort_estimate: XS
trigger: "bulk"
---

# Charter: glob test

## Files to modify

| File | Change |
|---|---|
| `src/handler.rs` | edit |
| `src/things/component-*.rs` | bulk edit |

## Tasks

1. Run.
"#;
    std::fs::write(charters_dir.join("01-glob.md"), charter).unwrap();

    std::fs::create_dir_all(dir.path().join("src/things")).unwrap();
    std::fs::write(dir.path().join("src/handler.rs"), "// initial\n").unwrap();
    std::fs::write(dir.path().join("src/things/component-a.rs"), "// initial\n").unwrap();
    std::fs::write(dir.path().join("src/things/component-b.rs"), "// initial\n").unwrap();

    git(dir.path(), &["init", "-q", "-b", "main"]);
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "initial"]);
    std::fs::write(dir.path().join("src/handler.rs"), "// edited\n").unwrap();
    std::fs::write(dir.path().join("src/things/component-a.rs"), "// edited\n").unwrap();
    std::fs::write(dir.path().join("src/things/component-b.rs"), "// edited\n").unwrap();
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "edit all"]);

    cargo_bin_cmd!("straymark")
        .args(["charter", "drift", "CHARTER-01", "--path"])
        .arg(dir.path().to_str().unwrap())
        .assert()
        .success()
        .stdout(predicate::str::contains("OK No drift detected"));
}

#[test]
fn charter_drift_ignores_path_references_in_change_column() {
    // F3 (cli-3.7.1 / fw-4.6.1): the drift script's regex used to extract
    // backtick-quoted paths from ANY column of the table, including the
    // "Change" column. A path mentioned as a textual reference (e.g. "follows
    // the pattern of `docs/plans/README.md`") would be parsed as a declared
    // deliverable → false-positive omission warning. This test pins the fix:
    // a Charter that mentions `docs/plans/README.md` in column 2 should
    // declare only the column-1 paths.
    let dir = TempDir::new().unwrap();
    setup_straymark(dir.path());

    // Build a Charter where the "Change" column contains a backtick-quoted path.
    let charters_dir = dir.path().join(".straymark").join("charters");
    std::fs::create_dir_all(&charters_dir).unwrap();
    let charter = r#"---
charter_id: CHARTER-01
status: declared
effort_estimate: S
trigger: "test"
---

# Charter: F3 cross-reference test

## Files to modify

| File | Change |
|---|---|
| `src/foo.go` | edit (follows the pattern of `docs/plans/README.md`) |
| `src/bar.go` | edit |

## Tasks

1. Run.
"#;
    std::fs::write(charters_dir.join("01-cross-ref.md"), charter).unwrap();

    // Create only the column-1 files, modify them. Don't touch
    // docs/plans/README.md — if F3 is fixed, the script must NOT flag it
    // as declared-but-not-modified.
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    std::fs::create_dir_all(dir.path().join("docs/plans")).unwrap();
    std::fs::write(dir.path().join("src/foo.go"), "// initial\n").unwrap();
    std::fs::write(dir.path().join("src/bar.go"), "// initial\n").unwrap();
    std::fs::write(dir.path().join("docs/plans/README.md"), "# plans\n").unwrap();

    git(dir.path(), &["init", "-q", "-b", "main"]);
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "initial"]);
    std::fs::write(dir.path().join("src/foo.go"), "// edited\n").unwrap();
    std::fs::write(dir.path().join("src/bar.go"), "// edited\n").unwrap();
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "edit foo and bar"]);

    cargo_bin_cmd!("straymark")
        .args(["charter", "drift", "CHARTER-01", "--path"])
        .arg(dir.path().to_str().unwrap())
        .assert()
        .success()
        .stdout(predicate::str::contains("OK No drift detected"));
}

// --- Table grammar: directory rows (#441) and multi-path cells (#443) -------

/// Commit `before`, then append to each file in `touched` and commit again.
/// The Charter declares `rows` verbatim as `(File cell, Change cell)`.
fn repo_with_rows(rows: &[(&str, &str)], before: &[&str], touched: &[&str]) -> TempDir {
    let dir = TempDir::new().unwrap();
    setup_straymark(dir.path());
    let charters_dir = dir.path().join(".straymark/charters");
    std::fs::create_dir_all(&charters_dir).unwrap();
    let table: String = rows.iter().map(|(f, c)| format!("| {f} | {c} |\n")).collect();
    std::fs::write(
        charters_dir.join("01-rows.md"),
        format!(
            "---\ncharter_id: CHARTER-01\nstatus: declared\neffort_estimate: S\ntrigger: \"test\"\n---\n\n# Charter: rows\n\n## Files to modify\n\n| File | Change |\n| --- | --- |\n{table}\n## Tasks\n\n1. Run.\n"
        ),
    )
    .unwrap();
    let write = |files: &[&str], text: &str| {
        for f in files {
            let p = dir.path().join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
    };
    git(dir.path(), &["init", "-q", "-b", "main"]);
    write(before, "initial\n");
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "initial"]);
    write(touched, "edited\n");
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "edit"]);
    dir
}

fn drift(dir: &Path) -> assert_cmd::assert::Assert {
    cargo_bin_cmd!("straymark")
        .args(["charter", "drift", "CHARTER-01", "--no-ailog-suppress", "--path"])
        .arg(dir)
        .assert()
}

#[test]
fn charter_drift_directory_row_covers_its_contents() {
    let dir = repo_with_rows(
        &[("`docs/evidence/`", "receipts"), ("`src/a.rs`", "edit")],
        &["src/a.rs"],
        &["src/a.rs", "docs/evidence/r1.txt", "docs/evidence/cut/m.json"],
    );
    drift(dir.path())
        .success()
        .stdout(predicate::str::contains("OK No drift detected"))
        .stdout(predicate::str::contains("NOT declared").not());
}

#[test]
fn charter_drift_directory_row_with_nothing_modified_is_still_an_omission() {
    let dir = repo_with_rows(
        &[("`docs/evidence/`", "receipts"), ("`src/a.rs`", "edit")],
        &["src/a.rs", "docs/evidence-old/x.txt"],
        &["src/a.rs", "docs/evidence-old/x.txt"],
    );
    drift(dir.path())
        .code(1)
        .stdout(predicate::str::contains("NOT modified (1 files)"))
        .stdout(predicate::str::contains("  - docs/evidence/\n"))
        // A sibling that only shares the prefix is not covered.
        .stdout(predicate::str::contains("  - docs/evidence-old/x.txt"));
}

#[test]
fn charter_drift_warns_about_a_cell_naming_two_changed_files() {
    let dir = repo_with_rows(
        &[("`src/a.rs` and `src/b.rs`", "Follow the pattern of `docs/example.md`")],
        &["src/a.rs", "src/b.rs", "docs/example.md"],
        &["src/a.rs", "src/b.rs"],
    );
    drift(dir.path())
        .success()
        .stdout(predicate::str::contains(
            "01-rows.md:14: checked src/a.rs; NOT checked src/b.rs",
        ))
        .stdout(predicate::str::contains("docs/example.md").not());
}

/// The case that hid real drift: the second file was declared and never
/// modified, and the report said the Charter was in sync.
#[test]
fn charter_drift_does_not_claim_sync_when_a_declared_path_was_not_read() {
    let dir = repo_with_rows(
        &[("`src/a.rs` and `src/b.rs`", "edit")],
        &["src/a.rs", "src/b.rs"],
        &["src/a.rs"],
    );
    drift(dir.path())
        .success() // the warning does not change the exit code
        .stdout(predicate::str::contains("in sync").not())
        .stdout(predicate::str::contains("No drift in the declared paths that were checked."))
        .stdout(predicate::str::contains("NOT checked src/b.rs"));

    // Split as the warning asks, the same change is reported as drift.
    let split = repo_with_rows(
        &[("`src/a.rs`", "edit"), ("`src/b.rs`", "edit")],
        &["src/a.rs", "src/b.rs"],
        &["src/a.rs"],
    );
    drift(split.path())
        .code(1)
        .stdout(predicate::str::contains("  - src/b.rs"))
        .stdout(predicate::str::contains("NOT checked").not());
}

#[test]
fn charter_drift_relocation_target_is_not_a_second_path() {
    let dir = repo_with_rows(
        &[("`src/a.rs` (relocated: `src/b.rs`)", "renamed")],
        &["src/a.rs"],
        &["src/a.rs"],
    );
    drift(dir.path())
        .success()
        .stdout(predicate::str::contains("OK No drift detected"))
        .stdout(predicate::str::contains("NOT checked").not());
}

/// A Charter born from a spec keeps its AILOGs in `execution_ailogs`; both AILOG
/// checks used to skip it (#457).
fn repo_with_spec_charter(ailog_body: &str) -> TempDir {
    let dir = TempDir::new().unwrap();
    setup_straymark(dir.path());
    std::fs::write(
        dir.path()
            .join(".straymark/07-ai-audit/agent-logs/AILOG-2026-05-02-001-run.md"),
        format!("---\nid: AILOG-2026-05-02-001\ntitle: Run\nagent: test\n---\n\n# AILOG: Run\n\n{ailog_body}"),
    )
    .unwrap();
    let charters = dir.path().join(".straymark/charters");
    std::fs::create_dir_all(&charters).unwrap();
    std::fs::write(
        charters.join("01-spec.md"),
        "---\ncharter_id: CHARTER-01\nstatus: in-progress\neffort_estimate: M\ntrigger: \"t\"\noriginating_spec: specs/001/spec.md\nexecution_ailogs: [AILOG-2026-05-02-001]\n---\n\n# Charter: Spec\n\n## Files to modify\n\n| File | Change |\n|---|---|\n| `src/foo.rs` | edit |\n| `src/bar.rs` | edit |\n",
    )
    .unwrap();
    std::fs::create_dir_all(dir.path().join("src")).unwrap();
    for file in ["src/foo.rs", "src/bar.rs"] {
        std::fs::write(dir.path().join(file), "// initial\n").unwrap();
    }
    git(dir.path(), &["init", "-q", "-b", "main"]);
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "initial"]);
    dir
}

fn commit_edit(dir: &Path, files: &[&str]) {
    for file in files {
        std::fs::write(dir.join(file), "// edited\n").unwrap();
    }
    git(dir, &["add", "."]);
    git(dir, &["commit", "-q", "-m", "edit"]);
}

#[test]
fn charter_drift_checks_the_batch_ledger_of_execution_ailogs() {
    let dir = repo_with_spec_charter("## Batch Ledger\n\n### Batch 1 — setup\n\n(pending)\n");
    commit_edit(dir.path(), &["src/foo.rs", "src/bar.rs"]);

    drift(dir.path())
        .failure()
        .stdout(predicate::str::contains("AILOG-2026-05-02-001: Batch 1"));
}

#[test]
fn charter_drift_suppresses_paths_documented_in_execution_ailogs() {
    let dir = repo_with_spec_charter("## Risk\n\n- `src/bar.rs` was not needed in the end.\n");
    commit_edit(dir.path(), &["src/foo.rs"]);

    cargo_bin_cmd!("straymark")
        .args(["charter", "drift", "CHARTER-01", "--path"])
        .arg(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("AILOG-suppressed"));
}
