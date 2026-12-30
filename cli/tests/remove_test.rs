//! `straymark remove` deletes what StrayMark installed and nothing else (#454).
//! The fixture installs the real `dist/`, the way `init` does.

use assert_cmd::cargo_bin_cmd;
use predicates::prelude::*;
use std::path::Path;
use tempfile::TempDir;

/// Agent file → its template in `dist/dist-templates/directives/`.
const AGENT_FILES: &[(&str, &str)] = &[
    ("AGENTS.md", "AGENTS.md"),
    ("CLAUDE.md", "CLAUDE.md"),
    ("GEMINI.md", "GEMINI.md"),
    ("QWEN.md", "QWEN.md"),
    (".github/copilot-instructions.md", "copilot-instructions.md"),
    (".cursorrules", "cursorrules"),
    (".cursor/rules/straymark.md", "cursor-rules-straymark.md"),
];

const SHIPPED: &[&str] = &[
    ".straymark",
    "STRAYMARK.md",
    ".claude/skills",
    ".codex/skills",
    ".qoder/skills",
    ".qwen/skills",
    ".agent/skills",
    ".github/workflows/docs-validation.yml",
];

fn copy(from: &Path, to: &Path) {
    if from.is_dir() {
        std::fs::create_dir_all(to).unwrap();
        for entry in std::fs::read_dir(from).unwrap().flatten() {
            copy(&entry.path(), &to.join(entry.file_name()));
        }
    } else {
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::copy(from, to).unwrap();
    }
}

fn install(dir: &Path) {
    let dist = Path::new(env!("CARGO_MANIFEST_DIR")).join("../dist");
    for path in SHIPPED {
        copy(&dist.join(path), &dir.join(path));
    }
    for (file, template) in AGENT_FILES {
        let source = dist.join("dist-templates/directives").join(template);
        copy(&source, &dir.join(file));
    }
    for generated in [".checksums.json", ".provenance.yml"] {
        std::fs::write(dir.join(".straymark").join(generated), "{}").unwrap();
    }
    std::fs::copy(
        dist.join("dist-manifest.yml"),
        dir.join(".straymark/dist-manifest.yml"),
    )
    .unwrap();
}

fn write(dir: &Path, relative: &str, content: &str) {
    let path = dir.join(relative);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
}

fn files(dir: &Path) -> Vec<String> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            if entry.file_type().unwrap().is_dir() {
                walk(root, &entry.path(), out);
            } else {
                let rel = entry.path().strip_prefix(root).unwrap().to_path_buf();
                out.push(rel.display().to_string().replace('\\', "/"));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

#[test]
fn remove_leaves_nothing_behind_in_an_untouched_install() {
    let dir = TempDir::new().unwrap();
    install(dir.path());

    cargo_bin_cmd!("straymark")
        .arg("remove")
        .current_dir(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("Deleted CLAUDE.md"))
        .stdout(predicate::str::contains("did not install").not())
        .stdout(predicate::str::contains("still mention").not())
        .stdout(predicate::str::contains("--full").not());

    let left: Vec<_> = std::fs::read_dir(dir.path()).unwrap().flatten().collect();
    assert!(left.is_empty(), "left behind: {left:?}");
}

#[test]
fn remove_keeps_and_reports_files_straymark_did_not_install() {
    let dir = TempDir::new().unwrap();
    install(dir.path());
    let mine = [
        ".agent/workflows/deploy.md",
        ".claude/settings.json",
        ".claude/skills/mi-skill/SKILL.md",
        ".straymark/00-governance/exceptions/EXC-1.md",
        ".straymark/03-implementation/mi-guia.md",
        ".straymark/07-ai-audit/agent-logs/AILOG-2026-12-29-001-login.md",
        ".straymark/charters/01-login.md",
        ".straymark/follow-ups-backlog.md",
        ".straymark/templates/mi-plantilla.md",
    ];
    for path in mine {
        write(dir.path(), path, "mine\n");
    }

    cargo_bin_cmd!("straymark")
        .arg("remove")
        .current_dir(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("did not install"))
        .stdout(predicate::str::contains("- .claude/skills/ (1)"))
        .stdout(predicate::str::contains("- .straymark/00-governance/ (1)"));

    assert_eq!(files(dir.path()), mine);
}

#[test]
fn remove_keeps_a_project_workflow_with_the_same_name() {
    let dir = TempDir::new().unwrap();
    install(dir.path());
    let workflow = ".github/workflows/docs-validation.yml";
    write(dir.path(), workflow, "name: our own docs check\n");

    cargo_bin_cmd!("straymark")
        .arg("remove")
        .current_dir(dir.path())
        .assert()
        .success();

    assert_eq!(files(dir.path()), [workflow]);
}

/// A skill folder may be a link into a shared checkout. Removing StrayMark from
/// one project must not empty it for the others.
#[cfg(unix)]
#[test]
fn remove_does_not_delete_through_symlinks() {
    let shared = TempDir::new().unwrap();
    write(shared.path(), "SKILL.md", "shared\n");
    let dir = TempDir::new().unwrap();
    install(dir.path());
    let link = dir.path().join(".claude/skills/straymark-new");
    std::fs::remove_dir_all(&link).unwrap();
    std::os::unix::fs::symlink(shared.path(), &link).unwrap();

    cargo_bin_cmd!("straymark")
        .arg("remove")
        .current_dir(dir.path())
        .assert()
        .success();

    assert!(shared.path().join("SKILL.md").exists());
}

/// GH #461: the rules outside the markers used to stay, and agents kept
/// following them in a project without StrayMark.
#[test]
fn remove_keeps_agent_files_with_text_of_your_own() {
    let dir = TempDir::new().unwrap();
    install(dir.path());
    let claude = dir.path().join("CLAUDE.md");
    let shipped = std::fs::read_to_string(&claude).unwrap();
    std::fs::write(&claude, format!("{shipped}\n## Ours\n\nUse tabs.\n")).unwrap();
    write(
        dir.path(),
        "AGENTS.md",
        "# Ours\n\nUse spaces.\n\n<!-- straymark:begin -->\nx\n<!-- straymark:end -->\n",
    );

    cargo_bin_cmd!("straymark")
        .arg("remove")
        .current_dir(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("still mention StrayMark"))
        .stdout(predicate::str::contains("    - CLAUDE.md"))
        .stdout(predicate::str::contains("    - AGENTS.md").not());

    assert_eq!(files(dir.path()), ["AGENTS.md", "CLAUDE.md"]);
    let read = |file: &str| std::fs::read_to_string(dir.path().join(file)).unwrap();
    assert_eq!(read("AGENTS.md"), "# Ours\n\nUse spaces.\n");
    assert!(read("CLAUDE.md").ends_with("## Ours\n\nUse tabs.\n"));
}

#[cfg(unix)]
#[test]
fn remove_leaves_no_broken_link_between_agent_files() {
    let dir = TempDir::new().unwrap();
    install(dir.path());
    let link = dir.path().join("CLAUDE.md");
    std::fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink("AGENTS.md", &link).unwrap();

    cargo_bin_cmd!("straymark")
        .arg("remove")
        .current_dir(dir.path())
        .assert()
        .success();

    let left: Vec<_> = std::fs::read_dir(dir.path()).unwrap().flatten().collect();
    assert!(left.is_empty(), "left behind: {left:?}");
}
