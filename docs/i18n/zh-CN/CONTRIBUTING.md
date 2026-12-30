# 为 StrayMark 做贡献

感谢你有兴趣为 StrayMark 做贡献！本文档提供贡献者的指南和相关信息。

**语言**: [English](../../../CONTRIBUTING.md) | [Español](../es/CONTRIBUTING.md) | 简体中文

## 目录

- [行为准则](#行为准则)
- [贡献者许可协议 (CLA)](#贡献者许可协议-cla)
- [如何贡献？](#如何贡献)
- [开发环境设置](#开发环境设置)
- [Pull Request 流程](#pull-request-流程)
- [风格指南](#风格指南)
- [文档标准](#文档标准)

---

## 行为准则

本项目遵循我们的[贡献者契约行为准则](../../../CODE_OF_CONDUCT.md)（[简体中文](CODE_OF_CONDUCT.md)）。参与即表示你同意遵守此准则。

简而言之：在所有互动中保持尊重、包容和建设性。骚扰、歧视和恶意行为不被容忍。请在贡献前阅读[完整行为准则](CODE_OF_CONDUCT.md)。

---

## 贡献者许可协议 (CLA)

本项目要求所有贡献者在 Pull Request 合并前签署**贡献者许可协议 (CLA)**。我们使用 [CLA Assistant](https://cla-assistant.io/) 管理此流程。

### 工作流程

1. 当你提交第一个 Pull Request 时，CLA Assistant 会自动发布评论，要求你签署 CLA。
2. 点击评论中的链接查看并签署协议。
3. CLA 只需签署一次——涵盖你对本项目的所有未来贡献。
4. 签署后，CLA Assistant 将更新 PR 检查状态，你的贡献即可进入审查流程。

如果你对 CLA 有疑问，请开启一个[讨论](https://github.com/StrangeDaysTech/straymark/discussions)。

---

## 如何贡献？

### 报告 Bug

在创建 Bug 报告之前，请检查现有 Issue 以避免重复。

**报告 Bug 时，请包含：**

- 清晰、描述性的标题
- 重现行为的步骤
- 预期行为
- 实际行为
- 截图（如适用）
- 环境详情（操作系统、AI 平台等）

### 建议功能

欢迎功能建议！请包含：

- 功能的清晰描述
- 它解决的问题
- 可能的实现方案
- 你考虑过的替代方案

### 改进文档

文档改进非常受重视：

- 修正错别字或不清晰的措辞
- 添加示例
- 改进说明
- 翻译为其他语言

### 提交代码

代码贡献应该：

- 修复 Bug 或实现功能
- 包含适当的测试（如适用）
- 遵循项目的风格指南
- 根据需要更新文档

---

## 开发环境设置

### 前提条件

- **Git**
- **文本编辑器**（推荐 VS Code）
- **Rust 工具链**（用于 CLI 开发——通过 [rustup.rs](https://rustup.rs/) 安装）
- **Node.js 20+**（可选，用于 markdownlint）

### 设置步骤

1. **Fork 仓库**

   在 [GitHub 仓库页面](https://github.com/StrangeDaysTech/straymark) 点击 "Fork"。

2. **克隆你的 Fork**
   ```bash
   git clone https://github.com/your-username/straymark.git
   cd straymark
   ```

3. **安装 pre-commit 钩子**
   ```bash
   printf '#!/bin/sh\nstraymark validate --staged\n' > .git/hooks/pre-commit
   chmod +x .git/hooks/pre-commit
   ```

4. **接入 follow-ups merge driver**
   ```bash
   straymark followups install-merge-driver
   ```

   本仓库提交了一行 `.gitattributes`，将
   `.straymark/follow-ups-backlog.md` 绑定到一个结构化的 merge driver，因为若不如此，
   该注册表必然会在并行 PR 之间产生冲突，而“显而易见”的解决方式会悄悄回退已做出的关闭
   （[#391](https://github.com/StrangeDaysTech/straymark/issues/391)）。

   接入的另一半位于 `.git/config` 中，它从不提交——因此**每个克隆都必须运行一次该命令**。
   如果跳过，git 会把注册表当作纯文本合并，冲突就会再次出现。

5. **安装开发工具（可选）**
   ```bash
   # Markdown 检查
   npm install -g markdownlint-cli
   ```

6. **创建分支**
   ```bash
   git checkout -b feat/your-feature-name
   # 或
   git checkout -b fix/your-bug-fix
   ```

7. **进行修改并验证**
   ```bash
   straymark validate
   ```

---

## Pull Request 流程

### 提交前

- [ ] 成功运行 `straymark validate`
- [ ] 如果修改了 Rust 代码，请在仓库根目录运行 `cargo test`。CI 会构建代码，但不运行测试
- [ ] 根据需要更新文档
- [ ] 将自己添加到 CONTRIBUTORS.md（如适用）
- [ ] 编写清晰的 PR 描述

### PR 标题格式

使用约定式提交格式：

```
type(scope): description

Examples:
feat(templates): add template for security reviews
fix(validation): correct regex for file naming
docs(readme): clarify installation steps
chore(ci): update GitHub Actions workflow
```

**类型：**
- `feat` - 新功能
- `fix` - Bug 修复
- `docs` - 文档变更
- `chore` - 维护任务
- `refactor` - 代码重构
- `test` - 测试添加或修复

### PR 描述模板

```markdown
## 摘要
变更的简要描述

## 动机
为什么需要这个变更？

## 变更内容
- 变更 1
- 变更 2

## 测试
这些变更是如何测试的？

## 检查清单
- [ ] `straymark validate` 通过
- [ ] 文档已更新
- [ ] 未包含敏感信息
```

### 审查流程

1. 维护者将审查你的 PR
2. 处理任何请求的变更
3. 批准后，维护者将合并

---

## 风格指南

### Markdown

- 使用 ATX 风格标题（`#`、`##` 等）
- 使用带语言标识符的围栏代码块
- 使用表格展示结构化数据
- 在可行的情况下保持行宽在 120 字符以内
- 使用空行分隔章节

### YAML Front-matter

```yaml
---
id: TYPE-YYYY-MM-DD-NNN
title: Clear, descriptive title
status: draft | accepted | deprecated
created: YYYY-MM-DD
# Additional fields as needed
---
```

### 文件命名

StrayMark 文档：
```
[TYPE]-[YYYY-MM-DD]-[NNN]-[description].md
```

- 描述部分使用小写字母
- 使用连字符分隔单词
- 描述保持简洁但清晰

### 脚本中的代码

- 使用清晰的变量名
- 为复杂逻辑添加注释
- 遵循 shell/PowerShell 最佳实践

---

## 文档标准

### 添加新的文档类型

如果你要提议新的文档类型：

1. **创建模板**
   - 将 `TEMPLATE-NEWTYPE.md` 添加到 `dist/.straymark/templates/`
   - 遵循现有模板模式

2. **更新治理文档**
   - `dist/.straymark/00-governance/DOCUMENTATION-POLICY.md`
   - `dist/.straymark/00-governance/AGENT-RULES.md`
   - `dist/.straymark/QUICK-REFERENCE.md`

3. **更新 Agent 配置**
   - `dist/dist-templates/directives/`（分发模板）

4. **更新验证**
   - 在 `core/src/document.rs` 中添加该类型
   - 在 `cli/src/validation.rs` 中添加其规则
   - `dist/.github/workflows/docs-validation.yml`

5. **记录变更**
   - 创建 ADR 说明新类型
   - 根据需要更新 README

### 编写模板

模板应包含：

- 完整的 YAML front-matter，包含所有字段
- 清晰的章节标题
- 占位文本说明每个章节应填写的内容
- 在有帮助的地方提供示例

### 编写治理文档

- 表述清晰无歧义
- 使用表格展示参考信息
- 包含示例
- 保持规则可操作

---

## CLI 开发

Rust 代码是一个包含四个 crate 的 Cargo workspace。请在仓库根目录运行以下命令。

| 目录 | Crate | 说明 |
|---|---|---|
| `core/` | `straymark-core` | 文档模型和知识图谱，由其他 crate 共享 |
| `cli/` | `straymark-cli` | `straymark` 命令 |
| `experiment-loom/` | `straymark-loom` | Loom，Web 视图（实验性） |
| `experiment-baton/` | `straymark-baton` | Baton，路由顾问（实验性） |

### 编译

```bash
cargo build
```

### 运行测试

```bash
cargo test --workspace        # 全部
cargo test -p straymark-cli   # 仅 CLI
```

### Release 构建

```bash
cargo build --release
```

Release 二进制文件经过 LTO 优化并精简以获得最小体积。

### 架构

```
cli/src/
├── main.rs              # 入口点和命令定义
├── commands/            # 每个命令一个文件或目录
├── validation.rs        # `straymark validate` 的规则
├── compliance.rs        # `straymark compliance` 的检查
├── followups.rs         # follow-ups 注册表
├── analysis_engine.rs   # 代码复杂度
├── metrics_engine.rs    # 治理指标
├── audit_engine.rs      # 审计报告
├── config.rs            # 已安装文件的校验和
├── download.rs          # GitHub Releases API
├── inject.rs            # CLAUDE.md、AGENTS.md 等文件中的规则
├── manifest.rs          # dist-manifest.yml
├── self_update.rs       # CLI 更新
└── tui/                 # `straymark explore`
```

### Skills

`dist/.claude/skills/` 中的 skills 是源文件。编辑其中一个之后：

1. 重新生成 Codex 和 Antigravity 版本：`cd cli && cargo run --bin gen_minimal_skills --features dev-tools`。CI 会检查它们是否一致。
2. 将该文件原样复制到 `dist/.qoder/skills/` 和 `dist/.qwen/skills/`。

> **注意**：每个组件都有自己的版本和标签（`fw-*`、`cli-*`、`loom-*`、`baton-*`）。详情参见 [CLI 参考手册](adopters/CLI-REFERENCE.md#版本管理)。

---

## 有疑问？

如果你对贡献有疑问：

1. 查看现有 [Issues](https://github.com/StrangeDaysTech/straymark/issues)
2. 查看 [Discussions](https://github.com/StrangeDaysTech/straymark/discussions)
3. 开启新的 Discussion 提问
4. 为特定 Bug 或功能开启 Issue

### 正在采用 StrayMark？

如果你正在真实项目中使用 StrayMark，并希望向上游发送遥测和发现：

1. 在 [Adopters 讨论类别](https://github.com/StrangeDaysTech/straymark/discussions/new?category=adopters)中**宣告采用**——这会记录你的采用情况以及你承诺分享的内容。
2. 使用 *Adopter feedback / upstream finding* 模板将**发现提交**为 Issue，并与你的采用讨论交叉链接。
3. 完整流程参见[采用者反馈指南](adopters/ADOPTER-FEEDBACK.md)和[采用者注册表](../../../ADOPTERS.md)。

---

## 致谢

贡献者将在以下位置获得认可：

- GitHub 贡献者图表
- 重要贡献的发布说明
- CONTRIBUTORS.md（针对持续贡献者）

感谢你帮助改进 StrayMark！

---

*StrayMark — 因为每一次变更都值得被记录。*

[Strange Days Tech](https://strangedays.tech)
