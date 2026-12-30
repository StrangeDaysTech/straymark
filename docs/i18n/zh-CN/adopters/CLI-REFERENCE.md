# StrayMark CLI 参考手册

**`straymark` 命令行工具的完整参考。**


---

## 目录

1. [安装](#安装)
2. [版本管理](#版本管理)
3. [命令](#命令) — init, update, remove, status, repair, install-skills, validate, approve, new, charter, followups, compliance, metrics, analyze, audit, explore, about, architecture, loom
4. [Skills](#skills)
5. [环境变量](#环境变量)
6. [退出码](#退出码)

---

## 安装

使用以下方法之一安装 StrayMark CLI。完整安装说明参见 [README](https://github.com/StrangeDaysTech/straymark/blob/main/docs/i18n/zh-CN/README.md#快速开始)。

**快速安装（预编译二进制文件）：**

```bash
# Linux / macOS
curl -fsSL https://raw.githubusercontent.com/StrangeDaysTech/straymark/main/install.sh | sh
```

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/StrangeDaysTech/straymark/main/install.ps1 | iex
```

**从源码安装：**

```bash
cargo install straymark-cli
```

---

## 版本管理

StrayMark 为每个组件使用**独立的版本标签**：

| 组件 | 标签前缀 | 示例 | 包含内容 |
|------|----------|------|----------|
| Framework | `fw-` | `fw-4.45.1` | 模板（12 种类型 + 4 种中国专属类型）、治理文档、指令、Charter 模板 + schema |
| CLI | `cli-` | `cli-3.50.0` | `straymark` 二进制文件 |
| Loom（实验性） | `loom-` | `loom-0.7.2` | `straymark-loom` 可视化服务器，由 `straymark loom serve` 按需下载 |

Framework 和 CLI 独立发布。Framework 更新不需要 CLI 更新，反之亦然。

**检查已安装的版本：**

```bash
straymark about    # 显示 CLI 版本 + Framework 版本（如已安装）
straymark status   # 显示完整的安装状态，包括版本
```

---

## 命令

### `straymark init [path] [--hooks] [--merge-driver | --no-merge-driver]`

在项目目录中初始化 StrayMark。

**参数和标志：**

| 参数/标志 | 默认值 | 描述 |
|-----------|--------|------|
| `path` | `.`（当前目录） | 目标项目目录 |
| `--hooks` *(cli-3.7.0+)* | off | 在 init 后将框架的 pre-PR 钩子（`.straymark/hooks/pre-pr.sh`）安装为 `.git/hooks/pre-push`。每次 push 之前自动运行 `straymark charter drift`。Opt-in，遵循原则 #6（认知纪律 > 原始生产力）。如果已存在 `pre-push` 钩子则拒绝覆盖。在 git 仓库之外会发出警告，不安装任何内容。 |
| `--merge-driver` *(cli-3.44.0+)* | 询问 | 不询问，直接接入 [follow-ups merge driver](#straymark-followups-merge-driver-base-ours-theirs-cli-3410)。不带此标志时，交互式终端会询问，其他情况下跳过。 |
| `--no-merge-driver` *(cli-3.44.0+)* | off | 从不询问 merge driver。用于脚本化安装。 |

**功能：**

1. 从 GitHub 下载最新的 Framework 版本（`fw-*`）
2. 创建 `.straymark/` 目录结构
3. 创建包含治理规则的 `STRAYMARK.md`
4. 配置 AI Agent 指令文件（`AGENTS.md`、`CLAUDE.md`、`GEMINI.md`、`QWEN.md`、`.cursorrules` 等）
5. 复制 Agent skills 和 CI 工作流（`.github/workflows/docs-validation.yml`）
6. *(`--hooks`)* 安装 pre-PR 钩子

**示例：**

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

最后那条命令不包含 Agent 文件。如果你的团队共享这些文件，请同时添加 `AGENTS.md`、`CLAUDE.md` 和 skills 目录。

---

### `straymark update [--method <auto|github|cargo>]`

将 Framework 和 CLI **同时**更新到最新版本。等同于依次运行 `update-framework` 和 `update-cli`。

如果当前目录中不存在 `.straymark/`，Framework 更新将被跳过并显示警告。

`--method` 作用于 CLI 那一半，与 `update-cli` 中相同。

**退出码：** 即使两项更新中有一项失败也为 `0`；失败以警告形式打印。在脚本中，请分别运行 `update-framework` 和 `update-cli`，并逐一检查。

---

### `straymark update-framework`

仅更新 Framework 文件。在 GitHub 上查找最新的 `fw-*` 版本。

**你编辑过的文件。** 对于 `.straymark/` 中或 `STRAYMARK.md` 里自安装后被你修改过的每个框架文件，该命令会询问如何处理：

| 选项 | 结果 |
|---|---|
| Keep my version *（默认）* | 保留你的文件。最终报告会列出它 |
| Use new version | 用发布版本的文件替换你的文件 |
| Backup mine + use new | 你的文件保存为 `*.md.bak`，并安装发布版本的文件 |

该询问需要交互式终端。在 CI 中，命令遇到第一个被编辑过的文件时会报错并停止。

**不会询问的内容：** Agent skills 和 `.github/workflows/docs-validation.yml` 会被直接替换。你自己的 skills 请使用不以 `straymark-` 开头的名称。

**Agent 文件**（`CLAUDE.md`、`AGENTS.md` 等）。StrayMark 标记之间的内容块总会更新。自 cli-3.51.0 起，只要没有人编辑过，内容块周围的规则也会更新。如果你编辑过某个文件，内容块之外的所有内容都保持原样。

> **从较早的 CLI 升级？** 请先运行 `straymark update-cli`，再运行 `straymark update-framework`。`straymark update` 的顺序相反，因此旧 CLI 会让这些规则保持原样。

**示例：**

```bash
$ straymark update-framework
→ Current version: fw-4.45.1
→ Checking for updates...
  Latest version: fw-4.45.1
✓ Framework is already at the latest version (fw-4.45.1)
```

---

### `straymark update-cli`

自动更新 `straymark` 二进制文件。自动检测安装方式并使用相应的更新机制：

- **预编译二进制文件**（通过 `install.sh` / `install.ps1` 安装）：从 GitHub Releases 下载最新二进制文件
- **Cargo**（通过 `cargo install` 安装）：请求确认，然后运行 `cargo install --force straymark-cli`

使用 `--method` 覆盖自动检测：`--method=github` 或 `--method=cargo`。

---

### `straymark remove [--full]`

从当前项目中移除 StrayMark。

**标志：**

| 标志 | 描述 |
|------|------|
| `--full` | 同时删除 `.straymark/` 中的文档。会请求两次确认，因此需要交互式终端。 |

**不带 `--full`** *（自 cli-3.51.0 起的行为）*，仅删除 StrayMark 安装的内容：框架文件、skills、`docs-validation.yml`，以及 Agent 文件（`CLAUDE.md`、`AGENTS.md` 等）。其余内容全部保留并列出：你的文档、Charter、审计、follow-up，以及你自己的任何 skill。

- **你编辑过的框架文件也会被删除。** 如果想保留这些修改，请先提交或复制它们。
- **含有你自己内容的 Agent 文件会保留。** 只移除 StrayMark 标记之间的内容块。如果其余部分仍提到 StrayMark，命令会列出该文件：请删除你不再需要的规则，因为你的 AI Agent 仍会读取它们。

> **在 cli-3.51.0 之前**，`remove` 会整个删除某些目录。你自己的 skills、治理例外，以及你添加到 `03-implementation/` 的指南会随之被删除（[issue #454](https://github.com/StrangeDaysTech/straymark/issues/454)）。运行该命令之前请先更新 CLI。

**示例：**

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

显示安装状态和文档统计。

**参数：**

| 参数 | 默认值 | 描述 |
|------|--------|------|
| `path` | `.`（当前目录） | 目标项目目录 |

**输出包含：**

- 项目路径
- Framework 版本
- CLI 版本
- 配置的语言
- 目录结构完整性
- 文档统计：12 种核心类型各自的数量。4 种中国专属类型不计入
- Charter 与 follow-up：简短摘要；如果还没有，则提示如何开始

**示例：**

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

#### `straymark status --where [path] [--out <dir>]` *(cli-3.25.0+，实验性)*

Loom 架构计划视图的文本版**"你在这里"**伴侣（仪表板的终端那一半）。加载 `architecture/model.yml`，并从你实时的治理信号中投影出每个组件的状态，因此你无需打开浏览器即可回答*"我们到哪儿了？"*。

> ⚠️ **实验性（Loom v0）。** 需要一个 `architecture/model.yml`（参见 `straymark architecture generate`）。输出形态可能在没有弃用周期的情况下更改。

| 标志 | 默认值 | 描述 |
|---|---|---|
| `--where` | 关 | 将 `status` 切换到架构投影视图 |
| `--out <dir>` | `.straymark/architecture` | 存放 `model.yml` 的目录（指向别处可投影保存在 `.straymark/` 之外的模型） |

每个组件都会被标记一个或多个状态，纯粹从治理派生（无需新的 frontmatter）：

- **`active`**——某个 `in-progress` 的 Charter 声明了匹配该组件的文件（← *你在这里*）；
- **`in-progress`**——在一个活跃组件中，已被改动的声明文件（声明 ∩ git 已修改）；
- **`implemented`**——某个已关闭的 Charter（及其 AILOG）触及了该组件；
- **`has-debt`**——某个开放的 `TDE` 与该组件相关；
- **`uncharted`**——磁盘上没有任何 Charter 或文档引用的文件。

该视图以一段**"我们到哪儿了"摘要**结尾：活跃的 Charter、声明与已修改的进度、近期的 AILOG，以及开放的债务。按构造，`active`/`implemented` 标志与 `straymark charter list --status in-progress`/`--status closed` + `charter drift` 一致（共享同一个投影）。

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

通过恢复缺失的目录和 Framework 文件来修复损坏的 StrayMark 安装。

**参数：**

| 参数 | 默认值 | 描述 |
|------|--------|------|
| `path` | `.`（当前目录） | 目标项目目录 |

**功能：**

1. 创建缺失的目录
2. 如果缺少框架文件，下载**最新**的 Framework 版本并恢复它们。自 cli-3.51.0 起也能发现单个缺失的文件；此前，只有当整个目录缺失时才会恢复其中的文件
3. 恢复每个缺失的 Agent 文件（`CLAUDE.md`、`AGENTS.md` 等）。自 cli-3.51.0 起，当 StrayMark 标记损坏时也会重写其内容块，并保留文件的其余部分
4. 仅更新已恢复文件的校验和，因此 `update-framework` 仍会询问你编辑过的文件 *(cli-3.51.0+)*

它不会触碰你的文档，也不会触碰已存在的框架文件。如果要撤销你对某个框架文件的修改，请删除该文件并运行 `repair`。

如果你的项目使用较旧的 Framework 版本，恢复的文件会比其余文件更新。运行 `update-framework` 可让所有文件回到同一版本。

**示例：**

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

将 StrayMark skills 安装到 AI Agent 的**用户级** skills 目录。`--agent codex` 将 `<path>/.codex/skills/` 中的每个 `straymark-*` skill（由 `straymark init` 或 `straymark update` 生成）复制到 `$CODEX_HOME/skills/`（若未设置 `CODEX_HOME` 则使用 `$HOME/.codex/skills/`）。`--agent qoder` 同理，从 `<path>/.qoder/skills/` 复制到 `$QODER_CONFIG_DIR/skills/`（若未设置 `QODER_CONFIG_DIR` 则使用 `$HOME/.qoder/skills/`）。`--agent qwen` *(cli-3.42.0+)* 同理，从 `<path>/.qwen/skills/` 复制到 `$QWEN_HOME/skills/`（若未设置 `QWEN_HOME` 则使用 `$HOME/.qwen/skills/`）——即 Qwen Code 自身 `Storage.getGlobalQwenDir()` 解析出的目录。

**仅 Codex 必须执行此步骤。** Qoder 和 Qwen Code 同样会解析项目级 skills 目录（`<project>/.qoder/skills/`、`<project>/.qwen/skills/`），因此对这两者而言，用户级安装只是便利：它让 StrayMark skills 在所有项目中可用，而不限于安装了框架的项目。

对于 `--agent claude` 和 `--agent agy`，命令会打印说明性错误并退出：这些 Agent 仅从项目树读取 skills（`.claude/skills/`、`.agent/skills/`），因此不支持用户级安装。

**参数和标志：**

| 参数/标志 | 默认值 | 描述 |
|---|---|---|
| `--agent` | 必填 | `codex`、`qoder`、`qwen`、`claude` 或 `agy` 之一。仅 `codex`、`qoder` 和 `qwen` 执行工作；其他选项打印说明后退出。 |
| `--path` | `.` | 源 `.codex/skills/`（或 `.qoder/skills/`、`.qwen/skills/`）所在的项目目录。 |
| `--dry-run` | off | 只打印将要安装的内容，不写入任何文件。 |
| `--symlink` | off | 对每个 skill 使用符号链接代替复制（仅 Unix；适合迭代 skill 内容的框架开发者）。 |

**示例：**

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

重新运行该命令会替换目标位置中所有同名的 skill。它会复制在源目录中找到的**每一个**文件夹，因此你放在 `<path>/.codex/skills/` 中的自有 skill 也会被安装。目标位置中的其他 skill（例如 Codex 的 `.system/` 包）不会被触动。

---

### `straymark validate [path] [--fix] [--staged] [--commit-msg <FILE>] [--agent <codex|qoder|qwen>] [--include-charters] [--check-pending-reviews [--max-pending-days N]]`

验证 StrayMark 文档的合规性和正确性。

**参数和标志：**

| 参数/标志 | 默认值 | 描述 |
|-----------|--------|------|
| `path` | `.`（当前目录） | 目标项目目录 |
| `--fix` | — | 自动修复简单问题（例如为高风险文档添加缺失的 `review_required: true`）。与 `--staged` 一起使用时被忽略 |
| `--staged` | — | 仅验证已暂存（git add）的文件。适合 pre-commit 钩子。`--fix`、`--include-charters` 和 `--check-pending-reviews` 与它一起使用时不起作用 |
| `--commit-msg <FILE>` *(cli-3.46.0+)* | — | 校验提交信息文件中的 id 形引用（而非文档）：每个 `AILOG-*` / `FU-*` / `CHARTER-*`（等）token 必须能解析到 `.straymark/` 中的文档、Charter 或 follow-up，否则退出码为 1（`COMMIT-REF-001`）。面向 `commit-msg` 钩子设计，正如 `--staged` 面向 pre-commit——`straymark validate --commit-msg "$1"`。自首日即阻断：id 形态由框架拥有，无法解析的 token 是幽灵引用，而非风格差异（#419）。 |
| `--agent` *(cli-3.16.0+)* | — | 切换到面向 Agent 的模式，检查用户级 skills 安装而非项目文档。取值为 `codex`、`qoder`、`qwen` 之一 *（后两者自 cli-3.42.0 起）*——校验 `~/.codex/skills/straymark-*`、`~/.qoder/skills/straymark-*` 或 `~/.qwen/skills/straymark-*` 是否存在、YAML frontmatter 是否可解析，以及必需的 `name`/`description`。对 `codex` 还会标记 `allowed-tools` 等 Claude 专用键（出现这些键意味着有人误从 `.claude/` 复制了 skills）；Qoder 和 Qwen Code 解析完整的 Claude frontmatter，因此其中出现 `allowed-tools` 属于预期。 |
| `--include-charters` | — | 同时根据 Charter JSON Schema 和引用完整性（来源 AILOG ID 可解析、来源 spec 路径存在）验证 `.straymark/charters/` 中的 Charter。包含 **`CHARTER-FILES-EXIST`** *(cli-3.17.0+)*：当 `## Files to modify` 中某行所指路径在磁盘上不存在且未标记为“New”时发出警告——捕获基于假设的、未读代码所撰写的 Charter（发现 #210）。还包含 **`CHARTER-FILES-ROW`** *(cli-3.50.0+)*：当一个表格单元格写了多个路径时发出警告并给出行号，因为只有第一个会被检查（#443）。两者都仅为警告，且不同于 `charter drift`（后者比较声明的文件与 git 修改的文件）。Opt-in，因此尚未使用 Charter 模式的项目不受影响。 |
| `--check-pending-reviews` *(cli-3.7.0+)* | off | 列出所有 `review_required: true` 且没有 `review_outcome`、早于 `--max-pending-days` 天数的文档。**仅警告**——永不影响 validate 的退出码；适合用于 CI 仪表板上的审批积压视图。 |
| `--max-pending-days` *(cli-3.7.0+)* | `14` | `--check-pending-reviews` 的天数阈值 |

**检查项目：**

- 命名规范（`TYPE-YYYY-MM-DD-NNN-description.md`）
- 必需的元数据字段（id、title、status、created、agent、confidence、review_required、risk_level）
- 跨字段一致性（例如高风险必须有 review_required）
- 类型特定字段（例如 INC 需要 `severity`）
- 敏感信息检测（API 密钥、密码）
- 关联文档存在性（`REF-001`）。**自 cli-3.46.0 起为错误**（#419）：无法解析的 `related:` 引用会导致验证失败——它是幽灵引用，而非风格问题。
- 文档正文中未解析的 id 引用（`REF-003`，*cli-3.46.0+，#419*）：扫描带日期文档的正文——以及在 `--include-charters` 下的 Charter 正文——查找无法解析到任何文档、Charter 或 follow-up 的 id 形 token（`AILOG-YYYY-MM-DD-NNN`、`FU-NNN`、`CHARTER-NN` 等）。**警告优先**：遗留内容和有意为之的幽灵引用（测试 fixture、示例）会触发该规则，因此在采用者测得基线之前仅作提示。AILOG 正文中的 FU token 豁免——该类别由 `FOLLOWUP-UNTRACKED-ID` 负责。
- 未登记的 follow-up id *(cli-3.41.0+，#392)*：AILOG 的正文在其自身的 `## Follow-ups` 章节之外——即提取器看不见的地方——提及 `FU-NNN` / `FU-NNN-NNN` id，且该 id **在注册表中任何位置都未出现**，则产生 `FOLLOWUP-UNTRACKED-ID` 警告。判定标准是“提取器是否有可能看见它”，因此以下三种情形保持静默 *(cli-3.41.1+)*：注册表已登记为条目的 id；注册表以其他任何形式提及的 id——条目标题中的作者 id 别名（`### FU-335 — FU-058-022 — …`）、`Notes` 中的回指、经分诊关闭并移除的条目；以及文档在自身 `## Follow-ups` 中声明的 id，无论正文提及出现在何处。**仅警告**；项目没有注册表时完全跳过。
- 声明式工作分类 *(fw-4.38.0+，Baton #332)*：Charter 中的 `work_verb` 与 `design_provenance`（需 `--include-charters`），以及 follow-up 中的 `Work verb` 与 `Design provenance`，会对照词汇表检查：`design | implement | audit | operate` 与 `new | upstream`。**仅警告**：词汇表之外的值从不阻塞，缺失的字段不产生任何报告。

当 `regional_scope` 包含 `china` 时，启用十二条额外规则（`CROSS-004` 至 `CROSS-011`、`TYPE-003` 至 `TYPE-006`），涵盖 TC260 审查升级、带 `pipl_sensitive_data: true` 的文档的 PIPIA 关联、CACFILE / AILABEL 交叉引用、CSL 严重程度与时限的一致性，以及 PIPIA 三年留存。未将 `china` 纳入范围时，这些规则被跳过。

**按 id 列出的规则。** 错误使命令以 1 退出；警告不会。

| 规则 | 级别 | 报告内容 |
|---|---|---|
| `PARSE-001` | 错误 | frontmatter 无法读取 |
| `NAMING-001` | 错误 | 文件名不符合 `TYPE-YYYY-MM-DD-NNN-description.md` |
| `NAMING-002`、`NAMING-003` | 警告 | 缺少描述，或描述包含小写字母、数字和连字符以外的字符。自 cli-3.51.0 起接受任何文字体系的字母 |
| `META-001` | 错误 | 缺少必需字段 |
| `META-002` | 错误 | `id` 与文件名开头不一致 |
| `META-003` | 错误 | `status`、`risk_level` 或 `confidence` 的值无效 |
| `META-004` | 警告 | `created` 与文件名中的日期不一致 |
| `CROSS-001`、`CROSS-002`、`CROSS-003` | 错误 | 高或严重风险、`eu_ai_act_risk: high`，或 SEC、MCARD、DPIA 文档缺少 `review_required: true` |
| `TYPE-001` | 错误 | INC 没有 `severity` |
| `TYPE-002` | 警告 | 涉及数据隐私的 ETH 没有 `gdpr_legal_basis` |
| `REF-001` | 错误 | `related` 中的某个 id 不存在 |
| `REF-002`、`REF-003` | 警告 | 文档没有任何关联，或其正文引用了不存在的 id |
| `SEC-001` | 错误或警告 | 可能的机密信息。看起来像文档说明时为警告 |
| `OBS-001` | 警告 | 带 `observabilidad` 标签，但正文未提及埋点 |
| `GUARD-001` | 警告 | 带 `trigger:` 的 AILOG 没有说明如何防止问题再次发生 |
| `FOLLOWUP-DUPLICATE-ID` | 错误 | 注册表中的两个条目共用同一个 id |
| `FOLLOWUP-UNTRACKED-ID`、`FOLLOWUP-WORK-VERB`、`FOLLOWUP-DESIGN-PROVENANCE` | 警告 | 注册表不认识的 id，或词汇表之外的值 |
| `host-marker-health` | 警告 | `CLAUDE.md`、`AGENTS.md` 或其他 Agent 文件中的 StrayMark 标记已损坏。`repair` 可修复它们 *(cli-3.51.0+)* |
| `REVIEW-PENDING` | 警告 | 仅在使用 `--check-pending-reviews` 时 |
| `CHARTER-*`、`TELEMETRY-*` | 错误或警告 | 仅在使用 `--include-charters` 时 |

**示例：**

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

*自 **cli-3.7.0** + **fw-4.6.0** 起可用。`--quiet` 与高风险警告于 cli-3.8.0 加入。*

在带 `review_required: true` 的文档上记录正式的人工审批。在一次原子编辑中写入三个审批 frontmatter 字段（`reviewed_by`、`reviewed_at`、`review_outcome`）**并**追加规范的 `## Approval` 正文章节。实现 `DOCUMENTATION-POLICY.md §3.5` 中规范化的关闭信号。

| 参数/标志 | 默认值 | 描述 |
|-----------|--------|------|
| `<doc-id>` | — | 文档 ID。接受裸前缀（`AIDEC-2026-05-02-001`）或带 slug 的完整 ID（`AIDEC-2026-05-02-001-foo`）。 |
| `--outcome` | — | `approved`、`revisions_requested`、`rejected` 之一。缺失时在 TTY 中提示。 |
| `--reviewer` | — | 审查者身份：邮箱、GitHub handle 或 DID。缺失时在 TTY 中提示。 |
| `--at` | 今天 | 审批日期（`YYYY-MM-DD`） |
| `--notes` | — | 审查者的可选备注（追加到正文章节） |
| `--force` | off | 在已有结果的文档上记录新的结果。不带此标志时，命令不做任何更改，给出说明并以 0 退出。 |
| `--quiet` | off | 仅打印警告和错误。用于批量运行。 |
| `--path` | `.` | 目标项目目录 |

**行为：**

- 如果文档没有 `review_required: true`，发出警告（不失败）——追溯式签核是真实用例。
- **`approved` 还会设置 `status: accepted`** *(cli-3.40.0+)*。另外两种结果保持 `status` 不变。
- **Frontmatter 修改**（最新优先）：带 `--force` 时替换已存在的 `reviewed_by/_at/outcome`；否则插入到 `review_required:` 之后。这实现了 §3.5 的多审查者约定：frontmatter 持有*最新*的审批。
- **正文修改**（按时间顺序）：在模板末尾的签名之前追加新的 `## Approval` 块。重新运行 `approve --force` 会保留之前的块，因此正文显示完整的审查历史。
- 审批后**不会**将 `review_required: true` 切换为 `false`——它作为为何需要审查的历史记录保留。

**示例：**

```bash
# 由标志驱动（CI / 脚本）
$ straymark approve AIDEC-2026-05-02-001 \
    --outcome approved \
    --reviewer pepe@example.com \
    --notes "Reviewed against ADR-007. LGTM."

  ✔ AIDEC-2026-05-02-001 marked as approved.
    Reviewer: pepe@example.com
    Date:     2026-05-02
    File:     .straymark/07-ai-audit/decisions/AIDEC-2026-05-02-001-foo.md

# 迭代审查周期：revisions_requested → 重新批准
$ straymark approve AIDEC-... --outcome revisions_requested --reviewer reviewer@x.io
# （作者迭代）
$ straymark approve AIDEC-... --outcome approved --reviewer reviewer@x.io --force
# Frontmatter 显示最新结果（approved）；正文按时间顺序显示两个块。

# 积压可见性
$ straymark validate --check-pending-reviews --max-pending-days 14
```

> 规范的流程定义（关闭语义、正文格式、多审查者约定）见 `.straymark/00-governance/DOCUMENTATION-POLICY.md` §3.5 “Recording Approval”。

---

### `straymark new [path] [-t <type>] [--title <title>]`

从模板创建新的 StrayMark 文档。

**参数和标志：**

| 参数/标志 | 默认值 | 描述 |
|-----------|--------|------|
| `path` | `.`（当前目录） | 目标项目目录 |
| `--doc-type`, `-t` | — | 文档类型。核心（12 种）：`ailog`、`aidec`、`adr`、`eth`、`req`、`tes`、`inc`、`tde`、`sec`、`mcard`、`sbom`、`dpia`。中国（4 种，opt-in）：`pipia`、`cacfile`、`tc260ra`、`ailabel`。 |
| `--title` | — | 新文档的标题 |

如果未指定 `--doc-type` 或 `--title`，将以交互方式提示。当 `regional_scope` 不包含 `china` 时，中国专属类型会从提示中过滤掉（`-t` 也会拒绝）。

**示例：**

```bash
# 交互式——提示输入类型和标题
$ straymark new

# 创建带标题的 AILOG（非交互式）
$ straymark new -t ailog --title "Implement JWT authentication"

# 创建 ADR
$ straymark new --doc-type adr --title "Use PostgreSQL for persistence"
```

**输出示例：**

```
$ straymark new -t ailog --title "Implement JWT authentication"

  ✔ Created: .straymark/07-ai-audit/agent-logs/AILOG-2026-04-01-001-implement-jwt-authentication.md

  Next steps:
    1. Edit the document to fill in details
    2. Commit: git add .straymark/07-ai-audit/agent-logs/AILOG-2026-04-01-001-implement-jwt-authentication.md
```

---

### `straymark charter <subcommand>`

管理 **Charter**：事前声明、事后验证的有界、可审计工作单元。一个 Charter 将声明性范围（要修改的文件、风险、可执行的验证）与事后审计锚点（漂移检测、多模型审计）配对。Charter 位于 `.straymark/charters/NN-slug.md`。

> **命名历史。** 在使该模式定型的 Sentinel `/plan-audit` 实验中（2026-04，6 个周期），Charter 被称为 *Plans*。此后 StrayMark CLI 使用 **Charter**，以避免与 GitHub SpecKit 的 `plan.md` 混淆。Sentinel 的历史文件刻意保留“Plan”命名。完整的概念范围见 [`WHAT-IS-A-CHARTER.md`](https://github.com/StrangeDaysTech/straymark/blob/main/docs/i18n/zh-CN/contributors/WHAT-IS-A-CHARTER.md)。

**子命令：**

- `straymark charter new` — 从框架模板创建新的 Charter
- `straymark charter list` — 用可选过滤器枚举 Charter
- `straymark charter status` — 显示 Charter 详情，或最近的 5 个 Charter
- `straymark charter close` — 记录执行后遥测并将状态改为 `closed` *(Phase 2，fw-4.6.0+)*
- `straymark charter drift` — 检测文件与提交之间的漂移，带 AILOG 感知抑制和 Batch Ledger 门控 *(Phase 2，fw-4.6.0+；Batch Ledger 门控 cli-3.13.0+)*
- `straymark charter batch-complete` — 在 AILOG 的 `## Batch Ledger` 中将 Charter 的某个批次标记为已完成 *(cli-3.13.0+, fw-4.14.0+)*
- `straymark charter audit` — 分两步编排多模型外部审计：准备 prompt 与合并报告 *(Phase 3，fw-4.9.0+)*
- `straymark charter refresh-suggest` — 面向多 Charter 模块的预声明 SpecKit 刷新启发式建议 *(cli-3.14.0+, fw-4.16.0+)*
- `straymark charter amend` — 为关闭后的 Batch N.4 修订做脚手架（在同一 execute 分支上进行审计驱动的修复）*(cli-3.14.0+, fw-4.16.0+)*

#### `straymark charter new [-t XS|S|M|L] [--from-ailog <id> | --from-spec <path>] [--title <title>] [--slug <slug>] [path]`

从框架模板将 Charter 创建到 `.straymark/charters/NN-slug.md`。如果未传入标题，会以交互方式提示。两个来源标志在 clap 级别互斥。

| 参数/标志 | 默认值 | 描述 |
|-----------|--------|------|
| `path` | `.`（当前目录） | 目标项目目录 |
| `--type`, `-t` | `M` | 工作量估计。`XS`、`S`、`M`、`L` 之一。 |
| `--title` | — | Charter 标题。用于构造 slug 和文件名。缺失时提示。 |
| `--slug` *(cli-3.7.2+)* | 取自标题 | 用于文件名和 id 的 slug，适用于由标题派生的 slug 失去含义的情况。 |
| `--from-ailog` | — | 来源 AILOG ID（如 `AILOG-2026-04-28-021`）。在 frontmatter 中预填充 `originating_ailogs`。**与 `--from-spec` 互斥。** |
| `--from-spec` | — | SpecKit spec.md 的路径（如 `specs/001-feature/spec.md`）。在 frontmatter 中预填充 `originating_spec`。创建时会校验该路径。**与 `--from-ailog` 互斥。** |

未传入任何来源标志时，`originating_ailogs` 和 `originating_spec` 在生成的 frontmatter 中均保持注释状态——Charter 以“无显式来源”的方式创建，由用户在状态变为 `in-progress` 之前填写。

生成的 frontmatter 还包含两个可选的**声明式工作分类**字段 *(fw-4.38.0+，Baton #332)*：`work_verb: design | implement | audit | operate` 与 `design_provenance: new | upstream`。在撰写时声明它们的成本 ≈ 0，且是成本感知模型路由的权威信号；未声明的 Charter 无法分类，会保守地路由到 frontier 层级。两条判定规则：定义有界的基础契约属于 `implement`，而非 `design`；`implement` + `design_provenance: upstream`（仅落实已有设计）降级为机械性工作。

**示例：**

```bash
# 独立（无来源）——以交互方式提示标题
$ straymark charter new --type M

# 维护 / MVP 之后的模式——Charter 源自已有的 AILOG
$ straymark charter new -t S --from-ailog AILOG-2026-04-28-021 --title "per-service thresholds"

# 全新项目模式——Charter 实现一份 SpecKit spec
$ straymark charter new -t L --from-spec specs/001-payments/spec.md --title "wire payment provider"
```

**输出示例：**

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

以表格形式枚举 Charter。

| 参数/标志 | 默认值 | 描述 |
|-----------|--------|------|
| `path` | `.` | 目标项目目录 |
| `--status` | `all` | 按生命周期状态过滤 |
| `--origin` | `any`（无过滤） | 按来源类型过滤：`ailog`、`spec` 或 `any` |

无法解析的文件作为警告输出到 stderr，不会使命令失败——表格列出能列出的内容。

**示例：**

```bash
$ straymark charter list
  NN  STATUS       EFFORT  ORIGIN                 TITLE
  01  declared     M       AILOG-2026-04-28-021   Per-service anomaly thresholds
  02  in-progress  XS      —                      Baseline recompute
  03  closed       L       specs/001/spec.md      Wire payment provider
```

#### `straymark charter status [CHARTER-ID] [--path <dir>]`

带 ID：打印完整的 Charter 详情（frontmatter、文件位置、正文章节列表）。不带 ID：按 NN 降序打印最近的 5 个 Charter。

| 参数/标志 | 默认值 | 描述 |
|-----------|--------|------|
| `CHARTER-ID` | — | Charter 标识符。接受完整的 `charter_id`（`CHARTER-01-test`）、`CHARTER-NN` 前缀（`CHARTER-01`），或仅数字 NN（`01` 或 `1`）。数字匹配对零填充宽容。 |
| `--path` | `.` | 目标项目目录。使用标志（而非位置参数），以免与可选的位置参数 `CHARTER-ID` 混淆。 |

**示例：**

```bash
# 最近的 5 个
$ straymark charter status

# 某个 Charter 的详情（以下任意一种都解析为 CHARTER-02-baseline-recompute）
$ straymark charter status CHARTER-02-baseline-recompute
$ straymark charter status CHARTER-02
$ straymark charter status 2
```

#### `straymark charter close <CHARTER-ID> [--from-template] [--non-interactive] [--path <dir>]`

记录执行后遥测并将 Charter 状态改为 `closed`。遥测被写入 `.straymark/charters/CHARTER-NN.telemetry.yaml`（旁置文件，**不**嵌入到 Charter 的 frontmatter——frontmatter 是事前声明性的；遥测是事后的大量数据）。其形状根据 `.straymark/schemas/charter-telemetry.schema.v0.json` 验证。

三种运行方式：

| 模式 | 标志组合 | 何时使用 |
|---|---|---|
| **交互式**（默认） | （无） | 按 schema 逐字段提示填写。目标时间：5–10 分钟。 |
| **From template** | `--from-template` | 在 Charter 旁复制 YAML 骨架供手动编辑。预填 `charter_id`、标题、`closed_at`。 |
| **From template, scripted** | `--from-template --non-interactive` | CI / 批量使用。完全跳过提示；重复运行幂等。 |

**使用 `--from-template` 时，状态会立即变为 `closed`**，早于你填写 YAML。模板带有无法通过 schema 的示例值。请编辑它，然后再次运行同一命令进行校验。模板还带有一个示例 `external_audit:` 条目：在运行 `charter audit --merge-into` 之前请删除它，因为该命令拒绝触碰已有条目的列表。

`charter close` 不运行漂移检查。请先运行 `straymark charter drift`。

| 参数/标志 | 默认值 | 描述 |
|---|---|---|
| `CHARTER-ID` | — | 与 `charter status` 相同的解析规则。 |
| `--from-template` | false | 复制模板骨架而非运行交互式流程 |
| `--non-interactive` | false | 跳过所有提示。需要 `--from-template`。 |
| `--path` | `.` | 目标项目目录。 |

**示例：**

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

**Follow-ups 调和** *(cli-3.22.0+，RFC #135 Tier 3)*。**交互式**关闭后，该命令对最近写入的 AILOG 运行默认的 `followups drift` 扫描（已提交的 git 范围 ∪ 工作树），将**尚未在注册表中**的 `§Follow-ups` / `R<N> (new)` 内容提取到 `## Bucket: ready`，然后针对 §3 的四条标准（先前 Charter 的遗留、跨多个模块/Charter、需要专用 Charter、需要人工排优先级）**逐条提供 TDE 提升**。拒绝某个提示会保留该 follow-up 的提取状态（已捕获进注册表，只是未提升）；接受则运行 `followups promote` 流程（创建带 `promoted_from_followup` 溯源的 TDE）。当项目没有 follow-ups 注册表或没有任何未提取内容时为**空操作**，并在 `--from-template` 路径上**跳过**（无交互提示上下文）——在那里请运行 `straymark followups drift --apply`。

#### `straymark charter drift <CHARTER-ID> [--range <REV..REV>] [--no-ailog-suppress] [--no-batch-ledger-check] [--path <dir>]`

在 Charter 关闭时检测文件与提交之间的漂移。**自 cli-3.23.0 起为原生 Rust**（#237）——不再委托给（现已弃用的）`.straymark/scripts/check-charter-drift.sh`，因此可在 Windows 原生环境运行（无需 WSL，也无需 Git Bash）。零误报特性（Sentinel 中的 PLAN-05 回顾性 + PLAN-06 前瞻性）由脚本等价性测试套件保留。CLI 在原始脚本之上的附加价值是 **AILOG 感知**：被报告为“已声明但未修改”的路径，如果出现在 Charter 的 `originating_ailogs` 或 `execution_ailogs` *（后者自 cli-3.51.0 起）* 所列任一 AILOG 的 `## Risk` / `## Riesgos` / `## 风险` 章节中，则被静默。使用 `--no-ailog-suppress` 来禁用。

**Batch Ledger 门控** *(cli-3.13.0+)*。当 Charter 状态为 `in-progress` 或 `closed` 时，该命令还会检查上述每个 AILOG 中仍为 `(pending)` 的 `## Batch Ledger` 条目，发现时以失败告终，并给出列明缺失批次的清晰诊断。没有 ledger 的 AILOG 不参与——该章节是 opt-in 的。使用 `--no-batch-ledger-check` 来绕过（面向在关闭后才合并 ledger 的采用者）。

| 参数/标志 | 默认值 | 描述 |
|---|---|---|
| `CHARTER-ID` | — | 与 `charter status` 相同的解析规则 |
| `--range` | `HEAD~1..HEAD` | 要检查的 git 修订范围 |
| `--no-ailog-suppress` *（cli-3.10.0+ 始终输出一行 INFO 确认）* | false | 禁用 AILOG 感知抑制（显示每条已声明但被遗漏的路径）。传入此标志时，CLI 始终打印 `INFO: AILOG-aware suppression bypassed (would have suppressed: N path(s)…)` 行——包括 N=0 时——使诊断模式即使在干净运行时也在输出中可见。 |
| `--no-batch-ledger-check` *(cli-3.13.0+)* | false | 禁用 Batch Ledger 门控。当 Charter 的 AILOG 在关闭时选择不使用 ledger 模式时使用。 |
| `--path` | `.` | 目标项目目录 |

**退出码：**

- `0`：没有漂移，或只有已在 AILOG 中说明的漂移，且没有 pending 批次。
- `1`：某个已声明文件未被修改、某个 `### Batch N` 仍为 `(pending)`，或命令失败（例如 Charter 不存在）。
- `2`：参数错误。

已修改但未声明的文件会被列出，不改变退出码。

**示例：**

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

#### 哪些内容算作声明 *(cli-3.50.0+)*

当 `## Files to modify` 中有表格时，**只有表格声明文件**。表格周围的文字只是说明，无论是正文、项目符号还是 HTML 注释。因此可以放心写“不修改 `AGENTS.md`”之类的说明。

在 cli-3.50.0 之前，这样的说明会把 `AGENTS.md` 当作已声明：文件未被改动时漂移检查会报告问题，而一旦有人改动它，却报告 Charter 已同步（[issue #447](https://github.com/StrangeDaysTech/straymark/issues/447)）。

没有表格的章节仍逐行读取，反引号中的每个路径都视为已声明。如果 Charter 在表格之外还用项目符号声明了更多文件，请将这些文件移入表格，因为项目符号不再被检查。`validate --include-charters` 和 `status --where` 使用同样的读取方式。

#### 已声明路径的通配符支持 *(fw-4.9.0+)*

漂移检查在 `## Files to modify` 中解析三种模式形式：

| 形式 | 示例 | 用例 |
|---|---|---|
| 省略号 | `` `.straymark/07-ai-audit/agent-logs/AILOG-...md` `` | 任何带该前缀的修改路径都满足该通配符。历史上用于执行期间会创建未知数量 AILOG 的情况。 |
| Glob | `` `AILOG-*.md` `` 或 `` `src/services/foo-*.rs` `` | 任何匹配该 glob（`*` → `.*`）的修改路径都满足该通配符。用于会触及一组参数化文件的批量 Charter 声明。在 Sentinel CHARTER-04 暴露出摩擦后于 fw-4.9.0 加入（[issue #81](https://github.com/StrangeDaysTech/straymark/issues/81)）。 |
| 目录 *(cli-3.50.0+)* | `` `docs/evidence/` `` | 末尾斜杠覆盖该目录下的所有内容，等同于 `docs/evidence/*`。在 cli-3.50.0 之前该行不匹配任何内容：它被报告为未修改，其下的每个文件被报告为未声明（[issue #441](https://github.com/StrangeDaysTech/straymark/issues/441)）。没有斜杠时按字面路径读取。 |

三种形式都双向处理：声明的通配符既抑制“已声明但未修改”警告（当至少一个匹配文件被修改时），也抑制“已修改但未声明”警告（当某个修改路径匹配已声明的通配符时）。

#### 每行一个路径或模式 *(cli-3.50.0+)*

表格的一行只声明其第一列中的**第一个**路径。“Change”列中的路径从不被当作声明读取。

如果第一列写了多个路径，例如 `` `src/a.rs` and `src/b.rs` ``，其余路径不会被检查。`charter drift` 会将它们连同行号列为 `NOT checked`，并且不会报告 Charter 已同步；`validate --include-charters` 会报告 `CHARTER-FILES-ROW`。退出码不变。修复方法是拆分该行：

- 每个路径都从项目根目录起完整书写。`` `cmd/app/wire.go` + `wire_gen.go` `` 这样的简写无法解析。
- 每个路径使用自己的豁免标记。`(new)`、`(external)` 和 `(removed)` 只作用于它们所跟随的路径。
- 对于重命名，保留一行并标记旧路径：`` `old.rs` (relocated: new.rs) ``。目标路径是元数据，不是另一个已声明路径。

项目符号列表的读取方式不变：该行上的每个路径都视为已声明。

#### 设计：治理路径始终在范围内

`.straymark/charters/*` 和 `.straymark/07-ai-audit/*` 下的路径**永远不会**被报告为“已修改但未声明”。这是有意的设计——当 Charter 本身或执行的 AILOG 被触及时，这些路径总是合法的。在 Sentinel CHARTER-04 中得到实证验证：一次意外的 `git add -A` 暂存了无关的用户未跟踪文件（`.claude/skills/`、`cmd/sentinel/sentinel`）；该规则正确抑制了治理噪声，而没有掩盖真正的项目文件扩展（[issue #81 W2](https://github.com/StrangeDaysTech/straymark/issues/81#issuecomment-update)）。

如果你运行的 Charter 其显式范围就是治理文件的变动（例如仅触及 `.straymark/07-ai-audit/` 的批量审批 Charter），漂移检查将报告 0 个修改文件，你需要通过阅读 AILOG 来核实范围。如果有真实的采用者报告这种不对称造成摩擦，未来的 minor 版本可能加入一个禁用“始终在范围内”规则的 `--strict-scope` 标志。

#### `straymark charter batch-complete <CHARTER-ID> <N> [--note <body>] [--non-interactive] [--path <dir>]`

*自 **cli-3.13.0** + **fw-4.14.0** 起可用。*

在 Charter 的 AILOG 的 `## Batch Ledger` 中将某个批次标记为已完成。该命令将 `### Batch <N>` 下的 `(pending)` 占位符替换为以交互方式（默认）或通过 `--note`（一次性 / 脚本化）捕获的批次说明。关闭时的漂移门控（`straymark charter drift`）拒绝任何仍为 `(pending)` 的 `### Batch N`，使按批次的更新真正具有约束力，而不只是一条纪律提醒。

**何时使用。** 仅用于跨越 3+ 批次或 >1 天执行的多批次 Charter。单批次 AILOG 在 `## Actions Performed` 中记录一切，完全跳过 ledger。Charter 模板的 §Tasks 会提醒作者在适用时维护 ledger。

| 参数/标志 | 默认值 | 描述 |
|---|---|---|
| `CHARTER-ID` | — | 与 `charter status` 相同的解析规则 |
| `N` | — | 批次号（从 1 开始）——与 AILOG `## Batch Ledger` 中的 `### Batch <N>` 标题匹配 |
| `--note <body>` | — | 预填充的批次说明正文。使用此标志时，命令以非交互方式写入说明并跳过提示。为 Agent 和脚本设计。 |
| `--non-interactive` | false | 禁用提示。需要 `--note`（缺少 `--note` 会中止而非挂起）。 |
| `--path` | `.` | 目标项目目录 |

该命令在 `execution_ailogs` 和 `originating_ailogs` 所列的 AILOG 中查找，并写入该批次仍为 pending 的那一个 *（cli-3.51.0+；此前始终使用第一个）*。出现以下情况时，以清晰的错误拒绝执行：

- Charter 在这两个字段中都没有列出 AILOG；
- AILOG 文件在 `.straymark/07-ai-audit/agent-logs/` 下不存在；
- 没有任何 AILOG 具有包含 `### Batch <N>` 标题的 `## Batch Ledger` 章节（请先添加；如果 Charter 是单批次的，则跳过该命令）；
- 目标批次已完成（拒绝覆盖——如需更正请手动编辑 AILOG）。

**交互流程。** 三个提示：触及的文件（单行）、添加的测试或状态（单行），以及多行设计说明（以单独一行 `.` 或 Ctrl-D 结束）。空字段在输出中被跳过。结果正文写入 `### Batch <N>` 标题下；`(pending)` 占位符被替换。

**示例：**

```bash
# 交互式——由人粘贴批次说明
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

# 一次性——Agent / 脚本
$ straymark charter batch-complete CHARTER-17 5 \
    --note "Migration 022 + handlers. Files: migrations/022_dedup.sql, services/handler_x.go. Tests passing. R8 surfaced (CHECK constraint missing ARCHIVED), fixed atomically."
OK `### Batch 5` written.
```

**工作流集成。** 根据 `Charter §Tasks` 模板的指引，在批次的 commit 落地**之后立即**、但在推送**之前**运行 `batch-complete`。AILOG 的更新和它所记录的工作随后随同一次 push 发出。关闭时的漂移门控（`straymark charter drift CHARTER-NN`）拒绝任何 pending 批次并打印列表——使“忘记更新 ledger”成为硬失败，而不是对审计轨迹的静默侵蚀。

#### `straymark charter audit <CHARTER-ID> [--range <REV..REV>] [--prepare | --merge-reports] [--merge-into <PATH>] [--round <LABEL>] [--include-audit-artifacts] [--path <dir>]` {#straymark-charter-audit}

*自 **cli-3.8.0** + **fw-4.7.0** 起可用。v1 统一流程在 **cli-3.10.0** + **fw-4.9.0** 中发布——用两步（PREPARE/MERGE-REPORTS）替换 v0 的三步（PREPARE/CALIBRATE/FINALIZE），统一审计员模板，并将规范路径迁移到 `.straymark/audits/`。*

编排 Charter 执行的多模型外部审计。**仅编排**——CLI 准备统一的审计 prompt，根据 schema 验证审计员的报告，并输出/合并 `external_audit` YAML 块。**它不调用 LLM API。** 操作员运行 N 个审计员侧 CLI（agy、claude-cli、copilot-cli、codex-cli——手头有什么就用什么），并将它们配置为对文件系统只读；每个 CLI 调用 `/straymark-audit-execute` skill 来读取 prompt、使用 tool use 进行审计并引用 `path:line`，然后写出报告。

两步，每步可独立调用：

| 步骤 | 标志 | 发生什么 |
|---|---|---|
| 1. PREPARE | `--prepare`（默认） | 根据 Charter + git diff + 其 AILOG（`originating_ailogs`，以及自 cli-3.51.0 起的 `execution_ailogs`）解析统一审计 prompt。写入到 `.straymark/audits/<CHARTER-ID>/audit-prompt.md`。 |
| 2. MERGE-REPORTS | `--merge-reports` | 读取 `.straymark/audits/<CHARTER-ID>/` 中的所有 `report-*.md` 文件（每个已完成的审计员一份）。逐一根据 `audit-output.schema.v0.json` 验证。输出 YAML 格式的 `external_audit` 数组——与 `--merge-into <PATH>` 组合使用可将其直接追加到 Charter 的遥测 YAML 中。 |

| 参数/标志 | 默认值 | 描述 |
|---|---|---|
| `<CHARTER-ID>` | — | 与 `charter status` 相同的解析规则 |
| `--range` | `origin/main..HEAD`（回退到 `origin/master..HEAD`，再到带警告的 `HEAD~1..HEAD`） | 审计员审查的 git 修订范围。默认值涵盖整个功能分支的实现；显式的 `--range <REV..REV>` 会覆盖它，且不再探测上游。**多批次陷阱：** 对早期阶段已合并到基础分支的 Charter 做按阶段审计时，默认的 `origin/main..HEAD` 会*排除*已合并的提交，从而静默地覆盖不足——请传入显式的 `--range <charter-first-commit>..HEAD` 以覆盖整个阶段。当 `--prepare` 检测到已完成的批次且没有显式范围时，会打印警告。 |
| `--prepare` | off（没有其他标志时的默认动作） | 运行步骤 1。与 `--merge-reports` 互斥。 |
| `--merge-reports` | off | 运行步骤 2。与 `--prepare` 互斥。 |
| `--merge-into <PATH>` | — | 与 `--merge-reports` 一起使用：将 `external_audit:` 数组直接追加到 `<PATH>` 处的遥测 YAML，而不是打印到 stdout。如果数组已有条目，除非传入新的 `--round`，否则 CLI 会拒绝。 |
| `--round <LABEL>` | — | 将单独的一轮审计保存在 `.straymark/audits/<CHARTER-ID>/<LABEL>/` 下，用于被多次审计的 Charter。合并时会把这一轮加入遥测。 |
| `--include-audit-artifacts` | off | 将 `.straymark/audits/**` 嵌入发送给审计员的 diff。自 **cli-3.38.0** 起默认关闭——参见下方的“审计员隔离”。仅当审计的目的就是审计轨迹本身时才传入。 |
| `--path` | `.` | 项目目录 |

**已弃用的 v0 标志（在 `--help` 中隐藏）：**

- `--calibrate`——发出警告并以错误退出。v0 的校准步骤已由 `/straymark-audit-review` skill 取代，它可访问文件系统，在对话中直接调和 N 份报告（不再需要单独粘贴 prompt）。
- `--finalize`——`--merge-reports` 的已弃用别名，保留向后兼容行为。发出警告并转到新的路径。

##### 审计员隔离——审计产物被排除在 diff 之外 *(cli-3.38.0+)*

`--prepare` 会把被审计范围的 git diff 嵌入 prompt。由于该流程要求报告和 review 存放在 `.straymark/audits/` 下，落地它们的提交就会把**上一轮的报告和合并 review 放进下一轮被要求审计的那份 diff 里**。审计员于是在形成自己的判断之前先读到了同侪的意见——而 N 份继承了同一框架的报告是戴着 N 顶帽子的同一个数据点，不是 N 个数据点。只有当每位审计员各自独立得出结论时，跨模型的趋同才是信号。

自 **cli-3.38.0** 起，嵌入的 diff 默认排除 `.straymark/audits/**`（在 `git diff` 上使用 `:(exclude)` pathspec）。审计报告从来不是审计的对象；它们是恰好位于受版本控制的文件树中的治理副产物。当范围确实触及它们时，`--prepare` 会明确说明并列出被排除的内容：

```text
  ℹ Excluded 2 audit artifact(s) from the embedded diff (prior-round reports/reviews) — auditor isolation preserved.
      .straymark/audits/CHARTER-55/ronda-1/report-gemini-3-pro.md
      .straymark/audits/CHARTER-55/ronda-1/review.md
```

`--include-audit-artifacts` 可重新纳入它们，并警告该轮的趋同不构成独立证据。

> **为何是预防而非检测。** `/straymark-audit-review` skill 有一个污染守卫，会标记出显示读过同侪迹象的报告。该守卫保留——但它只能标记被污染的报告，无法去除污染，而一份被标记的报告就是一次浪费掉的审计。在 prompt 或 README 里写“不要读这些”同样不是隔离：模型可以把先前的报告合理化为有用的上下文。强制独立性最便宜的位置，是构建 prompt 的那一刻。（由采用者 Sentinel 在一个 4 轮周期中报告，其中嵌入 diff 的 1,581 行里有 1,092 行是先前轮次的审计文字——issue #372。）

##### 异质性建议（不强制）

审计员组合应来自**不同的模型家族**：一个 Anthropic + 一个 Google + 一个 OpenAI，任意组合，永远不要两个同族。跨家族的异质性正是使 findings 上的趋同成为高价值信号的原因——同族审计员共享盲点。

v1 支持 **N≥2 个审计员**（不再固定为 2 个）。对于高风险 Charter，操作员可以选择使用 3 或 4 个审计员，包括专用模型（侧重安全、针对代码审查调优等）。`/straymark-audit-review` skill 会遍历审计目录中的所有 `report-*.md` 文件。

校准者角色从基于粘贴的模板（v0）转移到对话中的主 Agent，通过 `/straymark-audit-review` skill 完成——其任务是定义性的（调和已产生的判定），因此不要求与实现者异质。

##### 产生的规范布局（v1）

```
.straymark/audits/CHARTER-NN/
├── audit-prompt.md                          # 由 --prepare 解析（单一的统一 prompt）
├── report-claude-sonnet-4-6.md              # 由 claude-cli 中的 /straymark-audit-execute 写入
├── report-gemini-2-5-pro.md                 # 由 agy 中的 /straymark-audit-execute 写入
├── report-gpt-5-3-codex.md                  # 可选的第 3 位审计员
├── review.md                                # 由 /straymark-audit-review 写入（7 节合并分析）
└── external-audit-pending.yaml              # 遥测尚不存在时由 /straymark-audit-review 写入（Branch B）
```

该目录以 `.straymark/` 作为命名空间，以避免与采用者自定义的 `audit/` 文件夹冲突。`<UNIT-TYPE>-<UNIT-ID>` 的形式为 Charter 之外的未来审计单元类别（例如 `MODULE-payments/`、`RELEASE-v2.0/`）留出空间，而无需重新组织结构。

采用者可以 `git add` 整个 `.straymark/audits/` 目录，得到完全受版本控制的审计轨迹；如果希望该周期是临时的，也可以把它加入 `.gitignore`。

**示例（v1，使用审计 skills 封装——推荐用于 IDE 驱动的工作流）：**

```bash
# 在主 IDE 中（Claude Code、Antigravity、Cursor 等）：
> /straymark-audit-prompt CHARTER-05
  → 运行 `straymark charter audit CHARTER-05 --prepare`
  → 写入 .straymark/audits/CHARTER-05/audit-prompt.md
  → 指示操作员打开审计员 CLI

# 在 claude-cli 中（对仓库有读取权限）：
> /straymark-audit-execute CHARTER-05
  → 读取 .straymark/audits/CHARTER-05/audit-prompt.md
  → 使用 tool use 审计，引用 path:line
  → 写入 .straymark/audits/CHARTER-05/report-claude-sonnet-4-6.md
  → 提醒操作员在 review 之前等待所有审计完成

# 在 agy 中：
> /straymark-audit-execute CHARTER-05
  → 写入 .straymark/audits/CHARTER-05/report-gemini-2-5-pro.md

# 所有审计完成后，回到主 IDE：
> /straymark-audit-review CHARTER-05
  → 读取 N 份报告，对照代码核实每个 finding
  → 写入 .straymark/audits/CHARTER-05/review.md（7 节合并文档）
  → 运行 `straymark charter audit CHARTER-05 --merge-reports --merge-into <telemetry>`
  → external_audit YAML 合并到 Charter 遥测中
```

**示例（直接使用 CLI，不用 skills——用于 CI / 批量 / 非 IDE 场景）：**

```bash
$ straymark charter audit CHARTER-05 --prepare
  PREPARE audit prompt (CHARTER-05)
  ✔ Wrote .straymark/audits/CHARTER-05/audit-prompt.md

  Next:
    1. Open one or more auditor CLIs ... and invoke /straymark-audit-execute CHARTER-05.
    2. Each auditor reads the prompt above and writes report-<model-slug>.md.
    3. When ALL audits complete, run: /straymark-audit-review CHARTER-05

# （操作员在自选的 CLI 中运行审计员；报告落在规范路径）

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

> **为什么仅编排？** 实现 3 个 HTTP 客户端（OpenAI / Google / Anthropic）需要 1-2 周，外加 API 变化时的永久维护。v1 审计 skills 将仅编排的立场扩展到第二种模式（审计员侧 CLI，强制使用 tool use）：操作员运行自己的审计员 CLI，由 StrayMark 的 prompt 强制纪律（`cite path:line of files actually opened`）。StrayMark 依然不管理 API 密钥，不调用 API，也不维护 HTTP 客户端。

> **Skill 替代方案 *(fw-4.9.0+)*。** 三个 skill 为 IDE 驱动的工作流封装 CLI：`/straymark-audit-prompt CHARTER-ID`（调用 `--prepare`）、`/straymark-audit-execute CHARTER-ID`（在审计员 CLI 中运行，读取 prompt 并写出报告），以及 `/straymark-audit-review CHARTER-ID`（将 N 份报告合并为 `review.md` 并合并 YAML）。使用这些 skills，操作员从不复制/粘贴 prompt 或报告——文件交换通过 `.straymark/audits/` 下的规范文件系统路径进行。详见下方的 [Skills](#skills) 章节。CLI 仍是唯一事实来源——skills 只添加对话内的使用体验。

> **识别占位符的合并 *(fw-4.16.0+, Issue #156)*。** 自 `fw-4.16.0` 起，交互式的 `straymark charter close` 会在 `charter_telemetry:` 下写入 `external_audit: []` 占位符。`--merge-into` 现在会就地**替换**该占位符；只有非空的 `external_audit:` 数组仍会触发重复审计守卫（防止重复）。与关闭后审计周期（`/straymark-audit-review`）的往返无需手动编辑 YAML。

#### `straymark charter refresh-suggest <module> [--threshold N] [--path <dir>]`

*自 **cli-3.14.0** + **fw-4.16.0** 起可用。将 `.straymark/00-governance/CHARTER-CHAIN-EVOLUTION.md` 的模式 1 付诸实施（Issue [#156](https://github.com/StrangeDaysTech/straymark/issues/156)）。*

只读的启发式检查，建议在多 Charter 模块声明下一个 Charter 之前先提交一个预声明 SpecKit 刷新 PR。它读取 `charter_id` 包含模块名（不区分大小写的子串）的已关闭 Charter 的 `.telemetry.yaml` 文件，按 `closed_at` 选取最近的 3 个，计算 `agent_quality.r_n_plus_one_emergent_count` 的滚动均值，并与阈值（默认 6）比较。

| 参数/标志 | 默认值 | 描述 |
|---|---|---|
| `<module>` | — | 要匹配的模块名（例如 `commshub` 匹配 `CHARTER-18-commshub-us5-...`）。必填。 |
| `--threshold N` | `6` | 覆盖用于触发建议的滚动均值阈值。**在 v0.2 中，该标志是唯一的覆盖途径**——`config.yml` 中还没有对应此阈值的字段（该启发式源自 Sentinel；在第二个采用者验证出项目级默认值之前，调整只在操作员调用时进行）。 |
| `--path <dir>` | `.` | 项目目录 |

无论建议是什么，**退出码都是 0**：这是信息性的，绝不是 CI 门禁。只有当命令无法运行时才为 1，例如未安装 StrayMark。输出是一张匹配到的 Charter 表格（突出显示滚动窗口中的 3 个），外加一条建议：立即刷新、无需刷新或数据不足。

**示例：**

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

*自 **cli-3.14.0** + **fw-4.16.0** 起可用。将 `.straymark/00-governance/CHARTER-CHAIN-EVOLUTION.md` 的模式 2 付诸实施（Issue [#156](https://github.com/StrangeDaysTech/straymark/issues/156)）。*

当外部审计的 findings、生产事件或被推迟的实现缺口需要在同一 execute 分支上做一次有界的代码级修复时（不开新 Charter，也不从 `main` 拉分支），为已关闭的 Charter 做关闭后 Batch N.4 修订的脚手架。

该命令**不会**触碰 git。它准备三个产物，由操作员自行决定何时提交：

1. **新的 AILOG 存根**，位于 `.straymark/07-ai-audit/agent-logs/AILOG-YYYY-MM-DD-NNN-<slug>.md`，带有 `risk_level: high`、`review_required: true`，以及指回最近一份提及该 Charter 的先前 AILOG 的 `amends:` 字段。
2. **`## Historical correction (YYYY-MM-DD)` 小节**，追加到所找到的先前 AILOG，指向新的 id 并记录触发原因。
3. **渲染好的 `post_close_amendment:` YAML 块**，打印到 stdout 供手动粘贴，或通过 `--merge-into` 直接合并到 Charter 的遥测 YAML。

| 参数/标志 | 默认值 | 描述 |
|---|---|---|
| `<CHARTER-ID>` | — | 与 `charter status` 相同的解析规则。Charter **必须**处于 `status: closed`。 |
| `--trigger <kind>` | — | 必填。`external_audit`、`production_incident`、`deferred_implementation` 之一。 |
| `--ailog-title <title>` | — | 必填。决定新 AILOG 文件名的 slug 及其正文标题。 |
| `--findings-closed N` | `0` | 该修订关闭的审计 findings 数量。填入 `post_close_amendment.findings_closed` 字段。 |
| `--merge-into <PATH>` | — | 可选。将 `post_close_amendment:` 块直接写入 `<PATH>` 处的遥测 YAML，而不是打印出来。拒绝覆盖已填充的块。 |
| `--path <dir>` | `.` | 项目目录 |

**有界使用守卫：** 只有在以下情况下才适用修订模式：（a）修复范围能放进**一个内聚的 PR**（约 < 25 个文件，不重新打开架构），（b）未修复的触发因素使 Charter 的关闭标准实质上未得到满足，以及（c）findings 为 Critical 或 High（针对 `external_audit`）。更大的修复应开新的 Charter——CLI 不强制这些条件，但 `.straymark/00-governance/CHARTER-CHAIN-EVOLUTION.md` 的模式 2 对其有明确说明。

**示例：**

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

管理 **follow-ups 积压注册表**（`.straymark/follow-ups-backlog.md`）——这是跨 AILOG 聚合 `§Follow-ups` 与 `R<N> (new, not in Charter)` 条目的一等产物。Schema：`.straymark/schemas/follow-ups-backlog.schema.v1.json`（实验性 v1）。约定：`FOLLOW-UPS-BACKLOG-PATTERN.md` 与 `STRAYMARK.md §16`；随附的 Agent 指令见 `AGENT-RULES.md §13`。

解析是**宽容的**：v0 注册表（fw-4.21.0 之前）可被无误读取；首个写入命令（`drift --apply`——即使没有可提取内容，cli-3.20.0+——、`recount` 或 `promote`）会就地、非破坏性地将其升级为 v1。frontmatter 的 `total_*` 计数器由 **CLI 拥有**——每次写入时重新计算；切勿手工编辑。

- `straymark followups list` — 枚举条目 *(cli-3.19.0+)*
- `straymark followups status` — 注册表概览 / 条目详情 *(cli-3.19.0+)*
- `straymark followups drift` — 将注册表与 AILOG 同步（已弃用的采用者侧 `check-followups-drift.sh` 的原生替代）*(cli-3.19.0+)*
- `straymark followups recount` — 手动分诊会话后重新计算 CLI 拥有的计数器 *(cli-3.20.0+)*
- `straymark followups promote` — 将条目提升为 TDE 文档 *(cli-3.19.0+)*
- `straymark followups verify` — 在执行时重新验证一个有日期假设的前提 *(cli-3.37.0+)*
- `straymark followups note` — 向条目的 `Notes` 追加一条带日期的注记 *(cli-3.39.0+)*
- `straymark followups set-status` — 一步完成条目状态修改和计数器重算 *(cli-3.39.0+)*
- `straymark followups new` — 在声明 Charter 时创建**事前**声明的条目 *(cli-3.39.0+)*
- `straymark followups declare` — 声明条目的工作分类（`Work verb` / `Design provenance`，Baton #332）*(cli-3.49.0+)*
- `straymark followups merge-driver` — 以结构化方式解决注册表冲突的 git merge driver（#391）*(cli-3.41.0+)*
- `straymark followups install-merge-driver` — 在当前克隆中接入该 driver *(cli-3.44.0+)*

#### `straymark followups list [--bucket <name>] [--status <s>] [--severity <s>] [--label <tag>] [path]`

条目表格：FU id、status、severity、bucket、destination、description。解析警告（格式错误的 `### FU-` 标题）输出到 stderr，不会使命令失败。

| 标志 | 默认值 | 描述 |
|------|--------|------|
| `--bucket <name>` | — | 按 bucket 过滤：`ready`、`time-triggered`、`charter-triggered`、`phase-blocked`、`operational` |
| `--status <s>` | — | 按 status 过滤：`open`、`in-progress`、`suspected-closed`、`closed`、`superseded`、`promoted` |
| `--severity <s>` | — | 按 severity 过滤：`normal`、`blocking` |
| `--label <tag>` | — | 按 label 过滤（对单个 tag 的大小写不敏感精确匹配） |

不存在的 bucket 或 status 会给出空表，而不是错误。如果你预期有结果，请检查拼写。

```bash
$ straymark followups list --severity blocking
  FU      STATUS  SEV       BUCKET  DEST          DESCRIPTION
  FU-010  open    blocking  ready   mini-charter  Harden staging probe
```

#### `straymark followups status [FU-NNN] [--path <dir>]`

不带 id：注册表概览——计数器从实际条目状态**即时重新计算**（即使文件 frontmatter 已陈旧也可信；分歧会被标记）、按 bucket 的 open 明细、blocking 与 suspected-closed 提醒、咨询性 schema 校验。带 id：该条目的完整字段详情。

#### `straymark followups drift [--apply] [--scan-all] [--range <REV..REV>] [--path <dir>]`

检测其 follow-up 内容尚未提取到注册表的 AILOG。漂移**按 follow-up 逐条**检测：扫描范围内的每个 AILOG 都会被重新读取，每个条目按其内容与注册表比较。后来添加到已提取过的 AILOG 中的 follow-up 也能被发现。

| 标志 | 默认值 | 描述 |
|------|--------|------|
| *（默认）* | — | 扫描在工作树或 `origin/main..HEAD` 中变更的 AILOG（回退到 `origin/master..HEAD`，再到带警告的 `HEAD~1..HEAD`）。有漂移时发出警告并**以 1 退出**。 |
| `--apply` | off | 将缺失的条目提取到 `## Bucket: ready`，使用自动编号的 `FU-NNN` id，把 AILOG id 追加到 `fully_extracted_ailogs`，**重新计算计数器**，并就地把 v0 注册表升级为 v1。注册表不存在时从框架模板播种。自 cli-3.20.0 起，**即使没有可提取的内容也会重新计算计数器**（#222 Finding 1）。**标题**已存在于注册表中的条目会被跳过（#391）——id 是位置性的，重新生成时会重新编号，因此标题才是稳定身份；这使得一个移动过章节的声明不会衍生出遮蔽操作员 status 的重复 `open` 条目。标题会原样保留 code span 以及词内的下划线（`delivery_log`、`COMMSHUB_*`）；开头只有单个 token 的粗体（例如本地 id `**FU-SWEEP-006** — …`）被视为标签而非标题；标题最终只剩一个 id 的条目会以警告列出，而不是只报告一个干净的 `✓ Extracted` *(cli-3.49.1+，#433)*。 |
| `--scan-all` | off | 扫描项目中的每一个 AILOG，而非 git 范围。 |
| `--range <REV..REV>` | — | 默认扫描的显式 git 范围。 |

**抗噪声精炼**（issue #214 Signal 1）：其 AILOG 文本带有显式闭合标记的项目符号——`closed in-Charter`、`fixed in batch N`、反引号包裹的 commit hash，或 *(cli-3.20.0+，#222 Finding 2)* 生来即已解决的习语（关闭动词 `updated`/`corrected`/`remediated`/`resolved`/`fixed`/`closed` 后跟 `in this PR` / `in this commit`，如 `updated atomically in this PR`）——会被提取为 **`suspected-closed`** 而非 `open`，从而避免已解决的工作以 TBD 噪声污染 `ready` bucket。操作员在下次分诊时确认（→ `closed`）或重新打开。规范的习语词汇表记录在 `FOLLOW-UPS-BACKLOG-PATTERN.md` 中。

```bash
$ straymark followups drift --scan-all --apply
✓ Extracted 4 entries from 1 AILOG(s) into `## Bucket: ready`.
  ! 1 extracted as suspected-closed (closure marker in source AILOG) — confirm at the next triage.
  Counters recomputed: 3 open / 1 suspected-closed / 0 promoted (total 4).
```

#### `straymark followups recount [--path <dir>]` *(cli-3.20.0+)*

根据实际条目状态重新计算 CLI 拥有的 `total_*` 计数器并重写 frontmatter——不扫描 AILOG、不提取、不触碰条目。这是在**手动分诊会话**之后（按照被认可的分诊/消费生命周期手动翻转状态，没有剩余可提取或可提升的内容——#222 Finding 1，首个外部采用者）以符合 §13 的方式调和计数器。幂等：第二次运行会报告计数器已同步。与其他写入命令一样，就地将 v0 注册表升级到 v1。

```bash
$ straymark followups recount
✓ Counters recomputed: 0 open / 0 suspected-closed / 2 promoted (total 2).
```

#### `straymark followups promote <FU-NNN> [--title <title>] [--premise-verified] [--path <dir>]`

自动化 FU → TDE 的提升（`FOLLOW-UPS-BACKLOG-PATTERN.md` §Promotion to TDE）：从框架模板创建带 `promoted_from_followup: FU-NNN` 溯源的 TDE 文档，将条目翻转为 `Status: promoted` 并使 `Destination`/`Promoted to` 指向该 TDE id，再重新计算计数器。非交互式（对 Agent 友好）；除非用 `--title` 覆盖，否则 FU 描述将成为 TDE 标题。优先级排序与分配仍由人工决定（`AGENT-RULES.md §3`）。

自 **cli-3.37.0** 起，该命令会展示条目的 `Premise`（缺失则回退到 `Notes`）并附上重新验证提醒——一个 follow-up 是一个*有日期的假设*（§Epistemic status），所以在其之上构建之前，先针对代码重新核查它的前提。`--premise-verified` 记录你已这样做，并盖上 `Verified-at: <today>`。该提醒是建议性的——提升无论如何都会进行。

```bash
$ straymark followups promote FU-010 --premise-verified
✓ FU-010 promoted → TDE-2026-06-04-001
  TDE created: .straymark/06-evolution/technical-debt/TDE-2026-06-04-001-harden-staging-probe.md
  Premise re-verification recorded: Verified-at → 2026-06-04.
```

#### `straymark followups verify [FU-NNN] [--claims] [--premise "..."] [--verified] [--at <YYYY-MM-DD>] [--path <dir>]` *(cli-3.37.0+；`--claims` 自 cli-3.47.0 起)*

在**执行时**重新验证一个 follow-up 的前提并记录它。注册表条目是一个**有日期、会衰减的假设**（`AIDEC-2026-07-18-001`，来自 #365）：它的前提在捕获时可能就为假，或自那以后已经过时，而唯一真正的 bug 是在不重新检验其前提的情况下对它采取行动。注册表是一个推测性缓冲区——廉价捕获是它的价值——所以验证属于那个廉价的时刻（对条目采取行动时），而不是捕获时。此动词覆盖了条目作为杂务被执行、却从不提升的常见情形。

| 标志 | 默认值 | 描述 |
|------|--------|------|
| `--premise <text>` | — | 记录或更新条目的 `Premise`（需重新核查的假设）。省略 → 展示现有前提。 |
| `--verified` | off | 盖上 `Verified-at`，确认前提已针对代码重新核查。 |
| `--at <YYYY-MM-DD>` | 今天 | 验证日期。 |
| `--claims` *(cli-3.47.0+)* | off | 批处理模式（与各单条目标志互斥）：针对代码树重新推导 `open`/`in-progress` 条目中的机械性代码断言——反引号中的路径已不存在（`CLAIM-PATH-GONE`）、反引号中的符号在 `.straymark/` 之外无处可寻（`CLAIM-SYMBOL-GONE`），以及“no callers / not wired / unused”类断言的符号现在被 ≥2 个文件提及（`CLAIM-STALE-DEAD`）。给定明确的 `FU-NNN` 时，批处理只覆盖该条目。**警告优先**（#419）：打印发现，退出码保持 0。 |

不带 `--premise`/`--verified` 时它是**只读的**——展示前提并给出提示。人的判断留在 CLI 之外：它展示并盖印，从不裁定真伪。`--claims` 按设计为 grep 层级（无 AST，跨技术栈）：高召回、精度有限——因此采用警告优先。

```bash
$ straymark followups verify FU-016 --premise "yrs has an independent reference (Yjs)" --verified
✓ FU-016 premise recorded.
✓ FU-016 verified — Verified-at → 2026-06-04.
```

#### `straymark followups note <FU-NNN> "<text>" [--source <ID>] [--path <dir>]` *(cli-3.39.0+)*

以一次经过校验的编辑，向条目的 `Notes` 追加一条带日期的注记。在此动词出现之前（#355），记录某条目收到了*部分*缓解措施——而不改变其状态——意味着手工编辑一个由 CLI 解析的文件：这种编辑可能让条目变形并破坏 `list`/`status`/`drift`，而且没有任何东西记录该注记是何时写的、由什么促成。

| 标志 | 默认值 | 描述 |
|------|--------|------|
| `--source <ID>` | — | 促成该注记的 Charter 或 AILOG（如 `CHARTER-04`），与日期一并记录，使注记保持可归因。 |

按解析器契约，`Notes` 是单行字段，因此注记是在既有值上**组合**，而不是堆叠为新的项目符号。

```bash
$ straymark followups note FU-002 "Part-a shipped (size cap in the codec); part-b deferred." --source CHARTER-04
✓ FU-002 annotated.
  Notes: Extracted 2026-07-20. · [2026-07-26 · CHARTER-04] Part-a shipped (size cap in the codec); part-b deferred.
```

#### `straymark followups set-status <FU-NNN> <status> [--path <dir>]` *(cli-3.39.0+)*

修改条目状态**并**在同一步骤重算 CLI 拥有的计数器。这关闭了 `recount` 本来用于事后清理的失同步窗口（#355）：它所取代的两步流程——手工编辑 `Status` 项目符号，再记得运行 `recount`——一旦忘了后半步就会失同步，让计数器悄悄谎报积压。

有效状态：`open` · `in-progress` · `suspected-closed` · `closed` · `superseded`。词汇表之外的取值会被**拒绝**而非写入——解析器是宽容的，所以拼写错误不会失败：它会悄悄把该条目从所有计数器中剔除。`promoted` 会转到 `followups promote`，后者还会写出让该状态有所指的 TDE。

```bash
$ straymark followups set-status FU-002 closed
✓ FU-002: open → closed
  Counters: 2 open / 0 in-progress / 0 suspected-closed / 1 closed (was 3 / 0 / 0 / 0).
```

#### `straymark followups merge-driver <base> <ours> <theirs>` *(cli-3.41.0+)*

`.straymark/follow-ups-backlog.md` 的 git merge driver（#391）。注册表是 CLI 拥有的，因此每一个触碰 follow-ups 的并行 PR 都会在它上面产生冲突——而取其中一边再重跑 `drift --apply` 来解决冲突，会**悄悄回退另一边的关闭**（status 只存在于文件中，而重新提取会重新编号 id，所以即便比较 id 也无法检测到丢失）。接成 merge driver 后，冲突消失：git 把三个文件版本交给 CLI，结果被写回 `ours`。

该 merge 是**结构性的，而非文本性的**：条目跨两侧**按标题**匹配（id 是位置性的，无法在重新生成中存活；标题可以），并按如下规则调和：

| 情形 | 解决方式 |
|---|---|
| 同一条目，不同 status | 更高排名的 status 获胜（`open` < `in-progress` < `suspected-closed` < `closed`/`superseded`/`promoted`）——任一侧做出的关闭都得以存活。同排名分歧保留 `ours` 并报告到 stderr。 |
| 仅存在于 `theirs` 的条目 | 追加（若其 id 与 `ours` 中的条目冲突则重新编号）。 |
| 被 `theirs` 删除的条目 | 从 `ours` 中移除，除非 `ours` 更改了其 status（修改/删除 → 保留 + 报告）。 |
| `Notes` | 当 `theirs` 是 `ours` 的仅追加扩展时（`followups note` 的形态），`theirs` 获胜。 |
| Frontmatter | `fully_extracted_ailogs` 取并集，`last_scan` 取最新，计数器从合并后的正文重新计算。 |

退出码遵循 git 的 merge-driver 契约：`0` = 已合并（软冲突报告到 stderr），非零 = 未解决（git 回退为将该文件标记为冲突）。

**设置（每个克隆一次）——`straymark followups install-merge-driver [path]` *(cli-3.44.0+)*：**

```bash
straymark followups install-merge-driver
```

写入两个部分：`.gitattributes` 绑定（可提交，团队成员随之继承）以及该克隆 git config 中的 `merge.straymark-followups.driver`。幂等；若已存在绑定或已配置了不同的 driver，则保持不变并予以报告。`straymark init` 会以提示方式询问，也接受 `--merge-driver` / `--no-merge-driver` 用于无人值守安装。

> **每个克隆都需要。** `.git/config` 从不提交。拿到 `.gitattributes` 行却未运行该命令的同事会得到普通的文本冲突，而手工解决冲突可能会回退已做出的关闭。如果 git 报 `fatal: custom merge driver straymark-followups lacks command line`，说明该 driver 在 `.git/config` 中只配置了一半：请再次运行该命令。

手动等价操作：

```bash
echo '.straymark/follow-ups-backlog.md merge=straymark-followups' >> .gitattributes
git config merge.straymark-followups.driver 'straymark followups merge-driver %O %A %B'
```

#### `straymark followups new --title <title> --origin <origin> [--bucket <name>] [--status <s>] [--trigger <t>] [--destination <d>] [--cost <c>] [--work-verb <v> [--design-provenance <p>]] [--premise <p>] [--path <dir>]` *(cli-3.39.0+；声明类标志 cli-3.49.0+)*

创建来源为 **Charter 声明**（事前）的条目，此时尚不存在任何执行（#360）。此前的两条填充路径都假定来源是事后的：`drift --apply` 从 AILOG 提取，而在*声明时*做出的推迟——“Redis 的 CI job 不在范围内；登记这个覆盖缺口，使其被推迟而非被消音”——按设计先于任何 AILOG。

它关闭的是正确性风险，而非人机工程问题。由于缺少创建动词，提交该报告的采用者在 Charter 正文中前向引用了 `FU-011`，却没有任何东西为其预留；而 id 是在提取时按 `max(existing) + 1` 铸造的，于是下一次无关的 `drift --apply` 会把 `FU-011` 分配给别的条目，悄悄让 Charter 的引用指向错误的 follow-up。`new` 原子地分配并打印 id，因此当 Charter 引用它时该条目已经存在。

| 标志 | 默认值 | 描述 |
|------|--------|------|
| `--title <title>` | *（必填）* | 条目标题——之后每个读者首先看到的内容。 |
| `--origin <origin>` | *（必填）* | 决定推迟的文档，例如 `"CHARTER-06 §Scope"`。必填，因为 schema v1 要求每个条目都有来源。 |
| `--bucket <name>` | `charter-triggered` | 五个规范 bucket 之一。 |
| `--status <s>` | `open` | 初始状态。 |
| `--trigger` / `--destination` / `--cost` | `TBD` | 常规条目字段；未设置的写为 `TBD`，与模板的约定一致。 |
| `--premise <p>` | — | 条目所依赖的关键假设，使日后对它采取行动时只需几秒钟的复核。 |
| `--work-verb <v>` *(cli-3.49.0+)* | — | 声明的工作分类：`design` · `implement` · `audit` · `operate`。省略则条目保持未声明。见下方的 `followups declare`。 |
| `--design-provenance <p>` *(cli-3.49.0+)* | — | `new` · `upstream`，仅与 `--work-verb implement` 一起使用。 |

该条目写入时带 `Origin-class: ex-ante-planning` 且**不带 `Source-hash`**：没有 AILOG 可供哈希，而编造一个会让后续的 `drift --apply` 以为自己已经提取过它从未见过的东西。

```bash
$ straymark followups new --title "Redis CI job deferred" --origin "CHARTER-06 §Scope" --cost S
✓ FU-012 created in bucket `charter-triggered` (open).
  Counters: 3 open / 0 in-progress / 0 suspected-closed (total 3).

  Next: the id is assigned and written — cite FU-012 in the Charter body now, not a reserved guess.
```

#### `straymark followups declare <FU-NNN> --work-verb <v> [--design-provenance <p>] [--path <dir>]` *(cli-3.49.0+)*

为已有条目写入**声明的工作分类**：即 Baton 成本感知路由器读取的 `Work verb` / `Design provenance` 两行（#332）。此前没有任何动词能写入它们：`new` 没有对应的标志，`note` 只追加到 `Notes`（Baton 不读取该字段），`drift --apply` 提取时也不带它们。因此遵守“绝不手工编辑条目”的采用者没有受支持的方式来声明一个 follow-up（#432）。

- **词汇表会被校验。** `--work-verb` 接受 `design` · `implement` · `audit` · `operate`。`--design-provenance` 接受 `new` · `upstream`，且只能与 `implement` 一起使用：它说明所实现的设计是新的，还是已在上游确定；`upstream` 按机械性工作路由。无效输入会被拒绝，且不会写入任何内容。
- **作为整体写入。** 两行一起替换：写在原先的位置，若原先没有，则紧跟在 `Cost` 之后（与模板一致）。省略 `--design-provenance` 会**删除**先前的 provenance，使过时的值不会与新的 verb 配对。重复声明相同的值不会做任何改动。
- 计数器不受影响，但写入仍与其他所有动词一样经过同一条重算路径。

```bash
$ straymark followups declare FU-012 --work-verb implement --design-provenance new
✓ FU-012: undeclared → implement / new
```

`straymark followups status FU-NNN` 会显示该声明。对于词汇表之外的声明值，`straymark validate` 仍会给出（建议性）警告。自 cli-3.49.0 起，它会忽略注册表中被注释掉的格式示例（#431）。

> **`note`、`set-status`、`new` 和 `declare` 拒绝写入存在解析警告的注册表。** 针对被解析器误读的结构做手术式编辑可能损坏相邻条目，因此必须先修好变形的条目。`recount` 仍是批量手动分诊会话的逃生通道——也是这些动词算术是否正确的幂等校验。

---

### `straymark compliance [path] [--standard <name>] [--region <name>] [--all] [--output <format>]`

检查法规合规状态。默认评估其区域列于 `.straymark/config.yml` 的 `regional_scope` 中的标准（默认 `[global, eu]`）。当 `regional_scope` 包含 `china` 时，会加入六个中国框架。`--standard`、`--region` 和 `--all` 会运行你所请求的内容，与该范围无关。

**参数和标志：**

| 参数/标志 | 默认值 | 描述 |
|-----------|--------|------|
| `path` | `.`（当前目录） | 目标项目目录 |
| `--standard` | — | 检查特定标准：`eu-ai-act`、`iso-42001`、`nist-ai-rmf`、`china-tc260`、`china-pipl`、`china-gb45438`、`china-cac`、`china-gb45652`、`china-csl` |
| `--region` | — | 运行某区域的全部标准：`global`、`eu`、`china` 或 `all` |
| `--all` | — | 检查所有标准，忽略 `regional_scope` |
| `--output` | `text` | 输出格式：`text`、`markdown` 或 `json` |

优先级：`--standard` > `--all` > `--region` > 项目的 `regional_scope`。

**检查内容：**

全球 / 欧盟：

- **EU AI Act**：风险分类、伦理审查关联、DPIA 存在性、事件报告
- **ISO/IEC 42001**：治理策略、风险规划（ETH）、运营文档（AILOG/AIDEC）、附录 A 覆盖
- **NIST AI RMF**：MAP（AILOG）、MEASURE（TES）、MANAGE（ETH/INC）、GOVERN（策略 + ADR）、GenAI 风险覆盖（12 个 NIST 600-1 类别）

中国：

- **TC260 v2.0**：存在 TC260RA；高/很高/极严重等级要求审查；三项分级标准（场景 × 智能 × 规模）已填写
- **PIPL**：`pipl_applicable` 时存在 PIPIA；含敏感数据的文档关联到它；跨境传输已记录；按第 56 条留存 ≥ 3 年
- **GB 45438**：生成式内容存在 AILABEL；显式和隐式两条标识路径均已声明；必填元数据字段已填写
- **CAC 算法备案**：必要时存在 CACFILE；`cac_filing_status` 已显式设置；状态为 `*_approved` 时填写 `cac_filing_number`
- **GB/T 45652**：SBOM 与 MCARD 声明训练数据安全合规
- **CSL 2026**：每个 INC 都有 `csl_severity_level`；时限小时数与严重程度一致（1h ↔ particularly_serious、4h ↔ relatively_major）；较大及以上事件记录了 30 天事后审查

**示例：**

```bash
# 默认：仅运行其区域在 regional_scope 中的标准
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

# 仅运行六个中国框架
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

# 单个中国框架
$ straymark compliance --standard china-pipl --output json
[{"standard":"ChinaPipl","standard_label":"China PIPL","checks":[...],"score":100.0}]

# 强制运行所有标准，忽略 regional_scope
$ straymark compliance --all
```

> **启用说明**：不带参数的 `straymark compliance` 仅在范围包含 `china` 时才评估中国框架。在 `.straymark/config.yml` 中添加：
>
> ```yaml
> regional_scope:
>   - global
>   - eu
>   - china
> ```
>
> 使用 `--standard china-*` 或 `--region china` 可在不纳入范围的情况下临时运行它们。参见安装在 `.straymark/00-governance/` 下的 `CHINA-REGULATORY-FRAMEWORK.md` 指南。

---

### `straymark metrics [path] [--period <period>] [--output <format>]`

显示治理指标和文档统计。

**参数和标志：**

| 参数/标志 | 默认值 | 描述 |
|-----------|--------|------|
| `path` | `.`（当前目录） | 目标项目目录 |
| `--period` | `last-30-days` | 时间段：`last-7-days`、`last-30-days`、`last-90-days` 或 `all` |
| `--output` | `text` | 输出格式：`text`、`markdown` 或 `json` |

**包含的指标：**

- 指定时间段内按类型统计的文档数量
- 审查合规率：`review_required` 文档中已记录 `review_outcome` 的百分比 *(自 cli-3.50.0 起；此前为下方的按状态数据)*
- 已记录的审查结果 *(cli-3.50.0+)*：这些文档中各 `review_outcome` 的数量
- 同一批文档**按状态**：已达到 `accepted`/`superseded` 的百分比
- 风险分布（low/medium/high/critical）
- Agent 活动（每个 Agent 的文档数）
- 与上一时期的趋势对比（↑/↓/→）

**示例：**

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

**如何解读审查数据** *(cli-3.50.0+，#444)*：

- **合规率统计的是已记录的审查。** 它依据 frontmatter 中最新的 `review_outcome`，这是 `DOCUMENTATION-POLICY.md` 定义的关闭信号，也是 `validate --check-pending-reviews` 所使用的信号。三种结果都计入，而不仅是 `approved`。
- **按状态的数据回答的是另一个问题。** 文档可能处于 `accepted` 状态，却没有任何已记录的审查：AILOG 和 AIDEC 创建时即为 `accepted`。在 cli-3.50.0 之前，该数据是主要指标，因此如果审查已完成但未记录，升级后合规率会下降。可用 `straymark approve` 进行记录。
- **审查结果只是元数据汇总。** 它不验证由谁签署。每个文档按其当前结果计一次；`## Approval` 中保留的早期轮次不计入。
- **没有需要审查的内容不等于 100%。** 当该时间段内没有文档需要审查时，text 和 Markdown 输出显示 `N/A — no reviews required`。`0%` 表示存在需要审查的文档，但没有任何已记录的审查。

**JSON 中的现有内容均不变。** `review_compliance.reviewed`、`review_compliance.rate` 以及 "Reviews completed" 趋势仍为**按状态**的数据。新增三项：

- `review_compliance.outcomes`：`approved`、`revisions_requested`、`rejected`、`missing` 和 `unrecognized`（三个允许值之外的值，不计为审查）。五者之和等于 `total_requiring_review`。
- `review_compliance.outcome_rate`：主要合规率；没有需要审查的文档时为 `null`。**此时 `rate` 仍为 `100.0`**，因此展示前请先检查分母。
- `trends` 末尾新增一项 "Reviews with a recorded outcome"。

---

### `straymark analyze [path]... [--threshold <N>] [--output <format>] [--top <N>]`

使用认知复杂度和圈复杂度指标分析代码复杂度，由 [arborist-metrics](https://crates.io/crates/arborist-metrics) 驱动。

**参数和标志：**

| 参数/标志 | 默认值 | 描述 |
|-----------|--------|------|
| `path` | `.`（当前目录） | 待分析的文件或目录，一个或多个 *（自 cli-3.51.0 起支持多个路径和单个文件）* |
| `--threshold` | `8`（或来自配置） | 认知复杂度阈值 |
| `--output` | `text` | 输出格式：`text`、`json` 或 `markdown` |
| `--top` | — | 仅显示复杂度最高的前 N 个函数 |

**支持的语言：** Rust, Python, JavaScript, TypeScript, Java, Go, C, C++, C#, PHP, Kotlin, Swift

**路径** *(cli-3.51.0+)*。非源代码文件会被跳过并给出警告。不存在的路径是错误，因此请不要把已删除的文件列入其中。在 cli-3.51.0 之前，单个文件总是给出 0 个函数，且没有警告（[issue #456](https://github.com/StrangeDaysTech/straymark/issues/456)）。

**退出码：** 即使有函数超过阈值也为 `0`。要让 CI 作业失败，请读取 JSON 中的 `summary.above_threshold`。

**阈值解析顺序：** CLI 标志 → `.straymark/config.yml` → 默认值 (8)

**配置**（可选，在 `.straymark/config.yml` 中）：

```yaml
complexity:
  threshold: 8
```

**示例：**

```bash
# 分析当前目录
$ straymark analyze

# 自定义阈值并显示前 10 名
$ straymark analyze --threshold 5 --top 10

# 仅分析你修改过的内容，以 JSON 输出
$ straymark analyze $(git diff --name-only --diff-filter=d HEAD) --output json

# 分析指定项目
$ straymark analyze /path/to/project
```

**输出示例：**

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

> **注意：** 此命令无需 `straymark init` 即可工作。它操作源文件，而非 StrayMark 文档。`analyze` 功能可在编译时通过 `--no-default-features` 禁用。

> **文档触发：** AI Agent 使用 `straymark analyze <changed-files> --output json` 作为确定何时创建 AILOG 文档的主要方法。如果 JSON 输出中 `summary.above_threshold > 0`，Agent 应创建 AILOG。当 CLI 不可用时，Agent 回退到 >20 行业务逻辑的启发式规则。

> **由 arborist-metrics 驱动：** 认知复杂度与圈复杂度因子由 [`arborist-metrics`](https://github.com/StrangeDaysTech/arborist-metrics/) 计算——这是我们开源的 Rust 多语言代码度量库，由 StrangeDaysTech S.A.S. de C.V. 开发。也可在 [crates.io](https://crates.io/crates/arborist-metrics) 作为独立库使用。

---

### `straymark analyze declared-vs-wired [path] [--profile <name> | --declared-glob … --wired-glob … --declared-pattern … --wired-pattern …] [--show-orphans] [--output <format>]` *(cli-3.18.0+)*

标记在实现侧**没有接线对应物**的已声明符号——即*“声明了表层但未接线”*反模式的子类 5（客户端 IPC/RPC proxy 方法 vs 服务端接口）。由 LNXDrive 的 N=2 验证（发现 [#209](https://github.com/StrangeDaysTech/straymark/issues/209)/[#210](https://github.com/StrangeDaysTech/straymark/issues/210)）结晶而来；见 `.straymark/00-governance/POLISH-CHARTER-PATTERN.md`。

它是一个**由配置驱动的集合差**，本质上与语言/IPC 无关：你提供一个*声明*侧和一个*接线*侧，各为 `(glob, regex)` 对；每个 regex 的**捕获组 1** 即符号名。命令报告 **D \ W**（已声明但未接线），以及在 `--show-orphans` 下报告 **W \ D**（已接线但从未声明）。

**参数与标志：**

| 参数/标志 | 默认 | 说明 |
|---------------|---------|-------------|
| `path` | `.` | 目标目录 |
| `--profile` | — | 来自 `.straymark/config.yml` 的命名 profile（`declared_vs_wired.profiles`）。可替代四个内联标志。 |
| `--declared-glob` | — | 声明文件的 glob（相对于 `path`，proxy/stub/客户端）。 |
| `--wired-glob` | — | 实现文件的 glob（相对于 `path`，daemon/服务端接口）。 |
| `--declared-pattern` | — | 对声明文件的 regex；**捕获组 1** = 符号名。 |
| `--wired-pattern` | — | 对接线文件的 regex；**捕获组 1** = 符号名。 |
| `--show-orphans` | off | 同时报告已接线但从未声明的符号（`W \ D`）。 |
| `--output` | `text` | `text`、`json` 或 `markdown`。 |

必须传入 `--profile` **或**全部四个内联 glob/pattern，二者选一。

**退出码：** `0` 干净（每个已声明符号都已接线）；`1` 至少一个已声明符号没有接线对应物（一个发现）——适合作为 CI 门禁。

**配置**（可选，在 `.straymark/config.yml`）：

```yaml
declared_vs_wired:
  profiles:
    - name: dbus
      declared_glob: "client/**/*.rs"     # GTK 客户端的 D-Bus proxy
      declared_pattern: "fn (\\w+)"
      wired_glob: "daemon/src/interface.rs" # daemon 已实现的接口
      wired_pattern: "fn (\\w+)"
```

**示例：**

```bash
# 内联（一次性）
$ straymark analyze declared-vs-wired \
    --declared-glob "client/**/*.rs" --declared-pattern 'fn (\w+)' \
    --wired-glob "daemon/**/*.rs"    --wired-pattern 'fn (\w+)'

# 命名 profile（提交一次），JSON 供 CI 使用
$ straymark analyze declared-vs-wired --profile dbus --output json
```

**输出示例：**

```
  StrayMark Analyze — declared-vs-wired
  /home/user/project
  Profile: dbus   Symbols: 12 declared / 11 wired

  ✗ 1 declared symbol(s) with NO wiring counterpart:
    - complete_auth_with_tokens  (client/src/proxy.rs)

  → a declared surface with no implementation is the "surface declaration
    without wiring" anti-pattern (POLISH-CHARTER-PATTERN.md sub-class 5).
```

> **v0 范围：** 这是机械化可处理的 cross-stack 检查（子类 5）。子类 1–4 的基于 AST 的变体（env-var 文档、metric instrument、HTML embed、公共路由标记）以及动态运行时检查仍由各项目自行处理——见模式文档的 Open questions。

---

### `straymark audit [path] [--from <date>] [--to <date>] [--system <name>] [--output <format>]`

生成包含时间线、可追溯性映射和合规摘要的审计跟踪报告。

**参数和标志：**

| 参数/标志 | 默认值 | 描述 |
|-----------|--------|------|
| `path` | `.`（当前目录） | 目标项目目录 |
| `--from` | — | 审计期间的开始日期（YYYY-MM-DD） |
| `--to` | — | 审计期间的结束日期（YYYY-MM-DD） |
| `--system` | — | 按系统/组件名称过滤（匹配 tags 和 title） |
| `--output` | `text` | 输出格式：`text`、`markdown`、`json` 或 `html` |

**报告包含：**

- 所有文档的时间顺序时间线，含类型、标题、Agent 和风险级别
- 显示文档关系链的可追溯性映射（例如 REQ → ADR → AILOG → TES）
- 风险分布（low/medium/high/critical）
- 合规摘要（EU AI Act、ISO 42001、NIST AI RMF 评分）

**输出格式：**

| 格式 | 用途 |
|------|------|
| `text` | 终端查看（带颜色和格式） |
| `markdown` | 包含在 PR、Wiki 或报告中 |
| `json` | 与外部工具集成 |
| `html` | 独立报告，含样式表格和 SVG 风险图表 |

**示例：**

```bash
# 完整审计报告
$ straymark audit

# 2026 年 Q1 审计
$ straymark audit --from 2026-01-01 --to 2026-03-31

# 按系统过滤审计
$ straymark audit --system auth-service

# 生成 HTML 报告
$ straymark audit --from 2026-01-01 --to 2026-03-31 --output html > audit-q1.html

# 为 PR 生成 Markdown
$ straymark audit --output markdown
```

---

### `straymark explore [path]`

在终端界面（TUI）中交互式浏览和阅读 StrayMark 文档。

**参数：**

| 参数 | 默认值 | 描述 |
|------|--------|------|
| `path` | `.`（当前目录） | 目标项目目录 |

**标志：**

| 标志 | 默认值 | 描述 |
|------|--------|------|
| `--lang <code>` | 从项目解析（见下方） | TUI 界面与框架治理文档的显示语言（`en`、`es`、`zh-CN`）。缺少翻译时静默回退到英文。 |

**语言解析顺序**（自 cli-3.5.2 起）：

1. 提供 `--lang <code>` 标志时优先
2. `.straymark/config.yml` 文件存在时使用其中的 `language` 字段（即便是显式的 `language: en` 也视为用户的明确选择）
3. 环境变量 `$LC_ALL` / `$LANG`，映射到受支持的语言（如 `zh_CN.UTF-8` → `zh-CN`，`es_MX.UTF-8` → `es`）。繁体中文（`zh_TW` / `zh_HK`）及其他不受支持的 locale 会跳到下一项
4. `en`

**功能特性：**

- 双面板布局：导航树 + 文档查看器
- 元数据面板，显示状态、置信度、风险、标签和关联链接
- Markdown 渲染，支持颜色、表格、代码块和标题缩进
- 通过超链接在关联文档间导航
- 按文件名、标题、标签或日期搜索
- 全屏文档模式，`j` / `k` 作为 `↓` / `↑` 的替代按键
- 本地化感知：框架文档（`QUICK-REFERENCE`、`AGENT-RULES`、中国合规指南等）按 `.straymark/config.yml` 中的 `language` 或 `--lang` 提供对应语言版本

**快捷键：**

| 按键 | 操作 |
|------|------|
| `↑↓` / `j/k` | 导航 / 滚动 |
| `Enter` | 展开分组 / 打开文档 |
| `Tab` | 切换面板：导航 → 元数据 → 文档 |
| `f` | 切换全屏文档 |
| `/` | 搜索 |
| `L` | 切换显示语言（`en → es → zh-CN`） |
| `Esc` | 返回 / 折叠 / 清除搜索 |
| `?` | 帮助弹窗，显示所有快捷键 |
| `q` | 退出 |

**示例：**

```bash
$ straymark explore                       # 使用 config.language（默认 en）
$ straymark explore --lang zh-CN          # 以简体中文浏览框架文档
$ straymark explore --lang es             # 会话内切换到西班牙语
```

> **注意：** `explore` 命令需要 `tui` feature（默认启用）。如需不含此功能编译：`cargo build --no-default-features`。

---

### `straymark about`

显示版本、作者和许可证信息。

**示例：**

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

### `straymark architecture <generate|sync|validate>` *(cli-3.25.0+，实验性)* {#straymark-architecture-generatesyncvalidate-cli-3250-experimental}

编写并维护驱动 Loom 架构计划视图（Spec 002）的**架构模型**：一个语义化的 `model.yml`（组件 → 文件 glob + 层级 + 链接），搭配一份 `plan.drawio` 蓝图，二者由一个稳定的 `component_id` 关联（即 BIM 中"模型与图纸"的拆分）。该模型之上的文本投影是 `straymark status --where`；其可视化叠加层是 Loom（A2）。

> ⚠️ **实验性（Loom v0）。** 模型 schema、DrawIO 约定以及命令接口都可能在没有弃用周期的情况下更改。三个子命令默认都操作 `.straymark/architecture/`；`--out <dir>` 可覆盖该路径。

**`straymark architecture generate [path] [--force] [--out <dir>]`**——通过挖掘你的代码库结构（每个源目录对应一个组件，glob `dir/**`）并结合 ADR 信号（C4 Mermaid 图 + "Affected Components" 表可改进标签并添加链接）来写出 `model.yml` + `plan.drawio` 的初稿。挖掘器会向下穿过*容器*目录（`internal/`、`src/`、`pkg/`、`lib/`、`app/`、`modules/` 等），使得像 `internal/modules/<x>` 这样的树会拆分为真实的组件，而不是挤成一个大块；并会跳过构建*脚手架*（`src/main/java`、`src/main/kotlin` 等），从而把 Maven/Gradle 模块归属到其模块目录，而不是塌缩成单个 `main` 方块。组件会落在占位的 `unassigned` 层，而 `.straymark` 的 00–09 阶段为层级列表提供种子——之后你再手动精修（重新分配/重命名层级、收紧 glob、添加链接）。`--force` 会覆盖已有的产物。

> **按你的技术栈调整扫描（`config.yml`）。** 种子开箱即用就具备语言与结构感知，但你可以通过 `.straymark/config.yml` 中的 `architecture:` 区块为非默认生态扩展它。这些列表是**叠加式**的——它们扩展内置默认值，绝不替换：
>
> ```yaml
> architecture:
>   source_extensions:   [rb, ex, exs, gleam]   # 添加种子应统计的语言
>   container_dirs:      [services, domains]     # 额外要向下穿过的目录
>   scaffolding_prefixes: [src/main/java]        # 额外要跳过的构建脚手架（已含 Maven/Gradle 默认值）
>   excluded_dirs:       [generated]             # 额外要跳过的目录
> ```
>
> 状态叠加本身（glob → 文件匹配）已经与语言无关；这里只塑造生成的种子。

**`straymark architecture sync [path] [--out <dir>] [--apply]`**——**仅追加**的对账：检测尚未被模型覆盖的新顶层源目录 / ADR 组件，并将它们追加到 `model.yml` + `plan.drawio`，**绝不**破坏人工编辑或 DrawIO 几何布局。默认为试运行；`--apply` 才会写入。

**`straymark architecture validate [path] [--out <dir>] [--output <text|json|markdown>]`**——报告模型与计划之间的完整性信号：**undrawn**（组件没有对应的 DrawIO 单元格）、**unmodeled**（DrawIO 单元格在模型中不存在）、**empty**（glob 在磁盘上未匹配到任何文件）。一旦发现任何信号即**以 1 退出**（可用于 CI 门禁）。当 `plan.drawio` 缺失时，降级为仅做 glob 覆盖检查。

| 子命令 | 关键标志 | 是否写入？ |
|---|---|---|
| `generate` | `--force`、`--out` | 是（没有 `--force` 时拒绝覆盖） |
| `sync` | `--apply`、`--out` | 仅在 `--apply` 时（仅追加） |
| `validate` | `--output`、`--out` | 否（只读；任何信号都以 1 退出） |

**示例：**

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

### `straymark loom serve [path] [--port <port>] [--no-open]` *(cli-3.24.0+，实验性)*

启动 **Loom**——实验性知识图谱可视化服务器：一个仅回环、只读的 Web 仪表板，将项目的 StrayMark 文档渲染为实时力导向图（节点按 Louvain 社区着色、按连接度调整大小；节点面板和语料统计面板；服务器端的元数据/日期过滤器；选中节点会点亮其完整的关系线索；对被监视的 `.md` 文件的编辑会在一秒内更新已打开的浏览器）。

> ⚠️ **Loom 是实验性的（v0）。** 其 API、CLI 接口乃至其存在本身都可能在没有弃用周期的情况下更改或移除。`straymark-loom` 二进制文件**不**捆绑在 CLI 中——首次使用时从 `loom-*` GitHub 发布按需下载，并缓存在 `~/.straymark/bin/`。每次启动都会检查 GitHub，如有更新的版本则下载。离线时使用缓存的版本。

**参数和标志：**

| 参数/标志 | 默认值 | 描述 |
|---|---|---|
| `path` | `.`（当前目录） | 项目目录。如果存在 `.straymark/` 子目录则监视它，否则监视目录本身 |
| `--port` | `7700` | 在 `127.0.0.1` 上服务的端口 |
| `--no-open` | off | 不自动打开浏览器 |

**安全态势：** 仅绑定 `127.0.0.1`（否则拒绝启动），拒绝非回环 `Host` 头（防 DNS 重绑定），且从不写入被监视的目录。

**示例：**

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

StrayMark 提供一组 skills（slash 命令）供 AI 助手内使用（Claude Code、Antigravity CLI、Codex CLI、Qoder、Qwen Code、Cursor、通用 Agent 运行时）。每个 skill 在 `straymark init` 时以 5 种平行形式安装：

- `.claude/skills/<skill>/SKILL.md`（Claude — frontmatter 含 `allowed-tools`）
- `.codex/skills/<skill>/SKILL.md` *(fw-4.19.0+)*（Codex — 最小 frontmatter，仅 `name`+`description`；由 Claude 变体生成）
- `.qoder/skills/<skill>/SKILL.md`（Qoder — 与 Claude 变体相同的完整 frontmatter）
- `.qwen/skills/<skill>/SKILL.md` *(fw-4.41.0+)*（Qwen Code — 与 Claude 变体相同的完整 frontmatter）
- `.agent/skills/<skill>/SKILL.md` *(fw-4.42.0+)*（Antigravity CLI `agy` — 最小 frontmatter，由 Claude 变体生成；`.agent/` 是 Antigravity 的工作区定制化根目录之一）

Claude、Antigravity、Qoder 和 Qwen Code 都直接从项目树发现 skills。**Codex 是例外：它仅从 `~/.codex/skills/`（用户级）读取 skills**——在 `straymark init` 之后（以及每次框架更新之后）运行一次 `straymark install-skills --agent codex`，从 `.codex/skills/` 填充该目录。对 Qoder 和 Qwen Code 而言，对应命令（`--agent qoder`、`--agent qwen`）是可选的：它把 skills 复制到 `~/.qoder/skills/` 或 `~/.qwen/skills/`，以便在本项目之外也能使用。

| Skill | 用途 | 产生的文件 |
|---|---|---|
| `/straymark-status` | 检查近期变更的文档合规状态。 | 无（read-only） |
| `/straymark-new` | 交互式创建任意类型的文档。从上下文建议最佳匹配。 | `.straymark/<type-dir>/<TYPE>-YYYY-MM-DD-NNN-*.md` |
| `/straymark-ailog` | 快速 AILOG 创建快捷方式。 | `.straymark/07-ai-audit/agent-logs/AILOG-*.md` |
| `/straymark-aidec` | 快速 AIDEC 创建快捷方式。 | `.straymark/07-ai-audit/decisions/AIDEC-*.md` |
| `/straymark-adr` | 快速 ADR 创建快捷方式。 | `.straymark/02-design/decisions/ADR-*.md` |
| `/straymark-mcard` | 交互式 Model Card 创建流程。 | `.straymark/09-ai-models/MCARD-*.md` |
| `/straymark-sec` | 交互式 SEC（安全评估）流程。 | `.straymark/08-security/SEC-*.md` |
| `/straymark-charter-new` *(fw-4.12.0+)* | 搭建 Charter——声明式的事前工作单元。封装 `straymark charter new`（slug 派生、顺序编号、模板替换）；skill 负责来源/工作量选择以及“先侦察后声明”的纪律。 | `.straymark/charters/NN-slug.md` |
| `/straymark-followups` *(fw-4.22.0+)* | 维护 follow-ups backlog 注册表（`AGENT-RULES.md §13`）：会话开始时从规范注册表回答“有什么待办？”，提交前运行 `followups drift --apply` 使注册表与 AILOG 进入同一提交，Charter 关闭后进行分诊，以及由操作员把关的 `promote`。`straymark followups` 之上的薄封装——绝不编辑 CLI 拥有的计数器。 | 无直接产物（写入经由 `straymark followups drift --apply` / `promote` → `.straymark/follow-ups-backlog.md`，promote 时生成 TDE） |
| `/straymark-audit-prompt CHARTER-ID` *(fw-4.9.0+)* | 在规范路径处生成 Charter 的统一审计 prompt。封装 `straymark charter audit --prepare`。操作员随后在同一仓库中打开 N 个审计员 CLI，在每个中调用 `/straymark-audit-execute`——无需复制/粘贴。 | `.straymark/audits/<CHARTER-ID>/audit-prompt.md` |
| `/straymark-audit-execute [CHARTER-ID]` *(fw-4.9.0+)* | **在审计员 CLI 中运行**（agy、claude-cli、copilot-cli、codex-cli 等）。从磁盘读取已准备的 prompt，使用 tool use 进行审计并引用 `path:line`，写入以审计员模型 id 为键的报告。CHARTER-ID 参数可选——自动发现该模型尚未写出报告的 prompt。 | `.straymark/audits/<CHARTER-ID>/report-<sluggified-model-id>.md` |
| `/straymark-audit-review CHARTER-ID` *(fw-4.9.0+)* | `/straymark-audit-prompt` 的对应部分。读取 `.straymark/audits/<CHARTER-ID>/` 下的 N 份报告，对照实际代码核实每个 finding（并行 Explore agents），生成七节合并的 `review.md`（执行摘要、范围、按审计员评估、修复计划 P0-P4、丢弃的 findings、审计员评分、致谢），并运行 `straymark charter audit --merge-reports --merge-into` 将 `external_audit:` 追加到 Charter 遥测中。如果遥测尚不存在（Charter 尚未关闭），则写入 `external-audit-pending.yaml` 作为记录。请关闭 Charter，然后再合并。 | `.straymark/audits/<CHARTER-ID>/review.md`，`external_audit:` 数组合并入遥测（或 pending YAML） |
| `/straymark-architecture` *(fw-4.29.0+，实验性)* | 生成架构模型并与你一起精炼：层级、链接、绘图和校验。 | `.straymark/architecture/model.yml`、`plan.drawio` |
| `/straymark-architecture-sync` *(fw-4.29.0+，实验性)* | 将新的源目录和 ADR 组件加入模型，不触碰你的编辑。 | 同上 |
| `/straymark-loom` *(fw-4.29.0+，实验性)* | 从 Agent 启动、停止或检查 Loom 服务器。 | 无 |

### Skill vs CLI

三个审计 skill 是 CLI 命令和流程纪律的**封装**。`.straymark/audits/` 下的规范路径、统一的 prompt 模板、schema 验证、`external_audit` 的结构全部位于 CLI + 框架中——skills 处理对话内的使用体验：引导操作员走完审计周期，无需手动管理文件。**操作员从不复制/粘贴 prompt 或报告**——skills 通过规范文件系统路径交换产物。

在没有 AI 助手参与的情况下使用 StrayMark 的采用者，可直接通过 `straymark charter audit`（`--prepare` / `--merge-reports [--merge-into <path>]`）驱动相同工作流。`.straymark/audits/<id>/audit-prompt.md` 中的审计 prompt 在没有审计员 CLI 时粘贴到聊天类 LLM 中同样有效——skill 只是自动化文件交换。

### 审计检查点 *(fw-4.8.0+)*

`.straymark/00-governance/AGENT-RULES.md` §12 规定了一个工作流检查点：Agent 在一个特定时刻主动提议审计——当 Charter 实现完成、漂移检查干净，且尚未调用 `charter close` 时。建议根据启发式给出“是/否”（安全面、新组件、AILOG 风险、复杂度）。外部审计**完全可选**；检查点是**软性**的——永不阻塞 `charter close`，永不强制（v0+v1 的永久设计决策）。

---

## 环境变量

| 变量 | 描述 |
|------|------|
| `GITHUB_TOKEN` | GitHub 个人访问令牌，用于经过身份验证的 API 请求。在下载版本时有助于避免速率限制。 |
| `CODEX_HOME`、`QODER_CONFIG_DIR`、`QWEN_HOME` | Codex、Qoder 和 Qwen Code 的主目录。`install-skills` 和 `validate --agent` 使用它们。 |
| `LC_ALL`、`LANG` | 当 `--lang` 和 `config.yml` 都未设置语言时，`explore` 使用的语言。 |

---

## 退出码

| 代码 | 含义 |
|------|------|
| `0` | 成功 |
| `1` | 命令失败，或检查发现了问题 |
| `2` | 参数错误 |

失败信息打印到 stderr。`validate`、`charter drift` 和其他检查的发现输出到 stdout，因为它们就是结果。

**以下命令在发现问题时以 1 退出**，因此可用作 CI 门禁：`validate`（错误，而非警告）、`charter drift`、`followups drift`、`analyze declared-vs-wired` 和 `architecture validate`。

**以下情况即使你可能预期失败，也以 0 退出：**

- 在没有 StrayMark 的项目中运行 `status`、`validate`、`metrics`、`compliance` 和 `audit`。它们会打印“StrayMark is not installed”。
- `compliance` 得分较低，以及 `analyze` 存在超过阈值的函数。
- `update` 的两项更新中有一项失败。
