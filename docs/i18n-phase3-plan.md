# 阶段三（中文界面）修改方案

> 状态：计划，未实施。基线 `develop`（`684afa9` 之后的阶段二快照）。本文件只做设计，不含代码改动。
>
> 阶段二结束时：`csm-ui/src/i18n.rs` 两张表各 **316 键**；`csm-ui` 内仍约有 **461 条**候选英文串
> （剔除测试、demo、tool id/JSON 后约 **400 条**用户可见或读屏文本）；`csm-core` 另有一批由引擎产出、
> UI 直接绘制的文案。逐屏现状见 [docs/i18n.md](i18n.md) 的 “Not covered yet” 表。

## 0. 总体策略：先分三类，再谈翻译

| 类别 | 例子 | 语言由谁决定 | 阶段三做法 |
|---|---|---|---|
| UI 自有文案 | 菜单、面板、对话框、设置页、palette 外壳 | `csm-ui`（L4） | 直接进表，按屏幕分批 |
| 引擎产出的结构化事件 | toast、通知、退出解释、重连状态 | 引擎给「种类 + 参数」，UI 给语言 | 先改结构，再进表（本方案第 1 节） |
| 外部契约文本 | `ToolSpec.id`、MCP description、CLI 输出、`ToolError` 详情、日志 | 英文，跨进程/跨 Agent | 默认不译；只译 UI 自己的外层提示 |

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

### 1.3 引擎其他文案：`exit_explain`、`reconnect`、`bulk_restart`、`update`、`star_nudge`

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

- **`bulk_restart`（P1，现有 UX 缺陷）**：`build_confirm_text` 在**引擎**里拼确认文案，
  `tools/groups.rs:323` 与 `tools/bulk.rs:242` 以 `ToolError::Refused(format!("{text}\nPass force: true…"))`
  返回。UI 的“重启全部”传 `force:false`，于是中文界面会弹出一段英文 + `force: true` 的 API 术语。
  阶段三应让 UI 自己弹确认（`ConfirmState` 已有），引擎只对 MCP/CLI 调用方保留英文拒绝；
  或返回 `ToolError::NeedsConfirm { key, args }`。涉及 engine 两个工具 + UI 分组菜单，**7 键**。
  这是分批里唯一建议顺手修的行为问题。

- **`update`**：`update_check` 工具的英文结果与标题栏 `Update available: …`（`titlebar.rs:219`）
  是两条链路。工具输出属外部契约，保持英文；标题栏/设置页的更新状态由 UI 按结构化结果绘制，
  约 **6 键**（含“已是最新”“检查失败”等）。

- **`star_nudge`**：core 只存规则，卡片文本在 `overlays.rs`（已进第 2 节 B6），core 无需改。
- **`busy_rules`**：`reason()` 只用于“是否忙碌”的判断（`engine/status.rs:144`、`lifecycle.rs:1412`），
  字符串不直接绘制，**不译**。

### 1.4 ToolSpec 的标题与摘要（需要产品拍板）

**先纠正一个数**：当前 `docs/tools.md` 生成头是 **208 个引擎工具**（`Engine registry (208 tools)`），
不是 123；`csm-ui` 另有自己的 pane tools/stand-ins 不在这个注册表里。下面的成本按 208 估。

事实边界：

- `ToolSpec.id` **就是 MCP 工具名**（snake_case），CLI 用 kebab 形式；**永不翻译**。
- `summary` 同时进入 MCP description（`csm-mcp/src/mcp.rs:185`、`catalog.rs:29`）与
  生成物 `docs/tools.md`（`xtask/src/tools_doc.rs`，受 `cargo xtask tools --check` 与 `xtask ci` 约束）。
- `title` 进入 palette/菜单（`csm-ui/src/backend.rs:58`、`menus.rs:1063`、`settings.rs:766`、
  `app.rs:2395/2435`），也进入引擎的 JSON 回复（`engine.rs:777/963`）与 add-on 名称展示。

**不要改 `ToolSpec` 字段本身**：改成键会把键名泄进 MCP/引擎 JSON，并让 `docs/tools.md` 与
`cargo xtask tools --check`、`mcp-size` 全部抖动。可行的是 **UI 侧按 id 查表**。

| 方案 | 范围 | 新增键 | 成本 | 影响面 |
|---|---|---|---|---|
| A. 都不译（默认） | palette 标题、详情摘要保持英文 | 0 | 0 | 中文界面里 palette 行是半中半英 |
| B. 只译标题 | `tool.<id>.title`，5 个绘制点 + 覆盖测试 | 208 | 约 4–6 小时翻译 + 1 天接线/测试 | 不动 MCP、docs/tools.md、xtask；add-on 工具回退英文 |
| C. 标题 + 摘要 | 再加 `tool.<id>.summary` 仅供 palette 详情 | 416 | 再加 2–3 人日（技术句多，需审） | 同上，纯 UI |

建议：先做 B，摘要保持英文（Agent 向、技术性强，收益低）；但这是**产品决定**，方案不替用户定。

### 1.5 错误信息：先分类，再决定译不译

- `ToolError`（`csm-engine/src/tool.rs:189` 起）是跨 MCP/CLI 的错误契约，约 **446 个构造点**，
  注释明确“plain English”；UI 通过 `Notice::Error` / `Event::Error` 显示。
- 分类规则（写进 `docs/i18n.md`，作为评审标准）：
  1. **只在 UI 出现、由 csm-ui 构造的错误**（粘贴失败、上传取消、链接打开失败等，约 30 条）→ 进表。
  2. **跨 MCP/CLI 的工具错误** → 保持英文；UI 不包“操作失败：”之类外壳，直接显示详情，避免中英拼接。
  3. **`anyhow`/日志/内部断言** → 永不翻译。
- 例外：`ToolError::Refused` 里给 UI 用的确认型拒绝（1.3 的 bulk restart）改结构化，其余不动。
- 不建议阶段三做“错误码全量结构化”：446 个点收益低、回归面大，留作后续。

## 2. 按屏幕分批

键数为估算（候选串 × 可见比例，含动态模板）；“结构性阻塞”指是否必须先做第 1 节改造。

| 批次 | 范围与文件 | 预估新键 | 结构性阻塞 | 可独立提交 |
|---|---|---|---|---|
| **B0 消息地基** | `csm-peer-proto/event.rs`(+keys)、`csm-engine/{events,peer_wire,serve,engine,lifecycle,new_session_dialog}`、`csm-ui/{msg,app,backend}.rs`、全部 toast 调用点、`i18n::tf_dyn` | 0（仅少量既有串包成 `Msg`） | 无（本身是地基） | 是；输出逐字不变 |
| **B1 通知/托盘** | `csm-core/notify_rules.rs`、`csm-ui/{notify,background}.rs`、`apps/codeshell/{os_notify,tray}.rs`、`tests/behaviour.rs` | ~9 | 无（加 kind，不动语言） | 是 |
| **B2 引擎文案** | `csm-core/{exit_explain,reconnect,bulk_restart}.rs`、`csm-engine/tools/{groups,bulk}.rs`、`csm-ui/{model,panes,screens/groups}`、`titlebar.rs` 更新条 | ~40 | 需要先加中性字段；bulk restart 顺带修确认 UX | 拆 2–3 个提交（core 结构 / UI 渲染 / 确认修复） |
| **B3 简单屏幕** | `titlebar.rs`(6)、`recent.rs`(3)、`docs.rs`(8)、`backup.rs`(9)、`inspector.rs`(11)、`search.rs`(6)、`usage.rs`(11)、`usage_page.rs`(21)、`board.rs`(14)、`board_agents.rs`(3)、`addons.rs`(1)、`addon_screen/*`(21)、`markdown.rs`(2)、`sidebar.rs`(10) | ~125 | 其中 toast 依赖 B0 | 2–3 个提交 |
| **B4 数据屏幕** | `git.rs`(29)、`runs.rs`(39)、`open_with.rs`(9)、`claude_commands.rs`(4)、`broadcast.rs`(2)、`file_drop.rs`(3)、`panes.rs`(19) | ~105 | toast/错误框架依赖 B0 | 2 个提交 |
| **B5 命令面板** | `palette.rs`(36) | ~36 | toast 依赖 B0；ToolSpec 标题另算 B8 | 是 |
| **B6 弹层与其余设置** | `overlays.rs`(41)、`app.rs`(30)、`settings.rs` 其余分区(29) | ~100 | toast 依赖 B0 | 2 个提交 |
| **B7 远程访问** | `remote.rs`(48)、`connect_remote.rs`(13)、`remote_window.rs`(1) | ~62 | 无（远端窗口跑同一套表），引擎事件 toast 依赖 B0 | 是（可并行） |
| **B8 ToolSpec（可选）** | UI 侧映射 + 覆盖测试 | +208（只标题）/+416（含摘要） | 产品决定 | 是 |
| **B9 错误策略** | `docs/i18n.md` 规则 + 约 30 条 UI 自有错误 | ~30 | 依赖 B0（`Notice::Error` 已是 `Msg`） | 是 |

合计（不含 B8）：**约 +510 键/表**；含 B8 标题为 **约 +720**，含摘要 **约 +930**。`ui_glyphs`
会随每批增长，但走同一张表，无需改扫描逻辑。

## 3. 实施顺序与验收

```
B0 ─┬─ B3 ─┬─ B6
    ├─ B4 ─┴─ B5 ── B8（可选）
    ├─ B7（可与 B3–B6 并行）
    └─ B9
B1（独立）   B2（独立；UI 部分只依赖表）
```

先做 B0 的理由：toast 是 B3–B7 的共同出口；先统一结构后，各批只加键，不再各自拼英文。
B1/B2 与 B0 无代码依赖，可任意时刻并行。B7 的远端窗口用的是客户端自己的 `csm-ui` 表，
不需要改协议；但远端收到的引擎 toast 要走 B0 的 `WireMessage` 才是中文，所以建议排在 B0 之后。
B8 必须等 B5 的 palette 外壳完成，否则同一行里“中文外壳 + 英文标题”难以验收。

**每批的固定验收（全部在 `zig cc` 工具链下实跑）**

1. `cargo check --workspace --all-targets`
2. `cargo test -p csm-ui --lib`
3. 相关集成测试（见下表）
4. `cargo xtask ci --skip-cargo`
5. 语言切到中文、手工过一遍该屏（截图或逐个控件核对；B0/B1/B2 结构批次额外要求英文输出逐字不变）

| 批次 | 会受影响的测试 |
|---|---|
| B0 | `csm-peer-proto` 单测、`csm-engine`（`peer_wire` 相关）、`csm-ui` 的 `peer_wire`、`remote_window_ui`、`behaviour`、`pane_window` |
| B1 | `csm-core`（`notify_rules`）、`apps/codeshell` 托盘/通知测试、`behaviour` |
| B2 | `csm-core`（`exit_explain`/`reconnect`/`bulk_restart`）、`csm-engine`（`engine_flows`、`groups` 工具）、`reconnect_ui`、`pane_window`、`titlebar` 相关（`update_badge`） |
| B3 | 各屏测试：`docs_ui`、`board_ui`、`inspector_narrow`、`search_ui`、`usage_ui`、`addons_ui`、`addon_screens_ui`、`git_tab` 之外的 `behaviour`；`ui_glyphs` |
| B4 | `git_tab`、`runs_ui`、`claude_copy_ui`、`pane_clip_ui`、`behaviour` |
| B5 | palette 相关行为测试（`behaviour`/`real_engine`）、`new_session_ui`（New session 由 palette 承载） |
| B6 | `behaviour`、`new_session_ui`、`overlay_layers`、`keyboard_dialogs_ui` |
| B7 | `remote_*`（`remote_access_ui`、`remote_window_ui`、`remote_quick_ui`、`remote_board_ui`、`remote_uploads_ui`）、`view_locks` |
| B8 | `csm-ui` 的 ToolSpec 覆盖测试、`ui_glyphs`；**`cargo xtask tools --check` 必须不变**（英文 `summary` 未动） |
| 全案 | add-on sample pack 测试（`crates/csm-engine/tests/addons.rs::install_samples_*`，即 `sample_packs`）只受“是否改 `summary`/生成物”影响：按方案 A/B/C 不动 `summary` 时保持全绿 |
| B9 | `behaviour`、`pane_clip_ui`、`file_drop`/上传相关测试 |

已知基线噪声（不是本阶段引入，验收时单独标注）：`csm-ui --lib` 3 个 Windows 路径测试、
`behaviour::the_wsl_fields_ask_for_the_installed_distributions_once`、
`new_session_ui::the_dialogs_own_keys_switch_tab_cycle_the_place_and_open_the_group_menu` 在 Linux 上
本来就红。分批验收只看“新增失败”；每批最后仍按阶段二的口径报告通过/失败数。

## 4. 风险与代价

| 风险 | 影响 | 应对 |
|---|---|---|
| 键数从 316 涨到约 800–1200/表 | 审阅与维护成本，`ui_glyphs` 变慢一点点 | 按批提交；每批只审该屏；键命名沿用 `<区>.<对象>.<动作>` |
| 在 `csm-core` 里加语言依赖 | 分层上可行，但纯数据层会背上界面语言，CLI/MCP 被迫选语言 | 表不离开 `csm-ui`；core 只加 `NotifyKind`/`Explanation` 字段等中性结构（L0 同层不能互依赖，wire 类型放 `csm-peer-proto`） |
| wire 加字段 | 旧/新端互读 | 只加可选字段，保留 `message` 兜底；按 `csm-peer-proto` 的兼容规则不升 `WIRE_VERSION`；`peer_wire` 测试覆盖“只有 message”“有 msg”两路 |
| 中文变长 | 命令面板行、托盘菜单、确认按钮、工具栏元信息可能截断 | 托盘用 2–4 字（显示窗口/下一个/退出）；palette 标题不译或控制在 6 字内；按钮优先 4 字（仍然休眠/保持运行）；每批截图核对 |
| `ToolSpec` 译名质量 | 208 条技术动作，直译会伤可读性 | 单独一批、单独审；摘要不强译；MCP/CLI 名称与描述不动 |
| 错误信息翻译回归 | 446 个 `ToolError` 点，牵动 MCP 契约 | 阶段三只碰 UI 自有错误 + `Refused` 确认型；其余保持英文并写进评审规则 |
| 远端窗口语言不一致 | 宿主发英文 JSON、客户端显示中文/反之 | B0 的 `WireMessage` 由客户端渲染；系统通知与托盘仍跟随**宿主**语言，需产品确认是否接受 |

**需要用户拍板的问题**

1. ToolSpec：只译标题（推荐 B）、标题 + 摘要（C），还是都不译（A）？
2. 跨进程 toast：采用 `WireMessage`（推荐，远端窗口也能中文），还是只译本地 toast（远端保持英文）？
3. `ToolError` 详情：确认保持英文（推荐），还是要求 UI 里也中文（需全量结构化，成本另计）？
4. 系统通知与托盘：跟随应用语言（推荐），还是跟随操作系统语言？
5. 远端窗口：界面语言跟**客户端**设置（推荐），还是跟宿主设置？
6. 是否顺手修 bulk restart 的 `force: true` 英文确认（推荐修，B2 内完成）？

## 5. 非目标

- 不翻译终端内容、命令、路径、会话/分组名、Agent/产品/主题名。
- 不翻译 MCP 工具名、工具描述、CLI 帮助与输出、日志。
- 不为 add-on 自带文案建翻译机制（`tr_dyn` 找不到键就回退其英文原文）。
- 不引入命名槽位、复数/性别规则、ICU、第三方 i18n 框架。
- 不做繁体/日韩：没有表，保持英文回退。

## 6. 完成定义

- 上述批次全部合入后：中文界面在下列屏幕无整屏英文——命令面板、远程访问、Add-ons、Inspector、
  Runs、Git、Usage、Backup、Docs、Recent、Search、Board、标题栏更新条、托盘、toast、引擎通知与
  退出解释；ToolSpec 与错误详情按第 4 节的决定执行。
- `docs/i18n.md` 的覆盖清单与术语表同步；“Not covered yet” 只剩第 5 节的非目标。
- 每批的验收命令与手工核对记录留在对应提交/PR 描述里，不以“已验证”笼统带过。
