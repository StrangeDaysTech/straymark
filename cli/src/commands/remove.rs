use anyhow::{bail, Context, Result};
use colored::Colorize;
use dialoguer::{Confirm, theme::ColorfulTheme};
use std::collections::BTreeMap;
use std::path::Path;

use crate::commands::update_framework::{prune_empty_subtree, remove_empty_dirs};
use crate::framework_files;
use crate::inject::{self, Removal};
use crate::manifest::DistManifest;
use crate::utils;

/// Legacy hardcoded targets for backwards compatibility with installations
/// that don't have a local dist-manifest.yml
const LEGACY_DIRECTIVE_TARGETS: &[&str] = &[
    "AGENTS.md",
    "CLAUDE.md",
    "GEMINI.md",
    "QWEN.md",
    ".github/copilot-instructions.md",
    ".cursorrules",
    ".cursor/rules/straymark.md",
];

pub fn run(full: bool) -> Result<()> {
    let target = std::env::current_dir().context("Failed to get current directory")?;

    if !target.join(".straymark").exists() {
        bail!("StrayMark is not installed in this directory.");
    }

    if full {
        println!(
            "{} This will remove ALL StrayMark files including your documents!",
            "WARNING:".red().bold()
        );
        let confirmed = Confirm::with_theme(&ColorfulTheme::default())
            .with_prompt("Are you sure you want to remove everything?")
            .default(false)
            .interact()?;

        if !confirmed {
            println!("Aborted.");
            return Ok(());
        }

        let double_confirmed = Confirm::with_theme(&ColorfulTheme::default())
            .with_prompt("This will delete all your AILOG, AIDEC, ADR, and other documents. Really proceed?")
            .default(false)
            .interact()?;

        if !double_confirmed {
            println!("Aborted.");
            return Ok(());
        }
    }

    println!("{} StrayMark...", "Removing".red().bold());

    // Remove injections from directive files
    utils::info("Cleaning AI agent directives...");
    let edited = clean_directives(&target)?;

    // Remove framework files
    utils::info("Removing framework files...");

    if full {
        remove_dir_if_exists(&target.join(".straymark"))?;
    } else {
        // Written by the CLI at install time, so no release ships them
        for generated in [".checksums.json", ".provenance.yml", "dist-manifest.yml"] {
            remove_file_if_exists(&target.join(".straymark").join(generated))?;
        }
    }
    remove_shipped_files(&target)?;
    let straymark = target.join(".straymark");
    prune_empty_subtree(&straymark);
    remove_empty_dirs(&straymark, &target);

    // Clean up .cursor directories (injections already handled by clean_directives)
    remove_empty_dir(&target.join(".cursor/rules"))?;
    remove_empty_dir(&target.join(".cursor"))?;

    // Legacy: clean up scripts from pre-CLI installations (removed in fw-5.0)
    let scripts = [
        "scripts/straymark-new.sh",
        "scripts/straymark-status.sh",
        "scripts/pre-commit-docs.sh",
        "scripts/validate-docs.ps1",
    ];
    for script in &scripts {
        remove_file_if_exists(&target.join(script))?;
    }
    remove_empty_dir(&target.join("scripts"))?;

    println!();
    utils::success("StrayMark removed successfully.");

    let kept = kept_files(&target);
    if !kept.is_empty() {
        println!();
        println!(
            "  {} kept files that StrayMark did not install:",
            "Note:".bold()
        );
        for (dir, count) in &kept {
            println!("    - {dir}/ ({count})");
        }
    }
    if !edited.is_empty() {
        println!();
        println!(
            "  {} these files have text of your own and still mention StrayMark.",
            "Note:".bold()
        );
        println!("  Your AI agents keep reading them. Delete the rules you no longer want:");
        for file in &edited {
            println!("    - {file}");
        }
    }
    if straymark.exists() {
        println!();
        println!(
            "  Use {} to delete the documents in .straymark/ as well.",
            "straymark remove --full".yellow()
        );
    }

    Ok(())
}

/// Take StrayMark out of the agent files. Returns the ones that stay and still
/// mention it.
fn clean_directives(target: &Path) -> Result<Vec<String>> {
    // Try to load the local manifest for injection targets
    let manifest_path = target.join(".straymark/dist-manifest.yml");
    let directive_targets: Vec<String> = if manifest_path.exists() {
        match DistManifest::load(&manifest_path) {
            Ok(manifest) => manifest
                .injections
                .iter()
                .map(|inj| inj.target.clone())
                .collect(),
            Err(_) => {
                // Failed to parse — fall back to legacy list
                LEGACY_DIRECTIVE_TARGETS
                    .iter()
                    .map(|s| s.to_string())
                    .collect()
            }
        }
    } else {
        // No local manifest — legacy installation
        LEGACY_DIRECTIVE_TARGETS
            .iter()
            .map(|s| s.to_string())
            .collect()
    };

    // `CLAUDE.md` is often a link to `AGENTS.md`. Deleting one must not leave the
    // other pointing nowhere.
    let links: Vec<_> = directive_targets
        .iter()
        .map(|file| target.join(file))
        .filter(|path| path.is_symlink() && path.exists())
        .collect();

    let mut edited = Vec::new();
    for directive_target in &directive_targets {
        let path = target.join(directive_target);
        match inject::remove_injection(&path)? {
            Removal::Untouched => {}
            Removal::Deleted => utils::success(&format!("Deleted {directive_target}")),
            Removal::Cleaned { mentions_straymark } => {
                utils::success(&format!("Cleaned {directive_target}"));
                if mentions_straymark {
                    edited.push(directive_target.clone());
                }
            }
        }

        // Clean up empty parent directories
        if let Some(parent) = path.parent() {
            if parent != target {
                remove_empty_dir(parent)?;
            }
        }
    }
    for link in links {
        if link.is_symlink() && !link.exists() {
            std::fs::remove_file(&link)
                .with_context(|| format!("Failed to remove {}", link.display()))?;
        }
    }

    Ok(edited)
}

/// Workflow name that a project could well use for a file of its own.
const CI_WORKFLOW: &str = ".github/workflows/docs-validation.yml";

/// Folders StrayMark shares with other tools or with the project's own files.
const SHARED_DIRS: &[&str] = &[
    ".claude/skills",
    ".gemini/skills",
    ".codex/skills",
    ".qoder/skills",
    ".qwen/skills",
    ".agent/skills",
    ".agent/workflows",
];

/// Delete the files framework releases install, and the folders left empty.
/// Anything else is somebody's work and stays (GH #454).
fn remove_shipped_files(target: &Path) -> Result<()> {
    for relative in framework_files::all() {
        let path = target.join(relative);
        if !path.is_file() || goes_through_symlink(target, relative) {
            continue;
        }
        if relative == CI_WORKFLOW
            && !std::fs::read_to_string(&path).is_ok_and(|text| text.contains("StrayMark"))
        {
            continue;
        }
        remove_file_if_exists(&path)?;
        if let Some(parent) = path.parent() {
            remove_empty_dirs(parent, target);
        }
    }
    Ok(())
}

/// Whether a folder on the way to `relative` is a symlink. Deleting through it
/// would reach files outside the project.
fn goes_through_symlink(target: &Path, relative: &str) -> bool {
    Path::new(relative)
        .ancestors()
        .skip(1)
        .any(|dir| !dir.as_os_str().is_empty() && target.join(dir).is_symlink())
}

/// What is left where StrayMark installs files: folder → number of files.
fn kept_files(target: &Path) -> BTreeMap<String, usize> {
    let mut kept = BTreeMap::new();
    let mut add = |label: String, dir: &Path| {
        let count = count_files(dir);
        if count > 0 {
            *kept.entry(label).or_insert(0) += count;
        }
    };

    let straymark = target.join(".straymark");
    let mut loose = 0;
    for entry in std::fs::read_dir(&straymark).into_iter().flatten().flatten() {
        if entry.path().is_dir() {
            let name = entry.file_name().to_string_lossy().to_string();
            add(format!(".straymark/{name}"), &entry.path());
        } else {
            loose += 1;
        }
    }
    for dir in SHARED_DIRS {
        add(dir.to_string(), &target.join(dir));
    }
    if loose > 0 {
        kept.insert(".straymark".to_string(), loose);
    }
    kept
}

fn count_files(dir: &Path) -> usize {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| match entry.file_type() {
            Ok(kind) if kind.is_dir() => count_files(&entry.path()),
            _ => 1,
        })
        .sum()
}

fn remove_file_if_exists(path: &Path) -> Result<()> {
    if path.exists() {
        std::fs::remove_file(path).with_context(|| format!("Failed to remove {}", path.display()))?;
    }
    Ok(())
}

fn remove_dir_if_exists(path: &Path) -> Result<()> {
    if path.exists() {
        std::fs::remove_dir_all(path)
            .with_context(|| format!("Failed to remove {}", path.display()))?;
    }
    Ok(())
}

fn remove_empty_dir(path: &Path) -> Result<()> {
    if path.is_dir() {
        if let Ok(mut entries) = std::fs::read_dir(path) {
            if entries.next().is_none() {
                std::fs::remove_dir(path).ok();
            }
        }
    }
    Ok(())
}
