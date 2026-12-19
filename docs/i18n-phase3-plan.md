# 阶段三（中文界面）修改方案

> 状态：计划，未实施。基线 `develop`（`684afa9` 之后的阶段二快照）。本文件只做设计，不含代码改动。
>
> 阶段二结束时：`csm-ui/src/i18n.rs` 两张表各 **316 键**；`csm-ui` 内仍约有 **461 条**候选英文串。
> 按本方案的文案边界复核后，其中约 **400 条**属 GUI 可见、需要翻译；其余是 `ToolSpec` 标题/摘要、
> 错误契约、路径命令与数据名，明确保持英文（见第 5 节）。逐屏现状见 [docs/i18n.md](i18n.md) 的
> “Not covered yet” 表。

## 0. 总体策略：先分三类，再谈翻译

| 类别 | 例子 | 语言由谁决定 | 阶段三做法 |
|---|---|---|---|
| UI 自有文案 | 菜单、面板、对话框、设置页、palette 外壳 | `csm-ui`（L4） | 直接进表，按屏幕分批 |
| 引擎产出的结构化事件 | toast、通知、退出解释、重连状态 | 引擎给「种类 + 参数」，UI 给语言 | 先改结构，再进表（本方案第 1 节） |
| 机器契约与数据 | `ToolSpec` id/title/summary、MCP 名称与 description、`docs/tools.md`、CLI 输出、`ToolError`、日志、路径命令、数据名 | 英文 | 明确不译，见第 5 节 |

三条硬约束贯穿全案：

1. **表留在 `csm-ui`。** 把表放进 `csm-core` 在分层上是合法的（`csm-ui` L4 可以依赖 L0），但会让
   纯数据层背上界面语言，并逼着 CLI/MCP 也选语言；因此本方案只让 core 增加与语言无关的结构
   （`NotifyKind`、`Explanation` 的字段），中文表仍在 L4。要注意 `csm-peer-proto` 也在 L0，不能依赖
   `csm-core`（同层不允许），所以**跨进程的消息类型只能定义在 `csm-peer-proto`**。
2. **身份与文案继续分离。** 键、tool id、命令名、MCP 名、AX 表单名不动；翻译只影响绘制文本。
3. **不新增机制。** 沿用 `tr` / `tf`；只为「运行时才知道的键」补一个 `tf_dyn`（第 1.1 节），
   不引入命名槽位、复数规则或第三方 i18n 框架。

## 1. 跨 crate 结构化改造

### 1.1 Toast：`Action::Toast(format!(…))` → 键 + 参数

**现状（基线）**

- `crates/csm-ui/src/app.rs:115`：`Action::Toast(String)`；`Toast { text: String, … }`（`app.rs:633`）。
- `crates/csm-ui/src/backend.rs:106`：`Notice::Toast(String)` / `Notice::Error(String)`。
- UI 内生产点约 30 处（不含 demo 与测试）：`screens/board.rs`、`panes.rs`、`search.rs`、
  `broadcast.rs`、`upload_card.rs`、`palette.rs`、`git_model.rs`、`app.rs` 自身。
- 跨进程：`csm_engine::Event::Toast/Error { message: String }`（`crates/csm-engine/src/events.rs`）
  经 `peer_wire.rs:246/249` 转成 `csm_peer_proto::event::Event::Toast/Error { message }`，
  远端窗口再读；引擎生产点在 `engine.rs:436/457/491`、`events.rs:115`、
  `tools/new_session_dialog.rs:144`、`lifecycle.rs:1323`，peer 侧在 `serve.rs:663/750/896`。

**结论：toast 必须跨过 wire，所以消息结构放 `csm-peer-proto`（L0），渲染放 `csm-ui`（L4）。**

```rust
// crates/csm-peer-proto/src/event.rs —— L0，纯数据
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireMessage {
    /// 表键，如 "toast.copied_by"；纯数据消息为空串。
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub key: String,
    /// 已渲染的槽位参数（会话名、数量、命令名），按 `{}` 从左到右。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<String>,
    /// 英文成品：旧界面、未知键、日志的兜底。
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
}
```

`Event::Toast` / `Event::Error` 各加一个**可选字段**（不改原字段，旧端忽略、新端优先读）：

```rust
Toast {
    message: String,                 // 兼容：旧界面读它
    #[serde(default, skip_serializing_if = "Option::is_none")]
    msg: Option<WireMessage>,        // 新增：新界面优先读
},
```

这符合 `csm-peer-proto/src/lib.rs` 的兼容规则（“加字段/加事件变体是增量，`WIRE_VERSION` 不变；
改变字段含义才升版本”）。`csm-engine` 的 `Event` 同样加 `msg` 字段，`Events::toast` 保留，
新增 `toast_msg(WireMessage)`；`peer_wire.rs` 原样搬运。

`csm-ui` 侧：

```rust
// crates/csm-ui/src/msg.rs —— L4
#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    Key(&'static str),                 // tr
    Args(&'static str, Vec<String>),   // tf
    Text(String),                      // 会话名、路径、引擎错误详情
    Wire(csm_peer_proto::event::WireMessage),
    Parts(Vec<Msg>),                   // 一句话由多段拼成
}

impl Msg {
    /// 键 → 当前语言；Wire 的键不在表里时回退到 text；Text 原样。
    pub fn render(&self) -> String;
}
```

`Action::Toast(Msg)`、`Notice::Toast(Msg)`、`Toast { msg: Msg, until, error }`。
toast **在绘制时** render，切换语言后已显示的 toast 也跟随；`toast()` / `error_toast()` 只接 `Msg`。
`i18n.rs` 增加一个共享的填充函数（`tf` 改为调用它，不改变行为）：

```rust
pub fn tf_dyn(key: &str, args: &[&str]) -> String; // 运行时键：查表（缺 → 英文 → 键名）+ 填槽
fn fill(template: &str, args: &[&str]) -> String;  // tf 与 tf_dyn 共用
```

**键的归属。** 引擎要发键，但表在 `csm-ui`；为防拼写漂移，在 `csm-peer-proto` 里放一组常量
（`pub mod keys { pub const COPIED_BY: &str = "toast.copied_by"; … pub const ALL: &[&str]; }`），
引擎引用常量，`csm-ui` 加一个测试遍历 `keys::ALL` 断言表里有对应键。未知键仍有 `text` 兜底，
不会出现空 toast。

**哪些 toast 加键。** 只有“引擎/UI 自己写的、面向人的短句”（如“Copied to the clipboard by {name}”）
加键；`Event::Error` 与 `git_model` 里来自 `ToolError`、Git 输出的文本是数据/契约，走
`Msg::Text`，按第 1.5 / 5 节保持英文，不计入键数。

**改造范围**：`csm-peer-proto/event.rs`、`csm-engine/{events,peer_wire,serve,engine,lifecycle,tools/new_session_dialog}.rs`、
`csm-ui/{app,backend,msg}.rs` 与上述 screens、`csm-ui/tests/{peer_wire,remote_window_ui,behaviour}.rs`。
首批只做结构迁移：所有调用点先包成 `Msg::Text(原英文)`，**可见输出逐字不变**，测试只改匹配方式。

### 1.2 通知：`notify_rules` 给种类，UI 给语言

**现状**：`csm-core/src/notify_rules.rs` 的 `Notification { title, body }` 是成品英文；
`Notifier::observe` 产出 4 种标题（`Needs you: waiting for your approval.` 等，L55–58），
`tray_tooltip(n)` 产出 `CodeShellManager — 2 need you`（L218–222）。
消费方：`csm-ui/src/notify.rs`（应用内）、`apps/codeshell/src/os_notify.rs`（系统通知，L134–135）、
`apps/codeshell/src/tray.rs`（tooltip，L61/107）。CLI/MCP 不消费。

**设计**：加枚举，保留英文成品字段：

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotifyKind { Approval, Question, Done, Error, Test }

pub struct Notification {
    pub kind: NotifyKind,
    pub session: String,   // 会话名（不译）
    pub title: String,     // 英文，保留：测试、日志、无 UI 场景
    pub body: String,      // 英文/会话名
}

pub fn tray_needs_you(n: usize) -> usize; // 只给数，文案由 UI 决定
```

UI 渲染：`csm-ui/src/notify.rs` 按 `kind` 查 `notify.*` 键；`apps/codeshell` 已依赖 `csm-ui`，
`os_notify.rs` 与 `tray.rs` 改调 `csm_ui::notify::{title, body, tray_tooltip}`。
键约 **7** 条（4 标题 + 1 正文模板 + 2 tooltip 单复数）。`notify_rules` 现有单元测试继续断言英文
`title/body` 不变；新增 UI 测试断言四种 kind 都能渲染。

### 1.3 引擎其他文案：只改 GUI 会绘制的部分

- **`exit_explain`（P0，用户最需要看懂）**：`Explanation` 已有 `cause: Cause`（7 种）与英文
  `summary/hint`。增加中性字段，让 UI 能自己组句：

  ```rust
  pub struct Explanation {
      pub code: i32,
      pub cause: Cause,
      pub program: String,  // 新增：命令的程序名
      pub secs: i64,        // 新增：启动后几秒
      pub place: Place,     // 新增：Local/Wsl/Ssh
      pub summary: String,  // 保留：英文，engine_flows 测试与日志用
      pub hint: Option<String>,
  }
  ```

  UI 在 `model.rs` 加 `exit_text(&Explanation) -> (String, Option<String>)`，按 `cause` 查表；
  7 摘要 + 7 提示 + “启动后 N 秒” 2 条 ≈ **16 键**。英文 `summary/hint` 不动，避免引擎测试、
  MCP 工具输出和日志改语言。

- **`reconnect`**：`status_line(n, ms, held)` 返回英文；调用方只有 `csm-ui/src/model.rs:322`
  与 `reconnect_ui` 测试。增加 `ReconnectState { attempt, next_ms, held }`（或让 UI 用现有字段
  自拼）→ 3 条模板 + “保持重连（第 N 次）”1 条 ≈ **4 键**。测试改为断言结构或双语。

- **`update`**：只译 GUI 会画的那部分——标题栏更新徽标与设置页的更新状态（`titlebar.rs:219`），
  约 **3 键**。`update_check` 工具的输出是 CLI/MCP 契约，保持英文（第 5 节）。
- **`star_nudge`**：core 只存规则，卡片文本在 `overlays.rs`（已进第 2 节 B6），core 无需改。
- **`busy_rules`**：`reason()` 只用于“是否忙碌”的判断（`engine/status.rs:144`、`lifecycle.rs:1412`），
  字符串不直接绘制，**不译**。
- **`bulk_restart`**：`build_confirm_text` 拼出的确认文案由 `tools/groups.rs:323` 与
  `tools/bulk.rs:242` 以 `ToolError::Refused` 返回，属错误契约，**不译**（第 5 节）。UI 的
  “重启全部”因此会看到英文拒绝；要改成 UI 先弹自己的确认，是独立的 UX 修复，不计入本方案的
  键数与批次。

### 1.4 ToolSpec：整批移出翻译范围

当前 `docs/tools.md` 生成头是 **208 个引擎工具**；`csm-ui` 另有自己的 pane tools/stand-ins。
按已定边界，`id`/`summary` 属机器契约；`title` 虽在 GUI 出现，但同时是引擎 JSON 与 add-on 的
目录名，本阶段一并保持英文——这是阶段三的取舍，不改变 `AGENTS.md` 的原则，将来要译需单独立项。
具体地，三项都不翻译：

- `id` 就是 MCP 工具名（CLI 用 kebab 形式），永不翻译；
- `summary` 进 MCP description（`csm-mcp/src/mcp.rs:185`、`catalog.rs:29`）与生成物
  `docs/tools.md`（`xtask/src/tools_doc.rs`）；
- `title` 进 palette/菜单（`backend.rs:58`、`menus.rs:1063`、`settings.rs:766`、`app.rs:2395/2435`），
  也进引擎 JSON（`engine.rs:777/963`）与 add-on 展示。

它在 GUI 里确实可见，但同一条字符串同时是 MCP/CLI/生成文档的目录名；只在 palette 里译会让同一个
工具在界面、文档和 Agent 侧有三个叫法。因此阶段三把整批取消（上一版的 ToolSpec 批次删除），palette 的
**外壳**照常翻译，工具行保持注册表原文。若将来要译，必须单独立项并先解决“界面/文档/MCP 一致
命名”的契约问题，不能只加一张 UI 表。

### 1.5 错误信息：`ToolError` 不进翻译范围

- `ToolError`（`csm-engine/src/tool.rs:189` 起）是跨 MCP/CLI 的错误契约，约 **446 个构造点**，
  注释明确“plain English”；UI 通过 `Notice::Error` / `Event::Error` 显示原文，**不翻译、不改写、
  不包中文外壳**，避免同一错误在不同入口出现两种说法。
- 只翻译 **csm-ui 自己构造、且只出现在 GUI** 的错误提示（粘贴内容超限、上传取消、链接打开失败等，
  约 10 条）；判定标准：这条字符串会不会出现在 CLI、MCP、工具输出或日志里？会 → 英文。
- `anyhow`、日志、内部断言 → 永不翻译。

## 2. 按屏幕分批（已按“只译 GUI 可见”复核）

键数为估算（候选串 × 可见比例，含动态模板）；“结构性阻塞”指是否必须先做第 1 节改造。
**较上版**列为相对第一版方案的增减：机器契约项已移出，`ToolSpec` 与 `ToolError` 两批整体删除。

| 批次 | 范围与文件 | 预估新键 | 较上版 | 结构性阻塞 | 可独立提交 |
|---|---|---|---|---|---|
| **B0 消息地基** | `csm-peer-proto/event.rs`(+keys)、`csm-engine/{events,peer_wire,serve,engine,lifecycle,new_session_dialog}`、`csm-ui/{msg,app,backend}.rs`、全部 toast 调用点、`i18n::tf_dyn` | 0（既有串包成 `Msg`） | 0 | 无（本身是地基） | 是；输出逐字不变 |
| **B1 通知/托盘** | `csm-core/notify_rules.rs`、`csm-ui/{notify,background}.rs`、`apps/codeshell/{os_notify,tray}.rs`、`tests/behaviour.rs` | ~9 | 0 | 无（加 kind，不动语言） | 是 |
| **B2 引擎的 GUI 文案** | `csm-core/{exit_explain,reconnect}.rs`、`csm-ui/{model,panes}`、`titlebar.rs` 更新条 | ~23 | −17 | 需要先加中性字段；`bulk_restart`/`update_check` 输出不在此批（英文契约） | 拆 2 个提交（core 结构 / UI 渲染） |
| **B3 简单屏幕** | `titlebar.rs`(6)、`recent.rs`(3)、`docs.rs` 仅界面(4)、`backup.rs`(9)、`inspector.rs`(11)、`search.rs`(6)、`usage*.rs`(~25)、`board*.rs`(~13)、`addons.rs`+`addon_screen/*` 仅界面(~11)、`sidebar.rs`(~5) | ~95 | −31 | 其中 toast 依赖 B0；文档正文、add-on 自带文本不译 | 2–3 个提交 |
| **B4 数据屏幕** | `git.rs`(~24)、`runs.rs`(~30)、`open_with.rs`(9)、`claude_commands.rs`(4)、`broadcast.rs`(2)、`file_drop.rs`(3)、`panes.rs`(~15) | ~90 | −15 | toast 依赖 B0；Git 输出、run 命令名、程序名不译 | 2 个提交 |
| **B5 命令面板** | `palette.rs`(36) 的外壳、空态、提示 | ~36 | 0 | toast 依赖 B0；工具行不译（第 1.4 节） | 是 |
| **B6 弹层与其余设置** | `overlays.rs`(41)、`app.rs`(~25)、`settings.rs` 其余分区(~29) | ~95 | −5 | toast 依赖 B0；表单 AX 名保持英文 | 2 个提交 |
| **B7 远程访问** | `remote.rs`(~42)、`connect_remote.rs`(~12)、`remote_window.rs`(1) | ~55 | −7 | 无（远端窗口跑同一套表），引擎事件 toast 依赖 B0 | 是（可并行） |

合计：**约 +403 键/表**（316 → 约 719）。相对上一版：上一版各批合计约 **508**（第一版正文写作
“约 510”），本版 403，**净减约 105**——其中 ToolError 批次整批删除（−30），其余各批因边界复核
再减约 75；ToolSpec 批次整批删除，若按上一版含它的口径，另减 **208（只标题）/ 416（含摘要）**，
即总计约 **−313 / −521**。`ui_glyphs` 随每批增长，仍走同一张表。
`bulk_restart` 的 `force: true` 确认是独立的 UX 修复，不计入键数，也不在本批次表内。

## 3. 实施顺序与验收

```
B0 ─┬─ B3 ─┬─ B6
    ├─ B4 ─┴─ B5
    └─ B7（可与 B3–B6 并行）
B1（独立）   B2（独立；UI 部分只依赖表）
```

先做 B0 的理由：toast 是 B3–B7 的共同出口；先统一结构后，各批只加键，不再各自拼英文。
B1/B2 与 B0 无代码依赖，可任意时刻并行。B7 的远端窗口用的是客户端自己的 `csm-ui` 表，
不需要改协议；但远端收到的引擎 toast 要走 B0 的 `WireMessage` 才是中文，所以建议排在 B0 之后。
B5 只翻译面板外壳，工具行保持仓库原文，因此不再需要“等 ToolSpec 批次”这个前置。

**每批的固定验收（全部在 `zig cc` 工具链下实跑）**

1. `cargo check --workspace --all-targets`
2. `cargo test -p csm-ui --lib`
3. 相关集成测试（见下表）
4. `cargo xtask ci --skip-cargo`
5. 语言切到中文、手工过一遍该屏（截图或逐个控件核对；B0/B1/B2 结构批次额外要求英文输出逐字不变）
6. 边界检查：`grep -rnP '[\x{4e00}-\x{9fff}]' crates/csm-core crates/csm-engine crates/csm-mcp apps/csm-cli`
   为空（中文只进 `csm-ui` 的表；注释与测试数据除外，需逐条确认）

| 批次 | 会受影响的测试 |
|---|---|
| B0 | `csm-peer-proto` 单测、`csm-engine`（`peer_wire` 相关）、`csm-ui` 的 `peer_wire`、`remote_window_ui`、`behaviour`、`pane_window` |
| B1 | `csm-core`（`notify_rules`）、`apps/codeshell` 托盘/通知测试、`behaviour` |
| B2 | `csm-core`（`exit_explain`/`reconnect`）、`csm-engine`（`engine_flows` 里退出解释断言）、`reconnect_ui`、`pane_window`、`update_badge` |
| B3 | 各屏测试：`docs_ui`、`board_ui`、`inspector_narrow`、`search_ui`、`usage_ui`、`addons_ui`、`addon_screens_ui`、`behaviour`；`ui_glyphs` |
| B4 | `git_tab`、`runs_ui`、`claude_copy_ui`、`pane_clip_ui`、`behaviour` |
| B5 | palette 相关行为测试（`behaviour`/`real_engine`）、`new_session_ui`（New session 由 palette 承载） |
| B6 | `behaviour`、`new_session_ui`、`overlay_layers`、`keyboard_dialogs_ui` |
| B7 | `remote_*`（`remote_access_ui`、`remote_window_ui`、`remote_quick_ui`、`remote_board_ui`、`remote_uploads_ui`）、`view_locks` |
| 全案 | add-on sample pack 测试（`crates/csm-engine/tests/addons.rs::install_samples_*`，即 `sample_packs`）不涉及：`ToolSpec` 与 `summary` 均未改，`cargo xtask tools --check`/`mcp-size` 保持全绿 |

已知基线噪声（不是本阶段引入，验收时单独标注）：`csm-ui --lib` 3 个 Windows 路径测试、
`behaviour::the_wsl_fields_ask_for_the_installed_distributions_once`、
`new_session_ui::the_dialogs_own_keys_switch_tab_cycle_the_place_and_open_the_group_menu` 在 Linux 上
本来就红。分批验收只看“新增失败”；每批最后仍按阶段二的口径报告通过/失败数。

## 4. 风险与代价

| 风险 | 影响 | 应对 |
|---|---|---|
| 键数从 316 涨到约 720/表 | 审阅与维护成本，`ui_glyphs` 变慢一点点 | 按批提交；每批只审该屏；键命名沿用 `<区>.<对象>.<动作>` |
| 在 `csm-core` 里加语言依赖 | 分层上可行，但纯数据层会背上界面语言，CLI/MCP 被迫选语言 | 表不离开 `csm-ui`；core 只加 `NotifyKind`/`Explanation` 字段等中性结构（L0 同层不能互依赖，wire 类型放 `csm-peer-proto`） |
| wire 加字段 | 旧/新端互读 | 只加可选字段，保留 `message` 兜底；按 `csm-peer-proto` 的兼容规则不升 `WIRE_VERSION`；`peer_wire` 测试覆盖“只有 message”“有 msg”两路 |
| 中文变长 | 命令面板外壳、托盘菜单、确认按钮、工具栏元信息可能截断 | 托盘用 2–4 字（显示窗口/下一个/退出）；按钮优先 4 字（仍然休眠/保持运行）；工具行保持英文，长度不变；每批截图核对 |
| 边界漂移（有人顺手把 ToolSpec/错误详情译了） | 同一工具在界面/MCP/文档三个叫法，或同一错误两种语言 | 规则写进 `AGENTS.md`；评审清单核对第 5 节；验收第 6 条 grep；`ToolSpec`/`ToolError` 不新增键 |
| 远端窗口语言不一致 | 宿主发英文 JSON、客户端显示中文/反之 | B0 的 `WireMessage` 由客户端渲染；系统通知与托盘仍跟随**宿主**语言，需产品确认是否接受 |

**需要用户拍板的问题**

1. 跨进程 toast：采用 `WireMessage`（推荐，远端窗口也能中文），还是只译本地 toast（远端保持英文）？
2. 系统通知与托盘：跟随应用语言（推荐），还是跟随操作系统语言？
3. 远端窗口：界面语言跟**客户端**设置（推荐），还是跟宿主设置？

## 5. 明确不翻译（机器契约与数据）

这一节是硬边界：下列内容**不加键、不进 `i18n.rs`**，评审时按此拒绝。规则已同步到
[`AGENTS.md`](../AGENTS.md) §1「国际化」。

| 内容 | 例子 / 位置 | 为什么 | 守卫 |
|---|---|---|---|
| `ToolSpec` 的 id/title/summary | 208 个引擎工具；`backend.rs:58`、`menus.rs:1063`、`engine.rs:777/963` | id 是 MCP 名；summary 进 MCP description 与 `docs/tools.md`；title 也进引擎 JSON。只在 GUI 译会让同一工具在界面/文档/Agent 侧有三个叫法 | 不新增 `tool.*` 键；title 见第 1.4 节的阶段决定 |
| MCP 工具名与 description | `csm-mcp/src/{mcp,catalog}.rs` | 面向 Agent 的契约，客户端按英文匹配 | 同上 |
| `docs/tools.md` 生成物 | `xtask/src/tools_doc.rs`、`cargo xtask tools --check` | 由英文 summary 生成，翻译会破坏生成物与门禁 | 不动字段，`tools --check` 保持绿 |
| `ToolError` 详情、工具输出 | `csm-engine/src/tool.rs:189` 起，约 446 个构造点；`bulk_restart` 的 `force: true` 拒绝 | 跨 MCP/CLI 的错误契约；测试与调用方按英文断言 | UI 原文显示，不包中文外壳（第 1.5 节） |
| CLI 输出、帮助、JSON | `apps/csm-cli`、`ToolOutput` | 脚本与人共用，稳定英文 | 不改 |
| 日志、`anyhow`、审计记录 | 各 crate | 只进日志，不面向用户 | 不译 |
| 路径、命令、参数、环境变量、URL、端口 | 会话 folder/command、`--font`、`ssh -i` | 用户数据或可执行内容 | 原样展示 |
| 会话/分组/任务/笔记/Agent/分支/主题/add-on 名与 add-on 自带文案 | 侧栏名、Board 任务正文、`addon.toml` 的标题/命令、主题名 | 数据名或用户内容；改了会找不到对象 | 原样展示，`tr_dyn` 缺键回退英文 |
| 文档正文、代码块、终端内容、Git 输出 | Docs 屏的 markdown、README、`git status` | 内容而非界面文案 | 不译 |
| 键盘符号、快捷键、键名 | `Ctrl+K`、`Esc`、`Shift+Enter` | 键名是契约 | 只译说明句 |
| 专业术语（按需保留英文） | OSC 52、MCP、PTY、SSH、WSL、Git、commit、API、JSON | 强译反而难懂；术语表已定的（Sleep=休眠、Board=看板等）仍按表 | 逐条评审 |

**判断方法（三问）**：① 它只在 GUI 里画吗？② 它会不会出现在 CLI、MCP、生成物或日志里？
③ 它是用户数据吗？——②为“会”或③为“是”，就不翻译；只有①为“是”且②③为“否”才进表。

**仍不在阶段三范围**（与翻译边界无关）：命名槽位/复数规则/ICU/第三方 i18n 框架；繁体与日韩表
（没有表就回退英文）。

## 6. 完成定义

- 上述批次全部合入后：中文界面在下列屏幕**界面文案**无整屏英文——命令面板外壳、远程访问、
  Add-ons 界面、Inspector、Runs、Git、Usage、Backup、Docs 界面、Recent、Search、Board、
  标题栏更新条、托盘、toast、引擎通知与退出解释。
- 明确保持英文的：`ToolSpec` 工具行、`ToolError` 详情、CLI/MCP 输出、`docs/tools.md`、
  路径命令、日志与数据名（第 5 节）。palette 里“中文外壳 + 英文工具名”是预期结果，不算漏翻。
- `docs/i18n.md` 的覆盖清单与术语表同步；“Not covered yet” 只剩第 5 节的边界项。
- 每批的验收命令与手工核对记录留在对应提交/PR 描述里，不以“已验证”笼统带过。
