//! The UI's text: one table per language, a lookup, and the language the app is drawing in.
//!
//! Phase 1 covers the shell only (status words, the sidebar and its groups, the New session
//! dialog, the settings page's own labels, and the common empty states). Text that is not in the
//! tables yet stays English on purpose: `docs/i18n.md` lists it, and translating a screen in
//! half is worse than leaving it whole. [`tr`] is the lookup the screens use:
//!
//! ```
//! use csm_ui::i18n::tr;
//! let _ = tr("status.working");
//! ```
//!
//! Two rules keep this maintainable:
//! - A key missing from `zh-CN` falls back to `en`, and a key missing from both draws as the key
//!   itself (never a panic, never an empty label). A test keeps the two key sets equal.
//! - Values are `&'static str`: a lookup borrows from the table and allocates nothing. `{}` marks
//!   a value's slot and [`tf`] fills the slots left to right. The slots are positional, so a
//!   translation may word the sentence differently but cannot put two values in each other's
//!   places; that would need named slots, which phase 1 does not have.
//!
//! [`tr`] takes a literal key, which is what every screen has. A key that is not a literal — the
//! engine's `ToolSpec` titles in phase 2 — goes through [`tr_dyn`], which returns a [`Cow`].

use std::borrow::Cow;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

use csm_core::models::Language;

/// `(key, text)` pairs, sorted by key (the lookup binary-searches them; a test enforces this).
pub type Table = &'static [(&'static str, &'static str)];

/// English: the source language and the fallback for every other table.
pub static EN: Table = &[
    ("board.backlog", "Backlog"),
    ("board.done", "Done"),
    ("board.empty_backlog", "No tasks. + adds one."),
    ("board.empty_done", "Nothing done yet."),
    ("board.empty_idle", "No idle sessions."),
    ("board.empty_needs_you", "Nobody waits for you."),
    ("board.empty_review", "Nothing to review."),
    ("board.empty_running", "Nothing running."),
    ("board.idle", "Idle"),
    ("board.more_done", "{} more done"),
    ("board.needs_you", "Needs you"),
    ("board.review", "Review"),
    ("board.working", "Working"),
    ("detail.asleep", "Asleep: the process is stopped; it starts again when woken"),
    ("detail.exited", "The process ended; restart or close the session"),
    ("detail.running_on", "Running on the {}"),
    ("detail.running_on_claude", "Running on the {} · resumes its conversation on restart"),
    ("detail.starting", "Starting"),
    ("new_session.blank_default", "blank: the default command"),
    ("new_session.blank_keep", "blank: keep the session's command"),
    ("new_session.browse", "Browse…"),
    ("new_session.browse_tip", "Choose a folder with the system's folder dialog"),
    ("new_session.command", "Command"),
    ("new_session.command_cycles_tip", "With the focus on this row, Left and Right change the command (Tab and Shift+Tab move between the controls)"),
    ("new_session.command_other_tip", "Type a command for this session only"),
    ("new_session.command_session", "Command for this session"),
    ("new_session.create_folder", "Create folder “{}” and start here"),
    ("new_session.create_folders", "Create folders “{}” and start here"),
    ("new_session.cycles", "cycles"),
    ("new_session.default_command", "the default command"),
    ("new_session.edit_title", "Edit session"),
    ("new_session.enter_create", "Enter asks to create the folder, then starts here."),
    ("new_session.enter_starts", "Enter starts in “{}”. Down picks a folder below."),
    ("new_session.folder_hint", "Type a folder name or a path"),
    ("new_session.folder_hint_edit", "A folder path"),
    ("new_session.folders", "Folders"),
    ("new_session.group", "Group"),
    ("new_session.group_hint", "New sessions join this group in the sidebar."),
    ("new_session.group_tip", "The group the new session joins: suggested from the scope; pick another (Alt+G)"),
    ("new_session.hint_back", "back to the session"),
    ("new_session.hint_cancel", "cancel"),
    ("new_session.hint_close", "close"),
    ("new_session.hint_command", "command"),
    ("new_session.hint_create", "create"),
    ("new_session.hint_folders", "folders"),
    ("new_session.hint_keep", "start, keep open"),
    ("new_session.hint_next", "next control"),
    ("new_session.hint_restart", "A new folder, command or connection needs a restart"),
    ("new_session.hint_save", "save"),
    ("new_session.hint_start", "start {}"),
    ("new_session.keep_tip", "Start it and keep this dialog open for the next one (Ctrl+Enter)"),
    ("new_session.key_file", "Key file"),
    ("new_session.linux_folder", "Linux folder"),
    ("new_session.name", "Name"),
    ("new_session.no_match", "No folder matches. Enter starts in “{}” if it exists."),
    ("new_session.no_recent", "No recent folders yet. Type a path, or Browse… for one."),
    ("new_session.other", "Other…"),
    ("new_session.recent", "Recent folders"),
    ("new_session.remote_folder", "Remote folder"),
    ("new_session.save", "Save"),
    ("new_session.save_launch", "Also save it as a launch command"),
    ("new_session.save_launch_tip", "Adds it to Settings › Launch commands, so it is a choice here next time"),
    ("new_session.save_tip", "Save the changes (Enter)"),
    ("new_session.ssh", "SSH"),
    ("new_session.start", "Start"),
    ("new_session.start_in", "Start in {}"),
    ("new_session.start_keep", "Start and keep open"),
    ("new_session.start_siblings_many", "Start {} here and in {} sibling worktrees (Enter)"),
    ("new_session.start_siblings_one", "Start {} here and in 1 sibling worktree (Enter)"),
    ("new_session.start_tip", "Start {} (Enter)"),
    ("new_session.this_pc", "This PC"),
    ("new_session.title", "New session"),
    ("new_session.where", "Where"),
    ("new_session.wsl", "WSL"),
    ("settings.close", "Close settings"),
    ("settings.dark_theme", "Dark theme"),
    ("settings.language", "Language"),
    ("settings.language_follow", "System default"),
    ("settings.language_hint", "Applies to the app's own text immediately. Anything not translated yet stays English."),
    ("settings.light_theme", "Light theme"),
    ("settings.loading", "Loading the settings…"),
    ("settings.section.about", "About"),
    ("settings.section.addons", "Add-ons"),
    ("settings.section.appearance", "Appearance"),
    ("settings.section.general", "General"),
    ("settings.section.groups", "Group view"),
    ("settings.section.keyboard", "Keyboard"),
    ("settings.section.mcp", "MCP"),
    ("settings.section.remote", "Remote access"),
    ("settings.section.usage", "Usage"),
    ("settings.theme", "Theme"),
    ("settings.theme.dark", "Dark"),
    ("settings.theme.light", "Light"),
    ("settings.theme.system", "System"),
    ("settings.theme_system_hint", "System follows the light or dark setting of your desktop. Dark mode draws the dark theme below, light mode the light one."),
    ("settings.themes_addon_hint", "Add-on packs can add themes (docs/addons.md, Themes). The Themes sample in Settings › Add-ons has Catppuccin Frappé and Macchiato and a high-contrast dark theme."),
    ("settings.title", "Settings"),
    ("sidebar.collapse", "Click to collapse. Right-click for group actions."),
    ("sidebar.empty_all", "No sessions yet. Ctrl+T opens a folder."),
    ("sidebar.empty_group", "No sessions in this group yet. Drag one onto its tab, or press Ctrl+T."),
    ("sidebar.empty_headers", "Empty. Drag a session here."),
    ("sidebar.empty_here", "No sessions here yet."),
    ("sidebar.expand", "Click to expand. Right-click for group actions."),
    ("sidebar.group_actions", "Group actions (or right-click its tab)"),
    ("sidebar.group_name", "Group name"),
    ("sidebar.group_view.flat", "Flat list: no groups"),
    ("sidebar.group_view.headers", "Group headers: every group, collapsible"),
    ("sidebar.group_view.rail", "Group rail: one group at a time, panes follow it"),
    ("sidebar.hide_inbox", "Hide the inbox. Ctrl+J still works; the badge next to Sessions brings it back."),
    ("sidebar.inbox_resize", "Drag to resize the inbox. Double-click resets."),
    ("sidebar.needs_you", "Needs you"),
    ("sidebar.new_group", "New group"),
    ("sidebar.new_group_hint", "New group, e.g. Client X"),
    ("sidebar.new_group_name", "New group name"),
    ("sidebar.new_session", "New session"),
    ("sidebar.next", "Next"),
    ("sidebar.nothing_waiting", "Nothing is waiting on you."),
    ("sidebar.peek_hide", "Hide the sessions list"),
    ("sidebar.peek_show", "Show the sessions list"),
    ("sidebar.rename_group", "Rename group"),
    ("sidebar.rename_group_tip", "Double-click to rename (F2 renames the active session)"),
    ("sidebar.rename_session", "Rename session"),
    ("sidebar.repo_worktrees", "Worktrees of {}; its main checkout has no session here"),
    ("sidebar.session_name", "Session name"),
    ("sidebar.sessions", "SESSIONS"),
    ("sidebar.show_inbox", "Show the Needs you inbox"),
    ("sidebar.sort", "Sort sessions"),
    ("sidebar.tab_tip", "{}. Right-click for group actions."),
    ("sidebar.tab_tip_needs", "{} · {} need you. Right-click for group actions."),
    ("sidebar.ungrouped", "Ungrouped"),
    ("sidebar.unseen", "UNSEEN"),
    ("sidebar.window_n", "Window 2"),
    ("status.approval", "Needs you: approval"),
    ("status.asleep", "Asleep"),
    ("status.done_unseen", "Done, unseen"),
    ("status.error", "Error"),
    ("status.exited", "Exited"),
    ("status.exited_code", "Exited · code {}"),
    ("status.idle", "Idle"),
    ("status.question", "Needs you: question"),
    ("status.starting", "Starting"),
    ("status.starting_in", "Starting in {} s"),
    ("status.working", "Working"),
    ("status.working_progress", "Working · {}%"),
];

/// Simplified Chinese (`zh-CN`). Same keys as [`EN`], in the same order; the wording follows how
/// Chinese tools say these things, not the English word by word (the glossary is in
/// `docs/i18n.md`).
pub static ZH_CN: Table = &[
    ("board.backlog", "待办"),
    ("board.done", "已完成"),
    ("board.empty_backlog", "没有任务。点 + 添加。"),
    ("board.empty_done", "还没有已完成的任务。"),
    ("board.empty_idle", "没有空闲的会话。"),
    ("board.empty_needs_you", "没有需要你处理的会话。"),
    ("board.empty_review", "没有待查看的内容。"),
    ("board.empty_running", "没有正在运行的会话。"),
    ("board.idle", "空闲"),
    ("board.more_done", "另有 {} 项已完成"),
    ("board.needs_you", "待处理"),
    ("board.review", "待查看"),
    ("board.working", "工作中"),
    ("detail.asleep", "已休眠：进程已停止，唤醒后会重新启动"),
    ("detail.exited", "进程已结束；可重启或关闭会话"),
    ("detail.running_on", "运行于 {}"),
    ("detail.running_on_claude", "运行于 {} · 重启后继续原对话"),
    ("detail.starting", "启动中"),
    ("new_session.blank_default", "留空：使用默认命令"),
    ("new_session.blank_keep", "留空：沿用会话原命令"),
    ("new_session.browse", "浏览…"),
    ("new_session.browse_tip", "用系统文件夹对话框选择"),
    ("new_session.command", "命令"),
    ("new_session.command_cycles_tip", "焦点在这一行时，左右键切换命令（Tab 与 Shift+Tab 在各项之间移动）"),
    ("new_session.command_other_tip", "仅本会话使用的命令"),
    ("new_session.command_session", "本会话的命令"),
    ("new_session.create_folder", "创建文件夹“{}”并在此启动"),
    ("new_session.create_folders", "创建多级文件夹“{}”并在此启动"),
    ("new_session.cycles", "可切换"),
    ("new_session.default_command", "默认命令"),
    ("new_session.edit_title", "编辑会话"),
    ("new_session.enter_create", "按 Enter 会先请求创建文件夹，然后在此启动。"),
    ("new_session.enter_starts", "按 Enter 在“{}”中启动；按向下键从下方选择文件夹。"),
    ("new_session.folder_hint", "输入文件夹名称或路径"),
    ("new_session.folder_hint_edit", "文件夹路径"),
    ("new_session.folders", "文件夹"),
    ("new_session.group", "分组"),
    ("new_session.group_hint", "新会话会加入侧栏中的这个分组。"),
    ("new_session.group_tip", "新会话加入的分组：按当前范围推荐，可另选（Alt+G）"),
    ("new_session.hint_back", "返回会话"),
    ("new_session.hint_cancel", "取消"),
    ("new_session.hint_close", "关闭"),
    ("new_session.hint_command", "命令"),
    ("new_session.hint_create", "创建"),
    ("new_session.hint_folders", "文件夹"),
    ("new_session.hint_keep", "启动并保持打开"),
    ("new_session.hint_next", "下一项"),
    ("new_session.hint_restart", "新的文件夹、命令或连接需重启后生效"),
    ("new_session.hint_save", "保存"),
    ("new_session.hint_start", "启动 {}"),
    ("new_session.keep_tip", "启动后保持此对话框打开，方便继续新建（Ctrl+Enter）"),
    ("new_session.key_file", "密钥文件"),
    ("new_session.linux_folder", "Linux 文件夹"),
    ("new_session.name", "名称"),
    ("new_session.no_match", "没有匹配的文件夹。若“{}”存在，按 Enter 会在其中启动。"),
    ("new_session.no_recent", "还没有最近使用的文件夹。输入路径，或点“浏览…”选择。"),
    ("new_session.other", "其他…"),
    ("new_session.recent", "最近使用"),
    ("new_session.remote_folder", "远程文件夹"),
    ("new_session.save", "保存"),
    ("new_session.save_launch", "同时保存为启动命令"),
    ("new_session.save_launch_tip", "同时加入“设置 › 启动命令”，下次可直接选用"),
    ("new_session.save_tip", "保存修改（Enter）"),
    ("new_session.ssh", "SSH"),
    ("new_session.start", "启动"),
    ("new_session.start_in", "在 {} 中启动"),
    ("new_session.start_keep", "启动并保持打开"),
    ("new_session.start_siblings_many", "启动 {}，同时在 {} 个同级工作树中启动（Enter）"),
    ("new_session.start_siblings_one", "启动 {}，同时在 1 个同级工作树中启动（Enter）"),
    ("new_session.start_tip", "启动 {}（Enter）"),
    ("new_session.this_pc", "本机"),
    ("new_session.title", "新建会话"),
    ("new_session.where", "位置"),
    ("new_session.wsl", "WSL"),
    ("settings.close", "关闭设置"),
    ("settings.dark_theme", "深色主题"),
    ("settings.language", "语言"),
    ("settings.language_follow", "跟随系统"),
    ("settings.language_hint", "立即应用到应用自身文案。尚未翻译的内容仍显示英文。"),
    ("settings.light_theme", "浅色主题"),
    ("settings.loading", "正在加载设置…"),
    ("settings.section.about", "关于"),
    ("settings.section.addons", "扩展"),
    ("settings.section.appearance", "外观"),
    ("settings.section.general", "常规"),
    ("settings.section.groups", "分组视图"),
    ("settings.section.keyboard", "键盘"),
    ("settings.section.mcp", "MCP"),
    ("settings.section.remote", "远程访问"),
    ("settings.section.usage", "使用统计"),
    ("settings.theme", "主题"),
    ("settings.theme.dark", "深色"),
    ("settings.theme.light", "浅色"),
    ("settings.theme.system", "跟随系统"),
    ("settings.theme_system_hint", "“跟随系统”按桌面的浅色/深色设置切换：深色模式画下方的深色主题，浅色模式画浅色主题。"),
    ("settings.themes_addon_hint", "扩展包可以添加主题（见 docs/addons.md 的 Themes 一节）。设置 › 扩展里的 Themes 示例带有 Catppuccin Frappé、Macchiato 和一个高对比度深色主题。"),
    ("settings.title", "设置"),
    ("sidebar.collapse", "点击折叠。右键查看分组操作。"),
    ("sidebar.empty_all", "还没有会话。按 Ctrl+T 打开文件夹。"),
    ("sidebar.empty_group", "这个分组还没有会话。把会话拖到分组标签上，或按 Ctrl+T。"),
    ("sidebar.empty_headers", "这里是空的。把会话拖到这里。"),
    ("sidebar.empty_here", "这里还没有会话。"),
    ("sidebar.expand", "点击展开。右键查看分组操作。"),
    ("sidebar.group_actions", "分组操作（或右键分组标签）"),
    ("sidebar.group_name", "分组名称"),
    ("sidebar.group_view.flat", "平铺列表：不显示分组"),
    ("sidebar.group_view.headers", "分组标题：显示全部分组，可折叠"),
    ("sidebar.group_view.rail", "分组栏：一次显示一个分组，面板跟随"),
    ("sidebar.hide_inbox", "隐藏收件箱。Ctrl+J 仍可使用；点击“会话”旁的徽标可重新显示。"),
    ("sidebar.inbox_resize", "拖动调整收件箱高度，双击恢复默认。"),
    ("sidebar.needs_you", "待处理"),
    ("sidebar.new_group", "新建分组"),
    ("sidebar.new_group_hint", "新分组，例如“客户 A”"),
    ("sidebar.new_group_name", "新分组名称"),
    ("sidebar.new_session", "新建会话"),
    ("sidebar.next", "下一个"),
    ("sidebar.nothing_waiting", "暂无待处理事项。"),
    ("sidebar.peek_hide", "隐藏会话列表"),
    ("sidebar.peek_show", "显示会话列表"),
    ("sidebar.rename_group", "重命名分组"),
    ("sidebar.rename_group_tip", "双击重命名（F2 重命名当前会话）"),
    ("sidebar.rename_session", "重命名会话"),
    ("sidebar.repo_worktrees", "{} 的工作树；其主检出目录在此没有会话"),
    ("sidebar.session_name", "会话名称"),
    ("sidebar.sessions", "会话"),
    ("sidebar.show_inbox", "显示收件箱"),
    ("sidebar.sort", "会话排序"),
    ("sidebar.tab_tip", "{}。右键查看分组操作。"),
    ("sidebar.tab_tip_needs", "{} · {} 个待处理。右键查看分组操作。"),
    ("sidebar.ungrouped", "未分组"),
    ("sidebar.unseen", "未查看"),
    ("sidebar.window_n", "窗口 2"),
    ("status.approval", "待处理：等待授权"),
    ("status.asleep", "已休眠"),
    ("status.done_unseen", "已完成 · 未查看"),
    ("status.error", "出错"),
    ("status.exited", "已退出"),
    ("status.exited_code", "已退出 · 退出码 {}"),
    ("status.idle", "空闲"),
    ("status.question", "待处理：等待回答"),
    ("status.starting", "启动中"),
    ("status.starting_in", "{} 秒后启动"),
    ("status.working", "工作中"),
    ("status.working_progress", "工作中 · {}%"),
];

/// The language currently drawn. English until [`set_language`] says otherwise.
static CURRENT: AtomicU8 = AtomicU8::new(0);
/// The first `LC_ALL` / `LC_MESSAGES` / `LANG` that says something, read once.
static LOCALE: OnceLock<Option<String>> = OnceLock::new();

fn index(lang: Language) -> u8 {
    match lang {
        Language::En => 0,
        Language::ZhCn => 1,
    }
}

fn table(lang: Language) -> Table {
    match lang {
        Language::En => EN,
        Language::ZhCn => ZH_CN,
    }
}

/// The language the app draws in.
pub fn language() -> Language {
    match CURRENT.load(Ordering::Relaxed) {
        1 => Language::ZhCn,
        _ => Language::En,
    }
}

/// Draw in `lang` from the next frame on. The app calls this when the `Language` setting says so,
/// and the host at start (see [`startup_language`]).
pub fn set_language(lang: Language) {
    CURRENT.store(index(lang), Ordering::Relaxed);
}

/// The system's locale as the environment reports it, if it says anything. Read once. Windows
/// does not set these variables, so there only an explicit `LANG`/`LC_ALL` (or the person's
/// choice in Settings) gives a Chinese UI; the Windows UI language would need the host to pass it
/// in (see `docs/i18n.md`).
pub fn system_locale() -> Option<&'static str> {
    LOCALE.get_or_init(|| ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|k| std::env::var(k).ok().filter(|v| !v.trim().is_empty()))).as_deref()
}

/// The language a fresh app should draw in, from the system locale (English everywhere but a
/// Chinese system). The host calls this once at start (`apps/codeshell`, on the same chain as
/// `app::setup`, before the settings load), then the stored `Language` setting wins. The UI does
/// not call it itself: a process-wide language would also change what the UI tests draw, and they
/// assert English on whatever machine runs them (`docs/i18n.md`).
pub fn startup_language() -> Language {
    Language::resolve(None, system_locale())
}

fn lookup(table: Table, key: &str) -> Option<&'static str> {
    table.binary_search_by(|(k, _)| (*k).cmp(key)).ok().map(|i| table[i].1)
}

/// `key` in `lang`, falling back to English, then to the key itself (never a panic). Keys are
/// literals, so the key itself is still `&'static str` when neither table has it.
pub fn tr_in(lang: Language, key: &'static str) -> &'static str {
    lookup(table(lang), key).or_else(|| lookup(EN, key)).filter(|s| !s.is_empty()).unwrap_or(key)
}

/// `key` in the language the app is drawing in (see [`language`]).
pub fn tr(key: &'static str) -> &'static str {
    tr_in(language(), key)
}

/// [`tr`] for a key that is not a literal (a `ToolSpec` title, a string an add-on supplies).
/// Borrowed keys behave as [`tr`]; an owned key that neither table has comes back as it was, so
/// the caller always gets text to draw and nothing is ever panicked or leaked.
pub fn tr_dyn(key: impl Into<Cow<'static, str>>) -> Cow<'static, str> {
    match key.into() {
        Cow::Borrowed(k) => Cow::Borrowed(tr(k)),
        Cow::Owned(k) => match lookup(table(language()), &k).or_else(|| lookup(EN, &k)).filter(|s| !s.is_empty()) {
            Some(v) => Cow::Borrowed(v),
            None => Cow::Owned(k),
        },
    }
}

/// `key` with its `{}` slots filled left to right, in the language the app draws in. Allocates the
/// result (`tf` is the only allocating lookup); a missing argument leaves its slot as `{}`.
pub fn tf(key: &'static str, args: &[&str]) -> String {
    tf_in(language(), key, args)
}

/// [`tf`] with the language given, so tests do not depend on the process-wide one.
pub fn tf_in(lang: Language, key: &'static str, args: &[&str]) -> String {
    let mut out = String::with_capacity(key.len() + 16);
    let mut rest = tr_in(lang, key);
    for a in args {
        match rest.split_once("{}") {
            Some((before, after)) => {
                out.push_str(before);
                out.push_str(a);
                rest = after;
            }
            None => {
                out.push_str(rest);
                return out;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn keys(t: Table) -> BTreeSet<&'static str> {
        t.iter().map(|(k, _)| *k).collect()
    }

    /// The two tables name exactly the same keys, so a screen translated in one is translated in
    /// the other. This is the phase-1 guard the plan asks for.
    #[test]
    fn en_and_zh_cn_have_the_same_keys() {
        assert_eq!(keys(EN), keys(ZH_CN));
    }

    /// The lookup binary-searches, so the order is not cosmetic.
    #[test]
    fn both_tables_are_sorted_and_unique_and_nothing_is_empty() {
        for t in [EN, ZH_CN] {
            let ks: Vec<&str> = t.iter().map(|(k, _)| *k).collect();
            let mut sorted = ks.clone();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(ks, sorted, "a table is out of order or repeats a key");
            assert!(t.iter().all(|(_, v)| !v.is_empty()), "an empty translation");
        }
    }

    #[test]
    fn a_missing_key_draws_as_its_name_and_english_is_the_fallback() {
        assert_eq!(tr_in(Language::En, "status.working"), "Working");
        assert_eq!(tr_in(Language::ZhCn, "status.working"), "工作中");
        assert_eq!(tr_in(Language::ZhCn, "no.such.key"), "no.such.key");
    }

    #[test]
    fn slots_are_filled_in_each_language_s_order() {
        // `tf_in`, not `tf`: the test pins the language instead of reading the process-wide one.
        assert_eq!(tr_in(Language::En, "status.exited_code"), "Exited · code {}");
        assert_eq!(tf_in(Language::En, "status.exited_code", &["1"]), "Exited · code 1");
        assert_eq!(tf_in(Language::En, "status.starting_in", &["5"]), "Starting in 5 s");
        assert_eq!(tf_in(Language::En, "sidebar.repo_worktrees", &["app"]), "Worktrees of app; its main checkout has no session here");
        assert_eq!(tf_in(Language::En, "status.working_progress", &["40"]), "Working · 40%");
        assert_eq!(tf_in(Language::En, "status.exited_code", &[]), "Exited · code {}");
        assert_eq!(tf_in(Language::En, "status.exited_code", &["1", "2"]), "Exited · code 1", "extra arguments are ignored");
        assert_eq!(tf_in(Language::ZhCn, "status.exited_code", &["1"]), "已退出 · 退出码 1");
        assert_eq!(tf_in(Language::ZhCn, "status.working_progress", &["40"]), "工作中 · 40%");
        assert_eq!(tf_in(Language::ZhCn, "sidebar.repo_worktrees", &["app"]), "app 的工作树；其主检出目录在此没有会话");
        assert_eq!(tf_in(Language::ZhCn, "New.session", &[]), "New.session", "a missing key is its own name");
    }

    /// The phase-2 door: a key that is not a literal still resolves, and never panics.
    #[test]
    fn a_non_literal_key_resolves_and_falls_back_to_itself() {
        assert_eq!(tr_dyn("status.working").as_ref(), "Working");
        assert_eq!(tr_dyn(String::from("status.working")).as_ref(), "Working");
        assert_eq!(tr_dyn("no.such.key").as_ref(), "no.such.key");
        assert_eq!(tr_dyn(String::from("no.such.key")).as_ref(), "no.such.key");
        assert_eq!(tr_dyn(String::from("")).as_ref(), "");
    }
}
