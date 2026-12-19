# 上游 PR 拆分方案（fork `golddream-y/CodeShellManager` → `umage-ai/CodeShellManager`）

> 状态：方案，未执行。只描述分支、提交与门禁，不改代码、不提交、不推送、不开 issue。
> 核对时间：2026-12-19；基线 SHA 见第 1 节。本文档本身属于 fork 内部文档，不得进入任何上游 PR。

## 0. 结论摘要

- `develop` 确实只能当内容仓库用：8 个 `feat: update workspace` 快照 + 1 个上游 merge + 3 个具名提交，混合了 i18n、字体、CodeBuddy、macOS 工作流、内部文档与截图，**不能 cherry-pick**。四条线都从 `upstream/main` 重新拉分支，按路径取内容重建提交。
- 真正互相共用文件的只有 **两个 pack PR**（CodeBuddy 与主题），共 4 个文件：`docs/addons.md`、`apps/csm-session-summary/tests/summary.rs`、`.github/workflows/release-v2.yml`、`installer/CodeShellManager2.wxs`。i18n 与 ack 修复跟其余三线**零文件重叠**。
- 你提到的两个"已知识重叠"经核对**不成立**：`crates/csm-ui/src/screens/settings.rs` 只有 i18n 改动；`crates/csm-ui/src/theme.rs` 在 `develop` 与主题快照里都只有字体块（+18/−2），**没有任何 shadow token 的 Rust 扩展**——它目前只是 `docs/design/neumorphic-theme.md` 的设计稿（只在 `trae/neumorphic-theme` 上）。所以没有"要扣掉的 Rust 主题代码"，只需要把设计稿留在 fork。
- `develop` 的 CodeBuddy pack **少接了三处**：`release-v2.yml` 的 `$samples` 列表、MSI 的 `installer/CodeShellManager2.wxs`、`apps/csm-session-summary/tests/summary.rs` 的固定清单断言（8 个）。静态推断 `cargo test --workspace` 现在是红的；重建 PR 时必须补上。
- 建议 4 个 PR：`fix/addon-done-ack`、`feat/i18n-zh`、`feat/codebuddy-cli`、`feat/theme-pack`，基线统一取 `upstream/main`（当前 `d55be02`）。顺序：ack 与 i18n 先发，codebuddy 次之，theme 最后 rebase。

## 1. 现状核对（2026-12-19）

| 项目 | 方案里的假设 | 实测 | 结论 |
|---|---|---|---|
| `upstream/main` | `25b75da` | `d55be0218ce1cf9977c67642eca6fadd61aceee4`（`#234` `#235` `#236` 三个提交在 `25b75da` 之后） | 上游已前进；三提交只碰 `README.md`、`CHANGELOG.md`、`.claude/skills/release/*`、`docs/release-notes/2.0.1.md`、`docs/screens/*.png`、`crates/csm-ui/src/terminal/view.rs`，与四条线**无文件重叠** |
| `origin/main` | 已快进到 `25b75da`（远端待推） | `3be130a9cd3371276a8319493746af94d2a74609`（`#231`） | **不成立**：落后 `25b75da` 6 个提交；本地 `main` 同为 `3be130a` |
| `origin/develop` | 集成分支 | `c62cf7b46320fc4ae6fdef99d24947a4e4c8e7c6`，比 `origin/main` 多 18 个提交 | 与 `upstream/main` 的 merge-base = `25b75da` ✓，与假设一致 |
| `develop` 内容形态 | 快照混合、不可 cherry-pick | 相对 `25b75da` 共 12 个提交：8×`feat: update workspace`、1 个 `Merge upstream/main`、`b4e7f0e`（CodeBuddy done）、`48b3770`（macOS 工作流）、`5c39411`（清 patch） | 判断成立 |
| 主题 pack | 在 `develop` 里 | **不在** `develop`；只在 `origin/trae/neumorphic-theme`（`eb6cc36`） | 主题线要从该分支取**单个文件**，不能整树取 |
| shadow token 的 Rust 扩展 | 存在，需留在 fork | 全部分支都没有实现；`theme.rs` 的 `shadow` 字段本来就存在（上游 token），`theme.style` schema 也没有 shadow 键 | 无代码可扣；设计稿 `docs/design/neumorphic-theme.md` 留 fork |
| `develop` 版本号改动 | 有，不得进 PR | `Cargo.toml`、`Cargo.lock` 均未改 | 规则保留为提交前检查项 |
| 样例 pack 的接入点 | 只需 `samples/` + `docs/` | `develop` 未改 `release-v2.yml`、`wxs`、`summary.rs` | 重建 PR 必须补 3 处，否则 Windows 包缺 pack、`summary.rs` 断言失败 |
| 工具链 | — | 本沙箱**没有** `rustc`/`cargo` | 第 6 节门禁未实跑，本文只做静态核对；门禁须在装 1.97 的机器上执行 |
| 上游 issue `#164`/`#165` | 可引用 | 两号均为 issue（标题已核对）：`#164` "Per-agent detection rules as data (Codex, Copilot, Gemini…) plus an \"explain state\" view"、`#165` "Auto-resume non-Claude agents on restore (Codex, Copilot, Cursor, OpenCode…)" | 可引用；开闭状态因 GitHub API 403 未取到，引用前在页面确认 |
| fork 的 `trae/*` 分支 | — | `trae/i18n-zh-phase1`=`58f2bfd`、`trae/i18n-font`=`6f391d0`、`trae/i18n-font-develop`=`d27c648`、`trae/codebuddy-done`=`a434dad`、`trae/neumorphic-theme`=`eb6cc36`，全部基于 `3be130a`/`25b75da` 的混合快照 | 都不能直接当 PR 分支；只用于取文件内容 |

核对命令（可复现）：

```sh
git remote add upstream https://github.com/umage-ai/CodeShellManager.git   # 本仓库原先只有 origin
git fetch upstream --prune && git fetch origin --prune
git rev-parse upstream/main origin/main origin/develop
git merge-base origin/develop upstream/main
git log --oneline origin/main..origin/develop
```

## 2. 路径归属矩阵

### 2.1 ① 国际化（`feat/i18n-zh`，33 个文件）

| 分组 | 路径 |
|---|---|
| 字体 | `crates/csm-ui/assets/fonts/NotoSansSC-Regular.otf`（8.33 MB）、`crates/csm-ui/assets/fonts/OFL-NotoSansSC.txt`、`crates/csm-ui/src/theme.rs`（**只取字体块**，约 1043–1145 行） |
| 设置 | `crates/csm-core/src/models/language.rs`、`crates/csm-core/src/models/mod.rs`、`crates/csm-core/src/models/app_state.rs`、`crates/csm-engine/src/tools/app.rs`（`Language` 进 `MCP_SETTABLE_KEYS` 与 `full_settings`） |
| 文案与查找 | `crates/csm-ui/src/i18n.rs`、`crates/csm-ui/src/lib.rs` |
| 模型/无障碍 | `crates/csm-ui/src/model.rs`、`crates/csm-ui/src/icons.rs`、`crates/csm-ui/src/widgets.rs`（`segmented` 增加 `name` 参数）、`crates/csm-ui/src/engine_backend.rs`、`crates/csm-ui/src/app.rs`、`crates/csm-ui/src/menu_nav.rs` |
| 屏幕 | `crates/csm-ui/src/screens/`：`sidebar.rs`、`board.rs`、`menus.rs`、`palette.rs`、`panes.rs`、`settings.rs`、`titlebar.rs`、`inspector.rs`、`addons.rs`、`addon_screen/tree.rs`、`docs.rs`、`remote.rs`、`usage_page.rs` |
| 启动 | `apps/codeshell/src/main.rs`（两个窗口的 `set_language(startup_language())`） |
| 测试 | `crates/csm-ui/tests/ui_glyphs.rs`（`cjk_text_has_a_glyph_in_the_bundled_fonts`） |
| 文档 | `docs/i18n.md`、`docs/release.md`（二进制体积一行）、`docs/third-party-notices.md`（Noto Sans SC 一行） |

覆盖面：阶段一 + 阶段二，两张表各 316 键；`docs/i18n.md` 末尾列出了仍未翻译的屏幕（palette 提示、overlays、远程访问、add-ons、runs、git、usage、board agents、inspector 正文、搜索/最近/文档/备份、toast、引擎文案）。

### 2.2 ② CodeBuddy CLI（`feat/codebuddy-cli`，6 个文件）

| 状态 | 路径 |
|---|---|
| `develop` 已有 | `samples/addons/codebuddy-cli/addon.toml`、`crates/csm-core/tests/sample_packs.rs`、`docs/addons.md` |
| **`develop` 缺失、必须补** | `.github/workflows/release-v2.yml`（第 222 行 `$samples` 数组）、`installer/CodeShellManager2.wxs`（`SampleCodeBuddyCli` 目录 + 一个 `Component`/`File`）、`apps/csm-session-summary/tests/summary.rs`（`installed` 固定清单与 `addons.len() == 8`） |

Linux/macOS 打包用 `samples/addons/*/` 通配（`release-v2-unix.yml`），**不需要改**。

### 2.3 ③ 主题（`feat/theme-pack`，5 个文件）

| 状态 | 路径 |
|---|---|
| 取自 `origin/trae/neumorphic-theme` | `samples/addons/neumorphic-dev/addon.toml`（需删掉第 4 行对 `docs/design/neumorphic-theme.md` 的引用） |
| **该分支也没接、必须补** | `docs/addons.md`、`.github/workflows/release-v2.yml`、`installer/CodeShellManager2.wxs`、`apps/csm-session-summary/tests/summary.rs` |
| 留 fork | `docs/design/neumorphic-theme.md`（设计稿；上游 PR 不引用它，引用了就是死链） |

该 pack 只有调色板 + `corners = "soft"` / `borders = "flat"` + 标题栏颜色，**不动 Rust**。清单里"Degraded: no soft shadows in the current theme schema"的说明保留，这是诚实表述，也是将来 shadow 扩展的动机。

### 2.4 ④ add-on done acknowledge（`fix/addon-done-ack`，3 个文件）

`crates/csm-engine/src/lifecycle.rs`、`crates/csm-engine/src/session.rs`、`crates/csm-engine/tests/addon_done_ack.rs`。

### 2.5 绝不进上游

| 路径 | 原因 |
|---|---|
| `AGENTS.md`、`.agents/skills/**` | fork 的 agent 脚手架 |
| `docs/superpowers/**` | fork 工作流文档 |
| `docs/i18n-phase3-plan.md` | 内部阶段三计划（含未实施的跨 crate 改造设计） |
| `docs/pr-split-plan.md` | 本文档 |
| `.github/workflows/macos-dmg.yml`、`docs/build-macos-dmg-fork.md` | fork 专属未签名 macOS 工作流 |
| `.attachments/*.jpg`（3 张） | 截图附件 |
| `.gitignore` 的 fork 追加段（`AGENTS.local.md`、`*.patch` 等） | fork 习惯 |
| `*.patch`（如 `i18n-zh-phase1-integrated.patch`，只在旧快照里） | 临时产物 |
| `docs/design/neumorphic-theme.md` | 主题设计稿 |
| `Cargo.toml`/`Cargo.lock` 版本号 | 发版流程拥有；当前 `develop` 未改，仍列为检查项 |

### 2.6 共用文件与解法

| 共用文件 | 谁碰 | 冲突形态 | 解法（选定） |
|---|---|---|---|
| `docs/addons.md` | codebuddy、theme | 两行表格行（`codebuddy-cli` 在表首，`neumorphic-dev` 在表尾，相距远）；一句数量 `holds eight add-ons`；表后一段说明 | **按 hunk + 顺序**：codebuddy PR 把数量句改成 `holds the add-ons listed below`（去掉硬编码数字），表后段落只由 codebuddy 改；theme PR 只加表尾一行。这样两 PR 无同一行可争，git 自动合并。若维护者不喜欢改措辞，退回"theme 在 codebuddy 合并后 rebase"，冲突 1 行人工改 `nine`→`ten` |
| `apps/csm-session-summary/tests/summary.rs` | codebuddy、theme | `installed` 的 `json!([...])` 固定 8 个 id + `addons.len() == 8` | **顺序**：codebuddy 先改 8→9 并插 id；theme 合并后 rebase 改 9→10。冲突 2 行，机械解决。可选根治：codebuddy PR 顺手把期望 id 改为"读 `samples_dir()` 排序后比对"（少一处维护点，代价是测试不再硬编码清单；漏拷仍会被发现） |
| `.github/workflows/release-v2.yml` | codebuddy、theme | 同一个 `$samples` 数组的相邻元素 | **顺序**：同一 PR 内一次加一个 id；后发 PR rebase，冲突 1 行 |
| `installer/CodeShellManager2.wxs` | codebuddy、theme | `<Directory>` 列表与 `<Component>`/`<File>` 列表各一处 | **顺序**：同上，冲突 2 处 |
| `crates/csm-ui/src/screens/settings.rs` | 只有 i18n | — | 不构成共用（主题的 "Light theme/Dark theme" 列表本来就读主题注册表，不需要改设置页） |
| `crates/csm-ui/src/theme.rs` | 只有 i18n | — | 不构成共用；将来若实现 shadow token，改动在 `Tokens`（约 131 行）与 schema，与字体块（约 1043 行）相距很远，仍可自动合并 |

结论：**i18n、ack 与其它线完全路径隔离；唯一需要协调的是两个 pack PR，且都在同一台分支序列里顺序解决即可。**

## 3. 分支与提交序列

### 3.0 共同准备

```sh
git remote add upstream https://github.com/umage-ai/CodeShellManager.git   # 已有则跳过
git fetch upstream --prune && git fetch origin --prune
git switch main && git merge --ff-only upstream/main                        # main 对齐到 d55be02
```

- 所有分支从 `upstream/main`（`d55be02`）拉，不用 `25b75da`：`develop` 的 merge-base 是 `25b75da`，但上游那 3 个提交与四条线无重叠，从 `d55be02` 起步可省一次 rebase。
- 分支名按 `CONTRIBUTING.md` 的约定（`feat/`、`fix/`）。你举的 `pr/i18n-zh` 等名字可留作本地别名，对上游请用 `feat/i18n-zh`。
- 提交信息按要求用 Conventional Commits，但**上游自己的历史不用前缀**（如 `Themes: [theme.style] ...`、`A start without ... (#231)`）。两种都能过评审；维护者若偏好仓库原风格，合并时去前缀即可，不必为此改分支。
- 提交信息末尾统一带 `Refs #164` / `Refs #165`（codebuddy 线）；i18n、theme 各自 issue 开出来后补上编号；ack 线没有 issue，写复现步骤。
- 取内容统一用 `git checkout <ref> -- <path>`，然后 `git diff --cached upstream/main -- <path>` 逐文件过一遍，确认没有夹带 fork 内容。

### 3.1 `fix/addon-done-ack`

基线 `upstream/main`；面向 bug 修复路径，`CONTRIBUTING.md` 允许不开 issue 直提（PR 描述里说明现象即可）。

| # | 提交信息 | 文件 |
|---|---|---|
| 1 | `fix(engine): retire an acknowledged done and remember the screen it came from`<br>正文：说明为什么"看一眼"要让 done 退休、为什么按可见文本的哈希绑定（重绘不重复报 done、新屏幕重新判定） | `crates/csm-engine/src/lifecycle.rs`、`crates/csm-engine/src/session.rs` |
| 2 | `test(engine): an acknowledged done stays gone until the screen changes`<br>正文：自带测试二进制的原因（读屏计数是进程级） | `crates/csm-engine/tests/addon_done_ack.rs` |

```sh
git switch -c fix/addon-done-ack upstream/main
git checkout origin/develop -- crates/csm-engine/src/lifecycle.rs crates/csm-engine/src/session.rs crates/csm-engine/tests/addon_done_ack.rs
git add crates/csm-engine/src/lifecycle.rs crates/csm-engine/src/session.rs
git commit -m "fix(engine): retire an acknowledged done and remember the screen it came from"
git add crates/csm-engine/tests/addon_done_ack.rs
git commit -m "test(engine): an acknowledged done stays gone until the screen changes"
```

### 3.2 `feat/i18n-zh`

基线 `upstream/main`；需先开 issue 拿 thumbs-up（见第 6 节）。

| # | 提交信息 | 文件 |
|---|---|---|
| 1 | `feat(ui): bundle Noto Sans SC as the CJK fallback` | `crates/csm-ui/assets/fonts/NotoSansSC-Regular.otf`、`.../OFL-NotoSansSC.txt`、`crates/csm-ui/src/theme.rs`、`docs/third-party-notices.md` |
| 2 | `feat(core): add the Language setting` | `crates/csm-core/src/models/language.rs`、`models/mod.rs`、`models/app_state.rs` |
| 3 | `feat(engine): let MCP clients set the language` | `crates/csm-engine/src/tools/app.rs` |
| 4 | `feat(ui): add the Simplified-Chinese table and the text lookup` | `crates/csm-ui/src/i18n.rs`、`crates/csm-ui/src/lib.rs`、`crates/csm-ui/tests/ui_glyphs.rs` |
| 5 | `feat(ui): draw the interface in Simplified Chinese`<br>正文：列出阶段一/二覆盖的屏幕，并指向 `docs/i18n.md` 的未覆盖清单 | `crates/csm-ui/src/model.rs`、`icons.rs`、`widgets.rs`、`engine_backend.rs`、`app.rs`、`menu_nav.rs`、`screens/` 下 13 个文件 |
| 6 | `feat(app): start each window in the system locale's language` | `apps/codeshell/src/main.rs` |
| 7 | `docs: the Chinese UI, its coverage and its glossary` | `docs/i18n.md`、`docs/release.md` |

提交正文末尾带新 issue 的编号（`Refs #<i18n issue>`）。覆盖范围以 `docs/i18n.md` 的"Covered in phase 1 / 2 / Not covered yet"三节为准，不要在 PR 里另写一份口径。

顺序理由：字体先落地，第 4 个提交的 `cjk_text_has_a_glyph_in_the_bundled_fonts` 才能跑；`widgets::segmented` 的签名变化（加 `name`）必须和全部调用点同批（`settings.rs`、`addon_screen/tree.rs`、`docs.rs`、`remote.rs`、`usage_page.rs` 五个屏幕文件），否则中间提交编译不过；`main.rs` 依赖 `csm_ui::i18n`，放在 5 之后。

`theme.rs` 在 `develop` 上相对 `25b75da` 只有字体块（+18/−2），且上游 `d55be02` 没碰过它，可以整文件取；提交前仍用 `git diff --cached upstream/main -- crates/csm-ui/src/theme.rs` 确认没有夹带。`docs/addons.md` 不在本线，无需处理。

### 3.3 `feat/codebuddy-cli`

基线 `upstream/main`（或 ack PR 合并后的 `upstream/main`）；引用 `#164`（状态规则作为数据）、`#165`（非 Claude agent 的恢复语义）。

| # | 提交信息 | 文件 |
|---|---|---|
| 1 | `feat(samples): add the CodeBuddy CLI pack`<br>正文：`codebuddy`/`codebuddy --continue` 两个 profile、`/clear` 等命令、状态规则为**草案（待实测）**，并说明 approval/question/done/idle 各自的证据强度 | `samples/addons/codebuddy-cli/addon.toml` |
| 2 | `test(core): parse and match the CodeBuddy status rules` | `crates/csm-core/tests/sample_packs.rs` |
| 3 | `test: expect the CodeBuddy pack among the shipped samples` | `apps/csm-session-summary/tests/summary.rs` |
| 4 | `chore(release): stage the CodeBuddy pack` | `.github/workflows/release-v2.yml`、`installer/CodeShellManager2.wxs` |
| 5 | `docs(addons): list the CodeBuddy pack`<br>正文：接 `#164`；写清 `待实测` 的含义 | `docs/addons.md` |

提交 3、4 是 `develop` 漏掉的接入点，**不能省**，否则 Windows 安装包没有该 pack，`summary.rs` 仍断言 8 个而必红。提交 1、5 的正文末尾带 `Refs #164`；`continue` profile 与"恢复时不猜 session id"的说明带 `Refs #165`。

```sh
git switch -c feat/codebuddy-cli upstream/main
git checkout origin/develop -- samples/addons/codebuddy-cli/addon.toml crates/csm-core/tests/sample_packs.rs docs/addons.md
# docs/addons.md 取来后按 2.6 把数量句改成 "the add-ons listed below"（若采纳该写法）
# summary.rs、release-v2.yml、wxs 在 develop 里没有对应改动，必须手工补（见 2.6）
```

### 3.4 `feat/theme-pack`

基线：codebuddy 合并后的 `upstream/main`（或在 codebuddy 分支上开发、等其合并后再开 PR）。

| # | 提交信息 | 文件 |
|---|---|---|
| 1 | `feat(samples): add the Neumorphic Dev theme pack`<br>正文：说明是 palette-only 的新拟态（schema 无阴影 token），两套 light/dark | `samples/addons/neumorphic-dev/addon.toml`（删 `docs/design/neumorphic-theme.md` 引用） |
| 2 | `test: expect the Neumorphic Dev pack among the shipped samples` | `apps/csm-session-summary/tests/summary.rs` |
| 3 | `chore(release): stage the Neumorphic Dev pack` | `.github/workflows/release-v2.yml`、`installer/CodeShellManager2.wxs` |
| 4 | `docs(addons): list the Neumorphic Dev pack` | `docs/addons.md` |

```sh
git switch -c feat/theme-pack upstream/main
git checkout origin/trae/neumorphic-theme -- samples/addons/neumorphic-dev/addon.toml
# 编辑：删除文件头对 docs/design/neumorphic-theme.md 的引用
```

## 4. 争议项：建议与代价

### 4.1 8.3 MB 的 Noto Sans SC 随不随 i18n PR

**建议：随 i18n PR 一起提，但单独成一个提交（3.2 的第 1 个）。**

- 理由：没有字体，中文界面就是豆腐块，字体离开 i18n 没有独立价值；单独提交便于维护者要求拆分时用 `git rebase` 摘出去；`OFL-NotoSansSC.txt` 与 `third-party-notices.md` 同批，许可审计完整。
- 代价：PR 里有一个不可审的 8.3 MB 二进制，且每个平台的安装包都变大（`docs/release.md` 已写明）；维护者可能对整个 PR 犹豫。
- 缓解：issue 先行时**直接在 issue 里问体积**（承认 +8 MB，给出"只保留 Regular 单字重、SubsetOTF/SC 2.004"的事实），先拿口头同意再提 PR。
- 备选 A：拆成前置 PR `feat/cjk-font`（3 文件 + notices）。代价：多一轮 CI 与评审，且该 PR 单独看不出用途，容易被问"为什么现在加 8 MB 字体"；i18n PR 必须等它合并。
- 备选 B（仅当字体被拒）：改为构建期下载，仿 `scripts/get-conpty.ps1` 的做法，字体不进仓库。代价：破坏离线构建，`cargo xtask ci` 与 CI 都要加一步，评审成本更高；这条只作为"被拒后的退路"，不主动提。
- 不采纳"只留 fork"：那样上游的中文界面恒为豆腐块，等于 i18n 也不成立。

### 4.2 `addon done acknowledge` 放 CodeBuddy PR 还是单独 PR

**建议：单独 `fix/addon-done-ack`。**

- 理由：它是通用修复（任何 pack 的 `done` 都受益），测试用自造的 `demo` pack，不依赖 CodeBuddy；`CONTRIBUTING.md` 明确"不相关的修复单独 PR"；单独提可以走 bug 修复路径，**不必等 feature 的 issue thumbs-up**，能最快落地。
- 代价：多一个 PR；CodeBuddy 的 `done` 在它合并前"看过也不会退休"，行为略差（但不阻塞）。
- 顺序：先发；codebuddy PR 在其合并后 rebase（无文件冲突，只是让验收基线包含它）。
- 若被拒：CodeBuddy pack 仍然可用，只是 `done` 会一直显示到屏幕变化；在 pack 的注释与 PR 描述里如实写明，不要偷偷把引擎改动塞回 codebuddy PR。

### 4.3 主题 pack 单独提，还是和 CodeBuddy 合成一个"新增样例包"PR

**建议：分开提。**

- 理由：两者性质不同——一个是新工具支持（引用 `#164`/`#165`，状态规则还是草案），一个是纯调色板；分开可以让维护者接受一个、拒绝另一个；主题 PR 只有 5 个文件，独立评审很快。
- 代价：4 个共用文件的顺序冲突（见 2.6）；theme 必须排在 codebuddy 之后。
- 合并方案（不推荐，但记录代价）：一个 `feat(samples): add the CodeBuddy CLI and Neumorphic Dev packs`，4 个共用文件零冲突、一次 CI；代价是评审被绑定，草案状态规则可能拖累主题，或反之。

### 4.4 i18n 只提交已覆盖屏幕，还是等阶段三

**建议：就提交现在的阶段一 + 二（316 键），不等阶段三。**

- 理由：默认英文、显式选择才切中文，未覆盖处回落英文，没有回归风险；阶段三要靠"键 + 参数"重构 `Action::Toast`、通知种类、部分引擎文案（见 `docs/i18n-phase3-plan.md`），属于跨 crate 的契约改动，放进同一个 PR 会让评审无法收敛，也更可能被拒。
- 代价：中英混排（palette 提示、overlays、远程访问、add-ons、runs/git/usage、toast 等仍英文）。缓解：PR 描述里给出覆盖清单与未覆盖清单（`docs/i18n.md` 已有），并说明阶段三是后续独立 PR。
- 备选：只提阶段一（144 键）。代价：菜单与工具栏仍英文，观感更差，收益也更小，不建议。

## 5. 顺序、rebase 与冲突处理

### 5.1 提交顺序

| 波次 | 分支 | 前置 | 说明 |
|---|---|---|---|
| 1 | `fix/addon-done-ack` | 无 | 最小、无 issue 门槛，先落地 |
| 1 | `feat/i18n-zh` | issue + thumbs-up | 最大、评审最久，越早发越好；与 ack 无文件重叠 |
| 2 | `feat/codebuddy-cli` | `#164`/`#165` 引用；建议在 ack 合并后 rebase | 状态规则草案要在 PR 里说清 |
| 3 | `feat/theme-pack` | codebuddy 合并后 | 避免 4 个共用文件的双向冲突 |

同时最多保持 2 个 open PR（同一 fork 一次开太多会被认为刷屏）；1 波两个都合并后再发第 2 波。

### 5.2 rebase 规则

```sh
git fetch upstream --prune
git switch feat/codebuddy-cli
git rebase upstream/main          # 线性历史，不要在 PR 分支里 merge upstream
```

- 只用 `rebase`，不要 `git merge upstream/main`（否则 PR 里出现 merge 提交）。
- 若上游把 PR squash 合并，本地分支在下次 rebase 时用 `git rebase --onto upstream/main <旧基线> <分支>` 去掉已合并的提交。
- 合并后不要手动 squash，由维护者选合并策略（`CONTRIBUTING.md`）。

### 5.3 冲突避免与解决

- i18n 与 ack：无共用文件，不会冲突；唯一风险是上游动了 `screens/*` 或 `theme.rs`——`d55be02` 之后没有，若发生，按 `git rebase` 提示逐块解决，字体块与主题 token 相隔很远。
- 两个 pack PR：顺序解决 2.6 的 4 个文件。`docs/addons.md` 采用"去数字"写法后，理论零冲突；其余三处各 1–2 行，机械解决。
- 每次 rebase 后重跑第 6 节门禁，尤其是 `apps/csm-session-summary` 的清单断言与 `installer` 的 WiX 引用（后者只在 Windows 打包时验证）。

### 5.4 某个 PR 被拒时，其余线怎么保持可用

| 被拒 | 影响 | 处理 |
|---|---|---|
| ack | CodeBuddy 的 `done` 不退休（显示到下次读屏变化） | codebuddy PR 里如实写明该行为；其余三线不受影响 |
| i18n | 字体提交失去用途 | i18n 留 fork；codebuddy/theme/ack 不受影响。若只是字体被拒，按 4.1 备选 B 再议，或让中文界面留 fork |
| codebuddy | 少一个样例 pack | 从 `$samples`/`wxs`/`summary.rs` 移除该 id 即可，其它线不受影响；pack 留 fork |
| theme | 少一个调色板 pack | 同上；`docs/addons.md` 的数量句若已改成"listed below"，无需回滚 |

四条线路径隔离（除两个 pack 之间的 4 个文件），因此任意子集都能独立成立。

## 6. 每个 PR 的验收门禁

### 6.1 通用（每个 PR 都必须绿）

```sh
cargo +1.97 check --workspace --all-targets
cargo +1.97 test --workspace --no-fail-fast
cargo +1.97 clippy --workspace --all-targets -- -D warnings
cargo +1.97 xtask ci          # layers / policy / tools --check / secrets，并重跑 test 与 clippy
```

- `cargo fmt` 未全仓应用（`CONTRIBUTING.md` 明说），**只**格式化自己改过的文件：`rustfmt --edition 2024 <改动的 .rs>`，不要整仓重排。
- 分支名、PR 模板（Summary/Why/Implementation notes/Test plan/Checklist/Screenshots）、目标分支 `main`、不手动 squash。
- 夹带检查（每个 PR 提交前跑，输出必须为空）：

```sh
git diff --name-only upstream/main...HEAD | grep -E '^(AGENTS\.md|\.agents/|docs/superpowers/|docs/i18n-phase3-plan\.md|docs/pr-split-plan\.md|docs/build-macos-dmg-fork\.md|docs/design/neumorphic-theme\.md|\.github/workflows/macos-dmg\.yml|\.attachments/|Cargo\.toml|Cargo\.lock)'
```

### 6.2 issue 先行

- `CONTRIBUTING.md`：feature 先开 issue 或 Discussion，拿到 thumbs-up 再投入；bug 修复可直提。
- ack：bug 修复，直提，PR 描述给复现步骤（发一轮 `done` → 点进会话 → 不换屏，`done` 又回来）。
- i18n：上游未检索到对应 issue（GitHub 搜索页需 JS，API 403），**必须新开**。issue 里写清：默认英文、`Language` 设置、覆盖范围、未覆盖清单、字体 +8 MB。
- codebuddy：引用 `#164`（状态规则作为数据）与 `#165`（非 Claude agent 恢复），说明本 PR 是数据化的第一个第三方 pack；状态规则标 `待实测`。
- theme：新开 issue（"a palette-only neumorphic sample pack; soft shadows need schema work"），并把 shadow 扩展明确列为**不在本 PR** 的后续项。

### 6.3 各线额外门禁

| PR | 额外检查 |
|---|---|
| ack | `cargo +1.97 test -p csm-engine --test addon_done_ack`；`cargo +1.97 test -p csm-engine` 全量（读屏线程与状态机相邻） |
| i18n | `cargo +1.97 test -p csm-ui --lib i18n`（键集相等/有序/唯一/占位符）、`-p csm-core language`、`-p csm-ui --test ui_glyphs`（两半：英文符号 + 全部中文）；`cargo +1.97 xtask tools --check`（`Language` 进 MCP 白名单但不应改 `docs/tools.md`，若报差异则重生成）；人工：系统 `LANG=zh_CN.UTF-8` 冷启动首帧为中文、切回英文即时生效、远程窗口跟随主机 |
| codebuddy | `cargo +1.97 test -p csm-core --test sample_packs`；`cargo +1.97 test -p csm-session-summary`；人工：真实 `codebuddy`（2.191.3）跑一轮 approval/question/done，把实际屏幕文本补进 PR（`working` 与 `idle` 最弱，必须实测后再声称可用；截图放 issue，不进仓库） |
| theme | `cargo +1.97 test -p csm-core --test sample_packs`；`cargo +1.97 test -p csm-ui --lib theme`；人工：亮/暗两套主题在 Settings › Appearance 可选、可回退，与内置 `latte`/`mocha` 对比截图（放 PR 正文） |

### 6.4 环境说明

本沙箱没有 `rustc`/`cargo`（`cargo --version` 报 command not found），以上门禁**均未实跑**。执行前需装 Rust 1.97（`Cargo.toml` 的 `rust-version`，CI 固定该版本）与 Linux GUI 依赖：`libxkbcommon-dev libwayland-dev libx11-dev libxrandr-dev libxi-dev libgl1-mesa-dev libgtk-3-dev`；编译需联网拉 crates 与 `craft-dialogs` 的 git 依赖。

## 7. 未决与风险

1. `#164`/`#165` 的开闭状态未核实（API 403）。若已关闭，需在 issue 里说明延续关系，或另开 issue 再引用。
2. develop 缺 3 处样例接入是**静态推断**（`summary.rs` 断言 8 个 id），未实际跑测试；重建 PR 时按 3.3 补齐即可，同时在本地确认原 `develop` 是否真的红，作为拆分必要性的证据。
3. CodeBuddy 状态规则是草案：`working` 在真实等待中没有抓到屏幕文本、`idle` 依赖可选 footer。上游可能坚持"实测后才收"，这会让该 PR 延期；主题与 i18n 不受影响。
4. i18n 体量大：33 个文件、约 1.9 千行新增（不含 8.3 MB 二进制），`i18n.rs` 单文件 843 行；用提交切分降低单次阅读成本，但整体仍是最大的一个 PR，评审周期不可控。
5. 上游 `main` 在核对后又可能前进；每次提交前重跑 `git fetch upstream`，以当时的 `upstream/main` 为基线。
