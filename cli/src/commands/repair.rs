use anyhow::{bail, Context, Result};
use colored::Colorize;
use std::collections::HashMap;
use std::path::Path;

use crate::config::Checksums;
use crate::download;
use crate::framework_files;
use crate::inject;
use crate::manifest::{DistManifest, Injection};
use crate::commands::update_framework;
use crate::utils;

/// Expected directories inside .straymark/ (same as init.rs)
const EXPECTED_DIRS: &[&str] = &[
    ".straymark/00-governance/exceptions",
    ".straymark/01-requirements",
    ".straymark/02-design/decisions",
    ".straymark/03-implementation",
    ".straymark/04-testing",
    ".straymark/05-operations/incidents",
    ".straymark/05-operations/runbooks",
    ".straymark/06-evolution/technical-debt",
    ".straymark/07-ai-audit/agent-logs",
    ".straymark/07-ai-audit/decisions",
    ".straymark/07-ai-audit/ethical-reviews",
    ".straymark/08-security",
    ".straymark/09-ai-models",
];

pub fn run(path: &str) -> Result<()> {
    let resolved = match utils::resolve_project_root(path) {
        Some(r) => r,
        None => {
            utils::warn("StrayMark is not installed in this directory or repo root.");
            utils::info("Run 'straymark init' to initialize StrayMark.");
            bail!("No StrayMark installation found");
        }
    };

    if resolved.is_fallback {
        utils::info(&format!(
            "Using StrayMark installation at repo root: {}",
            resolved.path.display()
        ));
    }

    let target = resolved.path;

    println!(
        "{} StrayMark in {}",
        "Repairing".cyan().bold(),
        target.display()
    );

    // Phase 1: Check what's missing
    let mut missing_dirs: Vec<&str> = Vec::new();
    for dir in EXPECTED_DIRS {
        let dir_path = target.join(dir);
        if !dir_path.exists() {
            missing_dirs.push(dir);
        }
    }

    // Check for missing framework files that require download
    let missing_files = missing_framework_files(&target);
    let needs_download = !missing_files.is_empty() || check_needs_download(&target);

    // Paths the installed release retired but that are still on disk. An
    // otherwise-healthy installation has nothing *missing*, so without counting
    // these the early return below would skip the sweep entirely.
    let local_manifest = DistManifest::load(&target.join(".straymark/dist-manifest.yml")).ok();
    let has_retired_leftovers = local_manifest
        .as_ref()
        .map(|m| {
            m.retired
                .iter()
                .any(|p| target.join(p.trim_end_matches('/')).exists())
        })
        .unwrap_or(false);

    let missing_dir_count = missing_dirs.len();
    let total_issues = missing_dir_count
        + if needs_download { 1 } else { 0 }
        + if has_retired_leftovers { 1 } else { 0 };

    if total_issues == 0 {
        utils::success("StrayMark structure is healthy, nothing to repair.");
        return Ok(());
    }

    println!(
        "  {} Found {} issue(s) to repair",
        "→".blue().bold(),
        total_issues
    );

    // Phase 2: Repair missing directories (no download needed)
    if !missing_dirs.is_empty() {
        utils::info(&format!(
            "Restoring {} missing director{}...",
            missing_dir_count,
            if missing_dir_count == 1 { "y" } else { "ies" }
        ));
        for dir in &missing_dirs {
            let dir_path = target.join(dir);
            utils::ensure_dir(&dir_path)?;
            let gitkeep = dir_path.join(".gitkeep");
            if !gitkeep.exists() {
                std::fs::write(&gitkeep, "")?;
            }
            utils::success(&format!("Restored {dir}/"));
        }
    }

    // Phase 3: Download framework and restore missing files if needed
    let mut restored = Vec::new();
    if needs_download {
        utils::info("Downloading framework to restore missing files...");
        let release = download::get_latest_release()?;
        println!(
            "  {} {}",
            "Using version:".dimmed(),
            release.tag_name.green()
        );

        let temp_dir = tempfile::tempdir().context("Failed to create temp directory")?;
        let zip_path = temp_dir.path().join("straymark.zip");

        download::download_zip(&release.zip_url, &zip_path)?;

        restored = restore_missing_files(&zip_path, &target)?;
    }

    // Phase 3b: drop paths the installed release no longer distributes. Reads
    // the local manifest, so a project that never updated past the retirement
    // simply finds no `retired:` key and this is a no-op.
    if has_retired_leftovers {
        if let Some(manifest) = &local_manifest {
            let checksums = Checksums::load(&target).unwrap_or_default();
            let prune = update_framework::prune_retired(&target, manifest, &checksums)?;
            if !prune.removed.is_empty() {
                utils::info(&format!("Removed {} retired file(s)", prune.removed.len()));
            }
            for path in &prune.kept_modified {
                utils::warn(&format!(
                    "{path} is retired upstream but you modified it — kept"
                ));
            }
            for path in &prune.kept_foreign {
                utils::info(&format!(
                    "{path} is under a retired path but StrayMark did not install it — kept"
                ));
            }
        }
    }

    // Phase 4: Record the restored files in the checksum store
    utils::info("Updating checksums...");
    let version = load_current_version(&target);
    save_checksums(&target, &version, &restored)?;

    println!();
    utils::success("StrayMark repaired successfully!");
    println!();

    Ok(())
}

/// Framework files recorded at the last install or update that are gone now.
///
/// The checksum store says what this installation had. It also lists project
/// documents, which StrayMark cannot restore, so the shipped-paths list narrows
/// it down. `.gitkeep` files don't count: people delete them once the folder has
/// real content.
fn missing_framework_files(target: &Path) -> Vec<String> {
    let retired = DistManifest::load(&target.join(".straymark/dist-manifest.yml"))
        .map(|m| m.retired)
        .unwrap_or_default();
    let is_retired = |path: &str| {
        retired
            .iter()
            .any(|r| path == r || (r.ends_with('/') && path.starts_with(r.as_str())))
    };

    let mut missing: Vec<String> = Checksums::load(target)
        .unwrap_or_default()
        .files
        .into_keys()
        .filter(|path| framework_files::is_shipped(path))
        .filter(|path| !path.ends_with("/.gitkeep") && !is_retired(path))
        .filter(|path| !target.join(path).exists())
        .collect();
    missing.sort();
    missing
}

/// Check if any framework files are missing and a download is needed
fn check_needs_download(target: &Path) -> bool {
    let checks = [
        ".straymark/config.yml",
        ".straymark/dist-manifest.yml",
        "STRAYMARK.md",
    ];

    // Check essential files
    for file in &checks {
        if !target.join(file).exists() {
            return true;
        }
    }

    // Check if templates dir is empty or missing
    let templates_dir = target.join(".straymark/templates");
    if !templates_dir.exists() {
        return true;
    }
    if let Ok(entries) = std::fs::read_dir(&templates_dir) {
        if entries
            .flatten()
            .filter(|e| {
                e.path().is_file()
                    && e.path()
                        .extension()
                        .and_then(|ext| ext.to_str())
                        == Some("md")
            })
            .count()
            == 0
        {
            return true;
        }
    }

    // Check governance docs
    let governance_dir = target.join(".straymark/00-governance");
    if governance_dir.exists() {
        let has_md_files = std::fs::read_dir(&governance_dir)
            .ok()
            .map(|entries| {
                entries
                    .flatten()
                    .any(|e| {
                        e.path().is_file()
                            && e.path()
                                .extension()
                                .and_then(|ext| ext.to_str())
                                == Some("md")
                    })
            })
            .unwrap_or(false);
        if !has_md_files {
            return true;
        }
    }

    // Check injection targets declared in the local manifest (fw-4.16.2 / cli-3.14.1).
    // Before this version, `repair` only triggered the framework download when one
    // of the essential framework files was missing — a single deleted injection
    // target (e.g. `AGENTS.md` while `STRAYMARK.md` remained intact) was a silent
    // no-op. Walking `manifest.injections` here brings the download phase in line
    // with the restore phase, which now checks each target individually.
    let manifest_path = target.join(".straymark/dist-manifest.yml");
    if let Ok(manifest) = DistManifest::load(&manifest_path) {
        for injection in &manifest.injections {
            if needs_injection(&target.join(&injection.target)) {
                return true;
            }
        }
    }

    false
}

/// An agent file `repair` must write again: missing, or with damaged StrayMark
/// markers. `validate` reports the second case and sends the operator here.
fn needs_injection(path: &Path) -> bool {
    !path.exists() || inject::inspect_marker_health(path).is_ok_and(|h| h.is_malformed())
}

/// Restore missing files from the release ZIP. Returns the paths it wrote.
fn restore_missing_files(zip_path: &Path, target: &Path) -> Result<Vec<String>> {
    let file = std::fs::File::open(zip_path).context("Failed to open ZIP file")?;
    let mut archive = zip::ZipArchive::new(file).context("Failed to read ZIP archive")?;

    // Find prefix in ZIP
    let mut prefix = String::new();
    for i in 0..archive.len() {
        let entry = archive.by_index(i)?;
        let name = entry.name().to_string();
        if name.ends_with("dist-manifest.yml") {
            if let Some(pos) = name.find("dist-manifest.yml") {
                prefix = name[..pos].to_string();
            }
            break;
        }
    }

    // Read manifest from ZIP
    let mut manifest_content = None;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        if entry.name().ends_with("dist-manifest.yml") {
            let mut content = String::new();
            std::io::Read::read_to_string(&mut entry, &mut content)?;
            manifest_content = Some(content);
            break;
        }
    }

    let manifest_str = manifest_content.context("dist-manifest.yml not found in release ZIP")?;
    let manifest = DistManifest::from_str(&manifest_str)?;

    let mut restored: Vec<String> = Vec::new();

    // Extract only files that are missing
    for pattern in &manifest.files {
        restored.extend(extract_missing_files(&mut archive, &prefix, pattern, target)?);
    }

    // Restore each missing injection target individually (fw-4.16.2 / cli-3.14.1).
    // Before this version, this block was gated on `!STRAYMARK.md.exists()` — which
    // meant a single missing injection target (e.g. `AGENTS.md` while `STRAYMARK.md`
    // remained intact) was silently skipped, contradicting the `straymark repair`
    // promise to restore broken installations. The per-target presence check below
    // brings repair in line with the documented intent and with what `straymark
    // update-framework` already does for the same set of files.
    let missing_injections: Vec<&Injection> = manifest
        .injections
        .iter()
        .filter(|inj| needs_injection(&target.join(&inj.target)))
        .collect();

    if !missing_injections.is_empty() {
        // Load only the templates we will actually re-inject.
        let mut templates: HashMap<String, String> = HashMap::new();
        for injection in &missing_injections {
            if templates.contains_key(&injection.template) {
                continue;
            }
            let zip_entry_name = format!("{}{}", prefix, injection.template);
            for i in 0..archive.len() {
                let mut entry = archive.by_index(i)?;
                if entry.name() == zip_entry_name {
                    let mut content = String::new();
                    std::io::Read::read_to_string(&mut entry, &mut content)?;
                    templates.insert(injection.template.clone(), content);
                    break;
                }
            }
        }

        // Re-inject only the missing ones.
        for injection in &missing_injections {
            let template_content = match templates.get(&injection.template) {
                Some(content) => content,
                None => continue,
            };

            let embed_content = if let Some(embed_file) = &injection.embed {
                let embed_path = target.join(embed_file);
                if embed_path.exists() {
                    Some(std::fs::read_to_string(&embed_path)?)
                } else {
                    continue;
                }
            } else {
                None
            };

            let target_path = target.join(&injection.target);
            let existed = target_path.exists();
            inject::inject_directive(&target_path, template_content, embed_content.as_deref())?;
            utils::success(&if existed {
                format!("Repaired the StrayMark markers in {}", injection.target)
            } else {
                format!("Restored {}", injection.target)
            });
            restored.push(injection.target.clone());
        }
    }

    // Save manifest
    let manifest_path = target.join(".straymark/dist-manifest.yml");
    if !manifest_path.exists() {
        let content = manifest.to_yaml()?;
        std::fs::write(&manifest_path, content)?;
        utils::success("Restored dist-manifest.yml");
        restored.push(".straymark/dist-manifest.yml".to_string());
    }

    if !restored.is_empty() {
        utils::info(&format!("Restored {} file(s) from framework", restored.len()));
    }

    Ok(restored)
}

/// Extract files from ZIP that don't exist in the target
fn extract_missing_files(
    archive: &mut zip::ZipArchive<std::fs::File>,
    prefix: &str,
    pattern: &str,
    target: &Path,
) -> Result<Vec<String>> {
    let pattern_with_prefix = format!("{}{}", prefix, pattern);
    let mut restored = Vec::new();

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let name = entry.name().to_string();

        let matches = if pattern.ends_with('/') {
            name.starts_with(&pattern_with_prefix)
        } else {
            name == pattern_with_prefix
        };

        if matches && !entry.is_dir() {
            let relative = &name[prefix.len()..];
            let dest = target.join(relative);

            // Only restore if the file doesn't already exist
            if !dest.exists() {
                if let Some(parent) = dest.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                let mut outfile = std::fs::File::create(&dest)?;
                std::io::copy(&mut entry, &mut outfile)?;
                utils::success(&format!("Restored {relative}"));
                restored.push(relative.to_string());
            }
        }
    }

    Ok(restored)
}

fn load_current_version(target: &Path) -> String {
    let manifest_path = target.join(".straymark/dist-manifest.yml");
    match DistManifest::load(&manifest_path) {
        Ok(m) => m.version,
        Err(_) => "unknown".to_string(),
    }
}

/// Update the checksum store after a repair.
///
/// Only a file this run restored is known to match the distribution. Any other
/// file may carry the operator's edits, so it keeps the hash it already had:
/// recording the edited content as the original makes the next
/// `update-framework` overwrite it without asking (GH #455, same as GH #388).
fn save_checksums(target: &Path, version: &str, restored: &[String]) -> Result<()> {
    let previous = Checksums::load(target).unwrap_or_default();
    let mut checksums = Checksums::from_disk(target, version);

    // With no store there is no baseline to protect: keep what is on disk.
    if !previous.files.is_empty() {
        checksums.files = checksums
            .files
            .into_iter()
            .filter_map(|(path, on_disk)| {
                if restored.contains(&path) {
                    return Some((path, on_disk));
                }
                previous.files.get(&path).map(|hash| (path, hash.clone()))
            })
            .collect();
    }

    // Restoring files does not move the installation to another version. The
    // manifest may come from the latest release when it was the missing file.
    if !previous.version.is_empty() {
        checksums.version = previous.version;
    }

    checksums.save(target)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::Injection;
    use std::path::PathBuf;
    use tempfile::TempDir;

    fn write_manifest(target: &Path, injection_targets: &[&str]) {
        let manifest_path = target.join(".straymark/dist-manifest.yml");
        std::fs::create_dir_all(manifest_path.parent().unwrap()).unwrap();
        let injections_yaml: String = injection_targets
            .iter()
            .map(|t| {
                format!(
                    "  - target: {t}\n    template: dist-templates/directives/dummy.md\n"
                )
            })
            .collect();
        let body = format!(
            "version: \"4.16.2\"\ndescription: \"test\"\nrepository: \"x\"\nfiles: []\ninjections:\n{injections_yaml}"
        );
        std::fs::write(&manifest_path, body).unwrap();
    }

    #[test]
    fn damaged_markers_need_a_new_injection() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("CLAUDE.md");
        assert!(needs_injection(&file), "missing file");

        std::fs::write(&file, "my own rules\n").unwrap();
        assert!(!needs_injection(&file), "a file without markers is the operator's");

        let block = "<!-- straymark:begin -->\nrules\n<!-- straymark:end -->\n";
        std::fs::write(&file, block).unwrap();
        assert!(!needs_injection(&file), "healthy block");

        std::fs::write(&file, format!("{block}\n<!-- straymark:begin -->\n")).unwrap();
        assert!(needs_injection(&file), "orphan marker");
    }

    fn write_essential_framework_files(target: &Path) {
        // Files `check_needs_download` requires to be present in order to NOT
        // already short-circuit to true for other reasons (we want to isolate
        // the "missing injection target" branch).
        std::fs::create_dir_all(target.join(".straymark/templates")).unwrap();
        std::fs::write(target.join(".straymark/templates/template.md"), "x").unwrap();
        std::fs::create_dir_all(target.join(".straymark/00-governance")).unwrap();
        std::fs::write(target.join(".straymark/00-governance/AGENT-RULES.md"), "x").unwrap();
        std::fs::write(target.join(".straymark/config.yml"), "language: en\n").unwrap();
        std::fs::write(target.join("STRAYMARK.md"), "# StrayMark\n").unwrap();
    }

    #[test]
    fn check_needs_download_true_when_injection_target_missing() {
        let dir = TempDir::new().unwrap();
        write_essential_framework_files(dir.path());
        write_manifest(dir.path(), &["AGENTS.md", "CLAUDE.md"]);
        // Pre-create one target, leave the other missing.
        std::fs::write(dir.path().join("AGENTS.md"), "existing\n").unwrap();

        assert!(
            check_needs_download(dir.path()),
            "must trigger download when an injection target listed in the manifest is missing"
        );
    }

    #[test]
    fn check_needs_download_false_when_all_injection_targets_present() {
        let dir = TempDir::new().unwrap();
        write_essential_framework_files(dir.path());
        write_manifest(dir.path(), &["AGENTS.md", "CLAUDE.md"]);
        std::fs::write(dir.path().join("AGENTS.md"), "x").unwrap();
        std::fs::write(dir.path().join("CLAUDE.md"), "x").unwrap();

        assert!(
            !check_needs_download(dir.path()),
            "must NOT trigger download when nothing is missing"
        );
    }

    #[test]
    fn check_needs_download_true_when_essential_file_missing_independent_of_injections() {
        // Regression: pre-fw-4.16.2 behavior must still hold for the essential-file path.
        let dir = TempDir::new().unwrap();
        write_essential_framework_files(dir.path());
        write_manifest(dir.path(), &[]);
        std::fs::remove_file(dir.path().join("STRAYMARK.md")).unwrap();

        assert!(
            check_needs_download(dir.path()),
            "missing STRAYMARK.md must still trigger a download"
        );
    }

    #[test]
    fn missing_injections_filter_identifies_per_target_gaps() {
        // Exercises the same filter expression used in `restore_missing_files`
        // (and verifies it does not regress to the pre-fw-4.16.2 STRAYMARK.md gate).
        let dir = TempDir::new().unwrap();
        write_essential_framework_files(dir.path());
        std::fs::write(dir.path().join("AGENTS.md"), "x").unwrap();
        // CLAUDE.md intentionally missing.

        let injections = vec![
            Injection {
                target: "AGENTS.md".to_string(),
                template: "dist-templates/directives/AGENTS.md".to_string(),
                embed: None,
            },
            Injection {
                target: "CLAUDE.md".to_string(),
                template: "dist-templates/directives/CLAUDE.md".to_string(),
                embed: None,
            },
        ];

        let missing: Vec<&Injection> = injections
            .iter()
            .filter(|inj| !dir.path().join(&inj.target).exists())
            .collect();

        assert_eq!(missing.len(), 1, "exactly one target should be flagged missing");
        assert_eq!(missing[0].target, "CLAUDE.md");
    }

    #[test]
    fn missing_injections_filter_is_empty_when_all_present() {
        let dir = TempDir::new().unwrap();
        write_essential_framework_files(dir.path());
        std::fs::write(dir.path().join("AGENTS.md"), "x").unwrap();
        std::fs::write(dir.path().join("CLAUDE.md"), "x").unwrap();

        let injections = vec![
            Injection {
                target: "AGENTS.md".to_string(),
                template: "x".to_string(),
                embed: None,
            },
            Injection {
                target: "CLAUDE.md".to_string(),
                template: "x".to_string(),
                embed: None,
            },
        ];

        let missing: Vec<&Injection> = injections
            .iter()
            .filter(|inj| !dir.path().join(&inj.target).exists())
            .collect();

        assert!(missing.is_empty());
    }

    const RULES: &str = ".straymark/00-governance/AGENT-RULES.md";
    const KPIS: &str = ".straymark/00-governance/AI-KPIS.md";

    /// An installation as `init` leaves it: two governance docs, checksums saved.
    fn installed(dir: &Path) {
        write_essential_framework_files(dir);
        write_manifest(dir, &[]);
        std::fs::write(dir.join(KPIS), "shipped\n").unwrap();
        Checksums::from_disk(dir, "fw-4.45.0").save(dir).unwrap();
    }

    fn release_zip(dir: &Path, files: &[(&str, &str)]) -> PathBuf {
        use std::io::Write;
        let path = dir.join("release.zip");
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file("dist-manifest.yml", options).unwrap();
        zip.write_all(
            b"version: \"4.45.1\"\ndescription: x\nrepository: x\nfiles:\n  - .straymark/\ninjections: []\n",
        )
        .unwrap();
        for (name, content) in files {
            zip.start_file(*name, options).unwrap();
            zip.write_all(content.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
        path
    }

    /// GH #455: `repair` recorded an edited file as the original, and the next
    /// `update-framework` overwrote the edit without asking.
    #[test]
    fn repair_keeps_the_distribution_hash_of_files_it_did_not_restore() {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        installed(root);
        let before = Checksums::load(root).unwrap();
        std::fs::write(root.join(KPIS), "shipped\nmy edit\n").unwrap();
        std::fs::remove_file(root.join(RULES)).unwrap();

        let zip = release_zip(root, &[(RULES, "newer rules\n"), (KPIS, "newer kpis\n")]);
        let restored = restore_missing_files(&zip, root).unwrap();
        save_checksums(root, "4.45.1", &restored).unwrap();

        let after = Checksums::load(root).unwrap();
        assert_eq!(restored, [RULES]);
        assert_eq!(after.files[KPIS], before.files[KPIS], "edit became the baseline");
        assert_eq!(
            Some(&after.files[RULES]),
            utils::file_hash(&root.join(RULES)).as_ref(),
            "a restored file takes the hash of the release it came from"
        );
        assert_eq!(after.version, "fw-4.45.0", "repair does not update");
        assert_eq!(
            std::fs::read_to_string(root.join(KPIS)).unwrap(),
            "shipped\nmy edit\n"
        );
    }

    #[test]
    fn repair_records_what_is_on_disk_when_there_is_no_store() {
        let dir = TempDir::new().unwrap();
        write_essential_framework_files(dir.path());

        save_checksums(dir.path(), "4.45.1", &[]).unwrap();

        let store = Checksums::load(dir.path()).unwrap();
        assert!(store.files.contains_key(RULES));
        assert_eq!(store.version, "4.45.1");
    }

    /// The folder still had other documents, so a lost AGENT-RULES.md went
    /// unnoticed (GH #455).
    #[test]
    fn a_single_missing_framework_file_is_detected() {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join(".straymark/01-requirements")).unwrap();
        std::fs::write(root.join(".straymark/01-requirements/.gitkeep"), "").unwrap();
        std::fs::write(root.join(".straymark/01-requirements/REQ-1.md"), "x").unwrap();
        installed(root);
        assert!(missing_framework_files(root).is_empty());

        // A deleted project document or .gitkeep is not something to restore.
        std::fs::remove_file(root.join(".straymark/01-requirements/.gitkeep")).unwrap();
        std::fs::remove_file(root.join(".straymark/01-requirements/REQ-1.md")).unwrap();
        assert!(missing_framework_files(root).is_empty());

        std::fs::remove_file(root.join(RULES)).unwrap();
        assert_eq!(missing_framework_files(root), [RULES]);
    }
}
