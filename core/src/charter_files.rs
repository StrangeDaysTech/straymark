//! Shared parser for a Charter's `## Files to modify` section.
//!
//! Ported from the awk extraction in
//! `dist/.straymark/scripts/check-charter-drift.sh` (the bash drift script),
//! so the CLI's pure-Rust consumers (the `CHARTER-FILES-EXIST` validate rule,
//! the `charter new` reconnaissance nudge) agree byte-for-byte with the drift
//! script on what counts as a declared file.
//!
//! Two consumers, one source of truth:
//! - `validation.rs` — the `CHARTER-FILES-EXIST` rule warns when a declared
//!   path that is NOT tagged "new" does not exist on disk (Charter authored
//!   against assumed code — finding #210). This is a *static authoring* check,
//!   distinct from the drift script's *dynamic* git-range check.
//! - the `(new)` exemption keeps from flagging files the Charter itself creates.
//!
//! [`looks_like_path`] decides which backtick tokens are declared paths. It
//! originally mirrored the drift script's fixed recognized-extension grep
//! filter, but that allowlist silently dropped build/manifest files adopters
//! legitimately declare (`.sln`, `.csproj`, `Cargo.toml`, `Makefile`, …) —
//! finding #354. It now uses a path-*shape* heuristic instead, so a backtick
//! token like `` `cargo build` `` is still not mistaken for a declared file.

/// A declared path's exemption from the on-disk existence check (#215 Gap 3).
///
/// `New` keeps the original `(new)` semantics. The others let a *closed*
/// Charter's historical table legitimately carry paths that don't exist in the
/// adopter repo — without the parser-shaped de-backticking workaround adopters
/// reached for. A closed Charter's table is a historical record, not a forward
/// declaration; an unmarked missing path is still flagged (so substituted-late
/// `AILOG-YYYY-MM-NNN` placeholders keep being caught).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileExemption {
    /// Created by this Charter — Change column "New"/"Nuevo"/"新建" or a `(new)` tag.
    New,
    /// Lives in another repository (cross-repo Charter). Tagged `(external)`.
    External,
    /// Existed once / planned but deleted or never materialized. Tagged `(removed)`.
    Removed,
    /// Shipped under a different path; carries the new location.
    /// Tagged `(relocated: <path>)`.
    Relocated(String),
}

/// A file declared in a Charter's `## Files to modify` section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredFile {
    /// The path as declared, with any trailing exemption tag stripped. May still
    /// contain a wildcard (`...` or `*`); callers that check disk existence
    /// must skip those (see [`is_wildcard`]).
    pub path: String,
    /// The exemption disposition, if the row carries one. `None` is a normal
    /// declared path subject to the existence check.
    pub exemption: Option<FileExemption>,
    /// The trimmed Change-column text (empty for bullet/prose declarations).
    pub raw_change: String,
}

impl DeclaredFile {
    /// True when the row marks the file as created by this Charter. Back-compat
    /// accessor (was a public field before #215).
    pub fn is_new(&self) -> bool {
        matches!(self.exemption, Some(FileExemption::New))
    }

    /// True when the declared path is exempt from the on-disk existence check
    /// (created here, or a marked cross-repo / removed / relocated path).
    pub fn is_existence_exempt(&self) -> bool {
        self.exemption.is_some()
    }
}

/// Common build/config files declared by *basename* with no extension. A
/// pure-extension allowlist structurally cannot match these (finding #354), yet
/// they are among the files a Charter most often declares — so [`looks_like_path`]
/// recognizes them explicitly. Matched case-sensitively against the whole token.
///
/// Shared with [`crate::ailog`] (the AILOG "Modified Files" parser) so the two
/// markdown-table extractors agree on what counts as a path.
pub(crate) const EXTENSIONLESS_BUILD_FILES: &[&str] = &[
    "Makefile", "makefile", "GNUmakefile",
    "Dockerfile", "Containerfile", "Jenkinsfile",
    "Gemfile", "Rakefile", "Guardfile", "Berksfile", "Capfile", "Thorfile",
    "Procfile", "Vagrantfile", "Brewfile", "Justfile", "justfile",
    "BUILD", "WORKSPACE", "CODEOWNERS",
];

/// The `## Files to modify` heading in the three shipped locales.
const SECTION_HEADINGS: &[&str] = &["Files to modify", "Archivos a modificar", "要修改的文件"];

/// Change-column prefixes that mark a file as newly created (locale variants).
const NEW_MARKERS: &[&str] = &["new", "nuevo", "新建"];

/// True if a declared path uses a wildcard form (`prefix...suffix` ellipsis or
/// `prefix*suffix` glob). Such paths are git-range patterns, not literal paths,
/// and cannot be existence-checked.
pub fn is_wildcard(path: &str) -> bool {
    path.contains("...") || path.contains('*')
}

/// True if the `## Files to modify` section has a markdown table, in which case
/// the table is the whole declaration (#447).
///
/// Text beside a table is commentary, and it often names a file to say the
/// Charter does *not* touch it. Reading that as a declaration inverts the drift
/// check: it complains while the promise is kept and hides the change once it is
/// broken. The negation itself is not parsed: it depends on language and wording.
fn section_has_table(body: &str) -> bool {
    body.lines()
        .map(str::trim_start)
        .skip_while(|line| {
            !line.starts_with("## ")
                || !SECTION_HEADINGS.contains(&line.trim_start_matches('#').trim())
        })
        .skip(1)
        .take_while(|line| !line.starts_with("## "))
        .any(|line| line.starts_with('|'))
}

/// True if a backtick token looks like a declared file path.
///
/// Replaces the original fixed source-extension allowlist (finding #354).
/// Adopters legitimately declare build/manifest files whose extensions the
/// allowlist omitted (`.sln`, `.csproj`, `.fsproj`, `Cargo.toml`, `go.mod`,
/// `package.json`, …) plus extension-less build files (`Makefile`,
/// `Dockerfile`, `Gemfile`) that *no* pure-extension allowlist can match. Those
/// silently dropped from the declared-set, so `charter drift` re-flagged them as
/// "scope expansion" on every non-trivial charter — a recurring false positive.
///
/// The declaration itself — a backtick token in the table's File column — is the
/// signal; we only reject tokens that are clearly *not* paths. A token is a path
/// when it: references `.straymark/`; contains a directory separator (`/`);
/// carries a dotted, alphabetic extension (`Weft.sln`, `Cargo.toml`,
/// `.gitignore`); or is a known extension-less build file. Tokens with
/// whitespace (`cargo build`) or with no path shape (`risk_level`) are rejected,
/// and a purely numeric dotted suffix (a version like `1.5`) does not count as
/// an extension.
///
/// Shared with [`crate::ailog`] (the AILOG "Modified Files" parser) so the two
/// markdown-table extractors agree on what counts as a path.
pub(crate) fn looks_like_path(token: &str) -> bool {
    let t = token.trim();
    if t.is_empty() || t.chars().any(char::is_whitespace) {
        return false;
    }
    if t.contains(".straymark/") || t.contains('/') {
        return true;
    }
    // A dotted, *alphabetic* extension marks a file: `Weft.sln`, `Cargo.toml`,
    // `go.mod`, `.gitignore`. A trailing dot or a purely numeric suffix (a
    // version like `1.5`) does not qualify.
    if let Some(dot) = t.rfind('.') {
        let ext = &t[dot + 1..];
        if !ext.is_empty() && ext.chars().any(|c| c.is_ascii_alphabetic()) {
            return true;
        }
    }
    EXTENSIONLESS_BUILD_FILES.contains(&t)
}

/// Extract the first backtick-quoted token from a string, if any.
pub(crate) fn first_backtick_token(s: &str) -> Option<&str> {
    let start = s.find('`')? + 1;
    let rest = &s[start..];
    let end = rest.find('`')?;
    Some(&rest[..end])
}

/// Parse a `(relocated: <path>)` tag from a path cell, returning the target path.
fn parse_relocated(cell: &str) -> Option<String> {
    let lc = cell.to_lowercase();
    let idx = lc.find("(relocated:")?;
    let after = &cell[idx + "(relocated:".len()..];
    let end = after.find(')')?;
    Some(after[..end].trim().to_string())
}

/// Determine a declared path's exemption from `cell`/`change`. Explicit
/// parenthetical tags on the path cell win; otherwise a Change column starting
/// with a "new" locale variant marks the file as created here.
fn detect_exemption(col1_cell: &str, change: &str) -> Option<FileExemption> {
    if let Some(reloc) = parse_relocated(col1_cell) {
        return Some(FileExemption::Relocated(reloc));
    }
    let cell_lc = col1_cell.to_lowercase();
    if cell_lc.contains("(external)") {
        return Some(FileExemption::External);
    }
    if cell_lc.contains("(removed)") {
        return Some(FileExemption::Removed);
    }
    if cell_lc.contains("(new)") {
        return Some(FileExemption::New);
    }
    let change_lc = change.trim().to_lowercase();
    if NEW_MARKERS.iter().any(|m| change_lc.starts_with(m)) {
        return Some(FileExemption::New);
    }
    None
}

/// Strip a trailing exemption tag — `(new)`, `(external)`, `(removed)`,
/// `(relocated: …)` — and surrounding whitespace from a path.
fn strip_exemption_tag(path: &str) -> String {
    let trimmed = path.trim();
    if let Some(open) = trimmed.rfind('(') {
        if let Some(close_rel) = trimmed[open..].find(')') {
            let close = open + close_rel;
            // Only treat it as a tag when nothing but whitespace follows the ')'.
            if trimmed[close + 1..].trim().is_empty() {
                let tag = trimmed[open + 1..close].trim().to_lowercase();
                if tag == "new"
                    || tag == "external"
                    || tag == "removed"
                    || tag.starts_with("relocated:")
                {
                    return trimmed[..open].trim().to_string();
                }
            }
        }
    }
    trimmed.to_string()
}

/// Parse the `## Files to modify` section of a Charter body and return the
/// declared files. Recognizes the markdown-table form (column 1 = backtick
/// path, column 2 = change) or, in a section with no table (see
/// [`section_has_table`]), the legacy bullet/prose form (any backtick
/// token on a line). Non-path tokens are filtered out (see [`looks_like_path`]).
pub fn parse_files_to_modify(body: &str) -> Vec<DeclaredFile> {
    let has_table = section_has_table(body);
    let mut out = Vec::new();
    let mut in_section = false;

    for line in body.lines() {
        let trimmed = line.trim_start();

        if trimmed.starts_with("## ") {
            if in_section {
                // A new `## ` heading ends the section.
                break;
            }
            let title = trimmed.trim_start_matches('#').trim();
            if SECTION_HEADINGS.contains(&title) {
                in_section = true;
            }
            continue;
        }

        if !in_section {
            continue;
        }

        if trimmed.starts_with('|') {
            // Markdown table row. split('|') yields a leading empty element.
            let cols: Vec<&str> = line.split('|').collect();
            if cols.len() < 2 {
                continue;
            }
            let col1 = cols[1].trim();
            let col2 = cols.get(2).map(|c| c.trim()).unwrap_or("");

            // Skip separator rows (only dashes/colons/spaces) and header rows.
            if !col1.is_empty()
                && col1.chars().all(|c| matches!(c, '-' | ':' | ' '))
            {
                continue;
            }
            let col1_plain = col1.trim_matches('*').trim();
            if matches!(col1_plain, "File" | "Archivo" | "文件") {
                continue;
            }

            let Some(token) = first_backtick_token(col1) else {
                continue;
            };
            if !looks_like_path(token) {
                continue;
            }
            let exemption = detect_exemption(col1, col2);
            out.push(DeclaredFile {
                path: strip_exemption_tag(token),
                exemption,
                raw_change: col2.to_string(),
            });
        } else if !has_table {
            // Bullet / prose: extract every backtick token on the line. Any
            // exemption tag on the line applies to the tokens on it.
            let line_exemption = detect_exemption(line, "");
            let mut rest = line;
            while let Some(start) = rest.find('`') {
                let after = &rest[start + 1..];
                let Some(end) = after.find('`') else { break };
                let token = &after[..end];
                if looks_like_path(token) {
                    out.push(DeclaredFile {
                        path: strip_exemption_tag(token),
                        exemption: line_exemption.clone(),
                        raw_change: String::new(),
                    });
                }
                rest = &after[end + 1..];
            }
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(files: &[DeclaredFile]) -> Vec<&str> {
        files.iter().map(|f| f.path.as_str()).collect()
    }

    #[test]
    fn parses_table_col1_backtick_paths() {
        let body = r#"## Files to modify

| File | Change |
|---|---|
| `src/main.rs` | Adds routing |
| `src/config.rs` | New field `foo` |

## Verification
"#;
        let files = parse_files_to_modify(body);
        assert_eq!(paths(&files), vec!["src/main.rs", "src/config.rs"]);
        // The backtick `foo` in the Change column must NOT be picked up as a path.
        assert!(files.iter().all(|f| f.path != "foo"));
    }

    #[test]
    fn detects_new_via_change_column() {
        let body = r#"## Files to modify

| File | Change |
|---|---|
| `src/old.rs` | Refactor |
| `.straymark/07-ai-audit/agent-logs/AILOG-x.md` | New, `risk_level: low` |
| `src/created.rs` | Nuevo módulo |
"#;
        let files = parse_files_to_modify(body);
        let by_path = |p: &str| files.iter().find(|f| f.path == p).unwrap();
        assert!(!by_path("src/old.rs").is_new());
        assert!(by_path(".straymark/07-ai-audit/agent-logs/AILOG-x.md").is_new());
        assert!(by_path("src/created.rs").is_new()); // "Nuevo" prefix
    }

    #[test]
    fn detects_new_via_path_tag() {
        let body = r#"## Files to modify

- `src/foo.rs` (new) — created here
- `src/bar.rs` — existing
"#;
        let files = parse_files_to_modify(body);
        let by_path = |p: &str| files.iter().find(|f| f.path == p).unwrap();
        assert!(by_path("src/foo.rs").is_new());
        assert!(!by_path("src/bar.rs").is_new());
        // The `(new)` tag is stripped from the stored path.
        assert!(by_path("src/foo.rs").path == "src/foo.rs");
    }

    #[test]
    fn detects_exemption_markers() {
        let body = r#"## Files to modify

| File | Change |
|---|---|
| `dist/.straymark/templates/charter-template.md` (external) | cross-repo |
| `interfaces/module.go` (removed) | never materialized |
| `src/old-name.rs` (relocated: src/new-name.rs) | renamed at impl |
| `src/normal.rs` | edit |
"#;
        let files = parse_files_to_modify(body);
        let by_path = |p: &str| files.iter().find(|f| f.path == p).unwrap();
        assert_eq!(
            by_path("dist/.straymark/templates/charter-template.md").exemption,
            Some(FileExemption::External)
        );
        assert_eq!(
            by_path("interfaces/module.go").exemption,
            Some(FileExemption::Removed)
        );
        assert_eq!(
            by_path("src/old-name.rs").exemption,
            Some(FileExemption::Relocated("src/new-name.rs".to_string()))
        );
        assert_eq!(by_path("src/normal.rs").exemption, None);
        // All marked rows are existence-exempt; the plain one is not.
        assert!(by_path("dist/.straymark/templates/charter-template.md").is_existence_exempt());
        assert!(by_path("interfaces/module.go").is_existence_exempt());
        assert!(by_path("src/old-name.rs").is_existence_exempt());
        assert!(!by_path("src/normal.rs").is_existence_exempt());
        // Tags are stripped from the stored path.
        assert!(by_path("src/old-name.rs").path == "src/old-name.rs");
    }

    #[test]
    fn skips_separator_and_header_rows() {
        let body = r#"## Files to modify

| File | Change |
| --- | --- |
| `a.rs` | x |
"#;
        let files = parse_files_to_modify(body);
        assert_eq!(paths(&files), vec!["a.rs"]);
    }

    #[test]
    fn recognizes_spanish_and_chinese_headings() {
        let es = "## Archivos a modificar\n\n| File | Change |\n|---|---|\n| `x.rs` | y |\n";
        let zh = "## 要修改的文件\n\n| File | Change |\n|---|---|\n| `z.go` | w |\n";
        assert_eq!(paths(&parse_files_to_modify(es)), vec!["x.rs"]);
        assert_eq!(paths(&parse_files_to_modify(zh)), vec!["z.go"]);
    }

    #[test]
    fn preserves_wildcards_for_caller_to_skip() {
        let body = "## Files to modify\n\n| File | Change |\n|---|---|\n| `AILOG-*.md` | bulk |\n| `.straymark/07-ai-audit/agent-logs/AILOG-...md` | log |\n";
        let files = parse_files_to_modify(body);
        assert!(files.iter().any(|f| is_wildcard(&f.path)));
        assert_eq!(files.len(), 2);
    }

    #[test]
    fn stops_at_next_heading() {
        let body = r#"## Files to modify

| File | Change |
|---|---|
| `in.rs` | x |

## Risks

- `out.rs` should not be captured
"#;
        let files = parse_files_to_modify(body);
        assert_eq!(paths(&files), vec!["in.rs"]);
    }

    #[test]
    fn text_beside_a_table_does_not_declare() {
        // Before, after and between tables; as prose, bullet or comment (#447).
        let body = r#"## Files to modify

Everything lives under `src/`, see `docs/plan.md`.

<!-- Read `docs/guide.md` first. -->

| File | Change |
|---|---|
| `src/a.rs` | edit |

`AGENTS.md` and `src/infra/*` are not modified.

- `src/bullet.rs` stays as it is

### Added later

| File | Change |
|---|---|
| `src/b.rs` | edit |
"#;
        assert_eq!(paths(&parse_files_to_modify(body)), vec!["src/a.rs", "src/b.rs"]);
    }

    #[test]
    fn a_table_that_declares_nothing_does_not_fall_back_to_prose() {
        let body = "## Files to modify\n\n| File | Change |\n|---|---|\n| to be decided | - |\n\n`src/keep.rs` is not modified.\n";
        assert!(parse_files_to_modify(body).is_empty());
    }

    #[test]
    fn text_still_declares_when_the_section_has_no_table() {
        // A table in another section does not count.
        let body = r#"## Context

| Item | Value |
|---|---|
| `x.rs` | 1 |

## Archivos a modificar

Se modifica `src/a.rs`:

- `src/b.rs` y `src/c.rs`

## Riesgos

| Riesgo | Mitigación |
|---|---|
| `y.rs` | - |
"#;
        assert_eq!(
            paths(&parse_files_to_modify(body)),
            vec!["src/a.rs", "src/b.rs", "src/c.rs"]
        );
    }

    #[test]
    fn empty_when_section_absent() {
        let body = "## Context\n\nNo files section here.\n";
        assert!(parse_files_to_modify(body).is_empty());
    }

    #[test]
    fn recognizes_build_and_manifest_files_across_ecosystems() {
        // Finding #354: build/project/manifest files must enter the declared-set.
        // A fixed source-extension allowlist dropped them, so `charter drift`
        // re-flagged them as "scope expansion" on every non-trivial charter.
        let body = r#"## Files to modify

| File | Change |
|---|---|
| `Weft.sln` | Change — add project |
| `src/Weft.Server/Weft.Server.csproj` | New — server project |
| `tests/Weft.Server.Tests/Weft.Server.Tests.csproj` | New — test project |
| `Cargo.toml` | Change — workspace member |
| `Cargo.lock` | Change — lockfile |
| `package.json` | Change — deps |
| `go.mod` | Change — module |
| `pyproject.toml` | Change — build config |
| `pom.xml` | Change — maven |
| `Makefile` | Change — build target |
| `Dockerfile` | New — container |
| `Gemfile` | Change — gems |
| `.gitignore` | Change — ignore rule |
"#;
        // parse_files_to_modify preserves document order (drift.rs sorts).
        assert_eq!(
            paths(&parse_files_to_modify(body)),
            vec![
                "Weft.sln",
                "src/Weft.Server/Weft.Server.csproj",
                "tests/Weft.Server.Tests/Weft.Server.Tests.csproj",
                "Cargo.toml",
                "Cargo.lock",
                "package.json",
                "go.mod",
                "pyproject.toml",
                "pom.xml",
                "Makefile",
                "Dockerfile",
                "Gemfile",
                ".gitignore",
            ]
        );
    }

    #[test]
    fn still_rejects_non_path_backticks() {
        // The widened heuristic must not turn prose/command backticks into paths.
        // Table form: only col1's first token is considered, so `cargo build` and
        // the version `1.5` in the Change column are ignored either way; the
        // bullet form scans every token, which is the real test of the guard.
        let body = r#"## Files to modify

- setting `risk_level` to low, run `cargo build`, bump to `1.5`
- `src/real.rs` is the only path here
"#;
        assert_eq!(paths(&parse_files_to_modify(body)), vec!["src/real.rs"]);
    }
}
