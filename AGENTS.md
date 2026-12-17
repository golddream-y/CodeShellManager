# CodeShellManager — 团队 fork 工程入口

> **适用仓库：** 本文件只服务 `golddream-y/CodeShellManager`（下称「本 fork」）。上游是
> `umage-ai/CodeShellManager`。
>
> **强制规则只有一个入口：[CLAUDE.md](CLAUDE.md)。** 本文件不复述其中的规则、发布流程与门禁细节；
> 开始任何工作前先读它，需要判断时回到原文对应小节。架构、分层与决策理由见 [docs/plan.md](docs/plan.md)，
> 提交与评审约定见 [.github/CONTRIBUTING.md](.github/CONTRIBUTING.md)。
>
> **优先级：** 用户与系统的直接指令 > 本文件 > superpowers 技能正文 > 宿主默认行为。
> 本文件与 `CLAUDE.md` 冲突时以 `CLAUDE.md` 为准；两者都不覆盖时，按仓库既有代码与测试的契约办。

## 1. 项目认知与边界

CodeShellManager 是 Rust（egui + wgpu）写的跨平台桌面应用，把 Claude Code、Codex、Gemini CLI 等
CLI Agent 放进真实伪终端并行托管，并提供统一会话状态、全文检索、`csm` CLI 与 MCP 服务器。

- **它做什么：** 宿主端——终端多路复用 UI、PTY 与会话生命周期、输出索引、CLI / MCP 接口、远程投屏。
- **它不做什么：** 不实现也不调用任何 LLM；没有云端推理、账号体系与计费；不负责各 Agent 自身的行为与计费。
- **分层（`cargo xtask layers` 机器校验）：**
  `csm-core` → `csm-pty` / `csm-term` → `csm-services` / `csm-index` → `csm-engine` → `csm-mcp` / `csm-ui` / `csm-peer` → `apps/*`。
  下层不依赖上层；只有 `csm-ui` 与 `apps/*` 使用 egui。细节与例外以 `CLAUDE.md`、`docs/plan.md` 为准。
- **主要坐标：** `crates/csm-ui`（全部 egui 界面）、`crates/csm-engine`（会话生命周期、持久化、ToolSpec 分发）、
  `crates/csm-core`（纯数据层，不依赖 GUI）、`apps/codeshell`（GUI 入口）、`apps/csm-cli`（`csm` 命令与 `csm mcp`）、
  `crates/csm-pty`（唯一允许 `unsafe` 的 ConPTY 绑定）、`crates/csm-index`（SQLite FTS5 输出索引）。
- **新 Agent 接入：** 走上游既有的 add-on pack 路径——`samples/addons/<id>/addon.toml`，参考
  [docs/addons.md](docs/addons.md) 与 [docs/build-an-addon.md](docs/build-an-addon.md)。不要在 UI 或 engine 里
  为单个 CLI 写特例；这也是本团队引入 Codebuddy CLI 等新工具的方式。
- **国际化：** 上游 i18n 零基础，没有现成框架。这是本团队的改造方向，不是上游已有能力；动工前先按
  §5 写 spec，并把「新增可提交的上游代码」与「本 fork 的取舍记录」分开。
- **历史目录：** `docs/wpf/superpowers/` 是 0.x WPF 时代的上游历史产物，不是本 fork 的流程目录；
  本 fork 的 spec / status 在 `docs/superpowers/`，两者不合并、不互相搬运。

## 2. 命令入口

本文件只做索引，参数、前置依赖与完整门禁以
[CLAUDE.md § Build and test](CLAUDE.md) 和 [CONTRIBUTING § Build and run / The gate](.github/CONTRIBUTING.md) 为准。

| 目的 | 命令 |
|---|---|
| 全量仓库检查（分层、源码策略、工具目录、密钥） | `cargo xtask ci` |
| 跳过 cargo 的快速仓库检查 | `cargo xtask ci --skip-cargo` |
| 只校验分层 | `cargo xtask layers` |
| 新增 / 修改 `ToolSpec` 后重生成工具目录 | `cargo xtask tools`（校验用 `--check`） |
| 源码策略 / 密钥扫描 / MCP 体积 | `cargo xtask policy`、`cargo xtask secrets`、`cargo xtask mcp-size` |
| 工作区测试 | `cargo +1.97 test --workspace --no-fail-fast` |
| Clippy（CI 同款） | `cargo +1.97 clippy --workspace --all-targets -- -D warnings` |
| 隔离状态跑 GUI | `cargo +1.97 run -p codeshell -- --clean` |
| CLI 对着运行中的 app | `cargo +1.97 run -p csm-cli -- session-list` |
| Windows 一次性准备 bundled ConPTY | `pwsh scripts/get-conpty.ps1` |

- 工具链版本以 `Cargo.toml` 的 `rust-version` 与 CI 为准；本机未装时先装对应版本，不要用别的版本重写 `Cargo.lock`。
- Linux 的 GUI 依赖、截图再生成、发版前置条件都在 `CONTRIBUTING.md` 与 `CLAUDE.md` 里，这里不再抄写。

## 3. 协作规则

- **对外动作要明确授权。** 不擅自 `git push`、不向上游开 issue / PR、不评论上游、不发版、不打 tag、
  不 dispatch 发布 workflow。需要对外动作时先把结论与拟用文本给用户确认。
- **分支与提交** 沿用 `CONTRIBUTING.md`：`feat/`、`fix/`、`chore/`、`docs/` 前缀；提交标题说清改了什么，
  正文说清为什么。不手工 squash 别人的提交。
- **改动范围最小化。** 只做被要求的事；不顺手重构、不批量格式化、不动 `vendor/` 与发布配置
  （`installer/`、`packaging/`、`.github/workflows/`），除非任务明确要求。
- **结论要有出处。** 涉及仓库行为的判断给文件路径或行号；涉及上游状态的判断给链接或明确标注「未核实」，
  不臆测上游是否已收录、是否有人在做。
- **语言。** 面向上游的提交信息、PR 描述、代码注释与用户文档沿用仓库既有英文；本 fork 的内部协作文档
  （本文件、`docs/superpowers/`）用中文。
- **上游 PR 的描述**用上游习惯：问题、复现、改动、验证、影响面，结论先行；不贴内部 spec / status 链接，
  不把 fork 的路线图写进 PR。

## 4. superpowers（fork 专属开发工具）

本 fork 使用 [obra/superpowers](https://github.com/obra/superpowers) 作为开发期流程工具。安装方式与
`golddream-y/obsidian-ratel` 一致：**只取上游 `skills/` 目录**，原样放入 `.agents/skills/`；不安装它的
插件引导层（`index.js`、`hooks/`、`gemini-extension.json`、`.opencode/`、`.pi/` 等）。当前版本
**v7.1.0**（commit `522986d`，2026-12-11），来源、许可证与逐项适配登记在
[.agents/skills/THIRD-PARTY.md](.agents/skills/THIRD-PARTY.md)。

### 技能与触发条件

技能正文是英文，按需加载；本表只说明何时加载，不复制流程。宿主差异（工具名、子代理语义、计划模式）见
[trae-tools.md](.agents/skills/using-superpowers/references/trae-tools.md)。宿主没有自动发现
`.agents/skills/` 时，直接读对应的 `SKILL.md` 并按其执行；不能只凭技能名猜测流程。

| 触发条件 | 技能 |
|---|---|
| 任何会话开始、判断该用哪个技能 | [using-superpowers](.agents/skills/using-superpowers/SKILL.md) |
| 新需求、改动行为、做设计、写 spec 前 | [brainstorming](.agents/skills/brainstorming/SKILL.md) |
| 从已确认的 spec 写实施计划 | [writing-plans](.agents/skills/writing-plans/SKILL.md) |
| 在当前会话按 plan 逐任务实施 | [executing-plans](.agents/skills/executing-plans/SKILL.md) |
| 派子代理逐任务实施并双重审查 | [subagent-driven-development](.agents/skills/subagent-driven-development/SKILL.md) |
| 多个独立任务可并行 | [dispatching-parallel-agents](.agents/skills/dispatching-parallel-agents/SKILL.md) |
| 写 / 改测试与实现 | [test-driven-development](.agents/skills/test-driven-development/SKILL.md) |
| 修 bug、查根因 | [systematic-debugging](.agents/skills/systematic-debugging/SKILL.md) |
| 请人 / 子代理审查代码 | [requesting-code-review](.agents/skills/requesting-code-review/SKILL.md)、[receiving-code-review](.agents/skills/receiving-code-review/SKILL.md) |
| 收尾分支、合并前验证 | [verification-before-completion](.agents/skills/verification-before-completion/SKILL.md)、[finishing-a-development-branch](.agents/skills/finishing-a-development-branch/SKILL.md) |
| 需要隔离工作区 | [using-git-worktrees](.agents/skills/using-git-worktrees/SKILL.md) |
| 新建 / 修改技能 | [writing-skills](.agents/skills/writing-skills/SKILL.md)、[diagnosing-superpowers](.agents/skills/diagnosing-superpowers/SKILL.md) |

### 目录、工具与生成物归属

| 路径 | 归属 | 入库 | 说明 |
|---|---|---|---|
| `.agents/skills/<name>/SKILL.md` 及 `references/`、`scripts/` | 上游第三方 | 是 | 除 `THIRD-PARTY.md` 与 `trae-tools.md` 两处本地内容外，保持上游原样；不要为了顺手改流程而改正文 |
| `.agents/skills/<name>/LICENSE.txt` | 上游第三方 | 是 | 上游 MIT 许可证副本，升级时保留 |
| `.agents/skills/THIRD-PARTY.md` | 本 fork | 是 | 来源、版本与适配登记；升级时更新 |
| `.agents/skills/using-superpowers/references/trae-tools.md` | 本 fork | 是 | 宿主工具对照；`using-superpowers/SKILL.md` 只多一行指向它 |
| `docs/superpowers/specs/`、`plans/`、`archive/` | 本 fork | 是 | brainstorming / writing-plans / 归档的产物 |
| `docs/superpowers/STATUS.md`、`ARCHIVE.md`、`templates/` | 本 fork | 是 | 注册表、归档索引与模板 |
| `.superpowers/` | 本 fork，本机 | 否（gitignore） | brainstorming 可视化会话的运行时目录，随时可删 |
| `.worktrees/` | 本 fork，本机 | 否（gitignore） | `using-git-worktrees` 创建的工作树 |

- **升级 superpowers：** 拉取上游目标版本，覆盖同名技能目录，保留 `LICENSE.txt`、`THIRD-PARTY.md` 与
  `trae-tools.md`，重新核对适配表后再提交。不把上游的引导脚本、hooks 或宿主配置文件带进来。
- **开发期工具不是产品机制。** superpowers 的 skill / subagent / plan 是开发期工具，与 CodeShellManager
  产品内的 ToolSpec、`csm mcp`、会话机制不是同一套实现。改产品代码以 `crates/` 内既有契约与测试为准，
  不要把开发期工具的名字或语义写进产品文档、用户可见文案或代码注释。
- 技能与仓库规则冲突时，按本文件开头的优先级处理；技能要求「必须」做的事，若违反 `CLAUDE.md`，不做。

## 5. spec / status 生命周期

`docs/superpowers/` 是本 fork 的计划与状态区，**永不进入上游 PR**。结构对齐 obsidian-ratel：

| 路径 | 内容 | 模板 |
|---|---|---|
| `specs/` | **Spec = 要建什么**：背景、目标、非目标、详细设计、影响面 | [templates/spec.md](docs/superpowers/templates/spec.md) |
| `plans/` | **Plan = 怎么建**：任务、文件、测试、验证命令 | [templates/plan.md](docs/superpowers/templates/plan.md) |
| `archive/<id>/` | 已完成 / 废弃 / 被取代的 spec、plan 与执行日志 | [templates/execution-log.md](docs/superpowers/templates/execution-log.md) |
| `STATUS.md` | 所有**活跃** spec / plan 的唯一注册表 | 就地维护 |
| `ARCHIVE.md` | 归档索引与统计 | 就地维护 |

### 何时写、何时更新

| 事件 | 动作 | STATUS 状态 |
|---|---|---|
| 需求确认，开始设计 | 用 brainstorming 产出 `specs/YYYY-MM-DD-<slug>-design.md`；同一提交登记 | `Draft`（未确认）/ `Active`（已确认） |
| 设计确认，拆实施步骤 | 用 writing-plans 产出 `plans/YYYY-MM-DD-<slug>.md`，写清所属 Spec | `Pending` |
| 开始实施 | 记录分支名；每个任务按 plan 的验证命令跑 | `In Progress` |
| plan 完成 | 记录合并 commit / 分支、测试与门禁结果 | `Completed` |
| spec 被取代或放弃 | 备注原因并链接替代者；不留在主表冒充活跃 | `Superseded` / `Abandoned` |
| 归档 | 移入 `archive/<id>/`，写 `execution-log.md`，更新 `ARCHIVE.md`，从 `STATUS.md` 主表移除 | `Archived` |

- **ID：** `S-<AREA>-<NNN>` / `P-<AREA>-<NNN>`（例：`S-I18N-001`、`P-ADDON-002`）。ID 一旦分配不改，
  改名或改版本计划不重新编号。
- **命名：** spec 用 `YYYY-MM-DD-<slug>-design.md`，plan 用 `YYYY-MM-DD-<slug>.md`；归档保留原文件名。
- **同一次提交：** `STATUS.md` 必须与新建或改状态的 spec / plan 一起提交，绝不让注册表落后于现实。
- **什么时候需要 spec：** 跨 crate、改变用户可见行为、新增工具 / 新 Agent 接入、有真实取舍或影响面判断时。
  单行修复、纯文案与纯测试补强可以只写 plan 或不写；一旦写了 plan，就必须登记。
- **归档是手动动作：** 满足「plan 完成、分支已按批准方式合入、执行日志已写」后，**先问用户是否归档**，
  不自动归档，也不因归档宣称功能已发布。
- **一个 spec 可以对应多个 plan；** 只有部分 plan 完成时，不得把 spec 整体标成完成。

## 6. 只属于本 fork、永不进上游 PR 的清单

以下内容是本 fork 的开发脚手架与内部记录，**任何情况下都不提交到 `umage-ai/CodeShellManager`**：

1. **本文件：** `AGENTS.md`（以及未来任何 `AGENTS.local.md` / `CLAUDE.local.md`）。
2. **superpowers 相关工具与全部产物：** `.agents/` 整个目录，包括 `.agents/skills/**`、`THIRD-PARTY.md`、
   `trae-tools.md`、各技能 `LICENSE.txt`；以及 `.superpowers/`、`.worktrees/` 和它们生成的一切内容。
3. **spec / status 文档：** `docs/superpowers/**` 全部（`specs/`、`plans/`、`archive/`、`templates/`、
   `STATUS.md`、`ARCHIVE.md`），以及任何引用它们的内部链接、路线图或排期。
4. **fork 专属配置与个人环境内容：** `.gitignore` 中为本 fork 增加的段落；个人绝对路径、机器名、账号、
   token、密钥、`.env`、本地状态库、截图草稿、临时脚本与 `scratch/` 内容。

**上游 PR 只带：** 能独立成立的产品代码（`crates/`、`apps/`、`xtask/` 中与改动直接相关的部分）、测试，
以及**必需的** `docs/` 与 `samples/` 改动（例如新增 Agent 的 `samples/addons/<id>/addon.toml`、用户可见
行为的文档同步）。其余一律留在本 fork。

提交上游 PR 前自检（输出应为空）：

```sh
git diff --name-only origin/main...HEAD | grep -E '^(AGENTS\.md|AGENTS\.local\.md|CLAUDE\.local\.md|\.agents/|docs/superpowers/|\.superpowers/|\.worktrees/)'
```

若上游 PR 确实需要改 `.gitignore`，只挑与产品相关的 hunk，fork 段落留在本 fork；不要整文件带走。

## 7. 改动落点速查

| 要改的东西 | 放哪里 |
|---|---|
| 产品行为、UI、PTY、工具 | 对应 crate；先确认分层与 ToolSpec 契约 |
| 新 Agent 支持 | `samples/addons/<id>/addon.toml` + 必要的用户文档 |
| 面向用户的文档 | `docs/`（英文），必要时同步 README / CHANGELOG |
| 设计取舍与实施计划 | `docs/superpowers/`（中文），永不进上游 |
| 个人环境与私有路径 | `AGENTS.local.md`（不入库） |
