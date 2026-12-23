Title: i18n: an opt-in Simplified Chinese UI, with a bundled CJK font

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
