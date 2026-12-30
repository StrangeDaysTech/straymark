use clap::{Parser, Subcommand};
use colored::Colorize;

#[cfg(feature = "analyze")]
mod analysis_engine;
mod ailog;
mod audit_engine;
mod audit_schema;
mod charter_schema;
mod commands;
mod compliance;
mod config;
mod download;
mod followups;
mod followups_schema;
mod framework_files;
mod inject;
mod manifest;
mod metrics_engine;
mod platform;
mod prompts;
mod self_update;
mod telemetry_schema;
mod tree_grep;
#[cfg(feature = "tui")]
mod tui;
mod utils;
mod validation;

/// StrayMark CLI - Documentation Governance for AI-Assisted Development
#[derive(Parser)]
#[command(name = "straymark", version, about, long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize StrayMark in a project directory
    Init {
        /// Target directory (default: current directory)
        #[arg(default_value = ".")]
        path: String,
        /// After init, install the framework's pre-PR hook (runs
        /// `straymark charter drift` automatically before `git push`).
        /// Opt-in per principle #6 — friction with consent. Requires the
        /// project to be a git repository.
        #[arg(long)]
        hooks: bool,
        /// After init, wire the follow-ups registry merge driver
        /// (`.gitattributes` + `git config`) so parallel PRs stop conflicting
        /// on it (GH #391). Without this flag an interactive run offers it as a
        /// prompt; pass `--no-merge-driver` to decline non-interactively.
        #[arg(long)]
        merge_driver: bool,
        /// Skip the merge-driver prompt entirely, for scripted installs.
        #[arg(long, conflicts_with = "merge_driver")]
        no_merge_driver: bool,
    },
    /// Update both framework and CLI to the latest version
    Update {
        /// Update method for the CLI binary: auto, github, or cargo
        #[arg(long, default_value = "auto", value_parser = ["auto", "github", "cargo"])]
        method: String,
    },
    /// Update the StrayMark framework to the latest version
    UpdateFramework,
    /// Update the CLI binary to the latest version
    UpdateCli {
        /// Update method: auto (detect), github (prebuilt binary), or cargo (compile from source)
        #[arg(long, default_value = "auto", value_parser = ["auto", "github", "cargo"])]
        method: String,
    },
    /// Remove StrayMark from the project
    Remove {
        /// Remove everything including user-generated documents (requires confirmation)
        #[arg(long)]
        full: bool,
    },
    /// Show StrayMark installation status and documentation statistics
    Status {
        /// Target directory (default: current directory)
        #[arg(default_value = ".")]
        path: String,
        /// Show the EXPERIMENTAL architecture "you are here" view (Loom A1.4):
        /// per-component state from architecture/model.yml + governance signals
        #[arg(long = "where")]
        where_view: bool,
        /// Directory holding the architecture artifacts when using --where
        /// (default: <project>/.straymark/architecture)
        #[arg(long)]
        out: Option<String>,
    },
    /// Repair StrayMark structure by restoring missing directories and files
    Repair {
        /// Target directory (default: current directory)
        #[arg(default_value = ".")]
        path: String,
    },
    /// Install StrayMark skills into an AI agent's user-level skills directory
    /// (`--agent codex` targets `$CODEX_HOME/skills/` or `$HOME/.codex/skills/`;
    /// `--agent qoder` targets `$QODER_CONFIG_DIR/skills/` or `$HOME/.qoder/skills/`;
    /// `--agent qwen` targets `$QWEN_HOME/skills/` or `$HOME/.qwen/skills/`).
    /// Required only for Codex: Qoder and Qwen Code also read the project-scoped
    /// `.qoder/skills/` / `.qwen/skills/`, so there the user-level install just
    /// makes the skills available outside this project. Claude and Antigravity
    /// (`agy`) read skills exclusively from the project tree (`.claude/skills/`,
    /// `.agent/skills/`) and do not accept this command.
    InstallSkills {
        /// AI agent whose user-level skills directory we should populate.
        #[arg(long, value_parser = ["codex", "qoder", "qwen", "claude", "agy"])]
        agent: String,
        /// Project directory (default: current directory). The source of the
        /// skills is `<path>/.codex/skills/` (or `<path>/.qoder/skills/`,
        /// `<path>/.qwen/skills/`), materialized by `straymark init` or
        /// `straymark update`.
        #[arg(long = "path", default_value = ".")]
        path: String,
        /// Print what would be installed without writing anything.
        #[arg(long)]
        dry_run: bool,
        /// Symlink each skill instead of copying it. Unix-only; useful for
        /// framework devs working on skill content.
        #[arg(long)]
        symlink: bool,
    },
    /// Validate StrayMark documents for compliance and correctness
    Validate {
        /// Target directory (default: current directory)
        #[arg(default_value = ".")]
        path: String,
        /// Automatically fix simple issues
        #[arg(long)]
        fix: bool,
        /// Validate only git-staged files (for pre-commit hooks)
        #[arg(long)]
        staged: bool,
        /// Inspect an AI agent's user-level skills installation instead of
        /// validating documents. Supports `codex`, `qoder` and `qwen` — checks
        /// `~/.codex/skills/straymark-*` (resp. `~/.qoder/`, `~/.qwen/`) for
        /// presence, parseable frontmatter and required `name`/`description`.
        /// For `codex` it also flags Claude-only keys like `allowed-tools`;
        /// Qoder and Qwen Code parse the full Claude frontmatter, so there
        /// those keys are expected.
        #[arg(long, value_parser = ["codex", "qoder", "qwen"])]
        agent: Option<String>,
        /// Also validate Charters in .straymark/charters/ against the Charter schema
        /// and referential integrity (originating_ailogs IDs exist;
        /// originating_spec path exists). Default: false, to avoid breaking
        /// projects that don't yet use the Charter pattern.
        #[arg(long)]
        include_charters: bool,
        /// Surface documents with `review_required: true` and no
        /// `review_outcome` that are older than --max-pending-days. Warn-only
        /// (never fails the validate exit code); useful for CI dashboards of
        /// the approval backlog. See DOCUMENTATION-POLICY.md §3.5.
        #[arg(long)]
        check_pending_reviews: bool,
        /// Threshold for --check-pending-reviews (default: 14 days).
        #[arg(long, default_value_t = 14)]
        max_pending_days: i64,
        /// Validate id-shaped references (AILOG-*, FU-*, CHARTER-*, ...) in a
        /// commit message file: every token must resolve to a document, charter
        /// or follow-up in .straymark/, otherwise exit 1. Designed for
        /// commit-msg hooks the way --staged is designed for pre-commit (#419).
        #[arg(long, value_name = "FILE", conflicts_with_all = ["staged", "agent", "fix"])]
        commit_msg: Option<String>,
    },
    /// Check regulatory compliance (EU, NIST, ISO; China standards opt-in via regional_scope)
    Compliance {
        /// Target directory (default: current directory)
        #[arg(default_value = ".")]
        path: String,
        /// Check a specific standard
        #[arg(long, value_parser = [
            "eu-ai-act", "iso-42001", "nist-ai-rmf",
            "china-tc260", "china-pipl", "china-gb45438",
            "china-cac", "china-gb45652", "china-csl",
        ])]
        standard: Option<String>,
        /// Run all standards in a region: global, eu, china, or all
        #[arg(long, value_parser = ["global", "eu", "china", "all"])]
        region: Option<String>,
        /// Check all standards (equivalent to --region all, regardless of regional_scope)
        #[arg(long)]
        all: bool,
        /// Output format
        #[arg(long, default_value = "text", value_parser = ["text", "markdown", "json"])]
        output: String,
    },
    /// Generate audit trail reports with timeline and traceability
    Audit {
        /// Target directory (default: current directory)
        #[arg(default_value = ".")]
        path: String,
        /// Start date for audit period (YYYY-MM-DD)
        #[arg(long)]
        from: Option<String>,
        /// End date for audit period (YYYY-MM-DD)
        #[arg(long)]
        to: Option<String>,
        /// Filter by system/component name
        #[arg(long)]
        system: Option<String>,
        /// Output format
        #[arg(long, default_value = "text", value_parser = ["text", "markdown", "json", "html"])]
        output: String,
    },
    /// Show governance metrics and documentation statistics
    Metrics {
        /// Target directory (default: current directory)
        #[arg(default_value = ".")]
        path: String,
        /// Time period for metrics
        #[arg(long, default_value = "last-30-days", value_parser = ["last-7-days", "last-30-days", "last-90-days", "all"])]
        period: String,
        /// Output format
        #[arg(long, default_value = "text", value_parser = ["text", "markdown", "json"])]
        output: String,
    },
    /// Create a new StrayMark document from a template
    New {
        /// Target directory (default: current directory)
        #[arg(default_value = ".")]
        path: String,
        /// Document type (e.g., ailog, adr, sec)
        #[arg(long, short = 't')]
        doc_type: Option<String>,
        /// Document title
        #[arg(long)]
        title: Option<String>,
    },
    /// Show version, author, and license information
    About,
    /// Record a formal human approval on a `review_required: true` document.
    /// Writes the reviewed_by/reviewed_at/review_outcome frontmatter fields
    /// and appends the canonical `## Approval` body section in one edit.
    Approve {
        /// Document ID (e.g., AIDEC-2026-05-02-001 or with slug)
        doc_id: String,
        /// Outcome of the review
        #[arg(long, value_parser = ["approved", "revisions_requested", "rejected"])]
        outcome: Option<String>,
        /// Reviewer identity: email | github-handle | DID
        #[arg(long)]
        reviewer: Option<String>,
        /// Approval date (default: today, format YYYY-MM-DD)
        #[arg(long)]
        at: Option<String>,
        /// Optional reviewer notes (appended in the body section)
        #[arg(long)]
        notes: Option<String>,
        /// Re-apply approval on a document that already has one. Required for
        /// the revisions_requested → approved iteration cycle and for
        /// multi-reviewer hand-offs. Without this flag, re-running approve
        /// on an already-approved document is a no-op (cli-3.7.1+).
        #[arg(long)]
        force: bool,
        /// Suppress the per-document success and idempotent-skip messages.
        /// Useful for bulk approve runs (the operator just wants the
        /// exit code). High-risk warnings (`risk_level: high|critical`)
        /// are NOT silenceable by this flag — bulk-approving high-risk
        /// docs without seeing the warning is exactly the failure mode
        /// the warning exists to prevent (cli-3.8.0+, F5 of issue #81).
        #[arg(long)]
        quiet: bool,
        /// Project directory (default: current directory)
        #[arg(long = "path", default_value = ".")]
        path: String,
    },
    /// Analyze code: complexity metrics (default) or declared-vs-wired contract checks
    #[cfg(feature = "analyze")]
    #[command(args_conflicts_with_subcommands = true)]
    Analyze {
        /// Sub-analysis to run. Omit for the default complexity analysis.
        #[command(subcommand)]
        command: Option<AnalyzeCommands>,
        /// Files or directories to analyze (default: current directory).
        /// Files that are not source code are skipped
        #[arg(default_value = ".", value_name = "PATH")]
        paths: Vec<String>,
        /// Cognitive complexity threshold (default: from config or 8)
        #[arg(long)]
        threshold: Option<u32>,
        /// Output format
        #[arg(long, default_value = "text", value_parser = ["text", "json", "markdown"])]
        output: String,
        /// Show only top N most complex functions
        #[arg(long)]
        top: Option<usize>,
    },
    /// Explore StrayMark documentation interactively
    #[cfg(feature = "tui")]
    Explore {
        /// Target directory (default: current directory)
        #[arg(default_value = ".")]
        path: String,
        /// Display language override (e.g., en, es, zh-CN). Defaults to
        /// `language` from .straymark/config.yml.
        #[arg(long)]
        lang: Option<String>,
    },
    /// Manage Charters: bounded units of work declared ex-ante and audited ex-post
    Charter {
        #[command(subcommand)]
        command: CharterCommands,
    },
    /// Manage the follow-ups backlog registry (.straymark/follow-ups-backlog.md)
    Followups {
        #[command(subcommand)]
        command: FollowupsCommands,
    },
    /// Loom — EXPERIMENTAL knowledge-graph visualization server (downloaded on demand)
    Loom {
        #[command(subcommand)]
        command: LoomCommands,
    },
    /// Architecture model — EXPERIMENTAL "you are here" map (Loom Spec 002)
    Architecture {
        #[command(subcommand)]
        command: ArchitectureCommands,
    },
}

#[derive(Subcommand)]
enum ArchitectureCommands {
    /// Generate a first-draft architecture/model.yml + plan.drawio by mining
    /// the codebase structure (top-level source dirs → components) enriched
    /// with the C4 diagrams and "Affected Components" tables in existing ADRs.
    /// A rough seed the human then refines; re-running needs --force.
    Generate {
        /// Project directory (default: current directory)
        #[arg(default_value = ".")]
        path: String,
        /// Overwrite an existing model.yml / plan.drawio
        #[arg(long)]
        force: bool,
        /// Output directory for the artifacts (default:
        /// <project>/.straymark/architecture)
        #[arg(long)]
        out: Option<String>,
    },
    /// Append new code dirs / ADR components to the model (append-only, never
    /// clobbers human edits). Dry-run by default; --apply writes.
    Sync {
        /// Project directory (default: current directory)
        #[arg(default_value = ".")]
        path: String,
        /// Directory holding the artifacts (default: <project>/.straymark/architecture)
        #[arg(long)]
        out: Option<String>,
        /// Write the proposed additions (default is a dry-run report)
        #[arg(long)]
        apply: bool,
    },
    /// Report model ↔ plan.drawio integrity signals (undrawn / unmodeled /
    /// empty). Exits 1 when any signal is found.
    Validate {
        /// Project directory (default: current directory)
        #[arg(default_value = ".")]
        path: String,
        /// Directory holding the artifacts (default: <project>/.straymark/architecture)
        #[arg(long)]
        out: Option<String>,
        /// Output format
        #[arg(long, default_value = "text", value_parser = ["text", "json", "markdown"])]
        output: String,
    },
}

#[derive(Subcommand)]
enum LoomCommands {
    /// Launch the Loom server for a project (downloads the binary on first use)
    Serve {
        /// Project directory (defaults to the current directory)
        #[arg(default_value = ".")]
        path: String,
        /// Port on 127.0.0.1 to serve on
        #[arg(long, default_value_t = 7700)]
        port: u16,
        /// Do not open the browser automatically
        #[arg(long)]
        no_open: bool,
    },
}

#[derive(Subcommand)]
enum FollowupsCommands {
    /// List registry entries with optional filters
    List {
        /// Filter by bucket (ready, time-triggered, charter-triggered,
        /// phase-blocked, operational)
        #[arg(long)]
        bucket: Option<String>,
        /// Filter by entry status (open, in-progress, suspected-closed,
        /// closed, superseded, promoted)
        #[arg(long)]
        status: Option<String>,
        /// Filter by severity (normal, blocking)
        #[arg(long)]
        severity: Option<String>,
        /// Filter by label (case-insensitive exact match on one tag)
        #[arg(long)]
        label: Option<String>,
        /// Project directory (default: current directory)
        #[arg(default_value = ".")]
        path: String,
    },
    /// Show the registry pulse (counters recomputed on the fly), or one
    /// entry's detail when an FU id is given
    Status {
        /// Entry identifier (FU-NNN or just NNN)
        fu_id: Option<String>,
        /// Project directory (default: current directory).
        /// A flag (rather than positional) so it cannot be confused with
        /// the optional fu_id positional.
        #[arg(long = "path", default_value = ".")]
        path: String,
    },
    /// Detect AILOGs with follow-up content not yet extracted into the
    /// registry. Native replacement (cli-3.19.0) for the deprecated
    /// adopter-side check-followups-drift.sh. Exit 1 on drift unless --apply.
    Drift {
        /// Extract the missing entries into `## Bucket: ready`, append the
        /// AILOG ids to fully_extracted_ailogs, recompute the CLI-owned
        /// counters, and upgrade v0 registries to v1 in place. Entries whose
        /// source AILOG carries a closure marker (`closed in-Charter`,
        /// `fixed in batch N`, a commit hash) land as `suspected-closed`.
        #[arg(long)]
        apply: bool,
        /// Sweep every AILOG in the project instead of the git range.
        #[arg(long)]
        scan_all: bool,
        /// Git revision range for the default scan (default:
        /// origin/main..HEAD, falling back to origin/master..HEAD, then
        /// HEAD~1..HEAD).
        #[arg(long, conflicts_with = "scan_all")]
        range: Option<String>,
        /// Project directory (default: current directory)
        #[arg(long = "path", default_value = ".")]
        path: String,
    },
    /// Git merge driver for the follow-ups registry (#391). Resolves a
    /// `.straymark/follow-ups-backlog.md` conflict structurally instead of
    /// textually: entries are matched across sides by title, a non-open
    /// status beats open (closures survive), entries only on one side are
    /// unioned, and the CLI-owned counters are recomputed from the result.
    /// Setup: `git config merge.straymark-followups.driver
    /// 'straymark followups merge-driver %O %A %B'` plus a `.gitattributes`
    /// line `.straymark/follow-ups-backlog.md merge=straymark-followups`.
    MergeDriver {
        /// Common ancestor version of the file (git's %O)
        base: String,
        /// Current branch's version; the merged result is written here (%A)
        ours: String,
        /// Incoming branch's version (git's %B)
        theirs: String,
    },
    /// Wire the follow-ups registry merge driver into this clone
    /// (`.gitattributes` + `git config merge.straymark-followups.*`). Needed
    /// once per clone: the git-config half lives in `.git/config`, which is
    /// never committed, so cloning a repo that already carries the
    /// `.gitattributes` line still leaves the driver inert. Idempotent.
    InstallMergeDriver {
        /// Project directory (default: current directory)
        #[arg(default_value = ".")]
        path: String,
    },
    /// Recompute the CLI-owned frontmatter counters from actual entry
    /// statuses, without scanning AILOGs. The §13-compliant way to reconcile
    /// counters after a manual-triage session (statuses flipped by hand,
    /// nothing left to extract or promote). Idempotent; upgrades v0
    /// registries to v1 in place like every other write command.
    Recount {
        /// Project directory (default: current directory)
        #[arg(long = "path", default_value = ".")]
        path: String,
    },
    /// Promote an entry to a TDE document (creates the TDE with
    /// promoted_from_followup traceability, marks the entry `promoted`,
    /// recomputes counters). Non-interactive; prioritization stays human.
    Promote {
        /// Entry identifier (FU-NNN or just NNN)
        fu_id: String,
        /// TDE title override (default: the FU description)
        #[arg(long)]
        title: Option<String>,
        /// Confirm the entry's premise was re-verified against the code before
        /// promoting. Stamps `Verified-at: <today>`. A follow-up is a dated
        /// hypothesis (AIDEC-2026-07-18-001) — re-check its premise at
        /// execution, not capture. Advisory: promotion proceeds either way.
        #[arg(long = "premise-verified")]
        premise_verified: bool,
        /// Project directory (default: current directory)
        #[arg(long = "path", default_value = ".")]
        path: String,
    },
    /// Re-verify a follow-up's premise at execution time and record it. A
    /// follow-up is a dated, decaying hypothesis (AIDEC-2026-07-18-001): the
    /// only real bug is acting on one without re-testing its premise. Surfaces
    /// the premise, optionally records/updates it, and stamps `Verified-at`.
    Verify {
        /// Entry identifier (FU-NNN or just NNN). Optional with --claims:
        /// the batch then covers every open/in-progress entry, or just this one.
        #[arg(required_unless_present = "claims")]
        fu_id: Option<String>,
        /// Batch mode: re-derive the code claims embedded in registry entries
        /// against the tree — backticked paths that no longer exist, backticked
        /// symbols absent from the tree, and "no caller / not wired / unused"
        /// claims whose symbol now has callers (#419). Warn-first: findings
        /// print but the exit code stays 0.
        #[arg(long, conflicts_with_all = ["premise", "verified", "at"])]
        claims: bool,
        /// Record or update the entry's premise (the load-bearing assumption
        /// to re-check). When omitted, the existing premise is surfaced.
        #[arg(long)]
        premise: Option<String>,
        /// Stamp `Verified-at: <today>`, confirming the premise was re-checked
        /// against the code. Without it, the command only surfaces the premise.
        #[arg(long)]
        verified: bool,
        /// Verification date (default: today, format YYYY-MM-DD)
        #[arg(long)]
        at: Option<String>,
        /// Project directory (default: current directory)
        #[arg(long = "path", default_value = ".")]
        path: String,
    },
    /// Append a dated annotation to an entry's Notes, in one validated edit.
    /// Replaces hand-editing the CLI-parsed registry (#355).
    Note {
        /// Entry identifier (FU-NNN or just NNN)
        fu_id: String,
        /// The annotation to append. Stamped with today's date.
        text: String,
        /// What motivated the note (e.g. CHARTER-04, AILOG-2026-07-20-001).
        /// Recorded alongside the date so the annotation stays attributable.
        #[arg(long)]
        source: Option<String>,
        /// Project directory (default: current directory)
        #[arg(long = "path", default_value = ".")]
        path: String,
    },
    /// Change an entry's status AND recompute the CLI-owned counters in the
    /// same step, closing the edit-then-recount desync window (#355).
    SetStatus {
        /// Entry identifier (FU-NNN or just NNN)
        fu_id: String,
        /// New status: open | in-progress | suspected-closed | closed |
        /// superseded. (`promoted` is reached via `followups promote`, which
        /// also writes the TDE the status points at.)
        status: String,
        /// Project directory (default: current directory)
        #[arg(long = "path", default_value = ".")]
        path: String,
    },
    /// Create an entry declared ex-ante — at Charter-declaration time, before
    /// any AILOG exists (#360). Assigns the id atomically and prints it, so the
    /// Charter body cites an entry that already exists instead of a reserved
    /// guess that the next `drift --apply` could hand to something else.
    New {
        /// Entry title (the first thing every later reader sees)
        #[arg(long)]
        title: String,
        /// The document that decided the deferral, e.g. "CHARTER-06 §Scope".
        /// Required — schema v1 requires an origin on every entry.
        #[arg(long)]
        origin: String,
        /// Bucket (when it becomes actionable)
        #[arg(long, default_value = "charter-triggered")]
        bucket: String,
        /// Initial status
        #[arg(long, default_value = "open")]
        status: String,
        /// Observable condition that makes it actionable (default: TBD)
        #[arg(long)]
        trigger: Option<String>,
        /// Where the work lands: chore | mini-charter | charter-replanning |
        /// operations | <charter-id> (default: TBD)
        #[arg(long)]
        destination: Option<String>,
        /// Effort estimate, free-form (default: TBD)
        #[arg(long)]
        cost: Option<String>,
        /// Declared work classification (Baton #332): design | implement |
        /// audit | operate. Omit to leave the entry undeclared.
        #[arg(long = "work-verb")]
        work_verb: Option<String>,
        /// new | upstream — only with `--work-verb implement` (is the design
        /// being implemented new, or already decided upstream?)
        #[arg(long = "design-provenance", requires = "work_verb")]
        design_provenance: Option<String>,
        /// The load-bearing assumption this entry rests on — what a future
        /// reader must re-check before acting (AIDEC-2026-07-18-001)
        #[arg(long)]
        premise: Option<String>,
        /// Project directory (default: current directory)
        #[arg(long = "path", default_value = ".")]
        path: String,
    },
    /// Declare an existing entry's work classification (Baton #332, #432):
    /// writes the `Work verb` / `Design provenance` bullets as one unit, with
    /// the vocabulary validated. Omitting --design-provenance removes a
    /// previous one, so a stale provenance never pairs with a new verb.
    Declare {
        /// Entry identifier (FU-NNN or just NNN)
        fu_id: String,
        /// design | implement | audit | operate
        #[arg(long = "work-verb")]
        work_verb: String,
        /// new | upstream — only with `--work-verb implement`
        #[arg(long = "design-provenance")]
        design_provenance: Option<String>,
        /// Project directory (default: current directory)
        #[arg(long = "path", default_value = ".")]
        path: String,
    },
}

/// Sub-analyses under `straymark analyze`.
#[cfg(feature = "analyze")]
#[derive(Subcommand)]
enum AnalyzeCommands {
    /// Flag declared symbols (e.g. client IPC/RPC proxy methods) that have no
    /// wiring counterpart on the implementation side — the "surface declaration
    /// without wiring" anti-pattern (POLISH-CHARTER-PATTERN.md sub-class 5).
    /// Config-driven: supply --profile (from .straymark/config.yml) or the four
    /// inline globs/patterns. Capture group 1 of each pattern is the symbol name.
    DeclaredVsWired {
        /// Target directory (default: current directory)
        #[arg(default_value = ".")]
        path: String,
        /// Named profile from `.straymark/config.yml` (`declared_vs_wired.profiles`)
        #[arg(long)]
        profile: Option<String>,
        /// Glob (relative to path) for files holding declarations
        #[arg(long)]
        declared_glob: Option<String>,
        /// Glob (relative to path) for files holding implementations
        #[arg(long)]
        wired_glob: Option<String>,
        /// Regex over declared files; capture group 1 = symbol name
        #[arg(long)]
        declared_pattern: Option<String>,
        /// Regex over wired files; capture group 1 = symbol name
        #[arg(long)]
        wired_pattern: Option<String>,
        /// Also report symbols wired but never declared (W \ D)
        #[arg(long)]
        show_orphans: bool,
        /// Output format
        #[arg(long, default_value = "text", value_parser = ["text", "json", "markdown"])]
        output: String,
    },
}

#[derive(Subcommand)]
enum CharterCommands {
    /// Scaffold a new Charter from the framework template
    New {
        /// Effort estimate (defaults to M if absent)
        #[arg(long = "type", short = 't', value_parser = ["XS", "S", "M", "L"])]
        effort: Option<String>,
        /// Originating AILOG ID (e.g., AILOG-2026-04-28-021).
        /// Mutually exclusive with --from-spec.
        #[arg(long, conflicts_with = "from_spec")]
        from_ailog: Option<String>,
        /// Originating SpecKit spec path (e.g., specs/001-feature/spec.md).
        /// Mutually exclusive with --from-ailog.
        #[arg(long, conflicts_with = "from_ailog")]
        from_spec: Option<String>,
        /// Charter title (used to build the slug and filename)
        #[arg(long)]
        title: Option<String>,
        /// Explicit slug override (cli-3.7.2+). Use when the title-derived
        /// slug would lose meaningful context (e.g., a long title with a
        /// trailing reference like `… Plan 04 F3` whose suffix would be
        /// truncated). Input is normalized through the slugifier.
        #[arg(long)]
        slug: Option<String>,
        /// Project directory (default: current directory)
        #[arg(default_value = ".")]
        path: String,
    },
    /// List Charters with optional status / origin filter
    List {
        /// Filter by lifecycle status
        #[arg(long, default_value = "all", value_parser = ["declared", "in-progress", "closed", "all"])]
        status: String,
        /// Filter by origin type
        #[arg(long, value_parser = ["ailog", "spec", "any"])]
        origin: Option<String>,
        /// Project directory (default: current directory)
        #[arg(default_value = ".")]
        path: String,
    },
    /// Show Charter detail (or last 5 Charters if no ID is given)
    Status {
        /// Charter identifier (CHARTER-NN, CHARTER-NN-slug, or just NN)
        charter_id: Option<String>,
        /// Project directory (default: current directory).
        /// Use a flag (rather than positional) so it cannot be confused
        /// with the optional charter_id positional.
        #[arg(long = "path", default_value = ".")]
        path: String,
    },
    /// Record post-execution telemetry and bump status to `closed`
    Close {
        /// Charter identifier (CHARTER-NN, CHARTER-NN-slug, or just NN)
        charter_id: String,
        /// Copy the telemetry template next to the Charter for manual editing
        /// instead of running the interactive flow. Combine with
        /// --non-interactive for CI / scripted use.
        #[arg(long)]
        from_template: bool,
        /// Skip prompts. Requires --from-template (the schema cannot be
        /// validated until the user has filled in the YAML).
        #[arg(long, requires = "from_template")]
        non_interactive: bool,
        /// Project directory (default: current directory)
        #[arg(long = "path", default_value = ".")]
        path: String,
    },
    /// Mark a Charter batch as complete in the AILOG `## Batch Ledger`.
    /// For multi-batch Charters (3+ batches or >1 day): substitutes the
    /// `(pending)` placeholder under `### Batch <N>` with batch notes
    /// captured interactively (default) or via --note (one-shot / scripted).
    /// The `straymark charter drift` close-time gate rejects any batch left
    /// as `(pending)`.
    BatchComplete {
        /// Charter identifier (CHARTER-NN, CHARTER-NN-slug, or just NN)
        charter_id: String,
        /// Batch number (1-based) — matches the `### Batch <N>` heading in the
        /// AILOG `## Batch Ledger` section.
        batch_number: u32,
        /// Pre-filled batch note body. With this flag, the command writes the
        /// note non-interactively and skips prompts. Use for scripts / agents.
        #[arg(long)]
        note: Option<String>,
        /// Skip prompts. Requires --note (no batch content can be inferred).
        #[arg(long, requires = "note")]
        non_interactive: bool,
        /// Project directory (default: current directory)
        #[arg(long = "path", default_value = ".")]
        path: String,
    },
    /// Orchestrate a multi-model external audit cycle (3-step: prepare,
    /// calibrate, finalize). Phase 3 v0 is orchestration-only — the CLI
    /// resolves prompts, validates auditor outputs, and prints findings
    /// for telemetry. It does NOT invoke LLM APIs; the operator runs the
    /// prompts in their auditor of choice (Copilot, Antigravity, Claude, etc.)
    /// and saves responses to canonical paths.
    Audit {
        /// Charter identifier (CHARTER-NN, CHARTER-NN-slug, or just NN)
        charter_id: String,
        /// Git revision range (default: origin/main..HEAD with fallback to
        /// origin/master..HEAD; falls back to HEAD~1..HEAD with warning when
        /// no upstream is reachable). For a phase-scoped audit of a multi-batch
        /// Charter whose earlier phases already merged, pass an explicit range
        /// from the Charter's first commit (e.g. <decl-commit>..HEAD) — the
        /// default excludes already-merged commits and would under-cover.
        #[arg(long)]
        range: Option<String>,
        /// Generate the unified audit prompt and write it to
        /// .straymark/audits/CHARTER-NN/audit-prompt.md. Default action when
        /// no other flag is passed. Equivalent to the v0 PREPARE step.
        #[arg(long, conflicts_with_all = ["merge_reports", "calibrate", "finalize"])]
        prepare: bool,
        /// Read all report-*.md files in .straymark/audits/CHARTER-NN/,
        /// validate them against audit-output.schema.v0.json, and emit the
        /// external_audit YAML block. Combine with --merge-into to append
        /// the block directly into the Charter's telemetry YAML.
        #[arg(long, conflicts_with_all = ["prepare", "calibrate", "finalize"])]
        merge_reports: bool,
        /// Deprecated v0 flag. The v1 flow does not have a separate calibrate
        /// step — the calibrator role is handled by the main agent via the
        /// /straymark-audit-review skill. Emits a warning and exits.
        #[arg(long, hide = true, conflicts_with_all = ["prepare", "merge_reports", "finalize"])]
        calibrate: bool,
        /// Deprecated v0 flag. Use --merge-reports instead. Emits a
        /// deprecation warning and routes through the new path.
        #[arg(long, hide = true, conflicts_with_all = ["prepare", "merge_reports", "calibrate"])]
        finalize: bool,
        /// With --merge-reports (or deprecated --finalize): append the
        /// external_audit array directly into the Charter's telemetry YAML
        /// at the given path instead of printing it to stdout. Re-audit
        /// (file already has external_audit) is rejected with a clear error.
        #[arg(long)]
        merge_into: Option<String>,
        /// Optional round label for multi-phase audits (#341). Namespaces the
        /// whole triad under .straymark/audits/CHARTER-NN/<label>/ so a Charter
        /// audited across more than one round (e.g. one per code-heavy phase)
        /// does not collide on flat paths, and the report-*.md glob scopes to
        /// this round only. Omit for single-round Charters (flat, unchanged).
        /// The label must be a simple slug ([A-Za-z0-9._-], no path separators).
        #[arg(long)]
        round: Option<String>,
        /// Embed `.straymark/audits/**` in the diff sent to auditors. OFF by
        /// default (#372): audit reports live in the tracked tree, so a commit
        /// that adds them would hand round N's auditors the reports and reviews
        /// of round N-1 — collapsing the independence that makes cross-model
        /// convergence signal. Pass this only when auditing the audit trail
        /// itself is the point.
        #[arg(long)]
        include_audit_artifacts: bool,
        /// Project directory (default: current directory)
        #[arg(long = "path", default_value = ".")]
        path: String,
    },
    /// Pre-declare SpecKit refresh recommendation for a multi-Charter module.
    /// Read-only. Computes the rolling mean of
    /// `agent_quality.r_n_plus_one_emergent_count` across the last 3 closed
    /// Charters matching the module and compares against a threshold (default
    /// 6). See STRAYMARK.md §15.A and
    /// `.straymark/00-governance/CHARTER-CHAIN-EVOLUTION.md` Pattern 1.
    /// fw-4.16.0+ (Issue #156).
    RefreshSuggest {
        /// Module name to match (case-insensitive substring on charter_id).
        /// Example: `commshub` matches `CHARTER-18-commshub-us5-...`.
        module: String,
        /// Override the rolling-mean threshold (default: 6).
        #[arg(long)]
        threshold: Option<u32>,
        /// Project directory (default: current directory)
        #[arg(long = "path", default_value = ".")]
        path: String,
    },
    /// Scaffold a post-close Batch N.4 amendment for a closed Charter
    /// (audit-driven remediation, production incident, or deferred
    /// implementation). Creates a NEW AILOG stub, edits the most-recent
    /// originating AILOG with a `## Historical correction` subsection, and
    /// prints the `post_close_amendment:` YAML block ready for paste (or
    /// auto-merged into the telemetry with `--merge-into`). Does not touch
    /// git — operator decides when to commit. See STRAYMARK.md §15.B and
    /// `.straymark/00-governance/CHARTER-CHAIN-EVOLUTION.md` Pattern 2.
    /// fw-4.16.0+ (Issue #156).
    Amend {
        /// Charter identifier (CHARTER-NN, CHARTER-NN-slug, or just NN).
        /// Must be already closed.
        charter_id: String,
        /// What surfaced the need for the amendment.
        #[arg(long, value_parser = ["external_audit", "production_incident", "deferred_implementation"])]
        trigger: String,
        /// Number of findings closed by the amendment (default: 0).
        #[arg(long, default_value_t = 0)]
        findings_closed: u32,
        /// Short title for the new AILOG (drives filename slug).
        #[arg(long)]
        ailog_title: String,
        /// Optional: merge the rendered `post_close_amendment:` block directly
        /// into the Charter's telemetry YAML at the given path instead of
        /// printing it.
        #[arg(long)]
        merge_into: Option<String>,
        /// Project directory (default: current directory)
        #[arg(long = "path", default_value = ".")]
        path: String,
    },
    /// Detect file-vs-commit drift at Charter close (declared-but-not-modified
    /// files; scope expansion). Suppresses alerts on paths already documented
    /// as risks in the Charter's originating AILOGs.
    Drift {
        /// Charter identifier (CHARTER-NN, CHARTER-NN-slug, or just NN)
        charter_id: String,
        /// Git revision range (default: HEAD~1..HEAD)
        #[arg(long)]
        range: Option<String>,
        /// Disable AILOG-aware suppression (show every declared-omitted path
        /// even if documented in an AILOG).
        #[arg(long)]
        no_ailog_suppress: bool,
        /// Disable the Batch Ledger gate (do not fail on `### Batch N (pending)`
        /// entries in AILOGs referenced by this Charter). Use only when the
        /// adopter has explicitly opted out of the ledger pattern for this
        /// Charter (e.g., consolidating post-close).
        #[arg(long)]
        no_batch_ledger_check: bool,
        /// Project directory (default: current directory)
        #[arg(long = "path", default_value = ".")]
        path: String,
    },
}

fn main() {
    utils::exit_quietly_on_closed_pipe();

    // Clean up leftover binary from previous update
    self_update::cleanup_old_binary();

    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Init {
            path,
            hooks,
            merge_driver,
            no_merge_driver,
        } => commands::init::run(&path, hooks, merge_driver, no_merge_driver),
        Commands::Update { method } => commands::update::run(&method),
        Commands::UpdateFramework => commands::update_framework::run(),
        Commands::UpdateCli { method } => commands::update_cli::run(&method),
        Commands::Remove { full } => commands::remove::run(full),
        Commands::InstallSkills {
            agent,
            path,
            dry_run,
            symlink,
        } => commands::install_skills::run(&agent, &path, dry_run, symlink),
        Commands::Validate {
            path,
            fix,
            staged,
            agent,
            include_charters,
            check_pending_reviews,
            max_pending_days,
            commit_msg,
        } => commands::validate::run(
            &path,
            fix,
            staged,
            agent.as_deref(),
            include_charters,
            check_pending_reviews,
            max_pending_days,
            commit_msg.as_deref(),
        ),
        Commands::Audit {
            path,
            from,
            to,
            system,
            output,
        } => commands::audit::run(&path, from.as_deref(), to.as_deref(), system.as_deref(), &output),
        Commands::Compliance {
            path,
            standard,
            region,
            all,
            output,
        } => commands::compliance::run(&path, standard.as_deref(), region.as_deref(), all, &output),
        Commands::Metrics {
            path,
            period,
            output,
        } => commands::metrics::run(&path, &period, &output),
        Commands::New {
            path,
            doc_type,
            title,
        } => commands::new::run(&path, doc_type.as_deref(), title.as_deref()),
        Commands::Status {
            path,
            where_view,
            out,
        } => {
            if where_view {
                commands::architecture::where_view::run(&path, out.as_deref())
            } else {
                commands::status::run(&path)
            }
        }
        Commands::Repair { path } => commands::repair::run(&path),
        Commands::About => commands::about::run(),
        Commands::Approve {
            doc_id,
            outcome,
            reviewer,
            at,
            notes,
            force,
            quiet,
            path,
        } => commands::approve::run(
            &path,
            &doc_id,
            outcome.as_deref(),
            reviewer.as_deref(),
            at.as_deref(),
            notes.as_deref(),
            force,
            quiet,
        ),
        #[cfg(feature = "analyze")]
        Commands::Analyze {
            command,
            paths,
            threshold,
            output,
            top,
        } => match command {
            Some(AnalyzeCommands::DeclaredVsWired {
                path,
                profile,
                declared_glob,
                wired_glob,
                declared_pattern,
                wired_pattern,
                show_orphans,
                output,
            }) => commands::analyze_declared_vs_wired::run(
                commands::analyze_declared_vs_wired::Args {
                    path,
                    profile,
                    declared_glob,
                    wired_glob,
                    declared_pattern,
                    wired_pattern,
                    show_orphans,
                    output,
                },
            ),
            None => commands::analyze::run(&paths, threshold, &output, top),
        },
        #[cfg(feature = "tui")]
        Commands::Explore { path, lang } => commands::explore::run(&path, lang.as_deref()),
        Commands::Charter { command } => match command {
            CharterCommands::New {
                effort,
                from_ailog,
                from_spec,
                title,
                slug,
                path,
            } => commands::charter::new::run(
                &path,
                effort.as_deref(),
                from_ailog.as_deref(),
                from_spec.as_deref(),
                title.as_deref(),
                slug.as_deref(),
            ),
            CharterCommands::List {
                status,
                origin,
                path,
            } => commands::charter::list::run(&path, &status, origin.as_deref()),
            CharterCommands::Status { charter_id, path } => {
                commands::charter::status::run(&path, charter_id.as_deref())
            }
            CharterCommands::Close {
                charter_id,
                from_template,
                non_interactive,
                path,
            } => commands::charter::close::run(&path, &charter_id, from_template, non_interactive),
            CharterCommands::Drift {
                charter_id,
                range,
                no_ailog_suppress,
                no_batch_ledger_check,
                path,
            } => commands::charter::drift::run(
                &path,
                &charter_id,
                range.as_deref(),
                no_ailog_suppress,
                no_batch_ledger_check,
            ),
            CharterCommands::BatchComplete {
                charter_id,
                batch_number,
                note,
                non_interactive,
                path,
            } => commands::charter::batch_complete::run(
                &path,
                &charter_id,
                batch_number,
                note.as_deref(),
                non_interactive,
            ),
            CharterCommands::Audit {
                charter_id,
                range,
                prepare,
                merge_reports,
                calibrate,
                finalize,
                merge_into,
                round,
                include_audit_artifacts,
                path,
            } => commands::charter::audit::run(commands::charter::audit::AuditArgs {
                path: &path,
                charter_id: &charter_id,
                range: range.as_deref(),
                prepare,
                merge_reports,
                calibrate,
                finalize,
                merge_into: merge_into.as_deref(),
                round: round.as_deref(),
                include_audit_artifacts,
            }),
            CharterCommands::RefreshSuggest {
                module,
                threshold,
                path,
            } => commands::charter::refresh_suggest::run(&path, &module, threshold),
            CharterCommands::Amend {
                charter_id,
                trigger,
                findings_closed,
                ailog_title,
                merge_into,
                path,
            } => commands::charter::amend::run(
                &path,
                &charter_id,
                &trigger,
                findings_closed,
                &ailog_title,
                merge_into.as_deref(),
            ),
        },
        Commands::Followups { command } => match command {
            FollowupsCommands::List {
                bucket,
                status,
                severity,
                label,
                path,
            } => commands::followups::list::run(
                &path,
                &commands::followups::list::Filters {
                    bucket: bucket.as_deref(),
                    status: status.as_deref(),
                    severity: severity.as_deref(),
                    label: label.as_deref(),
                },
            ),
            FollowupsCommands::Status { fu_id, path } => {
                commands::followups::status::run(&path, fu_id.as_deref())
            }
            FollowupsCommands::Drift {
                apply,
                scan_all,
                range,
                path,
            } => commands::followups::drift::run(&path, apply, scan_all, range.as_deref()),
            FollowupsCommands::MergeDriver { base, ours, theirs } => {
                commands::followups::merge_driver::run(&base, &ours, &theirs)
            }
            FollowupsCommands::InstallMergeDriver { path } => {
                commands::followups::install_merge_driver::run(&path)
            }
            FollowupsCommands::Recount { path } => commands::followups::recount::run(&path),
            FollowupsCommands::Promote {
                fu_id,
                title,
                premise_verified,
                path,
            } => commands::followups::promote::run(
                &path,
                &fu_id,
                title.as_deref(),
                premise_verified,
            ),
            FollowupsCommands::Verify {
                fu_id,
                claims,
                premise,
                verified,
                at,
                path,
            } => {
                if claims {
                    commands::followups::verify_claims::run(&path, fu_id.as_deref())
                } else {
                    commands::followups::verify::run(
                        &path,
                        fu_id.as_deref().expect("clap requires fu_id unless --claims"),
                        premise.as_deref(),
                        verified,
                        at.as_deref(),
                    )
                }
            }
            FollowupsCommands::Note {
                fu_id,
                text,
                source,
                path,
            } => commands::followups::note::run(&path, &fu_id, &text, source.as_deref()),
            FollowupsCommands::SetStatus {
                fu_id,
                status,
                path,
            } => commands::followups::set_status::run(&path, &fu_id, &status),
            FollowupsCommands::New {
                title,
                origin,
                bucket,
                status,
                trigger,
                destination,
                cost,
                work_verb,
                design_provenance,
                premise,
                path,
            } => commands::followups::new::run(commands::followups::new::NewArgs {
                path: &path,
                title: &title,
                origin: &origin,
                bucket: &bucket,
                status: &status,
                trigger: trigger.as_deref(),
                destination: destination.as_deref(),
                cost: cost.as_deref(),
                work_verb: work_verb.as_deref(),
                design_provenance: design_provenance.as_deref(),
                premise: premise.as_deref(),
            }),
            FollowupsCommands::Declare {
                fu_id,
                work_verb,
                design_provenance,
                path,
            } => commands::followups::declare::run(
                &path,
                &fu_id,
                &work_verb,
                design_provenance.as_deref(),
            ),
        },
        Commands::Architecture { command } => match command {
            ArchitectureCommands::Generate { path, force, out } => {
                commands::architecture::generate::run(&path, force, out.as_deref())
            }
            ArchitectureCommands::Sync { path, out, apply } => {
                commands::architecture::sync::run(&path, out.as_deref(), apply)
            }
            ArchitectureCommands::Validate { path, out, output } => {
                commands::architecture::validate::run(&path, out.as_deref(), &output)
            }
        },
        Commands::Loom { command } => match command {
            LoomCommands::Serve { path, port, no_open } => {
                commands::loom::serve::run(&path, port, no_open)
            }
        },
    };

    if let Err(e) = result {
        // `{:#}` prints anyhow's full context chain ("parsing model.yml:
        // component id `core` collides with layer id `core`…") instead of only
        // the outermost context, which used to bury the real reason (#273).
        eprintln!("{} {:#}", "error:".red().bold(), e);
        std::process::exit(1);
    }
}
