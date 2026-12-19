//! The UI's text: one table per language, a lookup, and the language the app is drawing in.
//!
//! Phase 1 covered the shell (status words, the sidebar and its groups, the New session dialog,
//! the settings page's own labels, and the common empty states); phase 2 added the menus, the main
//! window's toolbar, the Appearance page's body and the pane header's hints. Text that is not in
//! the tables yet stays English on purpose: `docs/i18n.md` lists it, and translating a screen in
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
//!   places; that would need named slots, which the tables do not have.
//!
//! [`tr`] takes a literal key, which is what every screen has. [`tr_dyn`] takes one the UI receives
//! as data (an engine `ToolSpec` title, a string an add-on supplies) and returns a [`Cow`]; no
//! production caller uses it yet, so those strings still draw English (see `docs/i18n.md`).
//! [`tf_dyn_in`] is [`tf`] for a key the UI receives at run time (an engine message key), and says
//! so with `None` when neither table has it: the caller then draws the English the producer sent
//! beside the key, so the tables stay the only place a language is chosen.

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
    ("inspector.tab.docs", "Docs"),
    ("inspector.tab.git", "Git"),
    ("inspector.tab.notes", "Notes"),
    ("inspector.tab.runs", "Runs"),
    ("inspector.tab.session", "Session"),
    ("inspector.tab.usage", "Usage"),
    ("layout.board", "Board"),
    ("layout.focus", "Focus"),
    ("layout.free", "Free"),
    ("layout.grid", "Grid"),
    ("layout.overview", "Overview"),
    ("layout.side", "Side by side"),
    ("menu.cancel", "Cancel"),
    ("menu.claude_commands", "Claude commands"),
    ("menu.clear_selection", "Clear selection"),
    ("menu.clear_status", "Clear status"),
    ("menu.close", "Close"),
    ("menu.close_all", "Close all…"),
    ("menu.close_many", "Close ({})…"),
    ("menu.close_many_body", "They go to Recently closed (Ctrl+Shift+T reopens them one by one)."),
    ("menu.close_many_body_many", "{} of them are working or waiting for you; closing cuts that off. They go to Recently closed."),
    ("menu.close_many_body_one", "{} of them is working or waiting for you; closing cuts that off. They go to Recently closed."),
    ("menu.close_many_title", "Close {} sessions?"),
    ("menu.collapse_expand", "Collapse or expand"),
    ("menu.copy_code_block", "Copy code block {}: {}"),
    ("menu.copy_last_reply", "Copy last reply"),
    ("menu.copy_path", "Copy path"),
    ("menu.copy_remote_path", "Copy remote path"),
    ("menu.copy_replies_head", "Copy Claude's reply"),
    ("menu.copy_reply", "Copy reply…"),
    ("menu.delete_group", "Delete group…"),
    ("menu.demo_status", "Demo: set status"),
    ("menu.dock", "Dock"),
    ("menu.dock_back", "Dock back into the main window"),
    ("menu.duplicate", "Duplicate"),
    ("menu.duplicate_session", "Duplicate session"),
    ("menu.edit_session", "Edit session…"),
    ("menu.float", "Float in this window"),
    ("menu.focus", "Focus"),
    ("menu.folder_command_hint", "folder, command"),
    ("menu.head_group", "Group"),
    ("menu.head_panels", "Panels"),
    ("menu.head_session", "Session"),
    ("menu.keeps_in_sidebar", "keeps it in the sidebar"),
    ("menu.latest", "latest · {}"),
    ("menu.layout", "Layout"),
    ("menu.layout_current", "current"),
    ("menu.line_one", "1 line"),
    ("menu.lines", "{} lines"),
    ("menu.maximize", "Maximize"),
    ("menu.minimize", "Minimize"),
    ("menu.move_down", "Move down"),
    ("menu.move_group_down", "Move group down"),
    ("menu.move_group_up", "Move group up"),
    ("menu.move_left", "Move left"),
    ("menu.move_right", "Move right"),
    ("menu.move_to_group", "Move to group"),
    ("menu.move_to_group_n", "Move to group ({})"),
    ("menu.move_to_new_window", "Move to a new window"),
    ("menu.move_to_own_window", "Move to its own window"),
    ("menu.move_up", "Move up"),
    ("menu.new_group", "New group…"),
    ("menu.new_session_in", "New session in {}"),
    ("menu.new_worktree", "New worktree from this branch…"),
    ("menu.no_editors", "No editors yet: detect installed…"),
    ("menu.no_free_worktree", "No other worktree without a session"),
    ("menu.no_replies", "Claude has not replied yet"),
    ("menu.no_text", "(no text)"),
    ("menu.open_folder", "Open folder"),
    ("menu.open_shell_here", "Open a shell here"),
    ("menu.open_with", "Open with"),
    ("menu.open_with_default", "default · {}"),
    ("menu.open_with_edit", "Edit…"),
    ("menu.reading_replies", "Reading replies…"),
    ("menu.reading_worktrees", "Reading worktrees…"),
    ("menu.reconnect_hint", "a fresh connection"),
    ("menu.reconnect_now", "Reconnect now"),
    ("menu.rename", "Rename"),
    ("menu.rename_group", "Rename group"),
    ("menu.reset_accent", "Reset accent colour"),
    ("menu.restart", "Restart"),
    ("menu.restart_all", "Restart all ({})…"),
    ("menu.restart_many", "Restart ({})…"),
    ("menu.restart_many_body", "They restart one after another; Claude sessions resume their conversations. Running run commands stop."),
    ("menu.restart_many_title", "Restart {} sessions?"),
    ("menu.restart_run", "Restart {}…"),
    ("menu.restore", "Restore"),
    ("menu.run", "Run {}"),
    ("menu.runs_default", "{} runs default"),
    ("menu.send_all", "Send to all sessions…"),
    ("menu.session_selected", "{} sessions selected"),
    ("menu.show_here_instead", "Show here instead of {}"),
    ("menu.show_run", "Running: show {}"),
    ("menu.sibling_worktree", "New session in sibling worktree"),
    ("menu.sleep", "Sleep"),
    ("menu.sleep_all", "Sleep all"),
    ("menu.sleep_anyway", "Sleep anyway"),
    ("menu.sleep_body", "{} {}. Sleeping ends the process and cuts off what it does; the session stays in the sidebar to wake later."),
    ("menu.sleep_busy_output", "is busy (producing output)"),
    ("menu.sleep_busy_remote", "may be busy: a remote window cannot see that of a plain shell"),
    ("menu.sleep_busy_status", "is busy ({})"),
    ("menu.sleep_keep_running", "Keep it running"),
    ("menu.sleep_many", "Sleep ({})"),
    ("menu.sleep_title", "Put {} to sleep?"),
    ("menu.status_hint_crash", "stuck after a crash?"),
    ("menu.status_hint_program", "set by the program"),
    ("menu.stop_retrying", "Stop retrying"),
    ("menu.stop_run", "Stop {}"),
    ("menu.swap_with", "Swap with {}"),
    ("menu.ungrouped", "Ungrouped"),
    ("menu.wake", "Wake"),
    ("menu.wake_and_focus", "Wake and focus"),
    ("menu.wake_many", "Wake ({})"),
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
    ("pane.all_runs", "All run commands"),
    ("pane.also_minimized", "Also minimized: {}. Focus one from the sidebar to bring it back."),
    ("pane.change_settings", "Change the folder, command or connection"),
    ("pane.close_tip", "Close session"),
    ("pane.disconnect_tip", "Leave it disconnected; Reconnect now or Restart starts it again"),
    ("pane.dock_tree", "Dock into the split tree"),
    ("pane.float_inside", "Float inside this window"),
    ("pane.reconnect_now_tip", "Connect again at once, with the session's settings"),
    ("pane.restore_tooltip", "Restore {} · {}"),
    ("pane.sleep_tip", "Sleep session (Close is in Actions)"),
    ("pane.sleep_tip_long", "Sleep — end the process, keep it in the sidebar"),
    ("pane.tear_off", "Tear off into its own window"),
    ("settings.appearance.clean_claude_hint", "Copying a selection in a Claude Code pane drops its markers, frames and indentation and joins the lines Claude wrapped at the pane's edge. Ctrl+Alt+C copies a selection as shown."),
    ("settings.appearance.clean_claude_label", "Clean up copies from Claude"),
    ("settings.appearance.drawn_now", "Drawn now: {}. Installed fonts, monospace ones first; a theme with its own terminal font uses it while the built-in font is chosen. A font that cannot be used falls back to the built-in one, with a notice."),
    ("settings.appearance.drawn_pinned", "This run draws {}, given with --font at start-up; the font chosen here applies when the app starts without it."),
    ("settings.appearance.font", "Font"),
    ("settings.appearance.font_size", "Font size (0 = default)"),
    ("settings.appearance.fonts_all", "Show all fonts"),
    ("settings.appearance.fonts_all_hint", "Proportional fonts too. A terminal draws every character in the same width, so they look spaced out."),
    ("settings.appearance.fonts_looking", "Looking for installed fonts…"),
    ("settings.appearance.interface", "Interface"),
    ("settings.appearance.interface_size", "Interface size"),
    ("settings.appearance.interface_size_hint", "Text, icons and spacing of the whole window; terminals keep their own font size. Ctrl+= and Ctrl+- step it, Ctrl+0 resets it."),
    ("settings.appearance.off", "Off"),
    ("settings.appearance.on", "On"),
    ("settings.appearance.option_meta", "Use Option as Meta"),
    ("settings.appearance.option_meta_hint", "Option+letter sends Esc and the letter, for shortcuts like Option+B in the shell. Off, Option types the characters your keyboard layout puts on it, such as @, [ and {."),
    ("settings.appearance.osc_hint", "OSC 52, as tmux, Claude Code's fullscreen mode and remote shells use it (up to 1 MB). Programs can never read the clipboard."),
    ("settings.appearance.osc_label", "Let programs copy to the clipboard"),
    ("settings.appearance.padding", "Padding inside a pane"),
    ("settings.appearance.shift_enter", "Shift+Enter inserts a newline"),
    ("settings.appearance.shift_enter_hint", "Keeps typing on a new line instead of sending the prompt. cmd.exe may clear the line instead."),
    ("settings.appearance.slashed_auto", "Automatic"),
    ("settings.appearance.slashed_auto_hint", "Automatic: on for the built-in JetBrains Mono (at terminal sizes its dotted zero reads as an 8), off for a picked font, which is drawn as designed."),
    ("settings.appearance.slashed_zero", "Slashed zero"),
    ("settings.appearance.terminal", "Terminal"),
    ("settings.appearance.wt_caption", "Read from Windows Terminal's settings (Stable, Preview or unpackaged). A session keeps its look if the profile changes later. Font face, weight, ligatures, blink, transparency and the retro effect are kept with the session but not drawn."),
    ("settings.appearance.wt_hint", "The New and Edit session panel gets a Profile row: a profile's colours, font size, cursor and padding are stamped onto the session."),
    ("settings.appearance.wt_label", "Offer Windows Terminal profiles"),
    ("settings.appearance.wt_section", "Windows Terminal profiles"),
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
    ("theme.builtin", "built in"),
    ("toolbar.actions", "Actions"),
    ("toolbar.all_sessions", "All sessions"),
    ("toolbar.inspector", "Inspector"),
    ("toolbar.meta_board", "{} live · {} open tasks"),
    ("toolbar.meta_free", "split tree"),
    ("toolbar.meta_free_floats", "split tree · {} floating"),
    ("toolbar.meta_grid", "preset {}"),
    ("toolbar.meta_one", "one pane"),
    ("toolbar.meta_overview", "every live session"),
    ("toolbar.meta_side", "{} of {} live · list order"),
    ("toolbar.own_window", "Own window"),
    ("toolbar.own_window_tip", "Move this group, and its Board, into its own window"),
    ("toolbar.search", "Search sessions and commands"),
    ("window.close", "Close"),
    ("window.maximize", "Maximize"),
    ("window.minimize", "Minimize"),
    ("window.restore", "Restore"),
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
    ("inspector.tab.docs", "文档"),
    ("inspector.tab.git", "Git"),
    ("inspector.tab.notes", "笔记"),
    ("inspector.tab.runs", "运行"),
    ("inspector.tab.session", "会话"),
    ("inspector.tab.usage", "使用统计"),
    ("layout.board", "看板"),
    ("layout.focus", "聚焦"),
    ("layout.free", "自由"),
    ("layout.grid", "网格"),
    ("layout.overview", "总览"),
    ("layout.side", "并排"),
    ("menu.cancel", "取消"),
    ("menu.claude_commands", "Claude 命令"),
    ("menu.clear_selection", "清除选择"),
    ("menu.clear_status", "清除状态"),
    ("menu.close", "关闭"),
    ("menu.close_all", "关闭全部…"),
    ("menu.close_many", "关闭（{}）…"),
    ("menu.close_many_body", "它们会移到“最近关闭”（Ctrl+Shift+T 可逐个重新打开）。"),
    ("menu.close_many_body_many", "{} 个正在工作或等待你处理；关闭会中断这些工作。它们会移到“最近关闭”。"),
    ("menu.close_many_body_one", "{} 个正在工作或等待你处理；关闭会中断这些工作。它们会移到“最近关闭”。"),
    ("menu.close_many_title", "关闭 {} 个会话？"),
    ("menu.collapse_expand", "折叠或展开"),
    ("menu.copy_code_block", "复制代码块 {}：{}"),
    ("menu.copy_last_reply", "复制上次回复"),
    ("menu.copy_path", "复制路径"),
    ("menu.copy_remote_path", "复制远程路径"),
    ("menu.copy_replies_head", "复制 Claude 的回复"),
    ("menu.copy_reply", "复制回复…"),
    ("menu.delete_group", "删除分组…"),
    ("menu.demo_status", "演示：设置状态"),
    ("menu.dock", "停靠"),
    ("menu.dock_back", "停靠回主窗口"),
    ("menu.duplicate", "创建副本"),
    ("menu.duplicate_session", "创建会话副本"),
    ("menu.edit_session", "编辑会话…"),
    ("menu.float", "浮动到此窗口"),
    ("menu.focus", "聚焦"),
    ("menu.folder_command_hint", "文件夹、命令"),
    ("menu.head_group", "分组"),
    ("menu.head_panels", "面板"),
    ("menu.head_session", "会话"),
    ("menu.keeps_in_sidebar", "仍保留在侧栏"),
    ("menu.latest", "最新 · {}"),
    ("menu.layout", "布局"),
    ("menu.layout_current", "当前"),
    ("menu.line_one", "1 行"),
    ("menu.lines", "{} 行"),
    ("menu.maximize", "最大化"),
    ("menu.minimize", "最小化"),
    ("menu.move_down", "下移"),
    ("menu.move_group_down", "下移分组"),
    ("menu.move_group_up", "上移分组"),
    ("menu.move_left", "左移"),
    ("menu.move_right", "右移"),
    ("menu.move_to_group", "移到分组"),
    ("menu.move_to_group_n", "移到分组（{}）"),
    ("menu.move_to_new_window", "移到新窗口"),
    ("menu.move_to_own_window", "移到独立窗口"),
    ("menu.move_up", "上移"),
    ("menu.new_group", "新建分组…"),
    ("menu.new_session_in", "在 {} 中新建会话"),
    ("menu.new_worktree", "从此分支新建工作树…"),
    ("menu.no_editors", "还没有编辑器：检测已安装的…"),
    ("menu.no_free_worktree", "没有其他无会话的工作树"),
    ("menu.no_replies", "Claude 还没有回复"),
    ("menu.no_text", "（无文本）"),
    ("menu.open_folder", "打开文件夹"),
    ("menu.open_shell_here", "在此打开 Shell"),
    ("menu.open_with", "打开方式"),
    ("menu.open_with_default", "默认 · {}"),
    ("menu.open_with_edit", "编辑…"),
    ("menu.reading_replies", "正在读取回复…"),
    ("menu.reading_worktrees", "正在读取工作树…"),
    ("menu.reconnect_hint", "重新建立连接"),
    ("menu.reconnect_now", "立即重连"),
    ("menu.rename", "重命名"),
    ("menu.rename_group", "重命名分组"),
    ("menu.reset_accent", "重置强调色"),
    ("menu.restart", "重启"),
    ("menu.restart_all", "重启全部（{}）…"),
    ("menu.restart_many", "重启（{}）…"),
    ("menu.restart_many_body", "它们会依次重启；Claude 会话会继续原对话。正在执行的运行命令会停止。"),
    ("menu.restart_many_title", "重启 {} 个会话？"),
    ("menu.restart_run", "重启 {}…"),
    ("menu.restore", "还原"),
    ("menu.run", "运行 {}"),
    ("menu.runs_default", "{} 运行默认命令"),
    ("menu.send_all", "发送给分组内所有会话…"),
    ("menu.session_selected", "已选择 {} 个会话"),
    ("menu.show_here_instead", "在此显示（替换 {}）"),
    ("menu.show_run", "正在运行：显示 {}"),
    ("menu.sibling_worktree", "在兄弟工作树中新建会话"),
    ("menu.sleep", "休眠"),
    ("menu.sleep_all", "全部休眠"),
    ("menu.sleep_anyway", "仍然休眠"),
    ("menu.sleep_body", "{} {}。休眠会结束进程并中断它正在做的事；会话仍留在侧栏，之后可唤醒。"),
    ("menu.sleep_busy_output", "忙碌中（正在产生输出）"),
    ("menu.sleep_busy_remote", "可能忙碌：远程窗口看不到普通 Shell 的状态"),
    ("menu.sleep_busy_status", "忙碌中（{}）"),
    ("menu.sleep_keep_running", "保持运行"),
    ("menu.sleep_many", "休眠（{}）"),
    ("menu.sleep_title", "让 {} 休眠？"),
    ("menu.status_hint_crash", "崩溃后卡住？"),
    ("menu.status_hint_program", "由程序设置"),
    ("menu.stop_retrying", "停止重试"),
    ("menu.stop_run", "停止 {}"),
    ("menu.swap_with", "与 {} 交换"),
    ("menu.ungrouped", "未分组"),
    ("menu.wake", "唤醒"),
    ("menu.wake_and_focus", "唤醒并聚焦"),
    ("menu.wake_many", "唤醒（{}）"),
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
    ("pane.all_runs", "所有运行命令"),
    ("pane.also_minimized", "另外已最小化：{}。从侧栏聚焦其中一个即可恢复。"),
    ("pane.change_settings", "修改文件夹、命令或连接"),
    ("pane.close_tip", "关闭会话"),
    ("pane.disconnect_tip", "保持断开；“立即重连”或“重启”会再次启动它"),
    ("pane.dock_tree", "停靠到分割树"),
    ("pane.float_inside", "在此窗口内浮动"),
    ("pane.reconnect_now_tip", "立即按会话设置重新连接"),
    ("pane.restore_tooltip", "还原 {} · {}"),
    ("pane.sleep_tip", "休眠会话（关闭在“操作”中）"),
    ("pane.sleep_tip_long", "休眠：结束进程，仍保留在侧栏"),
    ("pane.tear_off", "拖出到独立窗口"),
    ("settings.appearance.clean_claude_hint", "在 Claude Code 窗格中复制选区时，会去掉标记、边框和缩进，并合并 Claude 在窗格边缘折行的内容。Ctrl+Alt+C 按原样复制选区。"),
    ("settings.appearance.clean_claude_label", "清理来自 Claude 的复制内容"),
    ("settings.appearance.drawn_now", "当前使用：{}。已安装字体按等宽优先排列；选择内置字体时，带终端字体的主题会使用自己的字体。无法使用的字体会回退到内置字体并给出提示。"),
    ("settings.appearance.drawn_pinned", "本次运行使用 {}（启动时由 --font 指定）；应用在不带该参数启动时会使用这里选择的字体。"),
    ("settings.appearance.font", "字体"),
    ("settings.appearance.font_size", "字号（0 = 默认）"),
    ("settings.appearance.fonts_all", "显示所有字体"),
    ("settings.appearance.fonts_all_hint", "也显示比例字体。终端以相同宽度绘制每个字符，因此它们看起来会比较稀疏。"),
    ("settings.appearance.fonts_looking", "正在查找已安装字体…"),
    ("settings.appearance.interface", "界面"),
    ("settings.appearance.interface_size", "界面大小"),
    ("settings.appearance.interface_size_hint", "整个窗口的文字、图标与间距；终端保留自己的字号。Ctrl+= 与 Ctrl+- 逐步调整，Ctrl+0 恢复默认。"),
    ("settings.appearance.off", "关闭"),
    ("settings.appearance.on", "开启"),
    ("settings.appearance.option_meta", "将 Option 作为 Meta 使用"),
    ("settings.appearance.option_meta_hint", "按下 Option+字母会发送 Esc 和该字母，用于 Shell 中类似 Option+B 的快捷键。关闭时，Option 输入键盘布局上的字符，例如 @、[ 和 {。"),
    ("settings.appearance.osc_hint", "OSC 52，tmux、Claude Code 的全屏模式和远程 Shell 都会用到（上限 1 MB）。程序永远无法读取剪贴板。"),
    ("settings.appearance.osc_label", "允许程序复制到剪贴板"),
    ("settings.appearance.padding", "窗格内边距"),
    ("settings.appearance.shift_enter", "Shift+Enter 插入换行"),
    ("settings.appearance.shift_enter_hint", "继续在新行输入，而不是直接发送。cmd.exe 可能改为清空该行。"),
    ("settings.appearance.slashed_auto", "自动"),
    ("settings.appearance.slashed_auto_hint", "自动：内置 JetBrains Mono 开启（在终端字号下，它的点状零容易被看成 8）；选择的字体则关闭，按设计绘制。"),
    ("settings.appearance.slashed_zero", "斜线零"),
    ("settings.appearance.terminal", "终端"),
    ("settings.appearance.wt_caption", "从 Windows Terminal 的设置读取（Stable、Preview 或免安装版）。之后配置文件变化，已有会话仍保持原来的外观。字体、字重、连字、闪烁、透明度和复古效果会随会话保存，但不绘制。"),
    ("settings.appearance.wt_hint", "新建和编辑会话面板会多出一行“配置文件”：配置文件中的颜色、字号、光标和内边距会写入会话。"),
    ("settings.appearance.wt_label", "提供 Windows Terminal 配置文件"),
    ("settings.appearance.wt_section", "Windows Terminal 配置文件"),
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
    ("theme.builtin", "内置"),
    ("toolbar.actions", "操作"),
    ("toolbar.all_sessions", "全部会话"),
    ("toolbar.inspector", "检查器"),
    ("toolbar.meta_board", "{} 运行中 · {} 个待办任务"),
    ("toolbar.meta_free", "分割树"),
    ("toolbar.meta_free_floats", "分割树 · {} 个浮动窗格"),
    ("toolbar.meta_grid", "预设 {}"),
    ("toolbar.meta_one", "单窗格"),
    ("toolbar.meta_overview", "所有运行中的会话"),
    ("toolbar.meta_side", "{} / {} 运行中 · 列表顺序"),
    ("toolbar.own_window", "独立窗口"),
    ("toolbar.own_window_tip", "把此分组及其看板移到独立窗口"),
    ("toolbar.search", "搜索会话和命令"),
    ("window.close", "关闭"),
    ("window.maximize", "最大化"),
    ("window.minimize", "最小化"),
    ("window.restore", "还原"),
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

/// [`tf`] with the language given and a key the UI receives at run time (an engine message key,
/// `csm_peer_proto::keys`). The same fallback as [`tr_dyn`] applies — the language given, then
/// English — but a key neither table has comes back as `None` rather than as the key: the caller
/// then draws the English text the producer sent beside it.
pub fn tf_dyn_in(lang: Language, key: &str, args: &[&str]) -> Option<String> {
    lookup_key_in(lang, key).map(|template| fill(template, args))
}

/// The row for `key` in the language the app draws in, falling back to English. `None` when
/// neither table has it, which is what lets a message from a newer engine fall back to its own
/// English text instead of a bare key.
pub fn lookup_key(key: &str) -> Option<&'static str> {
    lookup_key_in(language(), key)
}

/// [`lookup_key`] with the language given.
pub fn lookup_key_in(lang: Language, key: &str) -> Option<&'static str> {
    lookup(table(lang), key).or_else(|| lookup(EN, key)).filter(|s| !s.is_empty())
}

/// [`tf`] with the language given, so tests do not depend on the process-wide one.
pub fn tf_in(lang: Language, key: &'static str, args: &[&str]) -> String {
    fill(tr_in(lang, key), args)
}

/// `template` with its `{}` slots filled left to right. The one filler: [`tf`], [`tf_in`] and
/// [`tf_dyn_in`] all come through here, so a value lands in a slot the same way whichever key
/// found it.
pub(crate) fn fill(template: &str, args: &[&str]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut rest = template;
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
