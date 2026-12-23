### Problem or motivation

I'm a native Simplified Chinese speaker and a daily CodeShellManager user, running several CLI agents side by side all day. I'd like to offer a Simplified Chinese interface that follows the system locale by default and can be pinned to either language — whether to take it at all, and in what form, is entirely your call.

Three things make this worth a look:

- UI text is hardcoded in English, so a Chinese-speaking user meets English everywhere.
- The UI fonts come from bytes only (the bundled Latin faces plus egui's own), and none of them covers CJK, so Chinese text in the UI draws as empty boxes today.
- Terminal panes are a different story: they already have a system-font fallback for CJK, so terminal output is fine. The gap is only the application chrome.

An unset `Language` follows the locale the environment reports (`LC_ALL` / `LC_MESSAGES` / `LANG`): an English locale keeps the app exactly as it is today, a Simplified-Chinese locale starts in Chinese on the first frame, and either language can be pinned in Settings at any time, with that explicit choice winning over the locale from then on. Windows does not set those variables, so there it stays English until someone picks a language.

### Proposed solution

- A `Language` setting under Settings → General: `System` / `English` / `简体中文`. Unset means `System`, which follows the locale; `English` and `简体中文` pin the UI.
- A first pass covering the chrome: sidebar, Board, Settings, menus, toolbar and toasts.
- Machine-facing contracts stay English: tool ids and summaries, MCP tool names and descriptions, CLI output, logs, error contracts, paths and commands, and user-chosen data such as session, group and theme names.
- A few sentences are assembled below the UI today (toasts and notifications); those would need to become "key + parameters" so the UI can render them.
- For the font, my own preference would be to bundle Noto Sans SC Regular (about 8.3 MB, SIL OFL 1.1) at the end of each UI font family as a fallback, with the licence shipped and added to the third-party notices — but the other routes and their costs are under Alternatives, and either is fine by me.

Three things I'd like your call on:

1. Is a locale-following zh-CN, pinnable to English or to `System`, in scope at all? And would you rather I wait until egui 0.38 (#225) lands, so the UI-wide changes don't collide?
2. Should `Language` be allowed in the MCP setting allowlist (`MCP_SETTABLE_KEYS`) so an MCP client can change it, or should it stay an in-app setting only?
3. For toasts: is converting them to key + parameters, carried over the peer protocol as an optional field (older peers keep the current pre-rendered message), an acceptable way to stay compatible?

I'll follow CONTRIBUTING and the PR template, leave the default as following the system locale, include tests and before/after screenshots, and carry the OFL text and third-party notices with the font. If you'd rather I shrink the scope or take a different approach, I'll do that.

### Alternatives considered

On the font, besides bundling a face (my preference, under Proposed solution):

- Subset it: ship only the glyphs the UI strings need plus common characters. Much smaller, but each new string needs a regenerated subset, and rare characters in session names or paths would still show as boxes.
- Download on demand: no install growth, but it adds networking, caching and verification, and an offline first run has no face to draw Chinese with until the download completes.
- System-font fallback for the UI: no new asset, but metrics then differ per platform, and Linux machines without CJK fonts still show boxes.

On sequencing: I could also wait for #225 (egui 0.38) to land and rebase onto it, which avoids a broad conflict but delays anything I might contribute.

Two questions here: which font route do you prefer — and is an ~8 MB binary asset acceptable, or would you want a smaller subset or an on-demand download? And would you prefer one PR, or separate ones (font, setting, strings, toasts)?

### Mockups, screenshots, or examples

The current state is easy to show: with Chinese text in the chrome, glyphs render as boxes in the sidebar, Settings and menus, while the same characters are fine inside a terminal pane. I can attach before/after screenshots with a PR, or add them here if that helps the decision.

### Scope check

- [X] I've checked this isn't already an open issue
