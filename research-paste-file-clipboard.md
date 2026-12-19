# 文件型剪贴板在 CSM → CodeBuddy CLI 里粘贴无效：调研报告

调研日期：2026-12-19 · 仓库：`CodeShellManager`（fork `golddream-y/CodeShellManager`，HEAD `3be130a`）· 未改产品代码、未提交/推送/发 issue

证据标签：**【代码】**＝仓库或依赖源码；**【实测】**＝本机真实 PTY 跑出来的；**【推断】**＝由代码/平台事实推出、未在本机复现；**【未验证】**＝明确没跑。

---

## 结论先行

1. **根因是两段叠加，不是单点。**
   - **CSM 侧**：Ctrl+V 时 CSM 只处理“文本”剪贴板。剪贴板里是文件（Windows `CF_HDROP`、macOS file URL、Linux `text/uri-list`）时，没有文本，CSM **不会**把文件转成路径，而是走“图片粘贴”兜底，往 PTY 只发一个键：非 Windows 一律 `0x16`（^V），Windows 且命令是 `claude` 本地会话才发 `ESC v`。**【代码】**
   - **CodeBuddy 侧**：它的 Ctrl+V 只做“读剪贴板图片”，不读文件列表；它自带三平台文件列表读取函数 `getClipboardFiles`，但在 TUI bundle 里**没有任何调用点**，是死代码。**【代码】**
   - 两边叠加 → CSM 发了一个“让程序读图片”的键，CodeBuddy 去读图片、读不到文件，界面看起来“没反应”。
2. **拖拽能用，是因为 CSM 显式把 drop 的路径变成“带引号的路径文本”再 bracketed paste**（`session_drop_paths` → `csm_core::dropped_paths` → `input::paste`），CodeBuddy 收到的是普通文本。**CSM 这条路径里不产生任何 URL**（全仓库 drop 路径无 `file://` 拼接）。**【代码】**
3. **Claude Code 也不是把“文件型剪贴板”当一等入口**：官方只承诺“剪贴板图片 / 拖拽图片 / @ 文件引用 / 在提示里写路径”。它确实自己读系统剪贴板：macOS 有“file URL → POSIX path”的代码，Linux 会枚举剪贴板 target，Windows 只读文本 + 图片；但**没有证据**表明它在 Windows 上读 `CF_HDROP`。**【代码+文档】** 运行时验证被启动连通性检查挡住，**【未验证】**
4. **修复优先做在 CSM**：Ctrl+V 且无文本时先读“文件列表”（`arboard` 已有依赖，三平台都支持 `get().file_list()`），非空就复用拖拽那条 `session_drop_paths`；读不到再维持现状发图片键。否则至少给一句提示。不要指望 CodeBuddy 自己变好。

---

## 一、CSM 做了什么

### 1.1 粘贴（Ctrl+V）的三条分支

| 剪贴板内容 | CSM 实际行为 | 送到 PTY 的字节 |
|---|---|---|
| 文本 | `Event::Paste(text)` → `plan_paste` → `source.paste` | `ESC[200~` + 清洗后的文本 + `ESC[201~`（程序开了 bracketed paste）；不开则裸文本 |
| 图片 | 只发“图片粘贴键”，让程序自己读剪贴板 | 非 Windows：`0x16`；Windows+`claude`+本地：`ESC v` |
| **文件**（无文本/无图片） | **同“图片”分支**：只发一个键，不转路径 | **`0x16`**（CodeBuddy 也走这里；只有 `claude` 命令在 Windows 本地才是 `ESC v`） |

**【代码】**

- 文本事件与粘贴去重：`crates/csm-ui/src/terminal/view.rs` 中 `Event::Paste` 分支（约 L868–L876），`plan_paste`（L233–L249），`PasteWatch`（L1070–L1102）。
- 图片/非文本兜底：同文件 L817–L827，调 `source.send_key(self.image_key)`；`image_key` 由 `image_paste_key(windows, claude, local)` 决定（L109–L114：仅 `windows && claude && local` 返回 `b"\x1bv"`，其余 `CTRL_V = &[0x16]`）。
- `claude` 的判定是命令名：`crates/csm-ui/src/model.rs` L362–L364（`command` 第一个词等于 `claude`）。**CodeBuddy（`codebuddy`/`cbc`）不算 Claude**，所以任何平台都发 `0x16`。
- 文本→字节：`crates/csm-ui/src/terminal/source.rs` L65–L68 → `crates/csm-term/src/input.rs` 的 `paste()`（L166–L180）：`\r\n`/`\n` → `\r`，过滤 C0 与 ESC/C1（未开 bracketed 时还过滤 bidi/零宽/BOM），开 bracketed 时包 `ESC[200~ … ESC[201~`。
- 写入 PTY：`csm-pty` 只提供字节写入接口（`crates/csm-pty/src/lib.rs` L120），不解析内容。

### 1.2 为什么“文件”会走到“图片”分支

egui-winit 的 Ctrl+V 处理只取**文本**：

```rust
// egui-winit-0.36.2/src/lib.rs, is_paste_command 分支（约 L1027）
if let Some(contents) = self.clipboard.get() {
    if !contents.is_empty() { events.push(egui::Event::Paste(contents)); }
}
return;   // 拿不到文本时，连 Key 事件都不发
```

`clipboard.get()` 走 `arboard`：

- Windows：**只认 `CF_UNICODETEXT`**，没有就 `ContentNotAvailable`（`arboard-3.7.0/src/platform/windows.rs` L585–L609）。Explorer 复制文件放的是 `CF_HDROP`（Shell 文件传输格式），没有文本格式 → 取不到。
- Linux X11：只问 `UTF8_STRING` / `STRING` / `TEXT` 等（`.../linux/x11.rs` L971–L988）；Wayland 走 `MimeType::Text`。文件复制的 `text/uri-list` 不在其中 → 取不到。
- macOS：`NSString` 类型；Finder 复制文件给的是 file URL / filenames，不产生字符串 → 取不到。

取不到文本 → egui 不发生 `Event::Paste` → CSM 的 `PasteWatch` 把“有 Ctrl+V 的释放、没有按下、没有文本粘贴”判成“粘的是非文本”，于是发图片键。`PasteWatch` 的设计注释也写明它按“复制的是图片”来用。**【代码】**

> 平台事实（Explorer 复制文件只给 `CF_HDROP`、不给纯文本）属**【推断/外部佐证】**：本机无 Windows，未直接实测；第三方工具 pi-smart-paste 的描述与之一致——“资源管理器里复制文件，剪贴板里是文件拖放列表（既不是纯文本也不是图片），所以 Ctrl+V 没反应”。

### 1.3 图片：CSM 自己不读，只转发按键

`view.rs` L817–L826 注释明确：把程序自己的图片粘贴键发过去，让 Claude Code 之类**自己读剪贴板**；远程窗口例外（会读到办公室的剪贴板），只回一个 `image_paste` 标志，由上层上传图片。**CSM 本地从不读剪贴板图片**（唯一读图片的地方是远程上传：`crates/csm-remote/src/backend.rs` L602–L620 的 `clipboard_png()`）。

### 1.4 拖拽：路径文本，不是 URL

链路：

```
winit DroppedFile.path()                       // egui-winit/src/dropped_file.rs L14–L17
  → screens/file_drop.rs 取路径、选目标 pane   // crates/csm-ui/src/screens/file_drop.rs L52–L71
  → Action::Tool("session_drop_paths", {paths}) // 同文件 L34–L39
  → csm-engine 引号化                          // crates/csm-engine/src/tools/sessions.rs L988–L1018
  → csm_core::dropped_paths                   // crates/csm-core/src/dropped_paths.rs L84–L88
  → paste_into → input::paste                 // sessions.rs L1079–L1107；csm-term/src/input.rs L166–L180
```

- 产物是**空格分隔的带引号路径**（Windows 双引号、POSIX 单引号；含控制字符/Unicode 格式字符直接拒绝；最多 20 个），**从不追加回车**，并以 bracketed paste 发送。**【代码】**
- 全仓库 `file://` 只出现在打开链接、远程上传、UTF-8 解码等地方；**drop 路径没有任何 URL 拼接**。**【代码】**（`grep -rn "file://"` 已核对）
- 因此“拖拽才得到 URL”里的 URL **不是 CSM 拼的**。实测把同样的路径文本以 bracketed paste 送进 CodeBuddy，输入框里是纯路径、没有 OSC 8 链接（见 2.4）。若界面上出现 URL，只可能来自 CodeBuddy 自己的渲染（它确有 `createFileHyperlink` / `linkifyFilePaths` 生成 `file://` + OSC 8 的代码），但输入框这条路没复现。**【实测+代码，未复现 URL】**

### 1.5 小结（CSM 侧）

- 文件型剪贴板：**既不丢弃、也不转路径文本、也不读文件**；只把它当“非文本”发一个图片粘贴键。**【代码】**
- 拖拽：**转成路径文本**（带 shell 引号）后 bracketed paste。**【代码】**
- 图片：**只转发按键**，由被托管的程序自己读剪贴板。**【代码】**

---

## 二、CodeBuddy 认什么

证据来源：npm `@tencent-ai/codebuddy-code@2.191.3`（2026-12-15 发布），`dist/codebuddy.js`（36.6 MB）、`dist-server/codebuddy.js`、`dist/codebuddy-headless.js`、`dist/codebuddy-lite-wb.mjs`；`node bin/codebuddy --help`；真实 PTY 会话（Linux x86_64，pyte 渲染，X11 + `xclip`，`CODEBUDDY_API_KEY` 假 key 跳过登录）。

### 2.1 它读什么（代码证据）

`ClipboardUtils`（`dist/codebuddy.js`，类定义在 ~17,076,000 字节附近）：

| 能力 | 实现 |
|---|---|
| `hasImage()` / `readImage()` | macOS：`osascript -e "clipboard info"` + `pngpaste` / NSPasteboard / AppleScript；Windows：PowerShell `[Windows.Forms.Clipboard]::ContainsImage()` / `::GetImage()`，存临时 PNG；Linux：`xclip -selection clipboard -t TARGETS -o` 含 `image/`，再 `xclip -t image/png -o` 写临时 PNG |
| `readTextFromClipboard()` | **仅 Windows / WSL**：`powershell.exe ... Get-Clipboard -Raw`（`CODEBUDDY_API_KEY` 同级的 Windows 兜底） |
| `getClipboardFiles()` | macOS：`osascript` 取 `«class furl»` → POSIX path；Windows：`[Windows.Forms.Clipboard]::GetFileDropList()`；Linux：`xclip -selection clipboard -t text/uri-list -o`（`xsel` 兜底），`file://` 去前缀 |

关键点：**`getClipboardFiles` 在 TUI bundle 里没有调用点**。四个产品 bundle 中它都出现 8 次，全部是类内定义/`switch` 转发/三个平台实现；粘贴路径（`processPastedContent` / `processPasteWithImageDetection`）只调 `readImage()`，不调 `getClipboardFiles()`。**【代码】**

### 2.2 键位与分支（代码证据）

- 键位表：Chat 上下文 `chat:imagePaste` = **`process.platform === "win32" ? "alt+v" : "ctrl+v"`**。
- 输入框实际处理 `case "v"`：`if (meta && await tx()) return; await onPaste()`。
  - `tx()`：仅 Windows，读剪贴板**文本**（`Get-Clipboard -Raw`），读到了就插入文本。
  - `onPaste()`：读剪贴板**图片**，失败提示 `"No image on the clipboard"`。
- 提示条：`WindowsPasteHintBox` 文案为 *“Windows Ctrl+V may block input for large paste. Use Alt+V for fast paste.”*；`NoImageHintBox` 为 *“No image in clipboard. Please copy an image first and then Ctrl + V to paste.”*。
- 启动即开 bracketed paste：PTY 原始输出里有 `ESC[?2004h`。`InputParser` 识别 `ESC[200~` / `ESC[201~`（也容忍裸 `[200~`），粘贴内容做去 ANSI、`\r`→`\n`、保留 tab；Windows 下还会给“整段就是一个绝对盘符路径”的粘贴加双引号（`quoteWindowsPathInput`）。
- 欢迎页 tips（实测）：**“Press Ctrl + V to paste URLs, file paths, or images.”** ——这里的“URL/路径”指**文本形态**的 URL/路径，不是系统文件列表。

### 2.3 所以 CodeBuddy 认哪些形式

- ✅ **文本**（含 bracketed paste 文本）：路径/URL/代码都当普通文本插入，`@` 用于文件提及（欢迎页 “Press / to use commands, @ to mention files.”）。
- ✅ **剪贴板图片**：Ctrl+V（mac/Linux）、Alt+V（Windows，先文本后图片）。
- ❌ **文件型剪贴板（`CF_HDROP` / file URL / `text/uri-list`）**：没有接线；`getClipboardFiles` 是死代码。**【代码】**
- ❌ **自动把粘贴的路径变成附件/`@` 引用**：没有这条逻辑；路径就是文本（Windows 上最多加引号）。**【代码+实测】**

### 2.4 实测记录（Linux，CodeBuddy 2.191.3）

| 场景 | 写入 PTY 的序列 | 观察 |
|---|---|---|
| A 文本剪贴板 + 裸 `^V` | `0x16` | 输入框出现 `[Image #1]`；临时“PNG”只有 15 字节，内容正是 `hello-clipboard`（`xclip` 对被请求的任意 target 都回同一份字节，CodeBuddy 又不校验 PNG） |
| B 文本剪贴板 + bracketed paste | `ESC[200~hello-clipboardESC[201~` | 输入框 `> hello-clipboard`，正常 |
| C **文件 `text/uri-list`** + 裸 `^V` | `0x16` | 输入框出现 `[Image #1]`；临时“PNG”31 字节，内容是 `file:///tmp/cb/work/notes.txt`（同样不是 PNG） |
| E 真 `image/png` + 裸 `^V` | `0x16` | 输入框 `[Image #1]`，临时文件 73 字节合法 PNG |
| F 文件 `text/uri-list` + **bracketed paste 路径**（等价 CSM 拖拽） | `ESC[200~/tmp/cb/work/notes.txtESC[201~` | 输入框 `> /tmp/cb/work/notes.txt`；无 OSC 8、无 `@`、无附件 |
| G 空剪贴板 + 裸 `^V` | `0x16` | 界面无可见变化（未捕获到提示，可能是瞬时 toast） |

说明与限制：

- C 的 `[Image #1]` 是 **Linux + xclip 的环境特性**：`xclip` 对本机 owner 的任意 target 请求都回了同一份字节，CodeBuddy 也照单全收。真实桌面（GNOME/KDE 剪贴板、或没有 xclip）会走“No image”分支。**不能把 C 外推到 Windows。**
- **Windows / macOS 没有跑**（无环境）。下面 2.5 是代码推断。
- 上述会话用假 API key 只到输入框，不提交请求，所以只验证了“输入/粘贴”层。

### 2.5 Windows 上的推断（【推断】，依据 2.1/2.2 代码）

- CSM 发 `0x16` → CodeBuddy 把它当 Ctrl+V → 只走图片读取 → `[Windows.Forms.Clipboard]::ContainsImage()` 为 false（Explorer 复制文件是 `CF_HDROP`）→ 不插入任何文本；最好情况只闪一条 “No image” 提示 → 用户观感就是“没反应”。
- 就算用户按的是 CodeBuddy 的 Windows 推荐键 Alt+V，`tx()` 读的是 `Get-Clipboard -Raw` **文本**；文件复制没有文本格式 → 读不到 → 仍回落到图片 → 仍失败。
- 结论：**“CodeBuddy 不支持文件粘贴”这一半根因成立**，且在 Windows 上不依赖 CSM 的键位选择。

---

## 三、Claude Code 怎么做（对照）

### 3.1 官方文档写的入口（来源：code.claude.com）

| 入口 | 具体 | 前提 |
|---|---|---|
| 剪贴板图片 | `Ctrl+V`；iTerm2 也可 `Cmd+V`；**Windows 和 WSL 用 `Alt+V`**；WSL 两者都绑定，终端抢 Ctrl+V 时用 Alt+V。插入 `[Image #N]` 芯片 | Claude Code 自己读系统剪贴板；macOS 需终端/系统允许（它用 osascript/pngpaste 一类手段），Linux 需 `xclip` 类工具，Windows 走 PowerShell |
| 拖拽图片 | “Drag and drop an image into the Claude Code window” | 终端把文件路径作为文本插入；不同终端行为不同（有的直接贴路径），Claude 把路径当文本/再去读文件 |
| `@` 引用 | `@src/utils/auth.js`、`@src/components`、`@github:repos/...`；支持相对/绝对路径、Tab 补全、带 CLAUDE.md、目录只列文件 | 无剪贴板要求，纯输入 |
| 直接写路径 | “Analyze this image: /path/to/your/image.png” | 无 |

官方 FAQ 也强调：Mac 上是 **Ctrl+V 而不是 Cmd+V**（Cmd+V 是文本粘贴）。

### 3.2 二进制里的实现线索（【代码】，非运行验证）

对 `@anthropic-ai/claude-code-linux-x64@2.1.353` 的字符串审计：

- 出现 `/usr/bin/osascript -e 'get POSIX path of (the clipboard as «class furl»)'` —— macOS 上把剪贴板里的 **file URL 解析成 POSIX 路径**。
- 出现 `TARGETS`、`--list-types`（`xclip` / `wl-paste`）—— Linux 上先枚举剪贴板可提供的 target。
- 出现 `[Console]::OutputEncoding = [Text.Encoding]::UTF8; Get-Clipboard -Raw` —— Windows 上读剪贴板**文本**。
- 出现 `No image found in clipboard`、`No image read. Install …` 等提示。
- **没有** `CF_HDROP` / `FileDropList` 字符串。

据此：Claude Code 在 macOS 上确实处理“复制的是文件（file URL）”，Linux 会看 target 再决定，Windows 只看到文本+图片——**没有证据**说它在 Windows 上读文件拖放列表。

### 3.3 未验证项

尝试真实 PTY 跑 Claude Code（2.1.353）做与 CodeBuddy 相同的六组对照，但启动卡在连通性检查：

- 走代理：`Failed to connect to api.anthropic.com: Status 403`；
- 去掉代理：`timed out after 10 seconds`；
- 把 `ANTHROPIC_BASE_URL` 指到本地 mock、代理变量全部清掉：仍先做对 api.anthropic.com 的检查，未通过。

因此 **Claude Code 的运行时粘贴行为没有实测**，以上仅为官方文档 + 二进制字符串 + 第三方描述的交叉印证（第三方实测也提到“拖拽取决于终端，要么附加图片，要么把路径作为文本插入，两种都能用”，与文档一致）。

### 3.4 对照结论

- Claude Code 与 CodeBuddy 的**共同点**：剪贴板图片靠自己读；文本/路径靠终端 bracketed paste；`@` 是显式引用；拖拽本质是终端插入路径文本。
- **差异**：Claude Code 在 macOS 上有 file URL → 路径的处理（二进制证据），CodeBuddy 三平台的文件列表读取**写了但没接线**；CodeBuddy 在 Windows 的图片键是 Alt+V（并有 Ctrl+V 文本兜底读 PowerShell）。
- 所以“Claude Code 能、CodeBuddy 不能”这个直觉，**在文件型剪贴板上并不完全成立**：Claude Code 也没有把它做成文档化入口；真正稳定可用的是“拖拽（路径文本）/ `@` / 写路径”。**【代码+文档；运行时未验证】**

---

## 四、建议

### 4.1 根因归属

| 环节 | 问题 | 归属 |
|---|---|---|
| CSM 不把“文件型剪贴板”转成路径 | 只处理文本，其他一律发图片粘贴键 | **CSM 可修** |
| CodeBuddy 不读文件列表 | `getClipboardFiles` 未接线；Ctrl+V 只读图片 | **CodeBuddy 侧**，CSM 改不了 |
| Windows 上 CSM 的图片键写死 | `image_paste_key` 只认 `claude` 命令名 | CSM 可修（次要） |

### 4.2 选项与代价（不直接改代码，只给方案）

**方案 A（推荐，CSM 最小修复）**：Ctrl+V 且剪贴板没有文本时，先尝试读**文件列表**；非空就复用拖拽链路。

- 读取：`arboard` 已有 `get().file_list()`，Windows 走 `CF_HDROP`、macOS 走 file URL、Linux 走 `text/uri-list`；`arboard` 已在 `Cargo.lock`（`csm-remote` 直接用，`apps/codeshell` 也在用），不算引入新外部依赖。
- 落地：在 `TerminalView` 的 `PasteWatch` 分支增加“文件粘贴”结果（类似现有 `ViewResponse::image_paste`），由 `screens/panes.rs` 发达成 `Action::Tool("session_drop_paths", {session_id, paths})`，引号化/WSL 路径翻译/20 个上限/bracketed paste/不回车全部复用现成逻辑。
- 注意：剪贴板读取是 OS 调用，按 `CLAUDE.md`「不得阻塞 UI 线程」应放后台线程（现有 `PasteRequest` 已有“大文本交 worker”的模式可套）；`file_list()` 失败/为空时保持现状（发图片键）。
- 成本：一个平台无关的读取函数 + 一个 UI 决策分支 + 工具调用；单测可以只测“文件列表 → 工具参数”（引号化已被 `dropped_paths` 的单测覆盖），再加 UI 决策单测。风险低。

**方案 B（CSM，最省）**：只加提示。Ctrl+V 且无文本、无图片、有文件时 toast：“剪贴板里是文件，CodeBuddy 不能直接粘贴；把文件拖进面板，或输入 `@` 路径。” 成本最低，但不解决功能。

**方案 C（CSM，图片转临时文件再插路径）**：对 CodeBuddy **没意义**——它本来就是读图片的程序，绕成路径反而退化；且要处理临时文件清理。不建议。

**方案 D（工具元数据化图片键）**：把“图片粘贴键（Windows/其他平台）”放进 ToolSpec / add-on 声明，而不是继续按命令名 `claude` 写死（CodeBuddy 在 Windows 声明 `alt+v` 作为备选）。与团队“工具接入走 ToolSpec 扩展点”的约定一致，代价是一个字段 + 迁移默认值。

**方案 E（CodeBuddy 侧，上游）**：它已有三平台 `getClipboardFiles()`，建议上游在“空粘贴”分支里先试 `getClipboardFiles()`，把路径当文本插入（或生成 `@` 引用），再接 `readImage()`。当前任务要求不发 issue，仅记录方向。

### 4.3 用户可用的变通（今天就能用）

1. **拖拽**：已实测可用，CSM 会把路径加引号后 bracketed paste（多文件空格分隔，最多 20 个）。
2. **`@` 引用**：CodeBuddy 欢迎页确认支持 `@` 提及文件，直接 `@路径` 最稳。
3. **复制路径为文本**再粘：Windows 资源管理器 `Shift+右键 → 复制为路径`；macOS Finder `Cmd+Option+C`；Linux 文件管理器一般也有“复制位置”。这类剪贴板是纯文本，CSM 会正常 bracketed paste。
4. **命令行/工具**：`csm session_drop_paths --session-id ... --paths ...`（与拖拽同一条引擎路径），或 `csm session_send_text` 发路径文本。

### 4.4 验证建议（如果后续实现方案 A）

- `cargo test -p csm-core dropped_paths`：已有覆盖，确认文件列表复用同一引号化。
- 新增 UI 决策单测：文本 / 图片 / 文件 / 空 四种剪贴板 → 四种动作（paste 文本、发图片键、发 `session_drop_paths`、什么都不做）。
- 平台手测（无法在 CI 做）：Windows（Explorer 复制单/多文件、含空格与中文路径）、macOS（Finder 复制文件与图片）、Linux（Nautilus `text/uri-list`）。
- 回归：确认文本粘贴仍走 bracketed paste，且非 bracketed 程序的多行确认逻辑不变。

---

## 附：本次结论的证据类型一览

| 结论 | 类型 |
|---|---|
| CSM 文本粘贴走 `input::paste` + bracketed | 代码 |
| CSM 文件型剪贴板只发 `0x16`（Claude+Windows 本地才 `ESC v`） | 代码 |
| CSM 拖拽 = 引号化路径文本，不产生 URL | 代码 + 实测（等价序列） |
| egui-winit/arboard 只取文本，文件格式取不到 | 代码 |
| CodeBuddy Ctrl+V = 图片；`getClipboardFiles` 未接线 | 代码（bundle） |
| CodeBuddy bracketed paste 文本/路径可正常入框 | 实测（Linux PTY） |
| CodeBuddy 在 Windows 上文件粘贴会失败 | 推断（代码 + 平台事实） |
| CodeBuddy 在 Windows/macOS 的实际表现 | 未验证（无环境） |
| Claude Code 的入口与键位、`@`、拖拽、写路径 | 官方文档 |
| Claude Code 读 file URL / target / Windows 文本 | 二进制字符串（代码线索） |
| Claude Code 运行时粘贴行为 | 未验证（启动连通性检查被挡） |

### 参考来源

- Claude Code 官方文档：[Interactive mode](https://code.claude.com/docs/en/interactive-mode)、[Common workflows（Work with images / Reference files and directories）](https://code.claude.com/docs/en/common-workflows)、[Terminal configuration](https://code.claude.com/docs/en/terminal-config)
- Claude Help Center：[Claude Code user FAQ](https://support.claude.com/en/articles/14554922-claude-code-user-faq)
- Microsoft Learn：[Shell Clipboard Formats（CF_HDROP）](https://learn.microsoft.com/en-us/windows/win32/shell/clipboard)、[Handling Shell Data Transfer Scenarios](https://learn.microsoft.com/en-us/windows/win32/shell/datascenarios)
- 第三方旁证（文件复制不是文本/图片）：[pi-smart-paste](https://pi.dev/packages/pi-smart-paste)
