# 上游贡献要求调研（面向国际化 PR）

> 内部调研，仅供团队准备 PR 使用；**不进上游 PR**。
> 调研对象：`umage-ai/CodeShellManager`，基线 `upstream/main` = `7993a48`（2026-12-21 16:54 +0100）。
> 只读调研：未开 issue、未发 PR、未评论、未联系维护者。
> 本地仓库 HEAD 为 `3be130a`，落后上游 11 个提交；除 `.github/workflows/npm.yml`、`release-v2*.yml` 外，
> 贡献相关文件（`CONTRIBUTING.md`、PR/issue 模板、`ci.yml`、`CLAUDE.md`、`docs/plan.md`）与上游逐字节一致
> （`git diff HEAD FETCH_HEAD -- .github docs/plan.md CLAUDE.md Cargo.toml deny.toml clippy.toml rustfmt.toml xtask` 无差异）。

---

## 结论先行

1. **国际化必须先开 issue 并拿到维护者明确认可，不能直接提 PR。** 功能类改动要求先开 issue/Discussion 并得到
   thumbs-up（[CONTRIBUTING.md](file:///workspace/CodeShellManager-xrgqklt0/.github/CONTRIBUTING.md#L9-L12)）；
   i18n 在上游计划里被明确列为「optional, later」且当前未采用任何 i18n 库
   （[plan.md](file:///workspace/CodeShellManager-xrgqklt0/docs/plan.md#L57)、[plan.md L16](file:///workspace/CodeShellManager-xrgqklt0/docs/plan.md#L16)）。
2. **上游对 i18n 没有任何先例可援引。** i18n / localization / translation / locale 的 issue+PR 检索结果为 0；
   唯一相关的字体类 issue 是 #193（UI 字体与图标可配置，open，无维护者回复）；PR #209 只在性能语境提到 CJK 回退字体。
3. **现在不是提 i18n PR 的时间窗。** egui 0.38 迁移 PR #225 仍 open，改了 58 个文件、几乎全在 `crates/csm-ui`，
   与 i18n 的改面完全重叠；另外 11 个提交（含键盘 #226）在本地基线之后已合入。
4. **「中文 UI + 内置约 8 MB Noto」会同时触碰两条既有约定：** UI 字体只允许来自字节、绝不走系统路径
   （[theme.rs L1088-L1090](file:///workspace/CodeShellManager-xrgqklt0/crates/csm-ui/src/theme.rs#L1088-L1090)）；
   而现有的第三方字体资产政策（add-on 主题字体）上限是 **4 MiB 且必须含拉丁字母**
   （[theme.rs L180](file:///workspace/CodeShellManager-xrgqklt0/crates/csm-core/src/addons/theme.rs#L180)、
   [addons.md L241-L246](file:///workspace/CodeShellManager-xrgqklt0/docs/addons.md#L241-L246)）。
   8 MB 单字体属于新的资产/安装包决策，必须在 issue 里单独征得同意。
5. **PR 上不会自动跑 CI。** `ci.yml` 只监听 `push` 到 `ci/**`、`ci-full/**`，没有任何 `pull_request` 触发器
   （[ci.yml L3-L11](file:///workspace/CodeShellManager-xrgqklt0/.github/workflows/ci.yml#L3-L11)）；
   「CI green」实际等于合入前本地跑通 `cargo test / clippy / xtask ci`（[CONTRIBUTING.md L39-L54](file:///workspace/CodeShellManager-xrgqklt0/.github/CONTRIBUTING.md#L39-L54)）。
6. **合并方式是 squash。** `git log --merges` 为空，`main` 上每个提交都是单父提交且标题以 `(#N)` 结尾
   （如 `7993a48 ... (#241)`）；规则也写明「维护者决定合并方式」
   （[CONTRIBUTING.md L97](file:///workspace/CodeShellManager-xrgqklt0/.github/CONTRIBUTING.md#L97)）。

---

## 1. issue 先行要求

| 项目 | 结论 | 证据 |
|---|---|---|
| 功能类是否必须先开 issue | **是**：先开 issue（或 Discussion）并拿到认可再投入时间；判定标准是「维护者自己会不会天天用」 | [CONTRIBUTING.md L9-L12](file:///workspace/CodeShellManager-xrgqklt0/.github/CONTRIBUTING.md#L9-L12) |
| bug 修复是否必须先开 issue | 否：仅在需要确认诊断时开，否则直接提 PR | [CONTRIBUTING.md L9-L10](file:///workspace/CodeShellManager-xrgqklt0/.github/CONTRIBUTING.md#L9-L10) |
| 能否开空白 issue | **不能**，`blank_issues_enabled: false` | [config.yml L1](file:///workspace/CodeShellManager-xrgqklt0/.github/ISSUE_TEMPLATE/config.yml#L1) |
| Discussion 入口 | 文档与模板都指向 Discussions，但 `https://github.com/umage-ai/CodeShellManager/discussions` 返回 **404**（疑未开启，设置页不可见，**无法确认**）。实际只能走 issue | [config.yml L3-L5](file:///workspace/CodeShellManager-xrgqklt0/.github/ISSUE_TEMPLATE/config.yml#L3-L5) |

**Feature request 模板字段**（[feature_request.yml](file:///workspace/CodeShellManager-xrgqklt0/.github/ISSUE_TEMPLATE/feature_request.yml#L1-L49)）：
`Problem or motivation`（必填）、`Proposed solution`（必填）、`Alternatives considered`、`Mockups/screenshots`、
`Scope check`（必勾「已查过没有重复 issue」）；自动打 `enhancement` 标签。没有「影响范围 / 是否愿意提 PR」这类字段。

**Bug 模板**（[bug_report.yml](file:///workspace/CodeShellManager-xrgqklt0/.github/ISSUE_TEMPLATE/bug_report.yml#L1-L76)）：
描述、复现步骤、期望 vs 实际、版本、OS、涉及的 CLI 及版本、`csm doctor` 输出、其它；自动打 `bug`。

**标题习惯**：模板不限制标题格式，也没有 conventional-commit 前缀要求。观察到的两种写法：
- 维护者路线图条目：`v2: "Create shortcut" for a paired office (...)`、`v2: "Open <office>" from the tray menu ...`
- 外部贡献者：普通陈述句，如 #193 `UI font and icon settings should be configurable by the user`

**标签**：仓库共 14 个标签，含 `bug`、`enhancement`、`documentation`、`good first issue`、`help wanted`、
`on hold`、`dependencies`、`rust`、`github_actions` 等（GitHub labels API）。
`good first issue` **存在但从未使用**（`label:"good first issue"` 检索 total 0，含已关闭）；没有 `i18n` 类标签。

---

## 2. PR 要求

**PR 模板逐项**（[PULL_REQUEST_TEMPLATE.md](file:///workspace/CodeShellManager-xrgqklt0/.github/PULL_REQUEST_TEMPLATE.md#L1-L27)）：
1. `Summary`：一段话讲清端到端做了什么（L1-L3）
2. `Why`：动机；「如果有 issue 就链接」（L5-L7）——即**关联 issue 是期望而非硬门禁**
3. `Implementation notes`：可选，非显然的取舍与不变量（L9-L11）
4. `Test plan`：可逐条执行的清单，含正常路径与边界（L13-L17）
5. `Checklist`：test / clippy / `xtask ci`（改工具时跑 `cargo xtask tools`）/ 「新的用户可见动作必须是 tool 且 effects 诚实」（L19-L24）
6. `Screenshots`：UI 改动的 before/after，可选（L26-L27）

| 项目 | 结论 | 证据 |
|---|---|---|
| 分支命名 | `feat/<short-name>`、`fix/…`、`chore/…`、`docs/…` | [CONTRIBUTING.md L92](file:///workspace/CodeShellManager-xrgqklt0/.github/CONTRIBUTING.md#L92)；实例 `feat/keyboard-nav`（PR #226） |
| 目标分支 | `main` | [CONTRIBUTING.md L95](file:///workspace/CodeShellManager-xrgqklt0/.github/CONTRIBUTING.md#L95) |
| commit message | 标题用平实语言说「改了什么」，正文解释「为什么」；无前缀强制 | [CONTRIBUTING.md L93-L94](file:///workspace/CodeShellManager-xrgqklt0/.github/CONTRIBUTING.md#L93-L94)；实例 `Keyboard: move between sessions and groups, back/forward, scrollback (#226)` |
| PR 大小 | 「small and focused」，不相关的修复单独一个 PR | [CONTRIBUTING.md L95](file:///workspace/CodeShellManager-xrgqklt0/.github/CONTRIBUTING.md#L95) |
| 是否必须关联 issue | 模板只写「Link the issue if there is one」；功能类因 L11-L12 事实上必须 | 见上 |
| review 流程 | **无法确认**（分支保护、必需 review 数不公开）。可见事实：维护者合并自己的 PR（#226 由 AThraen 合并）；外部 PR #65（WSL 支持）以 closed 未合并收场（2 条评论） | https://github.com/umage-ai/CodeShellManager/pull/225 、…/pull/65 |
| 合并方式 | **squash**：`git log --merges` 为空，全部为单父提交 + `(#N)` 标题；规则说由维护者选 | [CONTRIBUTING.md L97](file:///workspace/CodeShellManager-xrgqklt0/.github/CONTRIBUTING.md#L97) |
| 手工 squash | 明确**不要**在合并前自己压提交 | 同上 |
| 自动 CI | PR 不触发任何 workflow（无 `pull_request` 触发器） | [ci.yml L3-L11](file:///workspace/CodeShellManager-xrgqklt0/.github/workflows/ci.yml#L3-L11) |

---

## 3. CI 与门禁

**必须通过（本地 gate，等同于 CI）**：

```sh
cargo +1.97 test --workspace --no-fail-fast
cargo +1.97 clippy --workspace --all-targets -- -D warnings
cargo +1.97 xtask ci
```
（[CONTRIBUTING.md L39-L47](file:///workspace/CodeShellManager-xrgqklt0/.github/CONTRIBUTING.md#L39-L47)）

- `cargo xtask ci` 的检查项：`layers`（crate 分层）、`policy`（源码规则）、`tools --check`（`docs/tools.md` 生成物）、
  `secrets`（token 模式），未加 `--skip-cargo` 时再跑 clippy 与 test
  （[ci.rs L47-L60](file:///workspace/CodeShellManager-xrgqklt0/xtask/src/ci.rs#L47-L60)；
  命令表见 [main.rs L3-L10](file:///workspace/CodeShellManager-xrgqklt0/xtask/src/main.rs#L3-L10)）。
- `docs/tools.md` 只有两个 marker 之间的表是生成的；`cargo xtask tools` 重写，`--check` 不一致即失败
  （[tools_doc.rs L12-L13、L58-L69](file:///workspace/CodeShellManager-xrgqklt0/xtask/src/tools_doc.rs#L12-L13)）。
- **`mcp-size` 不在门禁里**：命令存在（[main.rs L7](file:///workspace/CodeShellManager-xrgqklt0/xtask/src/main.rs#L7)），
  但 `ci` 只跑上面四项 + clippy/test（[ci.rs L48-L53](file:///workspace/CodeShellManager-xrgqklt0/xtask/src/ci.rs#L48-L53)），
  它是手动测量工具。
- **sample packs 不是 xtask 检查**：由 `cargo test` 覆盖（`crates/csm-core/tests/sample_packs.rs`），
  且示例字体被测试直接 `include_bytes!`（[theme.rs L1509](file:///workspace/CodeShellManager-xrgqklt0/crates/csm-ui/src/theme.rs#L1509)、
  `crates/csm-services/src/addons.rs:321`）——删/移示例字体资源会让测试编译失败。

**GitHub Actions 实际矩阵**（[ci.yml](file:///workspace/CodeShellManager-xrgqklt0/.github/workflows/ci.yml#L24-L79)）：
- 触发：仅 `push` 到 `ci/**`（只 Linux）与 `ci-full/**`（Windows + macOS + Linux）；PR 不触发。
- 步骤：Rust **1.97** 固定（L33-L40）、Linux 系统库（L45-L49，与 CONTRIBUTING L36-L37 一致）、
  `cargo build --workspace --all-targets`、`cargo test --workspace`、`cargo clippy … -D warnings`、
  `cargo xtask ci --skip-cargo`（L58-L70）；全局 `RUSTFLAGS: -D warnings`（L18）。
- 另有独立 `cargo-deny` job（L72-L79），许可证与安全公告，`deny.toml` 为准。

**格式**：`rustfmt.toml` 设了 `max_width = 150` 但**尚未全仓应用**，明确要求「不要重排你不改的文件」
（[rustfmt.toml L1-L4](file:///workspace/CodeShellManager-xrgqklt0/rustfmt.toml#L1-L4)、
[CONTRIBUTING.md L107-L111](file:///workspace/CodeShellManager-xrgqklt0/.github/CONTRIBUTING.md#L107-L111)）。
**Clippy**：`-D warnings`；workspace 把 `unwrap_used`/`expect_used`/`panic`/`todo` 设为 warn，部分 crate root 为 deny
（[Cargo.toml L12-L19](file:///workspace/CodeShellManager-xrgqklt0/Cargo.toml#L12-L19)、`policy.rs` 的 `DENY_ROOTS`）。

---

## 4. 规则与限制

**硬规则**（[CONTRIBUTING.md L65-L89](file:///workspace/CodeShellManager-xrgqklt0/.github/CONTRIBUTING.md#L65-L89)、
[CLAUDE.md L51-L77](file:///workspace/CodeShellManager-xrgqklt0/CLAUDE.md#L51-L77)）：
- **Everything is a tool**：每个用户可见动作都是 `csm-engine` 的 `ToolSpec`，UI/palette/keymap/CLI/MCP 按 id 分发；
  新增按钮必须同时是 tool，并如实声明 effects（MCP 授权由 effects 推导）。
- **分层**：`csm-core`（纯）→ `csm-pty`/`csm-term` → `csm-services` → `csm-engine` → `csm-ui` → `apps/*`；
  低层不得依赖高层，只有 `csm-ui` 与 apps 可用 egui。
- **`unsafe`**：workspace deny；除 `csm-pty` 的 ConPTY 与 `app_id.rs` 外每个 crate root `#![forbid(unsafe_code)]`；
  允许处每个块必须有 `// SAFETY:`。机器检查见 `policy.rs` 的 `UNSAFE_ALLOWED`
  （[policy.rs L28-L44](file:///workspace/CodeShellManager-xrgqklt0/xtask/src/policy.rs#L28-L44)）。
- **输入永不让程序崩溃**：来自 PTY/状态文件/导入/OSC/git 输出的值不得 `unwrap`/`expect`/`panic!`/索引。
- **绝不阻塞 UI 线程**：egui 帧代码里不得 spawn 进程、做文件/网络 I/O 或等锁；`policy.rs` 对 `UI_FRAME` 列表强制。
- **绝不把值拼进命令行**、**原生库只按全路径加载**、**不可信文本进 PTY 走 bracketed paste**、**颜色/尺寸/间距只用主题 token**。

**许可证 / CLA**：MIT（[LICENSE L1-L3](file:///workspace/CodeShellManager-xrgqklt0/LICENSE#L1-L3)）。
无 CLA、无 DCO/sign-off 要求；提交即视为以项目同许可证授权
（[CONTRIBUTING.md L113-L116](file:///workspace/CodeShellManager-xrgqklt0/.github/CONTRIBUTING.md#L113-L116)）。
依赖许可证白名单含 `OFL-1.1`（egui 内嵌字体）与 `Ubuntu-font-1.0`
（[deny.toml L29-L30](file:///workspace/CodeShellManager-xrgqklt0/deny.toml#L29-L30)）；第三方资产与许可证必须登记在
[third-party-notices.md L36-L41](file:///workspace/CodeShellManager-xrgqklt0/docs/third-party-notices.md#L36-L41)。

**AI 生成代码**：**没有成文政策**（CONTRIBUTING/README/SECURITY 均无）。实践是接受的：仓库有面向 agent 的
`CLAUDE.md`；`main` 上已合入的提交带 `Co-authored-by: Claude Opus 5.5`（如 `7993a48`）；open 的 PR #225 正文写
`🤖 Generated with Claude Code`。→ 建议在 PR/commit 中如实披露，不作为卖点。

**版本号 / tag / UpgradeCode**：
- 「**没有 Allan 同意绝不创建 tag**」；版本从 2.0.0 起（[CLAUDE.md L26-L32](file:///workspace/CodeShellManager-xrgqklt0/CLAUDE.md#L26-L32)）。
- 两个 MSI UpgradeCode **永不修改**（稳定版沿用 WPF 的 `3F7A9B1C-…`，beta 用自己的 `8B16A8B3-…`）
  （[release.md L26](file:///workspace/CodeShellManager-xrgqklt0/docs/release.md#L26)、[release.md L77](file:///workspace/CodeShellManager-xrgqklt0/docs/release.md#L77)）。
- 版本由 release workflow 从 tag 写入（本地构建显示 `0.0.1`，workspace `version = "0.0.1"`）
  （[release.md L103](file:///workspace/CodeShellManager-xrgqklt0/docs/release.md#L103)、`Cargo.toml` workspace 段）。
  → PR 里不要动版本号、tag、安装器身份。

**`vendor/`**：`vendor/*` 不在 workspace 内（[Cargo.toml L4](file:///workspace/CodeShellManager-xrgqklt0/Cargo.toml#L4)），
`craft-ipc` 通过 `[patch]` 引入并带一处 macOS 修复（[Cargo.toml L32-L34](file:///workspace/CodeShellManager-xrgqklt0/Cargo.toml#L32-L34)、
`vendor/craft-ipc/CSM_PATCH.md`）。vendored 代码仍被 `policy` 按本仓库规则检查；修改它等于修改第三方代码，
需要说明为何不能上游化（该文件明确写了「drop this: report upstream」的退出路径）。

---

## 5. 国际化先例（issue / PR / 讨论 / 代码）

检索方式：GitHub issue 搜索 API（`repo:umage-ai/CodeShellManager <term>`）+ 页面核对。

| 关键词 | 结果 |
|---|---|
| `i18n` | **0** |
| `localization` | **0** |
| `translat*` | **0** |
| `locale` | **0** |
| `CJK` | 1 条：PR #209（已关闭/已合入的性能 PR），只在「启动优化」里提到「62 MB 的 emoji/symbol/**CJK** 回退字体改为首帧后在工作线程读取」 |
| `font` | 17 条，与本议题相关的只有 #193、#225、#239（见下） |

**#193 `UI font and icon settings should be configurable by the user`**
- 状态：**open**，`enhancement`，作者 koozala，2026-11-08 创建，**0 条评论**（无维护者回复）。
- 内容：高分屏下 UI 字体与图标太小，希望可配置 UI 字体、字号、图标大小；作者自称已有本地实现、愿意提 PR。
- 关联：AThraen 的提交引用了它（UI zoom、终端字体选择器、字体选择分支），说明**部分相关能力已落地**（UI 缩放、终端字体选择），
  但「UI 字体/图标可配置」本身仍未关闭。
- URL：https://github.com/umage-ai/CodeShellManager/issues/193

**#225 `Move to egui 0.38 (#211, second half)`**：open，58 个文件（多数在 `crates/csm-ui`），
包含 emoji 字体开关、可访问性名称等 UI 级改动 → i18n 的最大冲突源。
**#239 / #240**：dependabot 的 egui/cargo 依赖升级，open。

**代码层面的现状（决定 i18n 的可行边界）**：
- **没有任何 i18n/locale 基础设施**：`crates`/`apps` 里检索 `i18n|locale|language` 只命中语法高亮的 `language`，
  没有语言设置、没有字符串表、没有 `--lang`。
- **UI 字体只从字节来**：Figtree（UI）、JetBrains Mono（终端）、egui 自带字体、或主题 add-on 提供的字体字节；
  注释明确「never from a system path」（[theme.rs L1088-L1128](file:///workspace/CodeShellManager-xrgqklt0/crates/csm-ui/src/theme.rs#L1088-L1128)）。
  egui 0.36 的默认字体集（Ubuntu-Light / Hack / NotoEmoji / emoji-icon-font）**不含 CJK**
  → 今天的中文 UI 文案会画成豆腐块。
- **终端有系统 CJK 回退**：Windows `msyh.ttc`、macOS `PingFang.ttc`、Linux `NotoSansCJK-Regular.ttc` 等，
  只用于终端渲染（[terminal/fonts.rs L133-L204](file:///workspace/CodeShellManager-xrgqklt0/crates/csm-ui/src/terminal/fonts.rs#L133-L204)）。
  → 中文**终端输出**能显示，中文 **UI 文案**不能；这是 issue 里最有力的现状证据。
- **跨 crate 文案**：`csm-core` 会拼好面向用户的成品句子（例：`open_folder.rs` 的 `Err` 承载「给 toast 的话」，
  [open_folder.rs L21](file:///workspace/CodeShellManager-xrgqklt0/crates/csm-core/src/open_folder.rs#L21)）。
  i18n 不能只改 `csm-ui`，必须决定「键 + 参数」的下沉边界。
- **既有字体资产政策**：add-on 主题字体 ≤ **4 MiB**、必须是含拉丁字母的 TTF/OTF、许可证文本随字体一起提供、
  只从字节加载（[addons.md L232-L246](file:///workspace/CodeShellManager-xrgqklt0/docs/addons.md#L232-L246)、
  [addons theme L180](file:///workspace/CodeShellManager-xrgqklt0/crates/csm-core/src/addons/theme.rs#L180)、
  [addons.rs L114-L146](file:///workspace/CodeShellManager-xrgqklt0/crates/csm-services/src/addons.rs#L114-L146)）。
  仓库里已有第三方 OFL 字体随包分发的先例（W95FA、Varela Round，
  [third-party-notices.md L38-L41](file:///workspace/CodeShellManager-xrgqklt0/docs/third-party-notices.md#L38-L41)）。
- **上游对 i18n 的唯一表态**：计划表里 `i18n | craft-libs/craft-i18n | optional, later`，且 craft-i18n 目前**未被采用**
  （[plan.md L57](file:///workspace/CodeShellManager-xrgqklt0/docs/plan.md#L57)、[plan.md L16](file:///workspace/CodeShellManager-xrgqklt0/docs/plan.md#L16)）。

**判定**：「中文 UI + 内置 ~8 MB Noto」**必须先开 issue 征得同意**，理由三条：
(a) 功能类改动本身就要求 issue + thumbs-up；(b) 8 MB 超过既有 add-on 字体 4 MiB 上限，属于新的资产/体积决策；
(c) i18n 在上游是「optional, later」，没有默认共识。**不存在**可直接提 PR 的先例。

**测试成本（写进 issue 的量化依据）**：`crates/csm-ui/tests` 里有 **444 处** `get_by_label(...)` 风格的断言，
分布在 **45 个**测试文件；把默认 UI 文案改成中文会直接打穿这些用例。
`screenshots.rs` 只是输出到 `CSM_SCREENS_OUT`（不做快照比对），
但 `docs/screens/` 的截图集是英文，改默认语言后需要重生成（[CONTRIBUTING.md L56-L63](file:///workspace/CodeShellManager-xrgqklt0/.github/CONTRIBUTING.md#L56-L63)）。

---

## 6. 上游最近动态

- `upstream/main` = **`7993a48`** `Installer: the desktop shortcut carries no AppUserModelID (#241)`，2026-12-21 16:54 +0100。
- 本地 fork 的 HEAD `3be130a` **落后 11 个提交**，期间合入的有：
  `#241` 安装器快捷方式、`#237` npm 发布路径、`#236` 去掉 CI 徽章、`#235` Release 2.0.1、
  `#234` Ctrl+V 图片粘贴、`#233`/`#232` 远程 pane 行为、**`#226` 键盘导航（会话/分组切换、前进后退、scrollback）**、
  `#223` 侧栏排序/关闭即休眠/pane 放置/主题、`#229`/`#230` 依赖升级。
- 与 i18n 大面积冲突的进行中工作：
  - **#225 egui 0.38 迁移**（open，58 文件，绝大多数 `crates/csm-ui`；含字体/emoji 相关改动）——**最高风险**。
  - #239 dependabot egui 组升级（open），与 #225 语义重叠。
  - #243（2 文件，侧栏 worktree 归属）、#242（8 文件，远程剪贴板）——冲突面小。
  - 键盘重构 #226 **已合入**，所以基于最新 `main` 开工反而能避开它；基于我们落后的 `3be130a` 才会冲突。

---

## 提 PR 前清单

### 必须做
1. 先开 **feature request issue**，写明痛点、方案、范围边界、资产与许可证、体积影响、测试影响，等维护者明确认可。
2. 从 **`upstream/main` = `7993a48`**（或届时最新）拉干净分支，不要用 `develop` 的历史（含 `feat: update workspace` 快照，不可 cherry-pick）。
3. 分支名 `feat/i18n-…`；目标 `main`；PR 小而聚焦，不混入 CodeBuddy、主题、addon-ack 等其它线。
4. 本地跑通完整门禁：`cargo test --workspace`、`cargo clippy --workspace --all-targets -- -D warnings`、
   `cargo xtask ci`（若动 tool，先 `cargo xtask tools`），外加 `cargo deny check`。
5. 如实填写 PR 模板六段，Checklist 四条全勾；UI 改动附 before/after 截图。
6. 若引入第三方字体：许可证文本随字体放入，并更新 `docs/third-party-notices.md`；在 PR 里说明资产来源与许可。
7. 保持 **默认英文**、语言可切换；面向机器的内容保持英文（ToolSpec id/summary、MCP 工具名与描述、`docs/tools.md` 生成区、CLI 输出、错误契约、路径、日志、Agent/分支/主题/分组名）。

### 建议做
1. 在 issue 里就把「字体体积 vs 系统字体回退 / 按需下载 / 子集化」的取舍摆出来，附上 4 MiB 现有政策与 #193 的上下文，降低维护者决策成本。
2. 主动提出与 #225 的协调方案（等它合入后再 rebase，或先只做不触碰 egui 字体 API 的部分：语言设置 + 字符串表）。
3. 把跨 crate 的成品句子改成「键 + 参数」再由 UI 渲染（`csm-core` 的 toast/通知/退出解释），并在 PR 说明理由。
4. 预先统计会被默认文案变更影响的测试（444 处 label 断言 / 45 文件），在 PR 里给出「默认英文 → 零测试改动」的证据。
5. 更新 `docs/` 中面向用户的说明（如新增语言设置项），但只带必需文档进 PR。
6. 在提交信息里披露 AI 协作（`Co-Authored-By`），与仓库现状一致。

### 不要做
1. 不要在没拿到认可前提 i18n PR（功能类明文要求 issue 先行）。
2. 不要动版本号、tag、MSI UpgradeCode/ProductCode、发布工作流。
3. 不要改 `vendor/`，不要新增 `unsafe`，不要在 UI 帧代码里做 I/O。
4. 不要翻译机器契约（ToolSpec id/summary、MCP 描述、`docs/tools.md` 生成区、CLI 输出、错误类型、日志、数据名）。
5. 不要顺手 `cargo fmt --all` 或重排无关文件。
6. 不要手动 squash、不要给 `main` 直接推、不要在 PR 分支上推送我们 fork 的额外脚手架（`AGENTS.md`、`.agents/`、`docs/superpowers/` 等）。
7. 不要假设 Discussions 可用（当前 404）；也不要引用我们 fork 的内部分支历史作为上游依据。

---

## 建议的 issue 草稿（只起草，不发送）

**标题**：`i18n: a language setting for the UI, with a bundled CJK font`

**正文要点**（对应 feature 模板字段）：

1. **Problem or motivation**
   - UI 文案全为英文硬编码；egui 默认字体与内置 Figtree/JetBrains Mono 都不含 CJK，中文界面今天会显示豆腐块。
   - 终端输出能显示 CJK（系统回退字体，见 `terminal/fonts.rs`），UI 不能——两处体验不一致。
   - 非英语用户在设置、错误提示、toast 上必须先读懂英文。
2. **Proposed solution**
   - Settings → General 增加 `Language`（`System` / `English` / `中文`），**默认 `English`**，避免改动现有测试与截图。
   - UI 字符串集中为「键 + 参数」；跨 crate 的成品句子改为键 + 参数由 UI 渲染。
   - UI 字体 family 末尾追加一个内置 CJK 子集字体（约 7.9 MiB，SIL OFL），保留 Figtree 作为拉丁主字体；机器契约保持英文。
3. **Alternatives considered**
   - 只做系统字体回退（不改内置资产）：体积 0，但「字体只从字节来」的约定与跨平台一致性会被打破。
   - 走 add-on 主题字体：受 **4 MiB** 上限限制，且要求含拉丁字母，无法容纳完整 CJK 子集。
   - 按需下载语言包：无体积增长，但引入网络与缓存/校验新面。
4. **Mockups / evidence**
   - 现状截图：中文文案显示为缺字方块（可提供）。
   - 体积对比：新增字体 ~7.9 MiB；当前内置字体为约 61 KB（Figtree）+ 264 KB（JetBrains Mono）。
   - 测试影响：默认英文下 `csm-ui` 的 444 处 label 断言零改动。
5. **Scope check**
   - 已检索：`i18n` / `localization` / `translation` / `locale` 均无既有 issue/PR；仅 #193（UI 字体可配置）与计划表 `optional, later` 相关。
6. **明确的问题（征求维护者意见）**
   - 是否接受内置 ~8 MB CJK 字体资产（超出 add-on 4 MiB 政策）？
   - 语言是否应默认跟随系统，还是默认英文、由用户切换？
   - 是否等 #225（egui 0.38）合入后再动 UI 字体层？
   - 机器契约（ToolSpec/MCP/CLI/日志）保持英文，是否符合预期？

---

## 不确定 / 无法核实

- 分支保护与「必需 review 数」：仓库设置不可见，仅能确认实际合并由维护者执行。
- Discussions：`/discussions` 返回 404，无法确认是未开启还是权限/路径问题。
- 维护者对 i18n 的态度：无任何公开表态；#193 至今无回复，不能推断为「欢迎」或「拒绝」。
- `good first issue` 标签是否曾用于历史 issue：检索 total 0（含已关闭），但历史标签移除无法回溯。
- 8 MB 字体对安装包体积的实际影响：仓库没有成文体积预算，只有 add-on 字体 4 MiB 与 `docs/distribution.md:472` 的内存提示。
