# 第三方技能来源与许可证登记

本目录同时存放本 fork 自写内容与第三方技能。本文件登记第三方技能的**上游来源、版本、上游路径、许可证**以及**安装时做的适配**，便于审计与后续升级。

- 第三方技能正文保留上游语言（英文）、流程与判断逻辑；本次只做工具入口层面的适配。
- 每个上游技能目录内均放置上游许可证全文副本 `LICENSE.txt`。
- 完整工具对照见 [using-superpowers/references/trae-tools.md](using-superpowers/references/trae-tools.md)。

## 上游 obra/superpowers（MIT）

- 上游仓库：<https://github.com/obra/superpowers>（许可证：MIT，版权归上游作者 Jesse Vincent）
- 安装版本：**v7.1.0**（commit `522986dabe61efd8bee711a6ffe30df679cf6195`，2026-12-11）
- 安装方式：与 `golddream-y/obsidian-ratel` 一致——只取上游 `skills/` 目录，原样放入本仓库 `.agents/skills/`；**不安装**插件引导层（`index.js`、`hooks/`、`gemini-extension.json`、`GEMINI.md`、`.opencode/`、`.pi/`、根 `scripts/`、根 `AGENTS.md`）。
- 升级方式：重新拉取上游对应版本，覆盖本目录下的同名技能，保留 `LICENSE.txt`、本文件与 `trae-tools.md` 的本地改动，并重新核对下面的适配表。

| 技能名称 | 上游路径 | 许可证 | 本次适配 |
|---|---|---|---|
| `brainstorming` | `skills/brainstorming/SKILL.md` | MIT | 仅迁移位置；正文未改写，子代理与可视化会话按 `trae-tools.md` 执行 |
| `diagnosing-superpowers` | `skills/diagnosing-superpowers/SKILL.md` | MIT | 仅迁移位置；正文未改写 |
| `dispatching-parallel-agents` | `skills/dispatching-parallel-agents/SKILL.md` | MIT | 仅迁移位置；并行派发按 `trae-tools.md` 的 `Agent` 语义执行 |
| `executing-plans` | `skills/executing-plans/SKILL.md` | MIT | 仅迁移位置；清单跟踪用 `TodoWrite` |
| `finishing-a-development-branch` | `skills/finishing-a-development-branch/SKILL.md` | MIT | 仅迁移位置；正文未改写 |
| `receiving-code-review` | `skills/receiving-code-review/SKILL.md` | MIT | 仅迁移位置；项目指令文件为根 `AGENTS.md` |
| `requesting-code-review` | `skills/requesting-code-review/SKILL.md` | MIT | 仅迁移位置；审查子代理按 `trae-tools.md` 派发 |
| `subagent-driven-development` | `skills/subagent-driven-development/SKILL.md` | MIT | 仅迁移位置；子代理不能再嵌套，见 `trae-tools.md` |
| `systematic-debugging` | `skills/systematic-debugging/SKILL.md` | MIT | 仅迁移位置；正文未改写 |
| `test-driven-development` | `skills/test-driven-development/SKILL.md` | MIT | 仅迁移位置；正文未改写 |
| `using-git-worktrees` | `skills/using-git-worktrees/SKILL.md` | MIT | 仅迁移位置；worktree 目录固定为 `.worktrees/`（已在 `.gitignore`） |
| `using-superpowers` | `skills/using-superpowers/SKILL.md` | MIT | 在 Platform Adaptation 列表增加一行 Trae 入口；新增 `references/trae-tools.md` |
| `verification-before-completion` | `skills/verification-before-completion/SKILL.md` | MIT | 仅迁移位置；正文未改写 |
| `writing-plans` | `skills/writing-plans/SKILL.md` | MIT | 仅迁移位置；计划落盘位置由根 `AGENTS.md` 收紧到 `docs/superpowers/plans/` |
| `writing-skills` | `skills/writing-skills/SKILL.md` | MIT | 仅迁移位置；项目约定文件为根 `AGENTS.md` |

## 本 fork 自写内容（非第三方）

以下内容由本 fork 维护，不适用上游许可证，升级 superpowers 时不得被覆盖：

| 路径 | 归属 | 说明 |
|---|---|---|
| `THIRD-PARTY.md` | 本 fork | 本文件：来源、版本与适配登记 |
| `using-superpowers/references/trae-tools.md` | 本 fork | 宿主工具对照；升级时保留 |

## 未纳入本目录的既有技能

`.claude/skills/release/` 是上游 CodeShellManager 自带的发版准备技能，不属于 superpowers，也不在本 fork 的改造范围内；保持原状。
