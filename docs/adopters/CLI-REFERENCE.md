# StrayMark CLI Reference

**Complete reference for the `straymark` command-line tool.**


---

## Table of Contents

1. [Installation](#installation)
2. [Versioning](#versioning)
3. [Commands](#commands) — init, update, remove, status, repair, install-skills, validate, approve, new, charter, followups, compliance, metrics, analyze, audit, explore, about, architecture, loom
4. [Skills](#skills)
5. [Environment Variables](#environment-variables)
6. [Exit Codes](#exit-codes)

---

## Installation

Install the StrayMark CLI using one of the methods below. For full setup instructions, see the [README](https://github.com/StrangeDaysTech/straymark/blob/main/README.md#getting-started).

**Quick install (prebuilt binary):**

```bash
# Linux / macOS
curl -fsSL https://raw.githubusercontent.com/StrangeDaysTech/straymark/main/install.sh | sh
```

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/StrangeDaysTech/straymark/main/install.ps1 | iex
```

**From source:**

```bash
cargo install straymark-cli
```

---

## Versioning

StrayMark uses **independent version tags** for each component:

| Component | Tag prefix | Example | What it includes |
|-----------|-----------|---------|------------------|
| Framework | `fw-` | `fw-4.45.1` | Templates (12 types + 4 for China), governance docs, directives, Charter template + schema |
| CLI | `cli-` | `cli-3.50.0` | The `straymark` binary |
| Loom (EXPERIMENTAL) | `loom-` | `loom-0.7.2` | The `straymark-loom` visualization server, downloaded on demand by `straymark loom serve` |

Framework and CLI are released independently. A framework update does not require a CLI update, and vice versa.

**Check installed versions:**

```bash
straymark about    # Shows CLI version + framework version (if installed)
straymark status   # Shows full installation health including versions
```

---

## Commands

### `straymark init [path] [--hooks] [--merge-driver | --no-merge-driver]`

Initialize StrayMark in a project directory.

**Arguments and flags:**

| Argument/Flag | Default | Description |
|---|---|---|
| `path` | `.` (current directory) | Target project directory |
| `--hooks` *(cli-3.7.0+)* | off | After init, install the framework's pre-PR hook (`.straymark/hooks/pre-pr.sh`) as `.git/hooks/pre-push`. Runs `straymark charter drift` automatically before each push. Opt-in per principle #6 (cognitive discipline > raw productivity). Refuses to overwrite an existing `pre-push` hook. Outside a git repository it warns and installs nothing. |
| `--merge-driver` *(cli-3.44.0+)* | ask | Wire the [follow-ups merge driver](#straymark-followups-merge-driver-base-ours-theirs-cli-3410) without asking. Without this flag, an interactive terminal asks and any other run skips it. |
| `--no-merge-driver` *(cli-3.44.0+)* | off | Never ask about the merge driver. For scripted installs. |

**What it does:**

1. Downloads the latest framework release (`fw-*`) from GitHub
2. Creates the `.straymark/` directory structure
3. Creates `STRAYMARK.md` with governance rules
4. Configures AI agent directive files (`AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `QWEN.md`, `.cursorrules`, etc.)
5. Copies the agent skills and the CI workflow (`.github/workflows/docs-validation.yml`)
6. *(`--hooks`)* installs the pre-PR hook

**Example:**

```bash
$ straymark init .
Initializing StrayMark in /home/user/my-project
→ Fetching latest release...
  Found version: fw-4.45.1
→ Downloading...
→ Extracting files...
→ Configuring AI agent directives...
✓ Configured AGENTS.md
✓ Configured CLAUDE.md
...

✓ StrayMark initialized successfully!

  Next steps:
    1. Review .straymark/config.yml for language settings
    2. Check STRAYMARK.md for governance rules
    3. Run straymark validate to validate your setup
    4. Commit: git add .straymark/ STRAYMARK.md && git commit -m "chore: adopt StrayMark"
```

That last command does not include the agent files. Add `AGENTS.md`, `CLAUDE.md` and the skill folders too if your team shares them.

---

### `straymark update [--method <auto|github|cargo>]`

Update **both** framework and CLI to their latest versions. Equivalent to running `update-framework` followed by `update-cli`.

If `.straymark/` does not exist in the current directory, the framework update is skipped with a warning.

`--method` applies to the CLI half, as in `update-cli`.

**Exit code:** `0` even if one of the two updates fails; the failure is printed as a warning. In a script, run `update-framework` and `update-cli` separately and check each one.

---

### `straymark update-framework`

Update only the framework files. Looks for the latest `fw-*` release on GitHub.

**Files you edited.** For each framework file in `.straymark/` or `STRAYMARK.md` that you changed since it was installed, the command asks what to do:

| Choice | Result |
|---|---|
| Keep my version *(default)* | Your file stays. The final report lists it |
| Use new version | The release file replaces yours |
| Backup mine + use new | Yours is saved as `*.md.bak` and the release file is installed |

The question needs an interactive terminal. In CI, the command stops with an error at the first edited file.

**What it does not ask about:** the agent skills and `.github/workflows/docs-validation.yml` are replaced without asking. Keep your own skills under a name that does not start with `straymark-`.

**Agent files** (`CLAUDE.md`, `AGENTS.md`…). The block between the StrayMark markers is always renewed. Since cli-3.51.0, the rules around it are renewed too, as long as nobody edited them. If you edited a file, everything outside the block stays as you left it.

> **Coming from an earlier CLI?** Run `straymark update-cli` before `straymark update-framework`. `straymark update` does it in the opposite order, so the old CLI would leave those rules as they were.

**Example:**

```bash
$ straymark update-framework
→ Current version: fw-4.45.1
→ Checking for updates...
  Latest version: fw-4.45.1
✓ Framework is already at the latest version (fw-4.45.1)
```

---

### `straymark update-cli`

Auto-update the `straymark` binary itself. Automatically detects the installation method and uses the appropriate update mechanism:

- **Prebuilt binary** (installed via `install.sh` / `install.ps1`): Downloads the latest binary from GitHub Releases
- **Cargo** (installed via `cargo install`): Asks for confirmation, then runs `cargo install --force straymark-cli`

Use `--method` to override auto-detection: `--method=github` or `--method=cargo`.

---

### `straymark remove [--full]`

Remove StrayMark from the current project.

**Flags:**

| Flag | Description |
|------|-------------|
| `--full` | Also delete the documents in `.straymark/`. Asks for confirmation twice, so it needs an interactive terminal. |

**Without `--full`** *(behavior since cli-3.51.0)*, it deletes only what StrayMark installs: framework files, skills, `docs-validation.yml` and the agent files (`CLAUDE.md`, `AGENTS.md`…). It keeps everything else and lists it: your documents, Charters, audits, follow-ups, and any skill of your own.

- **Framework files you edited are deleted too.** Commit or copy them first if you want to keep the changes.
- **An agent file with text of your own stays.** Only the block between the StrayMark markers goes. If the rest still mentions StrayMark, the command names the file: delete the rules you no longer want, because your AI agents keep reading them.

> **Before cli-3.51.0**, `remove` deleted some folders whole. Skills of your own, governance exceptions and guides you had added to `03-implementation/` went with them ([issue #454](https://github.com/StrangeDaysTech/straymark/issues/454)). Update the CLI before running it.

**Example:**

```bash
$ straymark remove
Removing StrayMark...
→ Cleaning AI agent directives...
✓ Deleted AGENTS.md
✓ Cleaned CLAUDE.md
...
→ Removing framework files...

✓ StrayMark removed successfully.

  Note: kept files that StrayMark did not install:
    - .straymark/07-ai-audit/ (1)
    - .straymark/audits/ (1)
    - .straymark/charters/ (2)

  Note: these files have text of your own and still mention StrayMark.
  Your AI agents keep reading them. Delete the rules you no longer want:
    - CLAUDE.md

  Use straymark remove --full to delete the documents in .straymark/ as well.
```

---

### `straymark status [path]`

Show installation health and documentation statistics.

**Arguments:**

| Argument | Default | Description |
|----------|---------|-------------|
| `path` | `.` (current directory) | Target project directory |

**Output includes:**

- Project path
- Framework version
- CLI version
- Configured language
- Directory structure integrity
- Document statistics: count for each of the 12 core types. The 4 China types are not counted
- Charters and follow-ups: a short summary, or how to start if there are none

**Example:**

```
$ straymark status

  StrayMark Status

  Project
  ┌───────────┬───────────────────────┐
  │ Path      │ /home/user/my-project │
  │ Framework │ fw-4.45.1             │
  │ CLI       │ cli-3.50.0            │
  │ Language  │ en                    │
  └───────────┴───────────────────────┘

  Structure
  ✓ All 17 items present

  Directory / File             │ Status
  ─────────────────────────────┼───────
  00-governance/               │ ✓ OK
  ...

  Documentation

  Type                             │ Count
  ─────────────────────────────────┼──────
  ADR   Architecture Decisions     │     7
  AILOG AI Action Logs             │    12
  ...
  TOTAL                            │    30

  Charters
  · No Charters yet — run `straymark charter new` to declare one (see STRAYMARK.md §15).

  Follow-ups
  · No follow-ups registry yet — adopt the pattern at ~20+ AILOGs (see STRAYMARK.md §16).
```

#### `straymark status --where [path] [--out <dir>]` *(cli-3.25.0+, EXPERIMENTAL)*

The textual **"you are here"** companion to Loom's Architecture Plan view (the terminal half of the dashboard). Loads `architecture/model.yml` and projects each component's state from your live governance signals, so you can answer *"where are we?"* without opening a browser.

> ⚠️ **EXPERIMENTAL (Loom v0).** Requires an `architecture/model.yml` (see `straymark architecture generate`). The output shape may change without a deprecation cycle.

| Flag | Default | Description |
|---|---|---|
| `--where` | off | Switch `status` into the architecture projection view |
| `--out <dir>` | `.straymark/architecture` | Directory holding `model.yml` (point it elsewhere to project a model kept outside `.straymark/`) |

Each component is tagged with one or more states, derived purely from governance (no new frontmatter):

- **`active`** — an `in-progress` Charter declares files matching the component (← *you are here*);
- **`in-progress`** — within an active component, declared files already touched (declared ∩ git-modified);
- **`implemented`** — a closed Charter (and its AILOGs) touched the component;
- **`has-debt`** — an open `TDE` relates to the component;
- **`uncharted`** — files on disk that no Charter or document references.

The view ends with a **"Where are we" summary**: the active Charter, declared-vs-modified progress, recent AILOGs, and open debt. The `active`/`implemented` flags line up with `straymark charter list --status in-progress`/`--status closed` + `charter drift` by construction (one shared projection).

```
$ straymark status --where

  Where are we

  Tooling (Rust workspace)
    ▸ straymark-cli   [active] [in-progress]  ← you are here
    · straymark-core  [implemented]

  Visualization
    · Loom            [has-debt]

  Summary
    Active Charter: A1.4 — status --where
    Progress: 1/2 declared files touched (50%)
    Debt: 1 component with open debt, 0 uncharted
```

---

### `straymark repair [path]`

Repair a broken StrayMark installation by restoring missing directories and framework files.

**Arguments:**

| Argument | Default | Description |
|----------|---------|-------------|
| `path` | `.` (current directory) | Target project directory |

**What it does:**

1. Creates the missing directories
2. If framework files are missing, downloads the **latest** framework release and restores them. Since cli-3.51.0 it also finds a single missing file; before, a file was restored only when its whole folder was missing
3. Restores each agent file that is missing (`CLAUDE.md`, `AGENTS.md`…). Since cli-3.51.0 it also rewrites the StrayMark block when its markers are damaged, and keeps the rest of the file
4. Updates the stored checksums for the restored files only, so `update-framework` still asks about files you edited *(cli-3.51.0+)*

It does not touch your documents or the framework files that exist. To undo your edits in a framework file, delete it and run `repair`.

If your project uses an older framework version, the restored files are newer than the rest. Run `update-framework` to bring everything to the same version.

**Example:**

```bash
$ straymark repair
Repairing StrayMark in /home/user/my-project
  → Found 1 issue(s) to repair
→ Downloading framework to restore missing files...
  Using version: fw-4.45.1
✓ Restored .straymark/templates/TEMPLATE-ADR.md
→ Restored 1 file(s) from framework
→ Updating checksums...

✓ StrayMark repaired successfully!
```

---

### `straymark install-skills --agent <codex|qoder|qwen|claude|agy> [--path .] [--dry-run] [--symlink]` *(cli-3.16.0+)*

Install StrayMark skills into an AI agent's **user-level** skills directory. `--agent codex` copies each `straymark-*` skill from `<path>/.codex/skills/` (materialized by `straymark init` or `straymark update`) into `$CODEX_HOME/skills/` (or `$HOME/.codex/skills/` if `CODEX_HOME` is unset). `--agent qoder` does the same from `<path>/.qoder/skills/` into `$QODER_CONFIG_DIR/skills/` (or `$HOME/.qoder/skills/` if `QODER_CONFIG_DIR` is unset). `--agent qwen` *(cli-3.42.0+)* does the same from `<path>/.qwen/skills/` into `$QWEN_HOME/skills/` (or `$HOME/.qwen/skills/` if `QWEN_HOME` is unset) — the directory Qwen Code's own `Storage.getGlobalQwenDir()` resolves.

**Only Codex requires this step.** Qoder and Qwen Code also resolve a project-scoped skills directory (`<project>/.qoder/skills/`, `<project>/.qwen/skills/`), so for those two the user-level install is a convenience: it makes the StrayMark skills available in every project, not just the ones where the framework is installed.

For `--agent claude` and `--agent agy`, the command exits with an explanatory error: those agents read skills exclusively from the project tree (`.claude/skills/`, `.agent/skills/`), so no user-level install is possible.

**Arguments and flags:**

| Argument/Flag | Default | Description |
|---|---|---|
| `--agent` | required | One of `codex`, `qoder`, `qwen`, `claude`, `agy`. Only `codex`, `qoder` and `qwen` perform work; the others exit with guidance. |
| `--path` | `.` | Project directory whose `.codex/skills/` (or `.qoder/skills/`, `.qwen/skills/`) is the source. |
| `--dry-run` | off | Print what would be installed without writing anything. |
| `--symlink` | off | Symlink each skill instead of copying it (Unix-only; convenient for framework developers iterating on skill content). |

**Example:**

```bash
$ straymark install-skills --agent codex --dry-run
  StrayMark Install Skills
  agent: codex
  from:  /work/project/.codex/skills
  to:    /home/me/.codex/skills
  mode:  dry-run

  → would replace straymark-adr (copy)
  → would install straymark-architecture (copy)
  ...

  → 15 skill(s) would be installed (12 replacing existing). Re-run without --dry-run to apply.
```

Re-running the command replaces every skill of the same name in the target. It copies **every** folder it finds in the source, so a skill of your own in `<path>/.codex/skills/` is installed too. Other skills in the target (for example Codex's `.system/` bundle) are left untouched.

---

### `straymark validate [path] [--fix] [--staged] [--commit-msg <FILE>] [--agent <codex|qoder|qwen>] [--include-charters] [--check-pending-reviews [--max-pending-days N]]`

Validate StrayMark documents for compliance and correctness.

**Arguments and flags:**

| Argument/Flag | Default | Description |
|---------------|---------|-------------|
| `path` | `.` (current directory) | Target project directory |
| `--fix` | — | Automatically fix simple issues (e.g., missing `review_required: true` for high-risk docs). Ignored with `--staged` |
| `--staged` | — | Validate only staged (git-added) files. Ideal for pre-commit hooks. `--fix`, `--include-charters` and `--check-pending-reviews` have no effect with it |
| `--commit-msg <FILE>` *(cli-3.46.0+)* | — | Validate id-shaped references in a commit message file instead of documents: every `AILOG-*` / `FU-*` / `CHARTER-*` (etc.) token must resolve to a document, charter, or follow-up in `.straymark/`, otherwise exit 1 (`COMMIT-REF-001`). Designed for `commit-msg` hooks the way `--staged` is designed for pre-commit — `straymark validate --commit-msg "$1"`. Blocking from day one: the id shapes are framework-owned, so an unresolvable token is a phantom reference, not a style difference (#419). |
| `--agent` *(cli-3.16.0+)* | — | Switch to agent-targeted mode and inspect a user-level skills installation instead of project documents. One of `codex`, `qoder`, `qwen` *(the latter two since cli-3.42.0)* — verifies `~/.codex/skills/straymark-*`, `~/.qoder/skills/straymark-*` or `~/.qwen/skills/straymark-*` for presence, parseable YAML frontmatter and required `name`/`description`. For `codex` it also flags Claude-only keys like `allowed-tools` (whose presence indicates someone copied skills from `.claude/` by mistake); Qoder and Qwen Code parse the full Claude frontmatter, so there `allowed-tools` is expected. |
| `--include-charters` | — | Also validate Charters in `.straymark/charters/` against the Charter JSON Schema and referential integrity (originating AILOG IDs resolve, originating spec paths exist). Includes **`CHARTER-FILES-EXIST`** *(cli-3.17.0+)*: warns when a `## Files to modify` row names a path that does not exist on disk and is not tagged "New" — catching Charters authored against assumed, un-read code (finding #210). Also includes **`CHARTER-FILES-ROW`** *(cli-3.50.0+)*: warns, with the line number, when one table cell names several paths, because only the first is checked (#443). Both are warn-only and distinct from `charter drift` (which compares declared vs git-modified files). Opt-in so projects that don't yet use the Charter pattern are unaffected. |
| `--check-pending-reviews` *(cli-3.7.0+)* | off | List documents with `review_required: true` and no `review_outcome` older than `--max-pending-days`. **Warn-only** — never fails the validate exit code; useful for CI dashboards of the approval backlog. |
| `--max-pending-days` *(cli-3.7.0+)* | `14` | Threshold in days for `--check-pending-reviews` |

**What it checks:**

- Naming conventions (`TYPE-YYYY-MM-DD-NNN-description.md`)
- Required metadata fields (id, title, status, created, agent, confidence, review_required, risk_level)
- Cross-field consistency (e.g., high risk must have review_required)
- Type-specific fields (e.g., INC needs `severity`)
- Sensitive information detection (API keys, passwords)
- Related document existence (`REF-001`). **Error since cli-3.46.0** (#419): an unresolvable `related:` reference fails validation — it is a phantom citation, not a style issue.
- Unresolved id citations in document bodies (`REF-003`, *cli-3.46.0+, #419*): bodies of dated documents — and of Charters, under `--include-charters` — are scanned for id-shaped tokens (`AILOG-YYYY-MM-DD-NNN`, `FU-NNN`, `CHARTER-NN`, …) that resolve to no document, charter, or follow-up. **Warn-first**: legacy content and intentional phantom citations (test fixtures, examples) trip the rule, so it advises until adopters measure a baseline. FU tokens in AILOG bodies are exempt — `FOLLOWUP-UNTRACKED-ID` owns that class.
- Untracked follow-up ids *(cli-3.41.0+, #392)*: an AILOG whose body mentions a `FU-NNN` / `FU-NNN-NNN` id outside its own `## Follow-ups` section — where the extractor cannot see it — and that id appears **nowhere in the registry**, emits a `FOLLOWUP-UNTRACKED-ID` warning. The question is "could the extractor ever have seen this?", so three shapes stay quiet *(cli-3.41.1+)*: ids the registry knows as entries; ids the registry mentions in any other form — an author-id alias inside an entry title (`### FU-335 — FU-058-022 — …`), a `Notes` back-reference, an entry closed and pruned by triage; and ids the document itself declares in its own `## Follow-ups`, wherever the prose mention sits. **Warn-only**, skipped entirely when the project has no registry.
- Declared work classification *(fw-4.38.0+, Baton #332)*: `work_verb` and `design_provenance` in Charters (with `--include-charters`), and `Work verb` and `Design provenance` in follow-ups, are checked against the vocabulary: `design | implement | audit | operate` and `new | upstream`. **Warning only**: a value outside it never blocks, and a missing field reports nothing.

When `regional_scope` includes `china`, twelve additional rules activate (`CROSS-004` to `CROSS-011`, `TYPE-003` to `TYPE-006`) covering TC260 review escalation, PIPIA linkage from documents with `pipl_sensitive_data: true`, CACFILE / AILABEL cross-references, CSL severity-to-deadline coherence, and PIPIA 3-year retention. Without `china` in scope, these rules are skipped.

**Rules by id.** Errors make the command exit 1; warnings do not.

| Rule | Level | What it reports |
|---|---|---|
| `PARSE-001` | error | The frontmatter cannot be read |
| `NAMING-001` | error | The filename is not `TYPE-YYYY-MM-DD-NNN-description.md` |
| `NAMING-002`, `NAMING-003` | warning | Description missing, or with characters other than lowercase letters, digits and hyphens. Letters of any script are accepted since cli-3.51.0 |
| `META-001` | error | A required field is missing |
| `META-002` | error | `id` does not match the start of the filename |
| `META-003` | error | `status`, `risk_level` or `confidence` has an invalid value |
| `META-004` | warning | `created` does not match the date in the filename |
| `CROSS-001`, `CROSS-002`, `CROSS-003` | error | `review_required: true` is missing on a high or critical risk, on `eu_ai_act_risk: high`, or on a SEC, MCARD or DPIA |
| `TYPE-001` | error | An INC has no `severity` |
| `TYPE-002` | warning | An ETH about data privacy has no `gdpr_legal_basis` |
| `REF-001` | error | An id in `related` does not exist |
| `REF-002`, `REF-003` | warning | The document has no links, or its body cites an id that does not exist |
| `SEC-001` | error or warning | A possible secret. Warning when it looks like documentation |
| `OBS-001` | warning | Tagged `observabilidad`, but the text does not mention instrumentation |
| `GUARD-001` | warning | An AILOG with `trigger:` does not say what prevents the problem from coming back |
| `FOLLOWUP-DUPLICATE-ID` | error | Two entries of the registry share an id |
| `FOLLOWUP-UNTRACKED-ID`, `FOLLOWUP-WORK-VERB`, `FOLLOWUP-DESIGN-PROVENANCE` | warning | An id the registry does not know, or a value outside the vocabulary |
| `host-marker-health` | warning | The StrayMark markers in `CLAUDE.md`, `AGENTS.md` or another agent file are damaged. `repair` fixes them *(cli-3.51.0+)* |
| `REVIEW-PENDING` | warning | Only with `--check-pending-reviews` |
| `CHARTER-*`, `TELEMETRY-*` | error or warning | Only with `--include-charters` |

**Example:**

```bash
$ straymark validate
  StrayMark Validate
  /home/user/my-project

  ✓ All 15 document(s) passed validation

$ straymark validate --fix
  StrayMark Validate
  /home/user/my-project

  ✓ Fixed: AILOG-2026-12-29-001-implement-jwt-authentication.md

  → 1 file(s) fixed automatically

  ✓ All 15 document(s) passed validation
```

---

### `straymark approve <doc-id> --outcome <outcome> --reviewer <id> [--at YYYY-MM-DD] [--notes "..."] [--force] [--quiet] [--path <dir>]`

*Available since **cli-3.7.0** + **fw-4.6.0**. `--quiet` and high-risk warning added in cli-3.8.0.*

Record a formal human approval on a `review_required: true` document. Writes the three approval frontmatter fields (`reviewed_by`, `reviewed_at`, `review_outcome`) **and** appends the canonical `## Approval` body section in one atomic edit. Implements the closure signal canonized in `DOCUMENTATION-POLICY.md §3.5`.

| Argument/Flag | Default | Description |
|---|---|---|
| `<doc-id>` | — | Document ID. Accepts the bare prefix (`AIDEC-2026-05-02-001`) or full ID with slug (`AIDEC-2026-05-02-001-foo`). |
| `--outcome` | — | One of `approved`, `revisions_requested`, `rejected`. Prompts on TTY if absent. |
| `--reviewer` | — | Reviewer identity: email, GitHub handle, or DID. Prompts on TTY if absent. |
| `--at` | today | Approval date (`YYYY-MM-DD`) |
| `--notes` | — | Optional reviewer notes (appended in the body section) |
| `--force` | off | Record a new outcome on a document that already has one. Without it, the command changes nothing, says so and exits 0. |
| `--quiet` | off | Print only warnings and errors. For bulk runs. |
| `--path` | `.` | Target project directory |

**Behavior:**

- Warns (does not fail) if the document doesn't have `review_required: true` — retroactive sign-off is a real use case.
- **`approved` also sets `status: accepted`** *(cli-3.40.0+)*. The other two outcomes leave `status` as it was.
- **Frontmatter mutation** (latest-wins): with `--force`, replaces existing `reviewed_by/_at/outcome`; otherwise inserts after `review_required:`. This implements the multi-reviewer convention from §3.5: frontmatter holds the *latest* approval.
- **Body mutation** (chronological): appends a new `## Approval` block before any trailing template signature. Re-running `approve --force` preserves earlier blocks so the body shows the full review history.
- `review_required: true` is **not** toggled to `false` after approval — it remains as historical record of why review was needed.

**Examples:**

```bash
# Flag-driven (CI / scripts)
$ straymark approve AIDEC-2026-05-02-001 \
    --outcome approved \
    --reviewer pepe@example.com \
    --notes "Reviewed against ADR-007. LGTM."

  ✔ AIDEC-2026-05-02-001 marked as approved.
    Reviewer: pepe@example.com
    Date:     2026-05-02
    File:     .straymark/07-ai-audit/decisions/AIDEC-2026-05-02-001-foo.md

# Iterative review cycle: revisions_requested → re-approve
$ straymark approve AIDEC-... --outcome revisions_requested --reviewer reviewer@x.io
# (author iterates)
$ straymark approve AIDEC-... --outcome approved --reviewer reviewer@x.io --force
# Frontmatter shows the latest (approved); body shows BOTH blocks chronologically.

# Backlog visibility
$ straymark validate --check-pending-reviews --max-pending-days 14
```

> See `.straymark/00-governance/DOCUMENTATION-POLICY.md` §3.5 "Recording Approval" for the canonical workflow definition (closure semantics, body format, multi-reviewer convention).

---

### `straymark new [path] [-t <type>] [--title <title>]`

Create a new StrayMark document from a template.

**Arguments and flags:**

| Argument/Flag | Default | Description |
|---------------|---------|-------------|
| `path` | `.` (current directory) | Target project directory |
| `--doc-type`, `-t` | — | Document type. Core (12): `ailog`, `aidec`, `adr`, `eth`, `req`, `tes`, `inc`, `tde`, `sec`, `mcard`, `sbom`, `dpia`. China (4, opt-in): `pipia`, `cacfile`, `tc260ra`, `ailabel`. |
| `--title` | — | Title for the new document |

If `--doc-type` or `--title` are omitted, the command prompts interactively. China-only types are filtered out of the prompt (and rejected from `-t`) when `regional_scope` does not include `china`.

**Examples:**

```bash
# Interactive — prompts for type and title
$ straymark new

# Create an AILOG with a title (non-interactive)
$ straymark new -t ailog --title "Implement JWT authentication"

# Create an ADR
$ straymark new --doc-type adr --title "Use PostgreSQL for persistence"
```

**Example output:**

```
$ straymark new -t ailog --title "Implement JWT authentication"

  ✔ Created: .straymark/07-ai-audit/agent-logs/AILOG-2026-04-01-001-implement-jwt-authentication.md

  Next steps:
    1. Edit the document to fill in details
    2. Commit: git add .straymark/07-ai-audit/agent-logs/AILOG-2026-04-01-001-implement-jwt-authentication.md
```

---

### `straymark charter <subcommand>`

Manage **Charters**: bounded, auditable units of work declared ex-ante and validated ex-post. A Charter pairs declarative scope (files to touch, risks, executable verification) with ex-post audit anchoring (drift detection, multi-model audit). Charters live at `.straymark/charters/NN-slug.md`.

> **Naming history.** In the Sentinel `/plan-audit` experiment that crystallized this pattern (2026-04, 6 cycles), Charters were called *Plans*. The StrayMark CLI uses **Charter** going forward to disambiguate from GitHub SpecKit's `plan.md`. Sentinel's historical files preserve "Plan" deliberately. The full conceptual scope lives in [`WHAT-IS-A-CHARTER.md`](https://github.com/StrangeDaysTech/straymark/blob/main/docs/contributors/WHAT-IS-A-CHARTER.md).

**Subcommands:**

- `straymark charter new` — scaffold a new Charter from the framework template
- `straymark charter list` — enumerate Charters with optional filters
- `straymark charter status` — show Charter detail, or the most recent 5 Charters
- `straymark charter close` — record post-execution telemetry and bump status to `closed` *(Phase 2, fw-4.6.0+)*
- `straymark charter drift` — detect file-vs-commit drift with AILOG-aware suppression and Batch Ledger gate *(Phase 2, fw-4.6.0+; Batch Ledger gate cli-3.13.0+)*
- `straymark charter batch-complete` — mark a Charter batch as complete in the AILOG `## Batch Ledger` *(cli-3.13.0+, fw-4.14.0+)*
- `straymark charter audit` — orchestrate a multi-model external review in two steps, prepare and merge reports *(Phase 3, fw-4.9.0+)*
- `straymark charter refresh-suggest` — heuristic recommendation for a pre-declare SpecKit refresh across a multi-Charter module *(cli-3.14.0+, fw-4.16.0+)*
- `straymark charter amend` — scaffold a post-close Batch N.4 amendment (audit-driven remediation on the same execute branch) *(cli-3.14.0+, fw-4.16.0+)*

#### `straymark charter new [-t XS|S|M|L] [--from-ailog <id> | --from-spec <path>] [--title <title>] [--slug <slug>] [path]`

Scaffold a Charter from the framework template into `.straymark/charters/NN-slug.md`. Prompts for the title interactively if not passed. The two origin flags are mutually exclusive at the clap level.

| Argument/Flag | Default | Description |
|---------------|---------|-------------|
| `path` | `.` (current directory) | Target project directory |
| `--type`, `-t` | `M` | Effort estimate. One of `XS`, `S`, `M`, `L`. |
| `--title` | — | Charter title. Used to build the slug and filename. Prompts if absent. |
| `--slug` *(cli-3.7.2+)* | from the title | Slug for the filename and the id, when the one derived from the title loses meaning. |
| `--from-ailog` | — | Originating AILOG ID (e.g., `AILOG-2026-04-28-021`). Pre-populates `originating_ailogs` in frontmatter. **Mutually exclusive with `--from-spec`.** |
| `--from-spec` | — | Path to a SpecKit spec.md (e.g., `specs/001-feature/spec.md`). Pre-populates `originating_spec` in frontmatter. The path is verified at scaffold time. **Mutually exclusive with `--from-ailog`.** |

When neither origin flag is given, both `originating_ailogs` and `originating_spec` stay commented out in the generated frontmatter — the Charter is scaffolded "without explicit origin" and the user fills it in before status moves to `in-progress`.

The scaffolded frontmatter also carries two optional **declared work-classification** fields *(fw-4.38.0+, Baton #332)*: `work_verb: design | implement | audit | operate` and `design_provenance: new | upstream`. Declaring them costs ≈ 0 at authoring and is the authoritative signal for cost-aware model routing; an undeclared Charter is unclassifiable and routes conservatively to the frontier tier. Two determination rules: defining a bounded foundational contract is `implement`, NOT `design`; and `implement` + `design_provenance: upstream` (only instruments prior design) degrades to mechanical work.

**Examples:**

```bash
# Standalone (no origin) — interactive title prompt
$ straymark charter new --type M

# Maintenance / post-MVP mode — Charter rooted in an existing AILOG
$ straymark charter new -t S --from-ailog AILOG-2026-04-28-021 --title "per-service thresholds"

# Greenfield mode — Charter implementing a SpecKit spec
$ straymark charter new -t L --from-spec specs/001-payments/spec.md --title "wire payment provider"
```

**Example output:**

```
$ straymark charter new -t M --title "Harden session tokens"

✓ Created: .straymark/charters/01-harden-session-tokens.md

  Next steps:
    1. Reconnaissance first: READ every file before you list it in `## Files to modify` ...
    2. Edit the Charter to fill in Context, Scope, Files to modify, Verification, Risks, Tasks.
    3. Set the trigger field in frontmatter to a concrete observable signal.
    4. Set originating_ailogs or originating_spec in frontmatter (or leave both absent if standalone).
    5. When you start executing: change frontmatter status from `declared` to `in-progress`.
```

#### `straymark charter list [--status declared|in-progress|closed|all] [--origin ailog|spec|any] [path]`

Enumerate Charters as a table.

| Argument/Flag | Default | Description |
|---------------|---------|-------------|
| `path` | `.` | Target project directory |
| `--status` | `all` | Filter by lifecycle status |
| `--origin` | `any` (no filter) | Filter by origin type: `ailog`, `spec`, or `any` |

Files that fail to parse are reported as warnings to stderr without failing the command — the table lists what it can.

**Example:**

```bash
$ straymark charter list
  NN  STATUS       EFFORT  ORIGIN                 TITLE
  01  declared     M       AILOG-2026-04-28-021   Per-service anomaly thresholds
  02  in-progress  XS      —                      Baseline recompute
  03  closed       L       specs/001/spec.md      Wire payment provider
```

#### `straymark charter status [CHARTER-ID] [--path <dir>]`

With an ID: print the full Charter detail (frontmatter, file location, body section list). Without an ID: print the 5 most recent Charters by NN descending.

| Argument/Flag | Default | Description |
|---------------|---------|-------------|
| `CHARTER-ID` | — | Charter identifier. Accepts the full `charter_id` (`CHARTER-01-test`), the `CHARTER-NN` prefix (`CHARTER-01`), or just the numeric NN (`01` or `1`). Numeric matching is permissive across zero-padding. |
| `--path` | `.` | Target project directory. Use a flag (rather than positional) so it cannot be confused with the optional `CHARTER-ID` positional. |

**Examples:**

```bash
# Most recent 5
$ straymark charter status

# Detail for a specific Charter (any of these resolves to CHARTER-02-baseline-recompute)
$ straymark charter status CHARTER-02-baseline-recompute
$ straymark charter status CHARTER-02
$ straymark charter status 2
```

#### `straymark charter close <CHARTER-ID> [--from-template] [--non-interactive] [--path <dir>]`

Record the post-execution telemetry and bump the Charter's status to `closed`. Telemetry is written to `.straymark/charters/CHARTER-NN.telemetry.yaml` (lateral file, **not** embedded in Charter frontmatter — frontmatter is declarative ex-ante; telemetry is voluminous ex-post). The shape is validated against `.straymark/schemas/charter-telemetry.schema.v0.json`.

Three ways to run it:

| Mode | Flag combination | When to use |
|---|---|---|
| **Interactive** (default) | (none) | Walks the schema field by field with prompts. Target time: 5–10 min. |
| **From template** | `--from-template` | Copies the YAML skeleton next to the Charter for manual editing. Pre-fills `charter_id`, title, `closed_at`. |
| **From template, scripted** | `--from-template --non-interactive` | CI / batch use. Skips prompts entirely; idempotent on re-run. |

**With `--from-template` the status becomes `closed` at once**, before you fill in the YAML. The template carries example values that do not pass the schema. Edit it and run the same command again to validate it. It also carries an example `external_audit:` entry: delete it before `charter audit --merge-into`, which refuses to touch a list that already has entries.

`charter close` does not run the drift check. Run `straymark charter drift` first.

| Argument/Flag | Default | Description |
|---|---|---|
| `CHARTER-ID` | — | Same resolution rules as `charter status` |
| `--from-template` | false | Copy the template skeleton instead of running the interactive flow |
| `--non-interactive` | false | Skip all prompts. Requires `--from-template`. |
| `--path` | `.` | Target project directory |

**Example:**

```bash
$ straymark charter close CHARTER-01

  Closing CHARTER-01-test-charter
    Title: Test charter
  Press Enter to accept defaults; type to override.

  ── Trigger ──
  Declared trigger kind › event_trigger
  Declared trigger description › first false-positive ticket
  Fired at (YYYY-MM-DD) [2026-05-02]:
  ...

  ✔ Charter CHARTER-01 closed.
    Telemetry: .straymark/charters/CHARTER-01.telemetry.yaml
    Status updated: in-progress/declared → closed

  ── Follow-ups ──
  ✔ Extracted 2 follow-ups from 1 AILOG(s) into the registry (`## Bucket: ready`).
    Review against the TDE-promotion criteria (AGENT-RULES.md §3): ...
  Promote FU-078 — wire the retry budget into the sync loop to a TDE? [y/N]
```

**Follow-ups reconciliation** *(cli-3.22.0+, RFC #135 Tier 3)*. After an **interactive** close, the command runs the default `followups drift` scan (committed git range ∪ working tree) over the recently-written AILOGs, extracts any `§Follow-ups` / `R<N> (new)` content **not yet in the registry** into `## Bucket: ready`, then offers **per-entry TDE promotion** against the four §3 criteria (prior-Charter heritage, multi-module/Charter span, dedicated Charter, human prioritization). Declining a prompt leaves the follow-up extracted (captured in the registry, just not promoted); accepting runs the `followups promote` flow (creates the TDE with `promoted_from_followup` traceability). It is a **no-op** when the project has no follow-ups registry or when nothing is unextracted, and is **skipped on the `--from-template` paths** (no interactive prompt context) — run `straymark followups drift --apply` there.

#### `straymark charter drift <CHARTER-ID> [--range <REV..REV>] [--no-ailog-suppress] [--no-batch-ledger-check] [--path <dir>]`

Detect file-vs-commit drift at Charter close. **Native Rust since cli-3.23.0** (#237) — no longer delegates to the (now-deprecated) `.straymark/scripts/check-charter-drift.sh`, so it runs on Windows-native (no WSL, no Git Bash). The zero-false-positives property (PLAN-05 retrospective + PLAN-06 prospective in Sentinel) is preserved by the script-equivalence test suite. The CLI value-add over the raw script is **AILOG-awareness**: paths reported as "declared but not modified" are silenced when they appear in the `## Risk` / `## Riesgos` / `## 风险` section of any AILOG that the Charter lists in `originating_ailogs` or `execution_ailogs` *(the second one since cli-3.51.0)*. Use `--no-ailog-suppress` to disable.

**Batch Ledger gate** *(cli-3.13.0+)*. When the Charter status is `in-progress` or `closed`, the command also checks each of those AILOGs for `## Batch Ledger` entries left as `(pending)` and fails with a clear diagnostic listing the missing batches. AILOGs without a ledger contribute nothing — the section is opt-in. Use `--no-batch-ledger-check` to bypass (intended for adopters consolidating the ledger post-close).

| Argument/Flag | Default | Description |
|---|---|---|
| `CHARTER-ID` | — | Same resolution rules as `charter status` |
| `--range` | `HEAD~1..HEAD` | Git revision range to check |
| `--no-ailog-suppress` *(cli-3.10.0+ always emits a confirming INFO line)* | false | Disable AILOG-aware suppression (show every declared-omitted path). When passed, the CLI always prints an `INFO: AILOG-aware suppression bypassed (would have suppressed: N path(s)…)` line — including when N=0 — so that the diagnostic mode is visible in output even on a clean run. |
| `--no-batch-ledger-check` *(cli-3.13.0+)* | false | Disable the Batch Ledger gate. Use when the Charter's AILOG opted out of the ledger pattern at close time. |
| `--path` | `.` | Target project directory |

**Exit codes:**

- `0`: no drift, or only drift explained in an AILOG, and no pending batches.
- `1`: a declared file was not modified, a `### Batch N` is still `(pending)`, or the command failed (for example, the Charter does not exist).
- `2`: wrong arguments.

Files modified but not declared are listed and do not change the exit code.

**Example:**

```bash
$ straymark charter drift CHARTER-01 --range origin/main..HEAD
=== Charter drift check ===
  Charter: .straymark/charters/01-test.md
  Range:   origin/main..HEAD
  Declared: 5 files
  Modified: 3 files

WARNING: Declared in Charter but NOT modified (1 files):
  - src/services/policy/repository.go

AILOG-suppressed: 1 path(s)
  - src/services/policy/repository.go [documented in AILOG-2026-05-02-001]

OK all declared-omitted paths are documented in AILOGs — drift accepted.
```

#### What counts as a declaration *(cli-3.50.0+)*

When `## Files to modify` has a table, **only the table declares files**. The text around it is commentary, whether prose, a bullet or an HTML comment. A note such as "`AGENTS.md` is not modified" is therefore safe to write.

Before cli-3.50.0 that note declared `AGENTS.md`: drift complained while the file was left alone, and reported the Charter as in sync once someone changed it ([issue #447](https://github.com/StrangeDaysTech/straymark/issues/447)).

A section with no table is still read line by line, and every path in backticks is declared. If a Charter combines a table with bullets that declare more files, move those files into the table, because the bullets are no longer checked. `validate --include-charters` and `status --where` use the same reading.

#### Wildcard support in declared paths *(fw-4.9.0+)*

The drift check resolves three forms of pattern in `## Files to modify`:

| Form | Example | Use case |
|---|---|---|
| Ellipsis | `` `.straymark/07-ai-audit/agent-logs/AILOG-...md` `` | Any modified path with that prefix satisfies the wildcard. Used historically when an unknown number of AILOGs would be created during execution. |
| Glob | `` `AILOG-*.md` `` or `` `src/services/foo-*.rs` `` | Any modified path matching the glob (`*` → `.*`) satisfies the wildcard. Used for bulk Charter declarations where a parameterized set is touched. Added in fw-4.9.0 after the friction surfaced in Sentinel CHARTER-04 ([issue #81](https://github.com/StrangeDaysTech/straymark/issues/81)). |
| Directory *(cli-3.50.0+)* | `` `docs/evidence/` `` | The trailing slash covers everything beneath the directory, like `docs/evidence/*`. Before cli-3.50.0 the row matched nothing, so it was reported as not modified and every file under it as not declared ([issue #441](https://github.com/StrangeDaysTech/straymark/issues/441)). Without the slash the path is read literally. |

All three are handled in both directions: a declared wildcard suppresses both "declared but not modified" warnings (when at least one matching file was modified) and "modified but not declared" warnings (when a modified path matches a declared wildcard).

#### One path or pattern per row *(cli-3.50.0+)*

A table row declares the **first** path of its first column. Paths in the Change column are never read as declarations.

If the first column names several paths, such as `` `src/a.rs` and `src/b.rs` ``, the others are not checked. `charter drift` lists them as `NOT checked` with their line number and does not report the Charter as in sync; `validate --include-charters` reports `CHARTER-FILES-ROW`. The exit code does not change. To fix it, split the row:

- Write each path in full from the project root. Shorthand such as `` `cmd/app/wire.go` + `wire_gen.go` `` cannot be resolved.
- Give each path its own exemption tag. `(new)`, `(external)` and `(removed)` apply only to the path they follow.
- For a rename, keep one row and tag the old path: `` `old.rs` (relocated: new.rs) ``. The target is metadata, not another declared path.

Bullet lists are read as before: every path on the line is declared.

#### Designed: governance paths are always in scope

Paths under `.straymark/charters/*` and `.straymark/07-ai-audit/*` are **never** reported as "modified but not declared". This is opinionated by design — those paths are always legitimate when the Charter itself or the AILOG of execution is touched. Empirically validated in Sentinel CHARTER-04: a stray `git add -A` staged unrelated user-untracked files (`.claude/skills/`, `cmd/sentinel/sentinel`); the rule correctly suppressed the governance noise without hiding the genuine project-file expansion ([issue #81 W2](https://github.com/StrangeDaysTech/straymark/issues/81#issuecomment-update)).

If you're running a Charter whose explicit scope is governance churn (e.g., a bulk approval Charter touching only `.straymark/07-ai-audit/`), the drift check will report 0 modified files and you'll need to verify scope by reading the AILOG. A `--strict-scope` flag that disables the always-in-scope rule is on the table for a future minor if a real adopter reports the asymmetry as a friction.

#### `straymark charter batch-complete <CHARTER-ID> <N> [--note <body>] [--non-interactive] [--path <dir>]`

*Available since **cli-3.13.0** + **fw-4.14.0**.*

Mark a Charter batch as complete in the `## Batch Ledger` of the Charter's AILOG. The command substitutes the `(pending)` placeholder under `### Batch <N>` with the batch notes captured interactively (default) or via `--note` (one-shot / scripted). The drift gate at close time (`straymark charter drift`) rejects any `### Batch N` left as `(pending)`, making the per-batch update load-bearing rather than a discipline reminder.

**When to use it.** Only for multi-batch Charters that span 3+ batches or >1 day of execution. Single-batch AILOGs document everything in `## Actions Performed` and skip the ledger entirely. The Charter template's §Tasks reminds the author to maintain the ledger when applicable.

| Argument/Flag | Default | Description |
|---|---|---|
| `CHARTER-ID` | — | Same resolution rules as `charter status` |
| `N` | — | Batch number (1-based) — matches the `### Batch <N>` heading in the AILOG `## Batch Ledger` |
| `--note <body>` | — | Pre-filled batch note body. With this flag, the command writes the note non-interactively and skips prompts. Designed for agents and scripts. |
| `--non-interactive` | false | Disable prompts. Requires `--note` (a missing `--note` aborts instead of hanging). |
| `--path` | `.` | Target project directory |

The command looks in the AILOGs listed in `execution_ailogs` and `originating_ailogs`, and writes to the one where that batch is pending *(cli-3.51.0+; before, it always used the first one)*. It rejects with a clear error when:

- the Charter lists no AILOG in either field;
- the AILOG file does not exist under `.straymark/07-ai-audit/agent-logs/`;
- no AILOG has a `## Batch Ledger` section with a `### Batch <N>` heading (add it first, or skip the command if the Charter is single-batch);
- the target batch is already completed (refuses to overwrite — edit the AILOG manually for corrections).

**Interactive flow.** Three prompts: files touched (one-liner), tests added or status (one-liner), and a multiline design note (terminate with `.` on a line by itself or Ctrl-D). Empty fields are skipped in the output. The resulting body is written under the `### Batch <N>` heading; the `(pending)` placeholder is replaced.

**Examples:**

```bash
# Interactive — humans pasting batch notes
$ straymark charter batch-complete CHARTER-17 5
✔ AILOG: .straymark/07-ai-audit/agent-logs/AILOG-2026-05-13-048-charter-17.md
✔ ### Batch 5 — Migration 022 + handlers
Files touched: migrations/022_dedup.sql, services/handler_x.go
Tests added or status: handler_x_test.go +12 -0, passing
note (multiline; finish with `.` on a line):
> Used existing processed_events table; saw R8 (CHECK constraint missing ARCHIVED).
> .

OK `### Batch 5` written.
Reminder: `git add .straymark/07-ai-audit/agent-logs/AILOG-2026-05-13-048-charter-17.md` before pushing.

# One-shot — agents / scripts
$ straymark charter batch-complete CHARTER-17 5 \
    --note "Migration 022 + handlers. Files: migrations/022_dedup.sql, services/handler_x.go. Tests passing. R8 surfaced (CHECK constraint missing ARCHIVED), fixed atomically."
OK `### Batch 5` written.
```

**Workflow integration.** Per `Charter §Tasks` template guidance, run `batch-complete` *immediately after* the batch commit lands but *before* pushing. The AILOG update and the work it documents then ride the same push. The drift gate at close (`straymark charter drift CHARTER-NN`) rejects any pending batch and prints the list — making "forgot to update the ledger" a hard failure rather than silent erosion of the audit trail.

#### `straymark charter audit <CHARTER-ID> [--range <REV..REV>] [--prepare | --merge-reports] [--merge-into <PATH>] [--round <LABEL>] [--include-audit-artifacts] [--path <dir>]` {#straymark-charter-audit}

*Available since **cli-3.8.0** + **fw-4.7.0**. v1 unified flow shipped in **cli-3.10.0** + **fw-4.9.0** — replaces the v0 three-step (PREPARE/CALIBRATE/FINALIZE) with a two-step (PREPARE/MERGE-REPORTS), unifies the auditor template, and moves canonical paths to `.straymark/audits/`.*

Orchestrate a multi-model external review of a Charter's execution. **Orchestration-only** — the CLI prepares the unified audit prompt, validates auditor reports against the schema, and emits/merges the `external_audit` YAML block. **It does NOT invoke LLM APIs.** The operator runs N auditor-side CLIs (agy, claude-cli, copilot-cli, codex-cli — whatever they have) configured with read-only filesystem access; each invokes the `/straymark-audit-execute` skill to read the prompt, audit with tool use citing `path:line`, and write the report.

Two steps, each invokable independently:

| Step | Flag | What happens |
|---|---|---|
| 1. PREPARE | `--prepare` (default) | Resolves the unified audit prompt against the Charter + git diff + its AILOGs (`originating_ailogs`, and `execution_ailogs` since cli-3.51.0). Writes it to `.straymark/audits/<CHARTER-ID>/audit-prompt.md`. |
| 2. MERGE-REPORTS | `--merge-reports` | Reads all `report-*.md` files in `.straymark/audits/<CHARTER-ID>/` (one per auditor that completed). Validates each against `audit-output.schema.v0.json`. Emits the YAML-formatted `external_audit` array — combine with `--merge-into <PATH>` to append it directly into the Charter's telemetry YAML. |

| Argument/Flag | Default | Description |
|---|---|---|
| `<CHARTER-ID>` | — | Same resolution rules as `charter status` |
| `--range` | `origin/main..HEAD` (with fallback to `origin/master..HEAD`, then `HEAD~1..HEAD` with warning) | Git revision range the auditors review. The default captures the full feature-branch implementation set; explicit `--range <REV..REV>` overrides without probing for upstream. **Multi-batch pitfall:** for a phase-scoped audit of a Charter whose earlier phases already merged to the base branch, the default `origin/main..HEAD` *excludes* the merged commits and silently under-covers the phase — pass an explicit `--range <charter-first-commit>..HEAD` to span it. `--prepare` prints a warning when it detects completed batches and no explicit range. |
| `--prepare` | off (default action when no other flag) | Run step 1. Mutually exclusive with `--merge-reports`. |
| `--merge-reports` | off | Run step 2. Mutually exclusive with `--prepare`. |
| `--merge-into <PATH>` | — | With `--merge-reports`: append the `external_audit:` array directly into the telemetry YAML at `<PATH>` instead of printing to stdout. If the array already has entries, the CLI refuses unless you pass a new `--round`. |
| `--round <LABEL>` | — | Keep a separate audit round under `.straymark/audits/<CHARTER-ID>/<LABEL>/`, for a Charter audited more than once. The merge adds this round to the telemetry. |
| `--include-audit-artifacts` | off | Embed `.straymark/audits/**` in the diff sent to auditors. Off by default since **cli-3.38.0** — see §Auditor isolation below. Pass only when auditing the audit trail itself is the point. |
| `--path` | `.` | Project directory |

**Deprecated v0 flags (hidden in `--help`):**

- `--calibrate` — emits a warning and exits with error. The v0 calibrate step is replaced by the `/straymark-audit-review` skill, which reconciles N reports inline with filesystem access (no separate paste-based prompt).
- `--finalize` — deprecated alias for `--merge-reports` with backwards-compat behavior. Emits a warning and routes through the new path.

##### Auditor isolation — audit artifacts are excluded from the diff *(cli-3.38.0+)*

`--prepare` embeds the git diff of the audited range in the prompt. Because the flow tells reports and reviews to live under `.straymark/audits/`, a commit that lands them puts **the previous round's reports and consolidated review inside the very diff the next round is asked to audit**. The auditor then reads its siblings' opinions before forming its own — and N reports that inherited one framing are one data point wearing N hats, not N data points. Cross-model convergence is only signal when each auditor reached it independently.

Since **cli-3.38.0** the embedded diff excludes `.straymark/audits/**` by default (a `:(exclude)` pathspec on the `git diff`). Audit reports are never the object of an audit; they are governance byproduct that happens to sit in the tracked tree. When the range does touch them, `--prepare` says so and lists what it dropped:

```text
  ℹ Excluded 2 audit artifact(s) from the embedded diff (prior-round reports/reviews) — auditor isolation preserved.
      .straymark/audits/CHARTER-55/ronda-1/report-gemini-3-pro.md
      .straymark/audits/CHARTER-55/ronda-1/review.md
```

`--include-audit-artifacts` opts back in and warns that this round's convergence is not independent evidence.

> **Why prevention, not detection.** The `/straymark-audit-review` skill has a contamination guard that flags reports showing signs of having read their siblings. That guard stays — but it can only flag a contaminated report, never un-contaminate it, and a flagged report is a wasted audit. A prompt or README rule saying "do not read these" is not isolation either: a model can rationalize prior reports as useful context. The cheapest place to enforce independence is the moment the prompt is built. (Reported by the Sentinel adopter across a 4-round cycle where 1,092 of 1,581 embedded diff lines were prior-round audit prose — issue #372.)

##### Heterogeneity recommendation (not enforced)

The auditor pair should be of **different model families**: one Anthropic + one Google + one OpenAI, in any combination, never two of the same family. Cross-family heterogeneity is what makes convergence on findings high-signal — same-family auditors share blind spots.

v1 supports **N≥2 auditors** (no longer fixed to 2). Operators may opt in to 3 or 4 auditors for high-risk Charters, including specialized models (security-focused, code-review-tuned, etc.). The skill `/straymark-audit-review` iterates over all `report-*.md` files in the audit dir.

The calibrator role moves from a paste-based template (v0) to the in-conversation main agent via the `/straymark-audit-review` skill — its task is definitional (reconcile already-produced verdicts), so heterogeneity from the implementer is NOT required.

##### Canonical layout produced (v1)

```
.straymark/audits/CHARTER-NN/
├── audit-prompt.md                          # resolved by --prepare (single unified prompt)
├── report-claude-sonnet-4-6.md              # written by /straymark-audit-execute in claude-cli
├── report-gemini-2-5-pro.md                 # written by /straymark-audit-execute in agy
├── report-gpt-5-3-codex.md                  # optional 3rd auditor
├── review.md                                # written by /straymark-audit-review (consolidated 7-section analysis)
└── external-audit-pending.yaml              # written by /straymark-audit-review when telemetry doesn't yet exist (Branch B)
```

The directory is namespaced under `.straymark/` to avoid collisions with adopter-defined `audit/` folders. The `<UNIT-TYPE>-<UNIT-ID>` shape leaves room for future audit-unit categories beyond Charter (e.g. `MODULE-payments/`, `RELEASE-v2.0/`) without restructuring.

Adopters can `git add` the entire `.straymark/audits/` directory for a fully version-controlled audit trail, or `.gitignore` it if they prefer the cycle to be ephemeral.

**Example (v1, with the audit-skills wrappers — recommended for IDE-driven workflows):**

```bash
# In the main IDE (Claude Code, Antigravity, Cursor, ...):
> /straymark-audit-prompt CHARTER-05
  → runs `straymark charter audit CHARTER-05 --prepare`
  → writes .straymark/audits/CHARTER-05/audit-prompt.md
  → instructs operator to open auditor CLIs

# In claude-cli (with read access to repo):
> /straymark-audit-execute CHARTER-05
  → reads .straymark/audits/CHARTER-05/audit-prompt.md
  → audits with tool use, citing path:line
  → writes .straymark/audits/CHARTER-05/report-claude-sonnet-4-6.md
  → reminds operator to wait for ALL audits before review

# In agy:
> /straymark-audit-execute CHARTER-05
  → writes .straymark/audits/CHARTER-05/report-gemini-2-5-pro.md

# Back in the main IDE, after ALL audits complete:
> /straymark-audit-review CHARTER-05
  → reads N reports, verifies each finding against code
  → writes .straymark/audits/CHARTER-05/review.md (7-section consolidated)
  → runs `straymark charter audit CHARTER-05 --merge-reports --merge-into <telemetry>`
  → external_audit YAML merged into Charter telemetry
```

**Example (CLI direct, without skills — for CI / batch / non-IDE use):**

```bash
$ straymark charter audit CHARTER-05 --prepare
  PREPARE audit prompt (CHARTER-05)
  ✔ Wrote .straymark/audits/CHARTER-05/audit-prompt.md

  Next:
    1. Open one or more auditor CLIs ... and invoke /straymark-audit-execute CHARTER-05.
    2. Each auditor reads the prompt above and writes report-<model-slug>.md.
    3. When ALL audits complete, run: /straymark-audit-review CHARTER-05

# (operator runs auditors in their CLIs of choice; reports land at canonical paths)

$ straymark charter audit CHARTER-05 --merge-reports \
    --merge-into .straymark/charters/CHARTER-05.telemetry.yaml
  MERGE-REPORTS audit cycle (CHARTER-05)
  ✔ Validated .straymark/audits/CHARTER-05/report-claude-sonnet-4-6.md (5 findings)
  ✔ Validated .straymark/audits/CHARTER-05/report-gemini-2-5-pro.md (4 findings)
  ✔ Validated .straymark/audits/CHARTER-05/report-gpt-5-3-codex.md (3 findings)

  Audit cycle merge complete.

  ✔ Merged external_audit array into .straymark/charters/CHARTER-05.telemetry.yaml

  Run `git diff` on the telemetry file to review the merge before commit.
```

> **Why orchestration-only?** Implementing 3 HTTP clients (OpenAI / Google / Anthropic) is 1-2 weeks + perpetual maintenance when APIs change. v1 audit-skills extend the orchestration-only stance to a second mode (CLI auditor-side with tool use enforcement) where the operator runs their own auditor CLIs and StrayMark's prompts enforce the discipline (`cite path:line of files actually opened`). StrayMark still doesn't manage API keys, doesn't invoke APIs, doesn't maintain HTTP clients.

> **Skill alternative *(fw-4.9.0+)*.** Three skills wrap the CLI for IDE-driven workflows: `/straymark-audit-prompt CHARTER-ID` (calls `--prepare`), `/straymark-audit-execute CHARTER-ID` (runs in auditor CLIs to read the prompt and write a report), and `/straymark-audit-review CHARTER-ID` (consolidates N reports into `review.md` and merges YAML). With these skills the operator never copies/pastes prompts or reports — file exchange happens via the canonical filesystem paths under `.straymark/audits/`. See the [Skills](#skills) section below. The CLI remains the single source of truth — the skills only add UX-inline.

> **Placeholder-aware merge *(fw-4.16.0+, Issue #156).*** From `fw-4.16.0` an interactive `straymark charter close` writes an `external_audit: []` placeholder under `charter_telemetry:`. `--merge-into` now REPLACES that placeholder in place; only a non-empty `external_audit:` array still triggers the re-audit guard (anti-duplicate). Round-trip with the post-close audit cycle (`/straymark-audit-review`) requires no manual YAML editing.

#### `straymark charter refresh-suggest <module> [--threshold N] [--path <dir>]`

*Available since **cli-3.14.0** + **fw-4.16.0**. Operationalizes Pattern 1 of `.straymark/00-governance/CHARTER-CHAIN-EVOLUTION.md` (Issue [#156](https://github.com/StrangeDaysTech/straymark/issues/156)).*

Read-only heuristic recommending a pre-declare SpecKit refresh PR before the next Charter declare for a multi-Charter module. Reads the `.telemetry.yaml` files of closed Charters whose `charter_id` contains the module name (case-insensitive substring), picks the 3 most recent by `closed_at`, computes the rolling mean of `agent_quality.r_n_plus_one_emergent_count`, and compares against a threshold (default 6).

| Argument/Flag | Default | Description |
|---|---|---|
| `<module>` | — | Module name to match (e.g. `commshub` matches `CHARTER-18-commshub-us5-...`). Required. |
| `--threshold N` | `6` | Override the rolling-mean threshold used to trigger the recommendation. **The flag is the only override path in v0.2** — there is no `config.yml` field for this threshold yet (the heuristic is Sentinel-derived; tuning lives at the operator-invocation level until a second adopter validates a project-wide default). |
| `--path <dir>` | `.` | Project directory |

**The exit code is 0** whatever the recommendation: this is informational, never a CI gate. It is 1 only when the command cannot run, for example because StrayMark is not installed. The output is a table of matched Charters (with the 3 in the rolling window highlighted) plus a recommendation: refresh-now, refresh-not-needed, or insufficient-data.

**Example:**

```bash
$ straymark charter refresh-suggest commshub

  Closed Charters matched (window: top 3 by closed_at)

    charter_id                              closed_at      R<N+1>  telemetry
    ----------                              ----------     ------  ---------
  ● CHARTER-18-commshub-us5-cloud-tasks…    2026-05-15          9  18-commshub-us5-….telemetry.yaml
  ● CHARTER-17-commshub-us4-templating      2026-05-10          8  17-commshub-us4-….telemetry.yaml
  ● CHARTER-16-commshub-us3-routing         2026-05-04          7  16-commshub-us3-….telemetry.yaml
    CHARTER-13-commshub-us1-foundation      2026-04-18          5  13-commshub-us1-….telemetry.yaml

  Heuristic
    Chain length (closed Charters in window): 3
    Threshold for rolling mean:               > 6
    Rolling mean of agent_quality.r_n_plus_one_emergent_count: 8.00

  ▶ Recommend a pre-declare SpecKit refresh for `commshub` before the next Charter.
    See .straymark/00-governance/CHARTER-CHAIN-EVOLUTION.md Pattern 1 for mechanics.
    Telemetry slot: `charter_telemetry.pre_declare_refresh` in the next Charter.
```

#### `straymark charter amend <CHARTER-ID> --trigger <kind> --ailog-title <title> [--findings-closed N] [--merge-into <PATH>] [--path <dir>]`

*Available since **cli-3.14.0** + **fw-4.16.0**. Operationalizes Pattern 2 of `.straymark/00-governance/CHARTER-CHAIN-EVOLUTION.md` (Issue [#156](https://github.com/StrangeDaysTech/straymark/issues/156)).*

Scaffold a post-close Batch N.4 amendment for an already-closed Charter when external audit findings, a production incident, or a deferred-implementation gap warrant a bounded code-level fix on the same execute branch (no new Charter, no branch off `main`).

The command does **NOT** touch git. It prepares three artifacts so the operator can commit at their leisure:

1. **A new AILOG stub** under `.straymark/07-ai-audit/agent-logs/AILOG-YYYY-MM-DD-NNN-<slug>.md` with `risk_level: high`, `review_required: true`, and an `amends:` field linking back to the most-recent prior AILOG that mentions the Charter.
2. **A `## Historical correction (YYYY-MM-DD)` subsection** appended to the located prior AILOG, pointing forward to the new id and recording the trigger.
3. **A rendered `post_close_amendment:` YAML block**, printed to stdout for manual paste or merged directly into the Charter's telemetry YAML via `--merge-into`.

| Argument/Flag | Default | Description |
|---|---|---|
| `<CHARTER-ID>` | — | Same resolution rules as `charter status`. The Charter MUST be `status: closed`. |
| `--trigger <kind>` | — | Required. One of `external_audit`, `production_incident`, `deferred_implementation`. |
| `--ailog-title <title>` | — | Required. Drives the slug of the new AILOG filename and its in-body heading. |
| `--findings-closed N` | `0` | Number of audit findings closed by the amendment. Populates the `post_close_amendment.findings_closed` field. |
| `--merge-into <PATH>` | — | Optional. Write the `post_close_amendment:` block directly into the telemetry YAML at `<PATH>` instead of printing it. Refuses to overwrite an already-populated block. |
| `--path <dir>` | `.` | Project directory |

**Bounded-use guard:** the amendment pattern applies only when (a) the fix surface fits in **one cohesive PR** (~< 25 files, no architectural reopen), (b) the Charter's closure criterion is materially unmet by the un-remediated trigger, and (c) the findings are Critical or High (for `external_audit`). Larger fixes warrant a new Charter — the CLI does not enforce these gates, but the doc at `.straymark/00-governance/CHARTER-CHAIN-EVOLUTION.md` Pattern 2 makes them explicit.

**Example:**

```bash
$ straymark charter amend CHARTER-18 \
    --trigger external_audit \
    --findings-closed 5 \
    --ailog-title "post-close DI wiring + retry header" \
    --merge-into .straymark/charters/18-commshub-us5.telemetry.yaml

  ✔ Appended `## Historical correction (2026-05-15)` to .straymark/07-ai-audit/agent-logs/AILOG-2026-05-14-049-original.md
  ✔ Created new AILOG at .straymark/07-ai-audit/agent-logs/AILOG-2026-05-15-050-post-close-di-wiring-retry-header.md
  ✔ Merged `post_close_amendment:` block into .straymark/charters/18-commshub-us5.telemetry.yaml

  Next: review the new AILOG, edit it with concrete details, then commit
  on the original execute branch (do NOT branch off main).
```

---

### `straymark followups <subcommand>` *(cli-3.19.0+)*

Manage the **follow-ups backlog registry** (`.straymark/follow-ups-backlog.md`) — the first-class artifact that aggregates `§Follow-ups` and `R<N> (new, not in Charter)` entries across AILOGs. Schema: `.straymark/schemas/follow-ups-backlog.schema.v1.json` (experimental v1). Convention: `FOLLOW-UPS-BACKLOG-PATTERN.md` and `STRAYMARK.md §16`; shipped agent directives in `AGENT-RULES.md §13`.

Parsing is **lenient**: v0 registries (pre-fw-4.21.0) are read without errors; the first write command (`drift --apply` — even with nothing to extract, cli-3.20.0+ —, `recount`, or `promote`) upgrades them to v1 in place, non-destructively. Frontmatter `total_*` counters are **CLI-owned** — recomputed on every write; never edit them by hand.

- `straymark followups list` — enumerate entries *(cli-3.19.0+)*
- `straymark followups status` — registry pulse / entry detail *(cli-3.19.0+)*
- `straymark followups drift` — sync the registry with AILOGs (native replacement for the deprecated adopter-side `check-followups-drift.sh`) *(cli-3.19.0+)*
- `straymark followups recount` — recompute the CLI-owned counters after a manual-triage session *(cli-3.20.0+)*
- `straymark followups promote` — elevate an entry to a TDE document *(cli-3.19.0+)*
- `straymark followups verify` — re-verify a dated hypothesis's premise at execution time *(cli-3.37.0+)*
- `straymark followups note` — append a dated annotation to an entry's `Notes` *(cli-3.39.0+)*
- `straymark followups set-status` — change an entry's status and recompute the counters in one step *(cli-3.39.0+)*
- `straymark followups new` — create an entry declared **ex-ante**, at Charter-declaration time *(cli-3.39.0+)*
- `straymark followups declare` — declare an entry's work classification (`Work verb` / `Design provenance`, Baton #332) *(cli-3.49.0+)*
- `straymark followups merge-driver` — git merge driver that resolves registry conflicts structurally (#391) *(cli-3.41.0+)*
- `straymark followups install-merge-driver` — wire that driver in this clone *(cli-3.44.0+)*

#### `straymark followups list [--bucket <name>] [--status <s>] [--severity <s>] [--label <tag>] [path]`

Table of entries: FU id, status, severity, bucket, destination, description. Parse warnings (malformed `### FU-` headings) go to stderr without failing the command.

| Flag | Default | Description |
|------|---------|-------------|
| `--bucket <name>` | — | Filter by bucket: `ready`, `time-triggered`, `charter-triggered`, `phase-blocked`, `operational` |
| `--status <s>` | — | Filter by status: `open`, `in-progress`, `suspected-closed`, `closed`, `superseded`, `promoted` |
| `--severity <s>` | — | Filter by severity: `normal`, `blocking` |
| `--label <tag>` | — | Filter by label (case-insensitive exact match on one tag) |

A bucket or status that does not exist gives an empty table, not an error. Check the spelling if you expected results.

```bash
$ straymark followups list --severity blocking
  FU      STATUS  SEV       BUCKET  DEST          DESCRIPTION
  FU-010  open    blocking  ready   mini-charter  Harden staging probe
```

#### `straymark followups status [FU-NNN] [--path <dir>]`

Without an id: the registry pulse — counters **recomputed on the fly** from actual entry statuses (trustworthy even when the file's frontmatter is stale; divergence is flagged), per-bucket open breakdown, blocking and suspected-closed alerts, advisory schema validation. With an id: the entry's full field detail.

#### `straymark followups drift [--apply] [--scan-all] [--range <REV..REV>] [--path <dir>]`

Detect AILOGs whose follow-up content is not yet extracted into the registry. Drift is detected **per follow-up**: every AILOG in the scan is read again and each entry is compared with the registry by its content. Follow-ups added later to an AILOG that was already extracted are found too.

| Flag | Default | Description |
|------|---------|-------------|
| *(default)* | — | Scan AILOGs changed in the working tree or in `origin/main..HEAD` (fallback `origin/master..HEAD`, then `HEAD~1..HEAD` with a warning). Warn + **exit 1** on drift. |
| `--apply` | off | Extract the missing entries into `## Bucket: ready` with auto-numbered `FU-NNN` ids, append the AILOG ids to `fully_extracted_ailogs`, **recompute the counters**, and upgrade v0 registries to v1 in place. Seeds the registry from the framework template when absent. Since cli-3.20.0 the counters are recomputed **even when there is nothing to extract** (#222 Finding 1). Entries whose **title** already exists in the registry are skipped (#391) — ids are positional and renumber on regeneration, so the title is the stable identity; this keeps a declaration that moved section from spawning a duplicate `open` entry that shadows the operator's status. Titles keep code spans and in-word underscores verbatim (`delivery_log`, `COMMSHUB_*`); a bold single-token lead such as a local id (`**FU-SWEEP-006** — …`) is read as a tag, not as the title; and entries whose title ends up being only an id are listed as a warning instead of a clean `✓ Extracted` *(cli-3.49.1+, #433)*. |
| `--scan-all` | off | Sweep every AILOG in the project instead of the git range. |
| `--range <REV..REV>` | — | Explicit git range for the default scan. |

**Anti-noise refinement** (issue #214 Signal 1): bullets whose AILOG text carries an explicit closure marker — `closed in-Charter`, `fixed in batch N`, a backtick-wrapped commit hash, or *(cli-3.20.0+, #222 Finding 2)* a born-resolved idiom (a closure verb `updated`/`corrected`/`remediated`/`resolved`/`fixed`/`closed` followed by `in this PR` / `in this commit`, e.g. `updated atomically in this PR`) — are extracted as **`suspected-closed`** instead of `open`, so already-resolved work stops polluting the `ready` bucket as TBD noise. The operator confirms (→ `closed`) or reopens at the next triage. The canonical idiom vocabulary is documented in `FOLLOW-UPS-BACKLOG-PATTERN.md`.

```bash
$ straymark followups drift --scan-all --apply
✓ Extracted 4 entries from 1 AILOG(s) into `## Bucket: ready`.
  ! 1 extracted as suspected-closed (closure marker in source AILOG) — confirm at the next triage.
  Counters recomputed: 3 open / 1 suspected-closed / 0 promoted (total 4).
```

#### `straymark followups recount [--path <dir>]` *(cli-3.20.0+)*

Recompute the CLI-owned `total_*` counters from actual entry statuses and rewrite the frontmatter — without scanning AILOGs, extracting, or touching entries. The §13-compliant way to reconcile counters after a **manual-triage session** (statuses flipped by hand per the sanctioned Triage/Consumption lifecycle, nothing left to extract or promote — #222 Finding 1, first external adopter). Idempotent: a second run reports the counters as already in sync. Upgrades v0 registries to v1 in place, like every other write command.

```bash
$ straymark followups recount
✓ Counters recomputed: 0 open / 0 suspected-closed / 2 promoted (total 2).
```

#### `straymark followups promote <FU-NNN> [--title <title>] [--premise-verified] [--path <dir>]`

Automate the FU → TDE elevation (`FOLLOW-UPS-BACKLOG-PATTERN.md` §Promotion to TDE): creates the TDE document from the framework template with `promoted_from_followup: FU-NNN` traceability, flips the entry to `Status: promoted` with `Destination`/`Promoted to` pointing at the TDE id, and recomputes the counters. Non-interactive (agent-friendly); the FU description becomes the TDE title unless `--title` overrides it. Prioritization and assignment stay human (`AGENT-RULES.md §3`).

Since **cli-3.37.0** the command surfaces the entry's `Premise` (falling back to `Notes`) with a re-verify reminder — a follow-up is a *dated hypothesis* (§Epistemic status), so re-check its premise against the code before building on it. `--premise-verified` records that you did, stamping `Verified-at: <today>`. The reminder is advisory — promotion proceeds either way.

```bash
$ straymark followups promote FU-010 --premise-verified
✓ FU-010 promoted → TDE-2026-06-04-001
  TDE created: .straymark/06-evolution/technical-debt/TDE-2026-06-04-001-harden-staging-probe.md
  Premise re-verification recorded: Verified-at → 2026-06-04.
```

#### `straymark followups verify [FU-NNN] [--claims] [--premise "..."] [--verified] [--at <YYYY-MM-DD>] [--path <dir>]` *(cli-3.37.0+; `--claims` since cli-3.47.0)*

Re-verify a follow-up's premise **at execution time** and record it. A registry entry is a **dated, decaying hypothesis** (`AIDEC-2026-07-18-001`, from #365): its premise may have been false at capture or gone stale since, and the only real bug is acting on one without re-testing its premise. The registry is a speculative buffer — cheap capture is its value — so verification belongs at the cheap moment (acting on the entry), not at capture. This verb covers the common case of an entry acted on as a chore that never promotes.

| Flag | Default | Description |
|------|---------|-------------|
| `--premise <text>` | — | Record or update the entry's `Premise` (the assumption to re-check). Omitted → the existing premise is surfaced. |
| `--verified` | off | Stamp `Verified-at`, confirming the premise was re-checked against the code. |
| `--at <YYYY-MM-DD>` | today | Verification date. |
| `--claims` *(cli-3.47.0+)* | off | Batch mode (conflicts with the per-entry flags): re-derive the mechanical code claims in `open`/`in-progress` entries against the tree — backticked paths that no longer exist (`CLAIM-PATH-GONE`), backticked symbols absent outside `.straymark/` (`CLAIM-SYMBOL-GONE`), and "no callers / not wired / unused" assertions whose symbol is now mentioned by ≥2 files (`CLAIM-STALE-DEAD`). With an explicit `FU-NNN` the batch filters to that entry. **Warn-first** (#419): findings print, exit code stays 0. |

With no `--premise`/`--verified` it is **read-only** — it surfaces the premise and nudges. Human judgment stays out of the CLI: it surfaces and stamps, it never decides truth. `--claims` is grep-tier by design (no AST, cross-stack): high recall, modest precision — hence warn-first.

```bash
$ straymark followups verify FU-016 --premise "yrs has an independent reference (Yjs)" --verified
✓ FU-016 premise recorded.
✓ FU-016 verified — Verified-at → 2026-06-04.
```

#### `straymark followups note <FU-NNN> "<text>" [--source <ID>] [--path <dir>]` *(cli-3.39.0+)*

Append a dated annotation to an entry's `Notes` in one validated edit. Before this verb (#355), recording that an entry received a *partial* mitigation — without changing its status — meant hand-editing a CLI-parsed file: an edit that can malform the entry and break `list`/`status`/`drift`, with nothing recording when the note was made or what motivated it.

| Flag | Default | Description |
|------|---------|-------------|
| `--source <ID>` | — | The Charter or AILOG that motivated the note (e.g. `CHARTER-04`), recorded alongside the date so the annotation stays attributable. |

`Notes` is a single-line field by parser contract, so annotations **compose** onto the existing value rather than stacking as new bullets.

```bash
$ straymark followups note FU-002 "Part-a shipped (size cap in the codec); part-b deferred." --source CHARTER-04
✓ FU-002 annotated.
  Notes: Extracted 2026-07-20. · [2026-07-26 · CHARTER-04] Part-a shipped (size cap in the codec); part-b deferred.
```

#### `straymark followups set-status <FU-NNN> <status> [--path <dir>]` *(cli-3.39.0+)*

Change an entry's status **and** recompute the CLI-owned counters in the same step. This closes the desync window `recount` exists to clean up after (#355): the two-step it replaces — hand-edit the `Status` bullet, then remember `recount` — desyncs the moment you forget the second half, leaving the counters quietly lying about the backlog.

Valid statuses: `open` · `in-progress` · `suspected-closed` · `closed` · `superseded`. A value outside that vocabulary is **refused**, not written — the parser is lenient, so a typo would not fail: it would silently drop the entry from every counter. `promoted` redirects to `followups promote`, which also writes the TDE that gives the status something to point at.

```bash
$ straymark followups set-status FU-002 closed
✓ FU-002: open → closed
  Counters: 2 open / 0 in-progress / 0 suspected-closed / 1 closed (was 3 / 0 / 0 / 0).
```

#### `straymark followups merge-driver <base> <ours> <theirs>` *(cli-3.41.0+)*

Git merge driver for `.straymark/follow-ups-backlog.md` (#391). The registry is CLI-owned, so every parallel PR that touches follow-ups conflicts on it — and resolving by taking one side and re-running `drift --apply` **silently reverted the other side's closures** (statuses live only in the file, and a re-extraction renumbers ids, so even comparing ids cannot detect the loss). Wired as a merge driver, the conflict disappears: git hands the three file versions to the CLI and the result is written back into `ours`.

The merge is **structural, not textual**: entries are matched across sides **by title** (ids are positional and do not survive regeneration; titles do), and reconciled as follows:

| Situation | Resolution |
|---|---|
| Same entry, different status | The higher-rank status wins (`open` < `in-progress` < `suspected-closed` < `closed`/`superseded`/`promoted`) — a closure made on either side survives. Equal-rank disagreements keep `ours` and are reported on stderr. |
| Entry only in `theirs` | Appended (renumbered if its id collides with an entry in `ours`). |
| Entry deleted by `theirs` | Dropped from `ours` unless `ours` changed its status (modify/delete → kept + reported). |
| `Notes` | `theirs` wins when it is an append-only extension of `ours` (the `followups note` shape). |
| Frontmatter | `fully_extracted_ailogs` unioned, newest `last_scan`, counters recomputed from the merged body. |

Exit code follows git's merge-driver contract: `0` = merged (soft conflicts reported on stderr), nonzero = unresolved (git falls back to marking the file conflicted).

**Setup (once per clone) — `straymark followups install-merge-driver [path]` *(cli-3.44.0+)*:**

```bash
straymark followups install-merge-driver
```

Writes both halves: the `.gitattributes` binding (committable, so teammates inherit it) and `merge.straymark-followups.driver` in the clone's git config. Idempotent; leaves an existing binding or a differently-configured driver untouched and reports it. `straymark init` offers the same thing as a prompt, or takes `--merge-driver` / `--no-merge-driver` for unattended installs.

> **Every clone needs it.** `.git/config` is never committed. A teammate who pulls the `.gitattributes` line without running the command gets a normal text conflict, and resolving it by hand can revert closures. If git says `fatal: custom merge driver straymark-followups lacks command line`, the driver is half configured in `.git/config`: run the command again.

The equivalent by hand:

```bash
echo '.straymark/follow-ups-backlog.md merge=straymark-followups' >> .gitattributes
git config merge.straymark-followups.driver 'straymark followups merge-driver %O %A %B'
```

#### `straymark followups new --title <title> --origin <origin> [--bucket <name>] [--status <s>] [--trigger <t>] [--destination <d>] [--cost <c>] [--work-verb <v> [--design-provenance <p>]] [--premise <p>] [--path <dir>]` *(cli-3.39.0+; declaration flags cli-3.49.0+)*

Create an entry whose origin is a **Charter declaration** (ex-ante), before any execution exists (#360). Both older population paths assume an ex-post origin: `drift --apply` extracts from AILOGs, and a deferral decided *at declaration time* — "the Redis CI job is out of scope; register the coverage gap so it is deferred, not silenced" — precedes any AILOG by design.

The hazard this closes is correctness, not ergonomics. Lacking a creation verb, the reporting adopter forward-referenced `FU-011` in the Charter body with nothing reserving it; since ids are minted `max(existing) + 1` at extraction time, the next unrelated `drift --apply` would hand `FU-011` to a different entry and silently point the Charter's citations at the wrong follow-up. `new` assigns the id atomically and prints it, so by the time the Charter cites it the entry exists.

| Flag | Default | Description |
|------|---------|-------------|
| `--title <title>` | *(required)* | Entry title — the first thing every later reader sees. |
| `--origin <origin>` | *(required)* | The document that decided the deferral, e.g. `"CHARTER-06 §Scope"`. Required because schema v1 requires an origin on every entry. |
| `--bucket <name>` | `charter-triggered` | One of the five canonical buckets. |
| `--status <s>` | `open` | Initial status. |
| `--trigger` / `--destination` / `--cost` | `TBD` | The usual entry fields; unset ones are written as `TBD`, matching the template's convention. |
| `--premise <p>` | — | The load-bearing assumption the entry rests on, so acting on it later is a seconds-long re-check. |
| `--work-verb <v>` *(cli-3.49.0+)* | — | Declared work classification: `design` · `implement` · `audit` · `operate`. Omit to leave the entry undeclared. See `followups declare` below. |
| `--design-provenance <p>` *(cli-3.49.0+)* | — | `new` · `upstream`, only with `--work-verb implement`. |

The entry is written with `Origin-class: ex-ante-planning` and **no `Source-hash`**: there is no AILOG to hash, and inventing one would make a later `drift --apply` believe it had already extracted something it never saw.

```bash
$ straymark followups new --title "Redis CI job deferred" --origin "CHARTER-06 §Scope" --cost S
✓ FU-012 created in bucket `charter-triggered` (open).
  Counters: 3 open / 0 in-progress / 0 suspected-closed (total 3).

  Next: the id is assigned and written — cite FU-012 in the Charter body now, not a reserved guess.
```

#### `straymark followups declare <FU-NNN> --work-verb <v> [--design-provenance <p>] [--path <dir>]` *(cli-3.49.0+)*

Write an existing entry's **declared work classification**: the `Work verb` / `Design provenance` bullets that Baton's cost-aware router reads (#332). Before this verb, nothing could write them. `new` had no flags for them, `note` only appends to `Notes` (which Baton does not read), and `drift --apply` extracts entries without them. An adopter following "never hand-edit an entry" therefore had no supported way to declare a follow-up (#432).

- **Validated vocabulary.** `--work-verb` takes `design` · `implement` · `audit` · `operate`. `--design-provenance` takes `new` · `upstream` and is accepted only with `implement`: it says whether the design being implemented is new or already decided upstream, and `upstream` routes as mechanical work. Invalid input is refused and nothing is written.
- **Written as a unit.** Both bullets are replaced together, where the old ones were or else right after `Cost`, as in the template. Omitting `--design-provenance` **removes** a previous provenance, so a stale one never pairs with a new verb. Re-declaring the same value is a no-op.
- Counters are unaffected, but the write still goes through the same recount path as every other verb.

```bash
$ straymark followups declare FU-012 --work-verb implement --design-provenance new
✓ FU-012: undeclared → implement / new
```

`straymark followups status FU-NNN` shows the declaration. `straymark validate` keeps warning (advisory) on a declared value outside the vocabulary. Since cli-3.49.0 it ignores the registry's commented format example (#431).

> **`note`, `set-status`, `new` and `declare` refuse to write a registry with parse warnings.** A surgical edit against a structure the parser mis-read can corrupt neighbouring entries, so a malformed entry must be fixed first. `recount` remains the escape hatch for a bulk manual-triage session — and the idempotent check that these verbs got the arithmetic right.

---

### `straymark compliance [path] [--standard <name>] [--region <name>] [--all] [--output <format>]`

Check regulatory compliance. By default, evaluates the standards whose region is in `regional_scope` from `.straymark/config.yml` (default `[global, eu]`). Six Chinese frameworks are added when `china` is in `regional_scope`. `--standard`, `--region` and `--all` run what you ask for, whatever the scope.

**Arguments and flags:**

| Argument/Flag | Default | Description |
|---------------|---------|-------------|
| `path` | `.` (current directory) | Target project directory |
| `--standard` | — | Check a specific standard: `eu-ai-act`, `iso-42001`, `nist-ai-rmf`, `china-tc260`, `china-pipl`, `china-gb45438`, `china-cac`, `china-gb45652`, `china-csl` |
| `--region` | — | Run all standards in a region: `global`, `eu`, `china`, or `all` |
| `--all` | — | Check every standard, regardless of `regional_scope` |
| `--output` | `text` | Output format: `text`, `markdown`, or `json` |

Precedence: `--standard` > `--all` > `--region` > the project's `regional_scope`.

**What it checks:**

Global / EU:

- **EU AI Act**: Risk classification, ethical review linkage, DPIA existence, incident reporting
- **ISO/IEC 42001**: Governance policy, risk planning (ETH), operations documentation (AILOG/AIDEC), Annex A coverage
- **NIST AI RMF**: MAP (AILOG), MEASURE (TES), MANAGE (ETH/INC), GOVERN (policy + ADR), GenAI risk coverage (12 NIST 600-1 categories)

China:

- **TC260 v2.0**: TC260RA exists; high/very-high/extremely-severe levels require review; the three grading criteria (scenario × intelligence × scale) are populated
- **PIPL**: PIPIA exists when `pipl_applicable`; documents with sensitive data link to it; cross-border transfer documented; retention ≥ 3 years per Art. 56
- **GB 45438**: AILABEL exists for generative content; both explicit and implicit labeling tracks declared; mandatory metadata fields populated
- **CAC Algorithm Filing**: CACFILE exists when required; explicit `cac_filing_status`; `cac_filing_number` populated when status is `*_approved`
- **GB/T 45652**: SBOM and MCARD declare training-data security compliance
- **CSL 2026**: Every INC has `csl_severity_level`; deadline hours coherent with severity (1h ↔ particularly_serious, 4h ↔ relatively_major); 30-day post-mortem documented for major+ incidents

**Examples:**

```bash
# Default: runs only standards whose region is in regional_scope
$ straymark compliance
  StrayMark Compliance
  /home/user/my-project
  12 document(s) analyzed

  ■ EU AI Act 88%
    ✓ [EU-001] AI systems have EU AI Act risk classification
    ~ [EU-002] High-risk AI systems have ethical review (ETH) linked
    ✓ [EU-003] Data Protection Impact Assessment (DPIA) exists where required
    ✓ [EU-004] Incident reporting compliant with EU AI Act Art. 73

  ■ ISO/IEC 42001 100%
    ✓ [ISO-001] AI Governance Policy exists (Clauses 4-5)
    ...

  ■ NIST AI RMF 90%
    ...
    ~ [NIST-GENAI-001] GenAI risk coverage — NIST AI 600-1 (4/12 categories)

  Overall compliance: 93%

# Run only the six Chinese frameworks
$ straymark compliance --region china
  ■ China TC260 v2.0 50%
    ✓ [TC260-001] At least one TC260 Risk Assessment (TC260RA) is present
    ~ [TC260-002] High / very-high / extremely-severe TC260 levels mandate review
    ✗ [TC260-003] TC260RA documents specify scenario × intelligence × scale

  ■ China PIPL 100%
    ✓ [PIPL-001] PIPIA exists when pipl_applicable is true
    ✓ [PIPL-002] Documents handling sensitive personal info link to a PIPIA
    ✓ [PIPL-003] Cross-border personal info transfer is documented in a PIPIA
    ✓ [PIPL-004] PIPIA retention is ≥ 3 years per PIPL Art. 56

  ■ China GB 45438 ...
  ■ China CAC Algorithm Filing ...
  ■ China GB/T 45652 ...
  ■ China CSL 2026 ...

# A single Chinese framework
$ straymark compliance --standard china-pipl --output json
[{"standard":"ChinaPipl","standard_label":"China PIPL","checks":[...],"score":100.0}]

# Force every standard, ignoring regional_scope
$ straymark compliance --all
```

> **Activation note**: a plain `straymark compliance` evaluates the Chinese frameworks only when `china` is in the scope. Add it in `.straymark/config.yml`:
>
> ```yaml
> regional_scope:
>   - global
>   - eu
>   - china
> ```
>
> Use `--standard china-*` or `--region china` to run them ad-hoc even when not in scope. See the `CHINA-REGULATORY-FRAMEWORK.md` guide installed under `.straymark/00-governance/`.

---

### `straymark metrics [path] [--period <period>] [--output <format>]`

Show governance metrics and documentation statistics.

**Arguments and flags:**

| Argument/Flag | Default | Description |
|---------------|---------|-------------|
| `path` | `.` (current directory) | Target project directory |
| `--period` | `last-30-days` | Time period: `last-7-days`, `last-30-days`, `last-90-days`, or `all` |
| `--output` | `text` | Output format: `text`, `markdown`, or `json` |

**Metrics included:**

- Document count by type within the period
- Review compliance rate: % of `review_required` docs with a recorded `review_outcome` *(since cli-3.50.0; before, it was the status figure below)*
- Recorded outcomes *(cli-3.50.0+)*: how many of those docs carry each `review_outcome`
- The same docs **by status**: % that reached `accepted`/`superseded`
- Risk distribution (low/medium/high/critical)
- Agent activity (documents per agent)
- Trends vs previous period (↑/↓/→)

**Example:**

```bash
$ straymark metrics --period last-30-days
  StrayMark Metrics
  /home/user/my-project
  Period: Last 30 days — 2026-02-25 to 2026-03-27

  Documents by Type
     AILOG   8 ████████
       ETH   3 ███
       ADR   2 ██
       INC   1 █

  Summary
    → Total documents: 14
    → Review compliance: 60% (3/5 with a recorded review outcome)
    → Recorded outcomes: 2 approved, 0 revisions requested, 1 rejected, 2 missing
    → By document status: 80% (4/5 accepted or superseded)

  Risk Distribution
          low 8
       medium 4
         high 2

  Agent Activity
    claude-code 10
    antigravity 4

  Trends
    ↑ Total documents 14 (was 9)
    ↑ Reviews completed (by status) 4 (was 2)
    → High/critical risk 2 (was 2)
    ↑ Reviews with a recorded outcome 3 (was 1)
```

**Reading the review figures** *(cli-3.50.0+, #444)*:

- **The rate counts recorded reviews.** It looks at the latest `review_outcome` in the frontmatter, the closure signal `DOCUMENTATION-POLICY.md` defines and the one `validate --check-pending-reviews` uses. Any of the three outcomes counts, not only `approved`.
- **The status figure answers another question.** A document can be `accepted` with no recorded review: AILOG and AIDEC start as `accepted`. This figure was the headline until cli-3.50.0, so expect the rate to drop on upgrade if reviews were done but not recorded. `straymark approve` records them.
- **The outcomes are a summary of metadata.** They do not verify who signed off. Each document counts once, by its current outcome; earlier rounds kept under `## Approval` are not counted.
- **Nothing to review is not 100%.** When no document in the period requires review, text and Markdown show `N/A — no reviews required`. A `0%` means reviews are required and none is recorded.

**In JSON nothing existing changes.** `review_compliance.reviewed`, `review_compliance.rate` and the "Reviews completed" trend are still the **status** figures. Three things are added:

- `review_compliance.outcomes`: `approved`, `revisions_requested`, `rejected`, `missing` and `unrecognized` (a value outside the three allowed, which does not count as a review). The five add up to `total_requiring_review`.
- `review_compliance.outcome_rate`: the headline rate, or `null` when nothing requires review. **`rate` is still `100.0` in that case**, so check the denominator before showing it.
- A last entry in `trends`, "Reviews with a recorded outcome".

---

### `straymark analyze [path]... [--threshold <N>] [--output <format>] [--top <N>]`

Analyze code complexity using cognitive and cyclomatic metrics powered by [arborist-metrics](https://crates.io/crates/arborist-metrics).

**Arguments and flags:**

| Argument/Flag | Default | Description |
|---------------|---------|-------------|
| `path` | `.` (current directory) | Files or directories to analyze, one or more *(several paths, and single files, since cli-3.51.0)* |
| `--threshold` | `8` (or from config) | Cognitive complexity threshold |
| `--output` | `text` | Output format: `text`, `json`, or `markdown` |
| `--top` | — | Show only top N most complex functions |

**Supported languages:** Rust, Python, JavaScript, TypeScript, Java, Go, C, C++, C#, PHP, Kotlin, Swift

**Paths** *(cli-3.51.0+)*. Files that are not source code are skipped with a warning. A path that does not exist is an error, so leave deleted files out of the list. Before cli-3.51.0, a single file always gave 0 functions, with no warning ([issue #456](https://github.com/StrangeDaysTech/straymark/issues/456)).

**Exit code:** `0` even when functions exceed the threshold. To fail a CI job, read `summary.above_threshold` from the JSON.

**Threshold resolution:** CLI flag → `.straymark/config.yml` → default (8)

**Configuration** (optional, in `.straymark/config.yml`):

```yaml
complexity:
  threshold: 8
```

**Examples:**

```bash
# Analyze current directory
$ straymark analyze

# Custom threshold and top 10
$ straymark analyze --threshold 5 --top 10

# Only what you changed, as JSON
$ straymark analyze $(git diff --name-only --diff-filter=d HEAD) --output json

# Analyze a specific project
$ straymark analyze /path/to/project
```

**Example output:**

```
  StrayMark Analyze
  /home/user/project
  Threshold: cognitive complexity > 8

  Functions exceeding threshold (3 of 42 total)

    FILE                                     FUNCTION                  LINE  COGN  CYCL  SLOC
    src/parser.rs                            parse_expression            42    18    12    45
    src/compiler.rs                          Compiler::emit             128    15     9    38
    src/eval.rs                              evaluate                    67    12     8    29

  Summary
    → Files analyzed: 12
    → Total functions: 42
    → Above threshold: 3 (7.1%)
    → Max cognitive complexity: 18 (src/parser.rs:parse_expression)
    → Average cognitive complexity: 3.8
```

> **Note:** This command works without `straymark init`. It operates on source files, not StrayMark documents. The `analyze` feature can be disabled at compile time with `--no-default-features`.

> **Documentation trigger:** AI agents use `straymark analyze <changed-files> --output json` as the primary method to determine when to create AILOG documents. If `summary.above_threshold > 0` in the JSON output, the agent should create an AILOG. When the CLI is not available, agents fall back to the >20 lines of business logic heuristic.

> **Powered by arborist-metrics:** the cognitive and cyclomatic complexity factors are computed by [`arborist-metrics`](https://github.com/StrangeDaysTech/arborist-metrics/) — our open-source Rust library for multi-language code metrics, developed by StrangeDaysTech S.A.S. de C.V. Also available standalone on [crates.io](https://crates.io/crates/arborist-metrics).

---

### `straymark analyze declared-vs-wired [path] [--profile <name> | --declared-glob … --wired-glob … --declared-pattern … --wired-pattern …] [--show-orphans] [--output <format>]` *(cli-3.18.0+)*

Flag declared symbols that have **no wiring counterpart** on the implementation side — the *"surface declaration without wiring"* anti-pattern, sub-class 5 (client-side IPC/RPC proxy method vs server interface). Crystallized from the LNXDrive N=2 validation (findings [#209](https://github.com/StrangeDaysTech/straymark/issues/209)/[#210](https://github.com/StrangeDaysTech/straymark/issues/210)); see `.straymark/00-governance/POLISH-CHARTER-PATTERN.md`.

It is a **config-driven set difference**, language/IPC-agnostic by construction: you supply a *declared* side and a *wired* side as `(glob, regex)` pairs; the **capture group 1** of each regex is the symbol name. The command reports **D \ W** (declared but not wired) and, with `--show-orphans`, **W \ D** (wired but never declared).

**Arguments and flags:**

| Argument/Flag | Default | Description |
|---------------|---------|-------------|
| `path` | `.` | Target directory |
| `--profile` | — | Named profile from `.straymark/config.yml` (`declared_vs_wired.profiles`). Alternative to the four inline flags. |
| `--declared-glob` | — | Glob (relative to `path`) for files holding declarations (proxy/stub/client). |
| `--wired-glob` | — | Glob (relative to `path`) for files holding implementations (daemon/server interface). |
| `--declared-pattern` | — | Regex over declared files; **capture group 1** = symbol name. |
| `--wired-pattern` | — | Regex over wired files; **capture group 1** = symbol name. |
| `--show-orphans` | off | Also report symbols wired but never declared (`W \ D`). |
| `--output` | `text` | `text`, `json`, or `markdown`. |

You must pass **either** `--profile` **or** all four inline globs/patterns.

**Exit codes:** `0` clean (every declared symbol is wired); `1` at least one declared symbol has no wiring counterpart (a finding) — suitable as a CI gate.

**Configuration** (optional, in `.straymark/config.yml`):

```yaml
declared_vs_wired:
  profiles:
    - name: dbus
      declared_glob: "client/**/*.rs"     # the GTK client's D-Bus proxy
      declared_pattern: "fn (\\w+)"
      wired_glob: "daemon/src/interface.rs" # the daemon's implemented interface
      wired_pattern: "fn (\\w+)"
```

**Examples:**

```bash
# Inline (one-off)
$ straymark analyze declared-vs-wired \
    --declared-glob "client/**/*.rs" --declared-pattern 'fn (\w+)' \
    --wired-glob "daemon/**/*.rs"    --wired-pattern 'fn (\w+)'

# Named profile (committed once), JSON for CI
$ straymark analyze declared-vs-wired --profile dbus --output json
```

**Example output:**

```
  StrayMark Analyze — declared-vs-wired
  /home/user/project
  Profile: dbus   Symbols: 12 declared / 11 wired

  ✗ 1 declared symbol(s) with NO wiring counterpart:
    - complete_auth_with_tokens  (client/src/proxy.rs)

  → a declared surface with no implementation is the "surface declaration
    without wiring" anti-pattern (POLISH-CHARTER-PATTERN.md sub-class 5).
```

> **v0 scope:** this is the mechanically-tractable cross-stack check (sub-class 5). The AST-based variants of sub-classes 1–4 (env-var docs, metric instruments, HTML embeds, public-route markers) and the dynamic runtime checks remain project-local — see the pattern doc's Open questions.

---

### `straymark audit [path] [--from <date>] [--to <date>] [--system <name>] [--output <format>]`

Generate audit trail reports with timeline, traceability map, and compliance summary.

**Arguments and flags:**

| Argument/Flag | Default | Description |
|---------------|---------|-------------|
| `path` | `.` (current directory) | Target project directory |
| `--from` | — | Start date for audit period (YYYY-MM-DD) |
| `--to` | — | End date for audit period (YYYY-MM-DD) |
| `--system` | — | Filter by system/component name (matches tags and title) |
| `--output` | `text` | Output format: `text`, `markdown`, `json`, or `html` |

**Report includes:**

- Chronological timeline of all documents with type, title, agent, and risk level
- Traceability map showing document relationship chains (e.g., REQ → ADR → AILOG → TES)
- Risk distribution (low/medium/high/critical)
- Compliance summary (EU AI Act, ISO 42001, NIST AI RMF scores)

**Output formats:**

| Format | Use case |
|--------|----------|
| `text` | Terminal review (colored, formatted) |
| `markdown` | Include in PRs, wikis, or reports |
| `json` | Integration with external tools |
| `html` | Standalone reports with styled tables and SVG risk chart |

**Examples:**

```bash
# Full audit report
$ straymark audit

# Audit for Q1 2026
$ straymark audit --from 2026-01-01 --to 2026-03-31

# Audit filtered by system
$ straymark audit --system auth-service

# Generate HTML report
$ straymark audit --from 2026-01-01 --to 2026-03-31 --output html > audit-q1.html

# Generate Markdown for a PR
$ straymark audit --output markdown
```

---

### `straymark explore [path]`

Browse and read StrayMark documentation interactively in a terminal UI.

**Arguments:**

| Argument | Default | Description |
|----------|---------|-------------|
| `path` | `.` (current directory) | Target project directory |

**Flags:**

| Flag | Default | Description |
|------|---------|-------------|
| `--lang <code>` | resolved from project (see below) | Display language for the TUI shell and framework governance docs (`en`, `es`, `zh-CN`). Falls back silently to English when a translation is missing. |

**Language resolution order** (since cli-3.5.2):

1. `--lang <code>` flag, when provided
2. `language` field in `.straymark/config.yml`, when the file exists (an explicit value — even `language: en` — is treated as a deliberate user choice)
3. `$LC_ALL` / `$LANG` env vars, mapped to a supported locale (e.g., `zh_CN.UTF-8` → `zh-CN`, `es_MX.UTF-8` → `es`). Traditional Chinese (`zh_TW` / `zh_HK`) and other unsupported locales fall through.
4. `en`

**Features:**

- Two-panel layout: navigation tree + document viewer
- Metadata panel showing status, confidence, risk, tags, and related links
- Markdown rendering with colors, tables, code blocks, and heading indentation
- Navigate between related documents via hyperlinks
- Search by filename, title, tags, or date
- Fullscreen document mode, with `j` / `k` as alternate keys for `↓` / `↑`
- Localization-aware: framework docs (`QUICK-REFERENCE`, `AGENT-RULES`, China regulatory guides, etc.) are served in the language set by `language` in `.straymark/config.yml` or by `--lang`

**Key bindings:**

| Key | Action |
|-----|--------|
| `↑↓` / `j/k` | Navigate / Scroll |
| `Enter` | Expand group / Open document |
| `Tab` | Cycle panels: Navigation → Metadata → Document |
| `f` | Toggle fullscreen document |
| `/` | Search |
| `L` | Cycle display language (`en → es → zh-CN`) |
| `Esc` | Back / Collapse / Clear search |
| `?` | Help popup with all shortcuts |
| `q` | Quit |

**Examples:**

```bash
$ straymark explore                       # uses config.language (defaults to en)
$ straymark explore --lang zh-CN          # browse framework docs in Simplified Chinese
$ straymark explore --lang es             # session override to Spanish
```

> **Note:** The `explore` command requires the `tui` feature (enabled by default). To compile without it: `cargo build --no-default-features`.

---

### `straymark about`

Show version, authorship, and license information.

**Example:**

```bash
$ straymark about
  StrayMark CLI cli-3.50.0
  Framework: fw-4.45.1
  Install: prebuilt binary (GitHub Releases)
  CLI for StrayMark — the cognitive discipline your AI-assisted projects need

  Author:  Strange Days Tech, S.A.S.
  License: MIT
  Repo:    https://github.com/StrangeDaysTech/straymark
  Web:     https://strangedays.tech
```

---

### `straymark architecture <generate|sync|validate>` *(cli-3.25.0+, EXPERIMENTAL)*

Author and maintain the **architecture model** that powers Loom's Architecture Plan view (Spec 002): a semantic `model.yml` (components → file globs + layers + links) paired with a `plan.drawio` blueprint, linked by a stable `component_id` (the BIM "model vs drawing" split). The textual projection over this model is `straymark status --where`; the visual overlay is Loom (A2).

> ⚠️ **EXPERIMENTAL (Loom v0).** The model schema, DrawIO conventions, and command surface may change without a deprecation cycle. All three subcommands operate on `.straymark/architecture/` by default; `--out <dir>` overrides it.

**`straymark architecture generate [path] [--force] [--out <dir>]`** — write a first-draft `model.yml` + `plan.drawio` by mining your codebase structure (one component per source directory, glob `dir/**`) enriched with ADR signal (C4 Mermaid diagrams + "Affected Components" tables improve labels and add links). The miner descends through *container* directories (`internal/`, `src/`, `pkg/`, `lib/`, `app/`, `modules/`, …) so a tree like `internal/modules/<x>` breaks out into real components instead of one blob, and it skips build *scaffolding* (`src/main/java`, `src/main/kotlin`, …) so a Maven/Gradle module is attributed to its module directory rather than collapsing to a single `main` box. Components land in a placeholder `unassigned` layer and the `.straymark` stages 00–09 seed the layer list — you then refine by hand (reassign/rename layers, tighten globs, add links). `--force` overwrites existing artifacts.

> **Tuning the scan for your stack (`config.yml`).** The seed is language- and structure-aware out of the box, but you can extend it for non-default ecosystems via an `architecture:` section in `.straymark/config.yml`. Lists are **additive** — they extend the built-in defaults, never replace them:
>
> ```yaml
> architecture:
>   source_extensions:   [rb, ex, exs, gleam]   # add languages the seed should count
>   container_dirs:      [services, domains]     # extra dirs to descend through
>   scaffolding_prefixes: [src/main/java]        # extra build scaffolding to skip (Maven/Gradle defaults included)
>   excluded_dirs:       [generated]             # extra dirs to skip
> ```
>
> The status overlay itself (glob → file matching) is already language-agnostic; this only shapes the generated seed.

**`straymark architecture sync [path] [--out <dir>] [--apply]`** — **append-only** reconciliation: detect new top-level source directories / ADR components not yet covered by the model and append them to `model.yml` + `plan.drawio`, **never** clobbering human edits or DrawIO geometry. Dry-run by default; `--apply` writes.

**`straymark architecture validate [path] [--out <dir>] [--output <text|json|markdown>]`** — report model↔plan integrity signals: **undrawn** (component with no DrawIO cell), **unmodeled** (a DrawIO cell absent from the model), **empty** (globs match no files on disk). **Exits 1** when any signal is found (CI-gateable). Degrades to glob-coverage-only when `plan.drawio` is absent.

| Subcommand | Key flags | Writes? |
|---|---|---|
| `generate` | `--force`, `--out` | Yes (refuses to overwrite without `--force`) |
| `sync` | `--apply`, `--out` | Only with `--apply` (append-only) |
| `validate` | `--output`, `--out` | No (read-only; exit 1 on any signal) |

**Example:**

```bash
$ straymark architecture generate
✓ Wrote .straymark/architecture/model.yml (4 components, 9 layers)
✓ Wrote .straymark/architecture/plan.drawio
→ Mined 3 ADRs: 2 labels improved, 1 link added.
→ Refine by hand: reassign components from `unassigned` to real layers, then open the plan in DrawIO.

$ straymark architecture validate
✓ Architecture model is consistent (4 components).
```

---

### `straymark loom serve [path] [--port <port>] [--no-open]` *(cli-3.24.0+, EXPERIMENTAL)*

Launch **Loom**, the EXPERIMENTAL knowledge-graph visualization server: a loopback-only, read-only web dashboard that renders the project's StrayMark documents as a live force-directed graph (nodes colored by Louvain community and sized by connectivity; node and corpus-stat panels; server-side metadata/date filters; selecting a node lights up its whole thread of relationships; edits to watched `.md` files update the open browser in under a second).

> ⚠️ **Loom is EXPERIMENTAL (v0).** Its API, CLI surface, and very existence may change or be removed without a deprecation cycle. The `straymark-loom` binary is **not** bundled into the CLI — it is downloaded on demand from the `loom-*` GitHub releases on first use and cached under `~/.straymark/bin/`. Each launch checks GitHub and downloads a newer version if there is one. Offline, it uses the cached one.

**Arguments and flags:**

| Argument/Flag | Default | Description |
|---|---|---|
| `path` | `.` (current directory) | Project directory. Loom watches its `.straymark/` subdirectory if present, otherwise the directory itself |
| `--port` | `7700` | Port on `127.0.0.1` to serve on |
| `--no-open` | off | Do not open the browser automatically |

**Security posture:** binds `127.0.0.1` exclusively (refuses to start otherwise), rejects non-loopback `Host` headers (anti DNS-rebinding), and never writes to the watched directory.

**Example:**

```bash
$ straymark loom serve

  ⚠  LOOM IS EXPERIMENTAL (v0)
     Unstable: API, CLI surface, and on-disk layout may change or be
     removed without a deprecation cycle. Loopback-only. Read-only.

ℹ Downloading Loom 0.7.2 (x86_64-unknown-linux-gnu) — first use is opt-in by download
✔ Loom 0.7.2 cached at ~/.straymark/bin/straymark-loom
loom: watching /project/.straymark (142 docs, 318 links)
loom: serving http://127.0.0.1:7700
```

---

## Skills

StrayMark ships a set of skills (slash commands) for use inside an AI assistant (Claude Code, Antigravity CLI, Codex CLI, Qoder, Qwen Code, Cursor, generic agent runtimes). Each skill is installed in 5 parallel forms during `straymark init`:

- `.claude/skills/<skill>/SKILL.md` (Claude — frontmatter with `allowed-tools`)
- `.codex/skills/<skill>/SKILL.md` *(fw-4.19.0+)* (Codex — minimal frontmatter, only `name`+`description`; generated from the Claude variant)
- `.qoder/skills/<skill>/SKILL.md` (Qoder — same full frontmatter as the Claude variant)
- `.qwen/skills/<skill>/SKILL.md` *(fw-4.41.0+)* (Qwen Code — same full frontmatter as the Claude variant)
- `.agent/skills/<skill>/SKILL.md` *(fw-4.42.0+)* (Antigravity CLI `agy` — minimal frontmatter, generated from the Claude variant; `.agent/` is one of Antigravity's workspace customization roots)

Claude, Antigravity, Qoder and Qwen Code all discover skills directly from the project tree. **Codex is the exception: it reads skills only from `~/.codex/skills/` (user-level)** — run `straymark install-skills --agent codex` once after `straymark init` (and after every framework update) to populate that directory from `.codex/skills/`. For Qoder and Qwen Code the equivalent command (`--agent qoder`, `--agent qwen`) is optional: it copies the skills to `~/.qoder/skills/` or `~/.qwen/skills/` so they are available outside this project too.

| Skill | Purpose | Files produced |
|---|---|---|
| `/straymark-status` | Check documentation compliance for recent changes. | none (read-only) |
| `/straymark-new` | Create any document type interactively. Suggests best fit from context. | `.straymark/<type-dir>/<TYPE>-YYYY-MM-DD-NNN-*.md` |
| `/straymark-ailog` | Quick AILOG creation shortcut. | `.straymark/07-ai-audit/agent-logs/AILOG-*.md` |
| `/straymark-aidec` | Quick AIDEC creation shortcut. | `.straymark/07-ai-audit/decisions/AIDEC-*.md` |
| `/straymark-adr` | Quick ADR creation shortcut. | `.straymark/02-design/decisions/ADR-*.md` |
| `/straymark-mcard` | Interactive Model Card creation flow. | `.straymark/09-ai-models/MCARD-*.md` |
| `/straymark-sec` | Interactive SEC (security assessment) flow. | `.straymark/08-security/SEC-*.md` |
| `/straymark-charter-new` *(fw-4.12.0+)* | Scaffold a Charter — declarative ex-ante work unit. Wraps `straymark charter new` (slug derivation, sequential numbering, template substitution); the skill drives origin/effort selection and the reconnaissance-before-declaration discipline. | `.straymark/charters/NN-slug.md` |
| `/straymark-followups` *(fw-4.22.0+)* | Maintain the follow-ups backlog registry (`AGENT-RULES.md §13`): session-start "what's pending?" answered from the canonical registry, pre-commit `followups drift --apply` riding the same commit as the AILOG, post-Charter-close triage and operator-gated `promote`. Thin wrapper over `straymark followups` — never edits CLI-owned counters. | none directly (writes go through `straymark followups drift --apply` / `promote` → `.straymark/follow-ups-backlog.md`, TDE on promote) |
| `/straymark-audit-prompt CHARTER-ID` *(fw-4.9.0+)* | Generate the unified audit prompt for a Charter at the canonical path. Wraps `straymark charter audit --prepare`. The operator then opens N auditor CLIs in the same repo and invokes `/straymark-audit-execute` in each — no copy/paste. | `.straymark/audits/<CHARTER-ID>/audit-prompt.md` |
| `/straymark-audit-execute [CHARTER-ID]` *(fw-4.9.0+)* | **Run inside an auditor-side CLI** (agy, claude-cli, copilot-cli, codex-cli, ...). Reads the prepared prompt from disk, audits with tool use citing `path:line`, writes a report keyed on the auditor's model id. CHARTER-ID argument is optional — auto-discovers prompts that don't yet have a report from this model. | `.straymark/audits/<CHARTER-ID>/report-<sluggified-model-id>.md` |
| `/straymark-audit-review CHARTER-ID` *(fw-4.9.0+)* | Counterpart to `/straymark-audit-prompt`. Reads N reports under `.straymark/audits/<CHARTER-ID>/`, verifies each finding against actual code (Explore agents in parallel), produces a consolidated `review.md` in seven sections (Executive summary, Scope, Per-auditor evaluation, Remediation plan P0-P4, Discarded findings, Auditor ratings, Credit), and runs `straymark charter audit --merge-reports --merge-into` to append `external_audit:` into the Charter telemetry. If the telemetry doesn't yet exist (Charter not yet closed), writes `external-audit-pending.yaml` as a record. Close the Charter and then merge. | `.straymark/audits/<CHARTER-ID>/review.md`, `external_audit:` array merged into telemetry (or pending YAML) |
| `/straymark-architecture` *(fw-4.29.0+, EXPERIMENTAL)* | Generate the architecture model and refine it with you: layers, links, drawing and validation. | `.straymark/architecture/model.yml`, `plan.drawio` |
| `/straymark-architecture-sync` *(fw-4.29.0+, EXPERIMENTAL)* | Add new source folders and ADR components to the model without touching your edits. | same files |
| `/straymark-loom` *(fw-4.29.0+, EXPERIMENTAL)* | Start, stop or check the Loom server from the agent. | none |

### Skill vs CLI

The three audit skills are **wrappers** around the CLI commands and discipline. The canonical paths under `.straymark/audits/`, the unified prompt template, the schema validation, and the `external_audit` shape all live in the CLI + framework — the skills handle the UX-inline part: dispatching the operator across the audit cycle without manual file management. **Operators never copy/paste prompts or reports** — the skills exchange artifacts via the canonical filesystem paths.

Adopters using StrayMark without an AI assistant in the loop can drive the same workflow directly via `straymark charter audit` (`--prepare` / `--merge-reports [--merge-into <path>]`). The audit prompt at `.straymark/audits/<id>/audit-prompt.md` works equally well pasted into a chat-based LLM if no auditor-side CLI is available — the skill just automates the file exchange.

### Audit checkpoint *(fw-4.8.0+)*

`.straymark/00-governance/AGENT-RULES.md` §12 codifies a workflow checkpoint where the agent proactively offers the audit at one specific moment — when the Charter implementation is done, drift is clean, and `charter close` has not yet been invoked. The recommendation is YES/NO based on heuristics (security surface, new components, AILOG risks, complexity). External audit is **fully optional**; the checkpoint is **soft** — never blocks `charter close`, never enforced (permanent v0+v1 design decision).

---

## Environment Variables

| Variable | Description |
|----------|-------------|
| `GITHUB_TOKEN` | GitHub personal access token for authenticated API requests. Useful to avoid rate limits when downloading releases. |
| `CODEX_HOME`, `QODER_CONFIG_DIR`, `QWEN_HOME` | Home folder of Codex, Qoder and Qwen Code. `install-skills` and `validate --agent` use them. |
| `LC_ALL`, `LANG` | Language of `explore` when neither `--lang` nor `config.yml` sets one. |

---

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Success |
| `1` | The command failed, or a check found problems |
| `2` | Wrong arguments |

Failures are printed to stderr. The findings of `validate`, `charter drift` and the other checks go to stdout, because they are the result.

**These commands exit 1 when they find something**, so they work as CI gates: `validate` (errors, not warnings), `charter drift`, `followups drift`, `analyze declared-vs-wired` and `architecture validate`.

**These exit 0 even where you might expect a failure:**

- `status`, `validate`, `metrics`, `compliance` and `audit` in a project without StrayMark. They print "StrayMark is not installed".
- `compliance` with a low score, and `analyze` with functions above the threshold.
- `update` when one of the two updates fails.
