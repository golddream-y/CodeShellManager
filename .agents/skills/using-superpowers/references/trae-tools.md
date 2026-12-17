# Trae Tool Reference

本文件只登记本仓库在 Trae 类宿主里执行 superpowers 技能时实际使用的工具与语义差异；不改写上游技能正文。宿主换成 Claude Code、Codex、Gemini CLI 时，优先读本目录下各自的 `*-tools.md`。

## 技能依赖的工具

| Trae 工具 | 用途 | 对应技能里的说法 |
|---|---|---|
| `Skill` | 加载并执行一个技能 | "invoke the skill" / "skill tool" |
| `Read` | 读文件（带行号） | read a file |
| `Write` / `Edit` | 新建文件 / 精确替换 | write / edit |
| `Glob` / `Grep` | 按路径找文件 / 按正则搜内容 | find / search |
| `Shell` | 非交互式 shell（`bash`） | bash / run command |
| `TodoWrite` | 多步流程的清单跟踪 | todo / todo_write |
| `Agent` | 派发子代理并取回最终结果 | subagent / dispatch |
| `SendMessage` | 给仍在运行的子代理追加指令 | continue a subagent |
| `ToolSearch` + `DeferExecuteTool` | 调用未直接暴露的工具（如 `EnterPlanMode`、`WebSearch`） | 平台无关，按需 |

## 子代理语义

- `Agent` 必须给 `subagent_type`（`general-purpose`、`Explore`、`Plan`、`browser_use`）和完整、自包含的 `prompt`。子代理不继承父会话上下文，调用方要把它需要的文件路径、结论、约束都写进 prompt。
- 子代理**不能再派子代理**。`dispatching-parallel-agents` 与 `subagent-driven-development` 里的并行/逐任务派发由当前会话执行；若某个任务本身还需要再拆，改成顺序执行或在父会话里拆好再派。
- 并行派发 = 在同一条消息里发多个 `Agent` 调用；需要等待结果再继续时不要并行。
- 提示词模板（审查者、实现者等）里的角色描述写进 `prompt` 文本，不是工具参数。

## 计划模式

Trae 用独立工具 `EnterPlanMode`（经 `ToolSearch` 查找后调用）进入计划模式；计划完成后按该工具的约定退出。技能里"enter plan mode"按此执行，不要把计划写进产品文档。

## 技能发现

本仓库按 obsidian-ratel 的约定把技能放在项目根 `.agents/skills/`（跨 Agent 目录）。宿主是否自动发现
取决于宿主版本：未被自动注入时，直接读 `<root>/<name>/SKILL.md`，frontmatter 至少含 `name` 与非空
`description`；不能只凭技能名猜测流程。

项目指令文件是 `AGENTS.md`，用户级等价物按宿主约定放在用户目录；本机私有内容写在仓库根
`AGENTS.local.md`（不入库）。

## 执行环境

本仓库的默认执行环境是非交互的（`CI=true`、无 TTY、stdin=EOF）：命令要带自动确认参数，禁止依赖交互输入；构建与测试命令见根 `AGENTS.md` 的命令入口。
