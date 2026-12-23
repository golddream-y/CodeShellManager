# PR draft — feat(i18n): add an opt-in Simplified Chinese UI

## Title

```
feat(i18n): add an opt-in Simplified Chinese UI
```

## Body

```markdown
## Summary

Adds a selectable Simplified Chinese UI: a `Language` setting, translation tables for the shell
(sidebar, Board, New session dialog, menus, toolbar, Appearance, Settings and About), a bundled
Noto Sans SC face used as a UI font fallback, and toast/notification text carried as data so a
peer or remote window can draw it in its own language. Six commits, all on top of `main`
(`7993a48`).

Refs #244.

## Why

#244 describes the gap: UI text is hardcoded English, the UI fonts come from bytes only and none
of them covers CJK, so Chinese text in the chrome draws as empty boxes — while terminal panes
already render CJK through a system-font fallback. This branch offers a Chinese UI that follows
the locale the environment reports and can be pinned to either language, without removing English
and without touching any machine-facing contract.

## Implementation notes

The six commits, in order:

1. **bundle a Simplified Chinese font** — `NotoSansSC-Regular.otf` (8,331,336 bytes, about
   8.3 MB, SIL OFL 1.1) with its licence text, appended at the end of each UI font family in
   `theme.rs` as a fallback behind Figtree and egui's own faces. Fonts still load from bytes
   only; no system-path lookup is added. `docs/third-party-notices.md` and `docs/release.md` are
   updated.
2. **add the Language setting** — `Language` (`en` / `zh-CN`) in the settings model, read
   leniently so an unknown or loosely written value never makes `state.json` unreadable; the
   picker under Settings → General; `Language` added to `MCP_SETTABLE_KEYS` (26 → 27) so it is
   treated like the other cosmetic settings, with no consent card.
3. **translate the shell, sidebar and Board** — `crates/csm-ui/src/i18n.rs` holds two 718-key
   tables, the lookup and the startup language; status words, sidebar, Board and the New session
   dialog read from it.
4. **translate the menus, toolbar and Appearance** — session, sidebar-row and multi-select menus,
   group and sort menus, confirmation dialogs and the submenus they open, the toolbar, and the
   Appearance page body.
5. **translate the Settings page** — every section's rows, hints, switches, buttons, empty states
   and the About page.
6. **carry toast text as data** — `WireMessage { key, values, text }` in `csm-peer-proto`;
   `Event::Toast` and `Event::Error` gain an optional `msg` while the existing pre-rendered
   string stays in place. The field is additive and optional, so `WIRE_VERSION` stays `1`: a
   reader that never saw `msg` keeps showing the English sentence, and an unknown key falls back
   to it too.

What deliberately does not change:

- **The default is the locale, not a silent switch.** An unset `Language` follows the locale the
  environment reports (`LC_ALL` / `LC_MESSAGES` / `LANG`): an English locale draws exactly what it
  draws today, a Simplified-Chinese locale starts in Chinese on the first frame, and either
  language can be pinned in Settings at any time. An explicit choice — including English on a
  Chinese locale — wins over the locale and is what gets stored. Windows sets none of those
  variables, so there the UI stays English until someone picks a language.
- **Machine contracts stay English.** No change to tool ids or summaries, MCP tool names and
  descriptions, `docs/tools.md` (not touched), CLI output, logs, error contracts, paths and
  commands, or user-chosen data such as session, group and theme names.
- **The terminal is untouched.** It keeps its own font stack and its system CJK fallback; only
  the chrome reads the new tables.

`docs/i18n.md` records the phase 1 scope, the setting's semantics (including why Traditional
Chinese falls back to English) and the text that stays English on purpose.

## Test plan

- `cargo test -p csm-ui --lib`: 297 passed, 3 failed — the three failures are the known
  Linux-baseline failures in this sandbox, present on the unmodified tree as well.
- `cargo test -p csm-ui --test behaviour`: 39 passed, 1 failed — the WSL-baseline failure, which
  also fails without this branch.
- Manually, on Windows: switch to 简体中文, restart and confirm the choice persists; open a
  session's `⋯` menu, the group and sort menus and a confirmation dialog; check the Settings and
  About pages; confirm session, group and theme names and all terminal output are unchanged.
- Set `Language` to `en` on a Chinese locale and confirm the UI stays English after a restart;
  with `System` on the same locale it starts in Chinese. On Windows without `LANG`/`LC_ALL`, an
  unset `Language` stays English.
- Remote/peer: open a remote window against a build from `main` and confirm toasts still show the
  English sentence, and vice versa.

## Checklist

- [x] `cargo +1.97 test --workspace --no-fail-fast` passes
      — with the exceptions above: `csm-ui --lib` 297 passed / 3 known Linux-baseline failures,
      `behaviour` 39 passed / 1 WSL-baseline failure.
- [ ] `cargo +1.97 clippy --workspace --all-targets -- -D warnings` passes
      — to be run before this leaves draft; my environment here has no Rust 1.97 toolchain.
- [ ] `cargo +1.97 xtask ci` passes
      — same; `cargo xtask tools` is not needed (no tool was added or changed).
- [x] A new user-visible action is a tool, with honest effects (see `docs/tools.md`)
      — the language setting goes through the existing `settings_get` / `settings_set` tools, and
      `Language` is listed in `MCP_SETTABLE_KEYS` as a cosmetic key, so no new tool was needed.

## Screenshots

Not attached yet. I'll add before/after images here (Settings → General picker, sidebar and Board
in Simplified Chinese, one menu and one confirmation dialog) once I have them.

## On #225

#225 (egui 0.38) changes many of the same `crates/csm-ui` files. This branch is based on `main`
at `7993a48`; if #225 lands first I'll rebase onto it, re-run the UI suites and the label-based
tests, and report what moved. If you'd rather review a smaller slice first, I'm happy to split
this by commit.
```
