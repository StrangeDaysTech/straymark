//! The paths a framework release installs in a project.
//!
//! `remove` used to delete whole directories (`00-governance/`,
//! `.claude/skills/`…), taking files StrayMark never installed with them
//! (GH #454). A directory name says nothing about who wrote its contents, and
//! `.checksums.json` does not either: it records everything under `.straymark/`,
//! project documents included. This list is what tells the two apart.

/// Paths relative to the project root, `/`-separated, from every release so far.
pub fn all() -> impl Iterator<Item = &'static str> {
    include_str!("framework-files.txt")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
}

/// Whether some framework release ships `relative` (a `/`-separated path).
pub fn is_shipped(relative: &str) -> bool {
    all().any(|path| path == relative)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::DistManifest;
    use std::path::{Path, PathBuf};

    fn files_under(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                files_under(&path, out);
            } else {
                out.push(path);
            }
        }
    }

    /// A file added to `dist/` without its line here would survive `remove` and
    /// be reported to the user as their own.
    #[test]
    fn list_covers_everything_dist_ships() {
        let dist = Path::new(env!("CARGO_MANIFEST_DIR")).join("../dist");
        if !dist.is_dir() {
            return; // building from the crates.io package, which has no dist/
        }
        let manifest = DistManifest::load(&dist.join("dist-manifest.yml")).unwrap();
        let mut files = Vec::new();
        files_under(&dist, &mut files);

        let missing: Vec<String> = files
            .iter()
            .map(|f| {
                f.strip_prefix(&dist)
                    .unwrap()
                    .display()
                    .to_string()
                    .replace('\\', "/")
            })
            .filter(|rel| {
                manifest.files.iter().any(|pattern| {
                    if pattern.ends_with('/') {
                        rel.starts_with(pattern.as_str())
                    } else {
                        rel == pattern
                    }
                })
            })
            .filter(|rel| !is_shipped(rel))
            .collect();

        assert!(
            missing.is_empty(),
            "add these paths to cli/src/framework-files.txt: {missing:#?}"
        );
    }

    #[test]
    fn project_files_are_not_shipped() {
        for path in [
            ".claude/skills/mi-skill/SKILL.md",
            ".straymark/00-governance/exceptions/EXC-1.md",
            ".straymark/03-implementation/mi-guia.md",
            ".straymark/charters/01-login.md",
        ] {
            assert!(!is_shipped(path), "{path}");
        }
    }
}
