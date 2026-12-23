# Issue draft — opt-in Simplified Chinese UI

## Title options

1. `i18n: an opt-in Simplified Chinese UI, with a bundled CJK font`
2. `Proposal: an optional Simplified Chinese interface (English stays the default)`
3. `i18n: add a Language setting and a Simplified Chinese UI`

---

## Body

### A bit about me

I'm a native Simplified Chinese speaker and a daily CodeShellManager user, running several CLI agents side by side all day. Thank you for building it.

I'd like to give something back where I can genuinely help: a Simplified Chinese interface. It would be **opt-in**, English would stay the default, and nothing would change for anyone who doesn't ask for it. Whether you want this at all, and in what form, is entirely your call — I'm offering a direction, and I'm glad to adjust or drop it.

### Where things stand

- UI text is hardcoded in English, so a Chinese-speaking user meets English everywhere.
- The UI fonts come from bytes only (the bundled Latin faces plus egui's own), and none of them covers CJK, so Chinese text in the UI draws as empty boxes today.
- Terminal panes are a separate story: they already have a system-font fallback for CJK, so terminal output is fine. The gap is the application chrome.

### What I'd propose

- A `Language` setting under Settings → General: `System` / `English` / `简体中文`, defaulting to English.
- A first pass covering the chrome: sidebar, Board, Settings, menus, toolbar and toasts.
- Machine-facing contracts stay English: tool ids and summaries, MCP tool names and descriptions, CLI output, logs, error contracts, paths and commands, and user-chosen data such as session, group and theme names.
- A few sentences are assembled below the UI today (toasts and notifications); those would need to become "key + parameters" so the UI can render them.

### The font decision

This is the part I'd most like your guidance on. Four options:

1. **Bundle a Chinese face.** Noto Sans SC Regular, about 8.3 MB, SIL OFL 1.1, appended at the end of each UI font family as a fallback. This keeps the "fonts come from bytes only" rule, and the licence ships with it and is added to the third-party notices. Cost: about 8 MB in every install, including English-only ones.
2. **Subset it.** Ship only the glyphs the UI strings need plus common characters. Much smaller, but each new string needs a regenerated subset, and rare characters in session names or paths would still show as boxes.
3. **Download on demand.** No install growth, but it adds networking, caching and verification, and a first run offline stays English.
4. **System-font fallback for the UI.** No new asset, but metrics then differ per platform, and Linux machines without CJK fonts still show boxes.

I have no strong preference — whichever you find proportionate.

### Questions for you

1. Is an opt-in zh-CN in scope at all? And would you rather I wait until egui 0.38 (#225) lands, so the UI-wide changes don't collide?
2. Which font route do you prefer — and is an ~8 MB binary asset acceptable, or would you want a smaller subset or an on-demand download?
3. Should `Language` be allowed in the MCP setting allowlist (`MCP_SETTABLE_KEYS`) so an MCP client can change it, or should it stay an in-app setting only?
4. For toasts: is converting them to key + parameters, carried over the peer protocol as an optional field (older peers keep the current pre-rendered message), an acceptable way to stay compatible?
5. Would you prefer one PR, or separate ones (font, setting, strings, toasts)?

### How I'd work

I'll follow CONTRIBUTING and the PR template, keep English as the default, include tests and before/after screenshots, and carry the OFL text and third-party notices with the font. If you'd rather I shrink the scope or take a different approach, I'll do that — and I won't chase you for an answer.

---

## 中文对照说明（仅供核对，不进入 issue）

- **定位**：开头自述中文母语、长期使用者，感谢项目；明确愿以母语能力贡献**可选**的简体中文界面，默认英文、不改变现有用户行为；并声明「是否接受、以什么形式接受完全由维护者决定，愿配合调整或放弃」。
- **现状**：对应「UI 文案硬编码英文 / UI 字体只从字节来且无 CJK 覆盖 → 方块 / 终端另有系统字体回退，不受影响」三点。
- **提议**：`Language` 三选一（跟随系统 / English / 简体中文），默认 English；首轮覆盖侧栏、Board、设置、菜单、工具栏、toast；ToolSpec、MCP、CLI、日志等机器契约保持英文；跨 crate 的成品句子改为「键 + 参数」。
- **字体取舍**：把「内置 Noto Sans SC（约 8.3 MB，OFL 1.1，随附许可证并登记 third-party notices，追加为 family 末尾 fallback，不破坏『只从字节来』）」列为方案一，另列子集化、按需下载、系统回退三种及其代价（体积 / 首帧与离线 / Linux 无字体仍方块），明确请维护者选。
- **请拍板的五个问题**：zh-CN 是否在范围内、是否等 #225；字体方式与 8 MB 是否可接受；`Language` 是否进 `MCP_SETTABLE_KEYS`；toast 改「键 + 参数」并经 peer 协议可选字段传输是否可接受的增量兼容；一笔 PR 还是拆分。
- **结尾**：遵循 CONTRIBUTING 与 PR 模板、默认英文、附测试与 before/after 截图、保留 OFL 与第三方声明；愿缩范围或改方案，不催。
- **未包含**：具体实现步骤、文件路径、排期诉求；全文用第一人称陈述，避免「希望你们尽快」一类措辞。
