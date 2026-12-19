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
  - **文案边界：** 只翻译 GUI 可见文案。面向机器与契约的内容保持英文：`ToolSpec` 的 id 与 summary、
    MCP 工具名与 description、`docs/tools.md` 生成物、CLI 输出、错误契约（`ToolError`）、路径与命令、
    日志，以及 Agent / 分支 / 主题 / 分组等数据名。专业计算机术语可保留英文，不强译。
  - **跨 crate 文案：** toast、系统通知、退出解释等由 `csm-core` 拼好的成品字符串，必须改成
    「键 + 参数」结构，再由 UI 渲染；不允许把英文整句硬套成中文，英文单复数与中英语序差异靠
    键 + 参数解决。
  - 术语与逐屏覆盖见 [docs/i18n.md](docs/i18n.md)，阶段三设计见
    [docs/i18n-phase3-plan.md](docs/i18n-phase3-plan.md)。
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
  不把 fork 的路线图写进 PR；一个子任务 PR 不关闭整个父特性。本 fork 的提交正文可引用 spec ID 作为溯源。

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

需求承接、spec、STATUS、plan、执行日志与归档**不走 superpowers 技能**，按 §5 的规则执行；
superpowers 的 brainstorming / writing-plans / executing-plans 只负责产出内容，登记与更新时机以 §5 为准。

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

## 5. spec / status 生命周期（对齐 obsidian-ratel）

> 本节逐条移植 `golddream-y/obsidian-ratel` 的
> [AGENTS.md](https://github.com/golddream-y/obsidian-ratel/blob/main/AGENTS.md)、
> `.agents/skills/ratel-project-management/SKILL.md` 与 `references/spec-lifecycle.md` 中关于
> spec / STATUS / plan / 执行日志 / 归档的规则。本仓库没有 GitHub Project、PRD 层和独立项目管理 Skill；
> 不能照搬的部分在 §5.9 单列原因，不静默删除。`docs/superpowers/` 永不进入上游 PR。

### 5.1 目录与命名

| 路径 | 内容 | 模板 |
|---|---|---|
| `specs/` | **Spec = 要建什么**：设计、架构、需求 | [templates/spec.md](docs/superpowers/templates/spec.md) |
| `plans/` | **Plan = 怎么建**：任务、文件、测试、验证命令 | [templates/plan.md](docs/superpowers/templates/plan.md) |
| `archive/<id>/` | 已归档的 spec、plan 与执行日志 | [templates/execution-log.md](docs/superpowers/templates/execution-log.md) |
| `STATUS.md` | 所有**活跃** spec / plan 的唯一注册表 | 就地维护 |
| `ARCHIVE.md` | 归档索引与统计 | 就地维护 |
| `templates/` | 三类模板，不参与登记 | — |

- **Spec ID / Plan ID：** `S-<AREA>-<NNN>` / `P-<AREA>-<NNN>`（例：`S-I18N-001`、`P-ADDON-002`）。
  ID 一旦分配不改；改名或改版本计划不重新编号。
- **Spec 文件：** `specs/YYYY-MM-DD-<slug>-design.md`。
- **Plan 文件：** `plans/YYYY-MM-DD-<slug>.md`。
- **归档目录：** 有 spec 的用 `archive/<spec-id>/`；没有 spec 的杂项 plan 用 `archive/<plan-id>/`。
- **归档保留原文件名**，不重命名，便于 git 历史追溯。
- **执行日志：** 每个归档目录一份 `execution-log.md`，合并该目录下所有 plan 的记录。

### 5.2 信息归属

| 信息 | 唯一维护位置 |
|---|---|
| 需求正文、场景、预期结果、验收条件、确认结论 | spec 的「需求摘要」与「目标 / 非目标」（本 fork 无 `docs/prd/`，见 §5.9） |
| 技术设计、架构取舍、影响面 | `specs/` |
| 实施步骤、文件清单、验证命令 | `plans/` |
| spec / plan 的登记、状态、执行记录、归档 | `STATUS.md`、`ARCHIVE.md`、`archive/<id>/execution-log.md` |
| 实现与验收证据 | 提交、PR、`CHANGELOG.md`、执行日志 |
| 优先级、排期、发布范围 | 用户当次指令；本 fork 不使用 GitHub Project |

- 正式 spec 形成前，STATUS 的 `Draft` 行只放一句话摘要与未决项，不放正文；spec 形成后 STATUS 只保留
  状态、链接与摘要，不在两边维护完整正文。
- 同一信息只维护一处；文档里的数字、版本与交付状态以 Release / `CHANGELOG.md` 为准。

### 5.3 确认节点：什么时候写 spec

按 ratel 的「先澄清，再分次确认」，本 fork 去掉 Project 层后是四个节点：

1. **收到需求：** 先澄清问题、范围、预期结果与未决事项；此时不写 spec、不写 plan、不开实现分支。
   需要跨会话跟踪时，只在 `STATUS.md` 放一行 `Draft`，文件列写「—（尚无 spec）」，
   备注写「需求未确认，尚无 spec」。
2. **确认需求：** 用户明确确认这份摘要后，才写 spec；状态 `Active`，与 spec 文件同一次提交登记。
   需求尚未确认时，不得用技术候选替代需求。
3. **确认设计：** 用户明确认可 spec 后，才写 plan；状态 `Pending`，并写明所属 Spec。
   `Confirmed` 只表示设计已确认，不等于批准实施。
4. **确认执行：** 用户明确批准 plan 后才开始实施；进入 `In Progress` 并记录分支名。
   批准 spec 不等于批准 plan，批准 plan 也不自动批准后加的范围。

- 「可以」「继续」只有在明确指向当前待确认内容时才算该节点确认；超时、无回复、批准别的事项都不算确认。
- 只修改 spec 文本时，留在设计确认节点，不推进 plan；不要借修订 spec 顺手批准实施。
- 已确认的需求或设计发生实质变化时，先更新对应文档与 STATUS 摘要，回到对应确认节点，
  保留先前结论与调整理由。
- 安装技能、改脚手架、改流程等维护请求，不自动建立需求 / spec；只有用户要求跟踪时才登记。

### 5.4 新建与登记（硬规则）

**每次 brainstorming、spec、plan 都要登记。不登记就找不到。** 唯一注册表是 `STATUS.md`。

| 事件 | 动作 | STATUS 状态 |
|---|---|---|
| 需求确认，开始设计（brainstorming 结束） | 在 `specs/` 新建 spec；同一次提交登记 | `Active`（未确认范围的技术候选用 `Draft`） |
| 设计确认，拆实施步骤（writing-plans 结束） | spec 改 `Confirmed`；在 `plans/` 新建 plan，填写所属 Spec | `Pending` |
| 开始执行（executing-plans / subagent-driven-development） | 记录分支名 | `In Progress` |
| plan 执行完成 | 记录合并 commit / 分支、测试与门禁结果 | `Completed` |
| spec / plan 暂停 | 备注原因与重开条件 | `Paused` |
| spec / plan 被取代、放弃或重复 | 移入 STATUS 的「Superseded / Archived」区，写明原因与替代者 / 保留项 | `Superseded` / `Abandoned` / `Duplicate` |
| 完成归档 | 移入 `archive/<id>/`，从主表移除 | `Archived`（不留在主表） |

- **Spec = 要建什么**（设计、架构、需求），放 `specs/`；**Plan = 怎么建**（任务、文件、测试），放 `plans/`。
  一个 spec 可以有多个 plan（例如实现 plan 与独立测试 plan）；一个 plan 只对应一个 spec。
- 状态映射：`Active` 对应 ratel 的「设计中」，`In Progress` 对应「实现中」；`Confirmed` 对应
  「设计已确认」，`Completed` 对应「开发完成、待归档」。
- 文件创建者负责同一次提交里更新 STATUS；`STATUS.md` 永远与被追踪文件同一次提交，绝不让注册表落后于现实。
- 创建、登记、开始执行或归档 spec / plan 前，先核对本节与 §5.8 的规则，不凭记忆操作。
- 废弃或被取代的 spec / plan 不得静默删除：先在 STATUS 的「Superseded / Archived」区保留一行
  （ID、原文件、状态、日期、原因 / 替代者），再按 §5.8 归档。
- 本 fork 的 spec 触发范围：跨 crate、改变用户可见行为、新增工具 / 新 Agent 接入、有真实取舍或影响面判断时。
  单行修复、纯文案与纯测试补强可以只写 plan 或不写；**一旦写了 spec 或 plan，就必须登记**。

### 5.5 内容要求

- **Spec 必须包含：** 背景、目标、非目标、详细设计、影响面、参考。若 spec 同时承担需求文档，
  还要有场景、预期结果、验收条件、确认结论，以及已存在的 Issue / 上游讨论（没有就写「未创建」）。
- **Plan 必须包含：** 目标、架构、技术栈、文件结构、任务清单、自审。每个任务写清文件（file）、
  步骤（step）、代码（code）与验证命令 / 预期结果（verification）。
- **章节层级不超过三级；** 更深的正文拆文件，不把 spec 写成多层目录。
- 产品愿景、候选需求、技术方案不得写成已交付能力；实际交付内容以 Release / `CHANGELOG.md` 为准。
- Spec / Plan 头部写 ID、状态、日期、关联 Spec / Issue / 上游讨论；见
  [spec 模板](docs/superpowers/templates/spec.md) 与 [plan 模板](docs/superpowers/templates/plan.md)。

### 5.6 STATUS 维护

- 主表只放**尚未归档**的项：草案、活跃、已确认、待执行、执行中、已完成待归档、阻塞、暂停。
- 归档后从主表**移除**；历史通过 `ARCHIVE.md` 的按月索引与 `archive/` 目录追溯。
  主表要简洁，完成细节下沉到执行日志。
- 状态图例：`Draft`、`Active`、`Confirmed`、`Pending`、`In Progress`、`Completed`、`Blocked`、
  `Paused`、`Abandoned`、`Superseded`、`Duplicate`；`Archived` 不是主表状态。
- `Completed` 是「所有任务完成、验证通过、等待归档」的临时态，不是已发布；合并后尚未交付的写「待发布」，
  发布或按约定验收后再写「已交付」与版本号。
- 失败不得标成成功；部分 plan 完成不得把 spec 整体标成完成。暂停、取消、重复与成功交付分开记录；
  重复项用 `Duplicate`，备注指向保留项。
- 每个节点都要同步：新建、衍生 plan、开始执行、完成、暂停、被取代、归档。
  更新后读回核对 ID、链接、状态与日期。

### 5.7 plan 与执行日志怎么用

- Plan 在 spec 确认后写、登记 `Pending`；执行前需用户批准。执行中按任务跑验证命令，
  结果留在 plan 的验证段或旁挂的 `<plan>-evidence.md`。
- **执行日志不是计划文档**：它在归档时创建，记录已经发生的事，不写新任务。
- 执行日志必须写：任务 / 分组、文件、状态、commit、备注；测试结果（通过 / 失败数）、门禁结果、
  分支、合并目标、plan 偏差、遗留项。按时间**倒序**，最新在前。
- 同一归档目录下多个 plan 的日志合并成一份 `execution-log.md`，保留各 plan 的原文件名与日期标题。
- 即使没有详细日志，也必须建 `execution-log.md`，写「归档时未写日志，详见 git log」，不得留空文件。
- 模板见 [execution-log 模板](docs/superpowers/templates/execution-log.md)。

### 5.8 归档

归档是**手动动作**，不是脚本；满足以下**全部**条件后才做：

1. 对应 plan 状态为 `Completed`：所有任务完成、测试通过、分支已按本次任务批准的方式合入约定目标。
2. worktree / 分支已清理（如使用）。
3. 状态记录已写入执行日志。

流程：

1. 询问用户「是否归档？」；不自动归档。
2. `mkdir -p docs/superpowers/archive/<spec-id>/`（无 spec 的 plan 用 `<plan-id>`）。
3. `git mv docs/superpowers/specs/<spec>.md docs/superpowers/archive/<spec-id>/`。
4. `git mv docs/superpowers/plans/<plan>.md docs/superpowers/archive/<spec-id>/`；保留原文件名。
5. 写 `archive/<spec-id>/execution-log.md`：合并该目录所有 plan 的执行记录，按时间倒序；
   无详细日志也要写，见 §5.7。
6. 更新 `ARCHIVE.md`：对应月份表加一行（ID | `archive/<id>/` | MM-DD | 一句话备注，
   写 squash commit / 发版版本 / 废弃原因）；同步顶部总数与按月统计。
7. 从 `STATUS.md` 的活跃表移除该行；若它已在「Superseded / Archived」区，把该行链接更新为
   `archive/<id>/`，保留原因与替代者。

- **Superseded 与 Archived 不同：** `Superseded` 是被新版本取代（链接替代者）；
  `Archived` 是实施完成、开发指导已落地，转历史档案。两者都进 `ARCHIVE.md`，前者备注写替代者。
- 归档后若衍生 v2：新开 `S-XXX-XXX-v2`（状态 `Active`），旧 spec 保持 `Archived`，不覆盖旧文件。
- 归档只动本 fork 的文档与登记，不关闭上游 Issue / PR，也不改它们的可见性。
- 归档不等于交付，也不等于用户已获得该特性；交付状态按 §5.6。

### 5.9 与 ratel 的差异（保留原规则，写明原因）

| ratel 的规则 | 本 fork 的处理 | 原因 |
|---|---|---|
| GitHub Project 看板、字段、私有草稿、Issue 双向关联、`REQ-` 需求 ID、Project 生命周期同步 | 不移植；用 `STATUS.md` + spec 头部 + 可选 Issue 链接承担 | 本 fork 没有 Project / 需求池，团队以任务对话驱动；强行建看板会造出无人维护的第二套状态 |
| 独立的 `ratel-project-management` Skill | 不移植；规则直接写在本节与 §4 | 避免 fork 专属技能与 AGENTS.md 双份维护；触发语义仍保留（见 §5.3 / §5.4） |
| `docs/prd/` 需求正文层 | 不移植；需求摘要写进 spec；ratel 的「确认需求文档」与「确认 spec 设计」两个节点合并为一次 spec 评审 | 本 fork 不维护产品需求库；spec 已能承载场景、验收与确认结论；合并节点在 §5.3 写明，不让确认被悄悄跳过 |
| Project 的交付阶段字段（待发布 / 已交付） | 收敛为 STATUS 备注列的「待发布 / 已交付 + 版本」 | 没有看板字段；但不省略交付状态，避免把 Completed / Archived 当已发布 |
| `ARCHIVE.md` 的按月柱状图与形态分布图 | 保留总数、形态计数与按月索引；统计图在有至少 3 个月数据后再加 | 空图无信息量；统计口径与按月行照 ratel 维护，不省略 |
| `docs/AGENTS.md` 子目录文档约束 | 不新建；本节收录与 spec / plan / 归档相关的约束 | 本仓库只有 `docs/superpowers/` 一个内部流程子树，多一层指令文件只会增加分叉；与 spec/status 无关的 docs 写作约定不纳入本脚手架 |
| 评审文档优先用提交固定链接；远端 ref 与锚点必须实际存在 | 内部文档只用仓库相对路径，不生成远端链接；上游 PR 只引用已推送的公开文件 | 内部 spec 永不推送，远端链接无法成立 |
| Project 同步失败待办文件（`.temp/project-sync-pending.json`） | 不移植 | 没有 Project 同步；本地写失败按 §5.6 读回核对处理 |
| Project 私有草稿与公开 Issue 的可见性控制 | 由 §6 的 fork 专属清单承担 | 本 fork 不分公开 / 私有看板；内部文档一律不进上游 |
| PR 关联 Issue / spec / 验证，子任务 PR 不关闭父特性 | 保留原则并落到 §3：本 fork 提交可引用 spec ID，上游 PR 不引用内部文档 | 内部 spec 永不进上游，不能作为上游 PR 的可访问链接 |

### 5.10 审计

用户要求核对时做只读审计，不改状态：检查 ID 重复、spec ↔ plan ↔ STATUS 双向链接、链接有效性、
归档项是否仍在主表、`archive/<id>/execution-log.md` 是否存在、STATUS 备注与交付状态是否矛盾。
正常节点内的更新不需要另问一次；写操作完成后读回核实。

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
