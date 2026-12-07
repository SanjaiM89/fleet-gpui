use gpui::img;
use gpui::{
    App, Bounds, Context, FocusHandle, InteractiveElement, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, SharedString, Window, WindowBounds,
    WindowOptions, div, prelude::*, px, rgb, size, svg,
};
use keel_editor::{EditorBuffer, next_boundary, prev_boundary};
use keel_filetree::FileTree;
use keel_git::GitStatus;
use keel_layout::{LayoutNode, SplitAxis, Tab, WorkspaceLayout};
use keel_notifications::{NotificationCenter, Severity};
use keel_settings::SettingsStore;
use keel_theme::{Rgba, ThemeFile, theme_global::KeelTheme};
use keel_workspace::{RecentWorkspaces, Workspace};
use serde_json::Value;
use std::path::PathBuf;

const DARK: &str = include_str!("../../../assets/imported/themes/dark.json");
const DARK_PURPLE: &str = include_str!("../../../assets/imported/themes/dark_purple.json");
const LIGHT: &str = include_str!("../../../assets/imported/themes/light.json");

const JB_MONO_REGULAR: &[u8] =
    include_bytes!("../../../assets/imported/fonts/JetBrainsMono/JetBrainsMono-Regular.ttf");
const JB_MONO_BOLD: &[u8] =
    include_bytes!("../../../assets/imported/fonts/JetBrainsMono/JetBrainsMono-Bold.ttf");
const JB_MONO_ITALIC: &[u8] =
    include_bytes!("../../../assets/imported/fonts/JetBrainsMono/JetBrainsMono-Italic.ttf");
const JB_MONO_BOLD_ITALIC: &[u8] =
    include_bytes!("../../../assets/imported/fonts/JetBrainsMono/JetBrainsMono-BoldItalic.ttf");

const ICON_FOLDER: &[u8] = include_bytes!("../../../assets/imported/icons/dark/folder.svg");
const ICON_FILE: &[u8] = include_bytes!("../../../assets/imported/icons/dark/air/file.svg");

#[derive(Clone)]
struct SettingEntry {
    category: &'static str,
    key: &'static str,
    kind: SettingKind,
}

#[derive(Clone, Copy)]
enum SettingKind {
    Theme,
    Accent,
    FontSize,
    Bool(&'static str),
    Number(&'static str),
}

fn settings_catalog() -> Vec<SettingEntry> {
    vec![
        SettingEntry {
            category: "Appearance",
            key: "theme",
            kind: SettingKind::Theme,
        },
        SettingEntry {
            category: "Appearance",
            key: "appearance.accent",
            kind: SettingKind::Accent,
        },
        SettingEntry {
            category: "Editor",
            key: "editor.fontSize",
            kind: SettingKind::FontSize,
        },
        SettingEntry {
            category: "Editor",
            key: "editor.lineNumbers",
            kind: SettingKind::Bool("editor.lineNumbers"),
        },
        SettingEntry {
            category: "Editor",
            key: "editor.tabSize",
            kind: SettingKind::Number("editor.tabSize"),
        },
    ]
}

fn bundled_themes() -> Vec<KeelTheme> {
    [
        ("dark", DARK),
        ("dark_purple", DARK_PURPLE),
        ("light", LIGHT),
    ]
    .into_iter()
    .map(|(id, json)| {
        let file = ThemeFile::from_json_str(json).expect("bundled theme json");
        KeelTheme::from_theme_file(id, file)
    })
    .collect()
}

fn config_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".config/keel")
}

fn user_settings_path() -> PathBuf {
    config_dir().join("settings.json")
}

fn workspace_settings_path() -> PathBuf {
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join(".keel/settings.json")
}

fn edited_theme_path() -> PathBuf {
    config_dir().join("edited-theme.json")
}

fn recents_path() -> PathBuf {
    config_dir().join("recent_workspaces.json")
}

fn layout_path() -> PathBuf {
    config_dir().join("layout.json")
}

fn session_path() -> PathBuf {
    config_dir().join("session.json")
}

fn load_fonts(cx: &App) {
    let fonts = vec![
        JB_MONO_REGULAR.to_vec().into(),
        JB_MONO_BOLD.to_vec().into(),
        JB_MONO_ITALIC.to_vec().into(),
        JB_MONO_BOLD_ITALIC.to_vec().into(),
    ];
    let _ = cx.text_system().add_fonts(fonts);
}

enum ViewMode {
    Welcome,
    Workspace,
}

struct KeelRoot {
    themes: Vec<KeelTheme>,
    index: usize,
    edit_color_index: usize,
    status: String,
    settings: SettingsStore,
    show_settings: bool,
    settings_filter: String,
    settings_selected: usize,
    mode: ViewMode,
    workspace: Option<Workspace>,
    recents: RecentWorkspaces,
    open_path_input: String,
    welcome_selected: usize,
    focus_handle: FocusHandle,
    layout: WorkspaceLayout,
    next_tab: usize,
    filetree: FileTree,
    selected_file: Option<PathBuf>,
    recent_files: Vec<PathBuf>,
    filetree_menu: Option<PathBuf>,
    panel_drag: Option<(f32, f32, bool)>,
    editor: EditorBuffer,
    editor_path: Option<PathBuf>,
    show_goto: bool,
    goto_query: String,
    goto_results: Vec<String>,
    goto_mode: GotoMode,
    goto_selected: usize,
    notifications: NotificationCenter,
    show_notifications: bool,
    notification_selected: usize,
    show_shortcuts: bool,
    image_path: Option<PathBuf>,
    image_zoom: f32,
    show_markdown_preview: bool,
    git_status: GitStatus,
    show_diff: bool,
    diff_lines: Vec<keel_diff::DiffLine>,
    diff_selected_hunk: usize,
    diff_side_by_side: bool,
    editor_scroll: usize,
    saved_text: String,
    pending_close_tab: bool,
    editor_crlf: bool,
    folded_lines: std::collections::HashSet<usize>,
    gutter_marks: Vec<char>,
    show_find: bool,
    find_query: String,
    find_replace_query: String,
    find_focus: usize,
    find_filter: String,
    find_results: Vec<keel_search::SearchHit>,
    find_selected: usize,
    find_case_sensitive: bool,
    find_regex: bool,
    show_run: bool,
    run_input: String,
    run_history: keel_run::RunHistory,
    run_history_idx: usize,
    run_manager: keel_run::RunManager,
    show_terminal: bool,
    terminals: Vec<keel_terminal::TerminalSession>,
    terminal_active: usize,
    viewport_size: (f32, f32),
    terminal_size: (u16, u16),
    terminal_scroll: usize,
    lsp: Option<keel_lsp::LspClient>,
    lsp_version: i32,
    lsp_hover: Option<String>,
    lsp_pending_hover: Option<i64>,
    lsp_pending_definition: Option<i64>,
    lsp_pending_completion: Option<i64>,
    lsp_completions: Vec<String>,
    lsp_completion_selected: usize,
    lsp_pending_format: Option<i64>,
    lsp_pending_references: Option<i64>,
    lsp_references: Vec<String>,
    lsp_pending_rename: Option<i64>,
    show_rename: bool,
    rename_input: String,
    lsp_pending_code_actions: Option<i64>,
    lsp_pending_symbols: Option<i64>,
    lsp_symbols: Vec<(String, usize, usize)>,
    lsp_code_actions: Vec<(String, Option<serde_json::Value>)>,
    lsp_code_action_selected: usize,
    show_lsp_code_actions: bool,
    show_lsp_completion: bool,
    show_lsp_hover: bool,
    show_history: bool,
    history_snapshots: Vec<keel_local_history::Snapshot>,
    history_selected: usize,
    show_editor_find: bool,
    editor_find_query: String,
    editor_find_matches: Vec<usize>,
    editor_find_index: usize,
    file_op: Option<(FileOpKind, String)>,
    show_editor_replace: bool,
    editor_replace_query: String,
    editor_find_focus_replace: bool,
    show_git_panel: bool,
    git_commit_msg: String,
    git_panel_selected: usize,
    git_panel_file_focus: bool,
    git_branch_mode: bool,
    git_branch_selected: usize,
    git_branches: Vec<String>,
    git_diff_patch: Option<String>,
    git_diff_path: Option<String>,
    git_diff_staged: bool,
    git_diff_hunk_offsets: Vec<(usize, usize)>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GotoMode {
    File,
    Action,
    Symbol,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FileOpKind {
    NewFile,
    NewDir,
    Rename,
    SaveAs,
}

impl KeelRoot {
    /// Periodically refresh the file tree so external filesystem changes appear.
    fn start_fs_poll(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(2))
                    .await;
                let alive = this
                    .update(cx, |root, cx| {
                        if root.workspace.is_some() {
                            let _ = root.filetree.refresh();
                            cx.notify();
                        }
                    })
                    .is_ok();
                if !alive {
                    break;
                }
            }
        })
        .detach();
    }

    fn active_terminal(&self) -> Option<&keel_terminal::TerminalSession> {
        self.terminals.get(self.terminal_active)
    }

    fn spawn_terminal(&mut self) -> usize {
        let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_string());
        let (cols, rows) = self.terminal_size;
        match keel_terminal::TerminalSession::spawn(&shell, rows, cols) {
            Ok(t) => {
                self.terminals.push(t);
                self.terminal_active = self.terminals.len() - 1;
                self.terminal_active
            }
            Err(e) => {
                self.status = format!("Terminal spawn failed: {e}");
                0
            }
        }
    }

    fn ensure_terminal(&mut self) {
        if self.terminals.is_empty() {
            self.spawn_terminal();
        }
    }

    fn restart_terminal(&mut self) {
        if self.terminal_active < self.terminals.len() {
            self.terminals.remove(self.terminal_active);
        }
        self.spawn_terminal();
        self.status = "Terminal restarted".into();
    }

    fn close_terminal(&mut self) {
        if self.terminals.is_empty() {
            return;
        }
        self.terminals.remove(self.terminal_active);
        if self.terminal_active >= self.terminals.len() && self.terminal_active > 0 {
            self.terminal_active = self.terminals.len().saturating_sub(1);
        }
        self.status = "Terminal session closed".into();
    }

    fn active_theme<'a>(&'a self, cx: &'a App) -> &'a KeelTheme {
        cx.global::<KeelTheme>()
    }

    fn apply_theme_by_name(&mut self, name: &str, cx: &mut Context<Self>) {
        if let Some((i, t)) = self
            .themes
            .iter()
            .enumerate()
            .find(|(_, t)| t.id == name)
            .map(|(i, t)| (i, t.clone()))
        {
            self.index = i;
            cx.set_global(t);
            cx.notify();
        }
    }

    fn cycle_theme(&mut self, cx: &mut Context<Self>) {
        self.index = (self.index + 1) % self.themes.len();
        let next = self.themes[self.index].clone();
        self.settings
            .set_user("theme", Value::from(next.id.clone()));
        let _ = self.settings.save_user();
        cx.set_global(next);
        if let Some(name) = self
            .settings
            .get("appearance.accent")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            && let Some(accent) = keel_theme::accent::AccentColor::all()
                .into_iter()
                .find(|a| a.name() == name)
        {
            self.apply_accent_palette(accent, cx);
        }
        self.status = format!("Switched to {}", self.active_theme(cx).file.meta.theme_name);
        cx.notify();
    }

    fn apply_accent_palette(
        &mut self,
        accent: keel_theme::accent::AccentColor,
        cx: &mut Context<Self>,
    ) {
        let mut current = cx.global::<KeelTheme>().clone();
        for (k, v) in accent.palette() {
            current.file.colors.insert(k, v.to_hex());
        }
        current.colors = keel_theme::resolve_theme_colors(&current.file);
        cx.set_global(current);
    }

    fn apply_accent(&mut self, accent: keel_theme::accent::AccentColor, cx: &mut Context<Self>) {
        self.apply_accent_palette(accent, cx);
        self.settings
            .set_user("appearance.accent", Value::from(accent.name()));
        let _ = self.settings.save_user();
        self.status = format!("accent = {}", accent.name());
        cx.notify();
    }

    fn apply_saved_accent(&mut self, cx: &mut Context<Self>) {
        if let Some(name) = self
            .settings
            .get("appearance.accent")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            && let Some(accent) = keel_theme::accent::AccentColor::all()
                .into_iter()
                .find(|a| a.name() == name)
        {
            self.apply_accent_palette(accent, cx);
        }
    }

    fn cycle_accent(&mut self, cx: &mut Context<Self>) {
        let all = keel_theme::accent::AccentColor::all();
        let cur = self
            .settings
            .get("appearance.accent")
            .and_then(|v| v.as_str())
            .unwrap_or("blue")
            .to_string();
        let idx = all.iter().position(|a| a.name() == cur).unwrap_or(0);
        let next = all[(idx + 1) % all.len()];
        self.apply_accent(next, cx);
    }

    fn cycle_background_color(&mut self, cx: &mut Context<Self>) {
        let palette = [
            "#1E1E1E", "#2D2A3E", "#1F3A2E", "#3A1F1F", "#FFFFFF", "#0B0D10",
        ];
        self.edit_color_index = (self.edit_color_index + 1) % palette.len();
        let chosen = palette[self.edit_color_index].to_string();

        let mut current = cx.global::<KeelTheme>().clone();
        current
            .file
            .colors
            .insert("background.primary".to_string(), chosen.clone());
        current.colors = keel_theme::resolve_theme_colors(&current.file);
        cx.set_global(current);
        self.status = format!("background.primary = {chosen}");
        cx.notify();
    }

    fn activate_find(&mut self, cx: &mut Context<Self>) {
        if let Some(hit) = self.find_results.get(self.find_selected).cloned() {
            self.open_file_in_editor(hit.path, cx);
            self.show_find = false;
        }
    }

    fn replace_find_hit(&mut self) {
        let Some(hit) = self.find_results.get(self.find_selected).cloned() else {
            return;
        };
        if self.find_regex {
            self.status = "Per-hit replace unavailable in regex mode".into();
            return;
        }
        let Ok(text) = std::fs::read_to_string(&hit.path) else {
            self.status = "Replace hit: read failed".into();
            return;
        };
        let li = hit.line.saturating_sub(1);
        let mut changed = false;
        let new_text = text
            .split('\n')
            .enumerate()
            .map(|(i, line)| {
                if i != li || changed {
                    return line.to_string();
                }
                let out = if self.find_case_sensitive {
                    line.replacen(&self.find_query, &self.find_replace_query, 1)
                } else {
                    match line.to_lowercase().find(&self.find_query.to_lowercase()) {
                        Some(pos) => {
                            let mut o = line.to_string();
                            o.replace_range(
                                pos..pos + self.find_query.len(),
                                &self.find_replace_query,
                            );
                            o
                        }
                        None => line.to_string(),
                    }
                };
                if out != line {
                    changed = true;
                }
                out
            })
            .collect::<Vec<_>>()
            .join("\n");
        if changed && std::fs::write(&hit.path, &new_text).is_ok() {
            if self.editor_path.as_ref() == Some(&hit.path) {
                self.editor.text = new_text;
                self.editor.cursor = self.editor.cursor.min(self.editor.text.len());
                self.editor.selection_anchor = None;
            }
            self.status = format!("Replaced 1 hit in {}", hit.path.display());
            self.refresh_find();
            self.refresh_git_status();
        } else {
            self.status = "Replace hit: no change".into();
        }
    }

    fn replace_all_in_path(&mut self) {
        if self.find_query.is_empty() || self.find_results.is_empty() {
            self.status = "Replace: no matches".into();
            return;
        }
        if self.find_regex {
            self.status = "Replace-all unavailable in regex mode".into();
            return;
        }
        let mut files: Vec<std::path::PathBuf> =
            self.find_results.iter().map(|h| h.path.clone()).collect();
        files.sort();
        files.dedup();
        let mut changed = 0usize;
        for path in files {
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let new_text = if self.find_case_sensitive {
                text.replace(&self.find_query, &self.find_replace_query)
            } else {
                let ql: Vec<char> = self.find_query.to_lowercase().chars().collect();
                let tl: Vec<char> = text.to_lowercase().chars().collect();
                let tc: Vec<char> = text.chars().collect();
                if ql.is_empty() {
                    continue;
                }
                let mut out = String::new();
                let mut i = 0usize;
                while i < tc.len() {
                    if i + ql.len() <= tl.len() && tl[i..i + ql.len()] == ql[..] {
                        out.push_str(&self.find_replace_query);
                        i += ql.len();
                    } else {
                        out.push(tc[i]);
                        i += 1;
                    }
                }
                out
            };
            if new_text != text && std::fs::write(&path, &new_text).is_ok() {
                changed += 1;
                if self.editor_path.as_ref() == Some(&path) {
                    self.editor.text = new_text;
                    self.editor.cursor = self.editor.cursor.min(self.editor.text.len());
                    self.editor.selection_anchor = None;
                }
            }
        }
        self.refresh_find();
        self.refresh_git_status();
        let _ = self.filetree.refresh();
        self.status = format!("Replaced in {changed} files");
    }
    fn refresh_find(&mut self) {
        self.find_results.clear();
        self.find_selected = 0;
        let Some(ws) = &self.workspace else {
            return;
        };
        if self.find_query.trim().is_empty() {
            return;
        }
        self.find_results = keel_search::search_in_path(
            &ws.root,
            &self.find_query,
            200,
            self.find_case_sensitive,
            self.find_regex,
            &self.find_filter,
        );
    }

    fn restart_lsp(&mut self) {
        self.lsp = None;
        self.lsp_hover = None;
        self.lsp_completions.clear();
        self.lsp_code_actions.clear();
        if let Some(path) = self.editor_path.clone() {
            self.ensure_lsp_for(&path);
            if let Some(lsp) = &self.lsp {
                let uri = format!("file://{}", path.display());
                let lang = path.extension().and_then(|e| e.to_str()).unwrap_or("text");
                let _ = lsp.did_open(&uri, lang, &self.editor.text);
            }
        }
        self.status = "LSP restarted".into();
    }

    fn ensure_lsp_for(&mut self, path: &std::path::Path) {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if ext != "rs" {
            return;
        }
        if self.lsp.is_some() {
            return;
        }
        let root_uri = self
            .workspace
            .as_ref()
            .map(|w| format!("file://{}", w.root.display()))
            .unwrap_or_else(|| "file:///".to_string());
        if let Ok(client) = keel_lsp::LspClient::spawn("rust-analyzer", &[]) {
            let _ = client.initialize(&root_uri);
            self.lsp = Some(client);
            self.status = "LSP: rust-analyzer started".to_string();
        }
    }

    fn execute_file_op(&mut self, cx: &mut Context<Self>) {
        let Some((kind, name)) = self.file_op.take() else {
            return;
        };
        let name = name.trim().to_string();
        if name.is_empty() {
            self.status = "File operation cancelled (empty name)".into();
            return;
        }
        let base = self
            .selected_file
            .clone()
            .or(self.editor_path.clone())
            .or_else(|| self.workspace.as_ref().map(|w| w.root.clone()));
        let Some(base) = base else {
            self.status = "No workspace".into();
            return;
        };
        let dir = if base.is_dir() {
            base
        } else {
            base.parent().map(|p| p.to_path_buf()).unwrap_or(base)
        };
        let target = match kind {
            FileOpKind::NewFile | FileOpKind::NewDir => dir.join(&name),
            FileOpKind::Rename => dir.join(&name),
            FileOpKind::SaveAs => {
                let p = std::path::PathBuf::from(&name);
                if p.is_absolute() { p } else { dir.join(&name) }
            }
        };
        let result = match kind {
            FileOpKind::NewFile => self.filetree.create_file(&target),
            FileOpKind::NewDir => self.filetree.create_dir(&target),
            FileOpKind::Rename => {
                let from = self
                    .selected_file
                    .clone()
                    .or(self.editor_path.clone())
                    .unwrap_or(target.clone());
                self.filetree.rename_path(&from, &target)
            }
            FileOpKind::SaveAs => {
                if let Some(parent) = target.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let out_text = if self.editor_crlf {
                    self.editor.text.replace('\n', "\r\n")
                } else {
                    self.editor.text.clone()
                };
                std::fs::write(&target, &out_text)
            }
        };
        match result {
            Ok(_) => {
                self.status = format!("File op ok: {}", target.display());
                self.notifications.push(Severity::Info, self.status.clone());
                if matches!(kind, FileOpKind::NewFile | FileOpKind::SaveAs) {
                    self.open_file_in_editor(target, cx);
                } else {
                    self.filetree.refresh().ok();
                    cx.notify();
                }
            }
            Err(e) => {
                self.status = format!("File op failed: {e}");
                self.notifications
                    .push(Severity::Error, self.status.clone());
                cx.notify();
            }
        }
    }
    fn activate_history(&mut self, cx: &mut Context<Self>) {
        if let Some(snap) = self.history_snapshots.get(self.history_selected).cloned()
            && let Ok(bytes) = std::fs::read(&snap.path)
        {
            let text = String::from_utf8_lossy(&bytes).to_string();
            self.editor = keel_editor::EditorBuffer::new(text);
            self.status = format!("Restored local history snapshot {}", snap.timestamp_ms);
            self.notifications
                .push(keel_notifications::Severity::Info, self.status.clone());
            self.show_history = false;
            self.refresh_diff();
            cx.notify();
        }
    }

    fn replace_all_matches(&mut self) {
        if self.editor_find_query.is_empty() {
            return;
        }
        let q = self.editor_find_query.clone();
        let r = self.editor_replace_query.clone();
        self.editor.text = self.editor.text.replace(&q, &r);
        self.editor.cursor = self.editor.cursor.min(self.editor.text.len());
        self.editor.selection_anchor = None;
        self.refresh_editor_find();
    }
    fn replace_current_match(&mut self) {
        if let Some(pos) = self
            .editor_find_matches
            .get(self.editor_find_index)
            .cloned()
        {
            let qlen = self.editor_find_query.len();
            if pos + qlen <= self.editor.text.len() {
                self.editor.cursor = pos + qlen;
                self.editor.selection_anchor = Some(pos);
                self.editor.insert(&self.editor_replace_query.clone());
                self.refresh_editor_find();
                self.jump_editor_find();
            }
        }
    }
    fn jump_editor_find(&mut self) {
        if let Some(&pos) = self.editor_find_matches.get(self.editor_find_index) {
            self.editor.cursor = pos.min(self.editor.text.len());
        }
    }
    fn refresh_editor_find(&mut self) {
        self.editor_find_matches.clear();
        self.editor_find_index = 0;
        if self.editor_find_query.is_empty() {
            return;
        }
        let text = self.editor.text.to_lowercase();
        let q = self.editor_find_query.to_lowercase();
        let mut start = 0;
        while let Some(pos) = text[start..].find(&q) {
            let abs = start + pos;
            self.editor_find_matches.push(abs);
            start = abs + q.len().max(1);
        }
    }

    fn save_layout(&self) {
        let _ = self.layout.save_to_file(layout_path());
        self.save_session();
    }

    fn save_session(&self) {
        let mut tabs = Vec::new();
        let mut active = None;
        if let Some(g) = self.layout.editor.first_group() {
            for t in &g.tabs {
                tabs.push(t.id.clone());
            }
            active = g.active_tab.clone();
        }
        let st = keel_layout::SessionState {
            workspace: self
                .workspace
                .as_ref()
                .map(|w| w.root.to_string_lossy().to_string()),
            tabs,
            active,
            cursor: self.editor.cursor,
            scroll: self.editor_scroll,
        };
        let _ = st.save_to_file(session_path());
    }

    fn restore_session(&mut self, cx: &mut Context<Self>) {
        let Ok(st) = keel_layout::SessionState::load_from_file(session_path()) else {
            return;
        };
        let current_ws = self
            .workspace
            .as_ref()
            .map(|w| w.root.to_string_lossy().to_string());
        if st.workspace != current_ws {
            return;
        }
        let mut restored_active = None;
        for tab in &st.tabs {
            let path = PathBuf::from(tab);
            if !path.exists() {
                continue;
            }
            self.open_file_in_editor(path, cx);
        }
        if let Some(active) = st.active
            && PathBuf::from(&active).exists()
        {
            restored_active = Some(PathBuf::from(active));
        }
        if let Some(path) = restored_active {
            self.open_file_in_editor(path, cx);
            self.editor.cursor = st.cursor.min(self.editor.text.len());
            self.editor_scroll = st.scroll;
            self.ensure_cursor_visible();
        }
    }
    fn refresh_history(&mut self) {
        self.history_snapshots.clear();
        self.history_selected = 0;
        let (Some(ws), Some(path)) = (&self.workspace, &self.editor_path) else {
            return;
        };
        let base = std::env::var_os("XDG_DATA_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/share"))
            })
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        if let Ok(snaps) = keel_local_history::list_snapshots(&base, &ws.root, path) {
            self.history_snapshots = snaps;
        }
    }
    fn toggle_fold(&mut self, fold: bool) {
        let text = self.editor.text.clone();
        let c = self.editor.cursor.min(text.len());
        let line = text[..c].matches('\n').count();
        let regions = keel_editor::fold_regions(&text);
        if let Some((start, _)) = regions
            .iter()
            .filter(|(s, e)| line >= *s && line <= *e)
            .min_by_key(|(s, _)| *s)
        {
            if fold {
                self.folded_lines.insert(*start);
            } else {
                self.folded_lines.remove(start);
            }
        }
    }

    fn ensure_cursor_visible(&mut self) {
        const VIEW: usize = 60;
        let (line, _) = self.cursor_line_col();
        let line = line as usize;
        if line < self.editor_scroll {
            self.editor_scroll = line;
        } else if line >= self.editor_scroll + VIEW {
            self.editor_scroll = line + 1 - VIEW;
        }
    }

    fn cursor_line_col(&self) -> (u32, u32) {
        let c = self.editor.cursor.min(self.editor.text.len());
        let mut line = 0u32;
        let mut col = 0u32;
        for (i, ch) in self.editor.text.char_indices() {
            if i >= c {
                break;
            }
            if ch == '\n' {
                line += 1;
                col = 0;
            } else {
                col += ch.len_utf16() as u32;
            }
        }
        (line, col)
    }

    fn request_lsp_hover(&mut self) {
        let Some(lsp) = &self.lsp else {
            self.status = "No LSP".into();
            return;
        };
        let Some(path) = &self.editor_path else {
            self.status = "No file for hover".into();
            return;
        };
        let uri = format!("file://{}", path.display());
        let (line, character) = self.cursor_line_col();
        match lsp.hover(&uri, line, character) {
            Ok(id) => {
                self.lsp_pending_hover = Some(id);
                self.status = "Hover requested".into();
            }
            Err(e) => self.status = format!("Hover failed: {e}"),
        }
    }

    fn poll_lsp_hover(&mut self) {
        let Some(id) = self.lsp_pending_hover else {
            return;
        };
        let Some(lsp) = &self.lsp else {
            return;
        };
        if let Some(resp) = lsp.take_response(id) {
            self.lsp_pending_hover = None;
            let text = resp
                .pointer("/result/contents/value")
                .and_then(|v| v.as_str())
                .or_else(|| resp.pointer("/result/contents").and_then(|v| v.as_str()))
                .or_else(|| {
                    resp.pointer("/result/contents").and_then(|v| {
                        v.get("kind")
                            .and_then(|_| v.get("value"))
                            .and_then(|x| x.as_str())
                    })
                })
                .unwrap_or("")
                .to_string();
            self.lsp_hover = if text.is_empty() {
                Some("(no hover)".into())
            } else {
                Some(text)
            };
        }
    }

    fn request_lsp_definition(&mut self) {
        let Some(lsp) = &self.lsp else {
            self.status = "No LSP".into();
            return;
        };
        let Some(path) = &self.editor_path else {
            self.status = "No file for definition".into();
            return;
        };
        let uri = format!("file://{}", path.display());
        let (line, character) = self.cursor_line_col();
        match lsp.definition(&uri, line, character) {
            Ok(id) => {
                self.lsp_pending_definition = Some(id);
                self.status = "Definition requested".into();
            }
            Err(e) => self.status = format!("Definition failed: {e}"),
        }
    }

    fn poll_lsp_definition(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.lsp_pending_definition else {
            return;
        };
        let Some(lsp) = &self.lsp else {
            return;
        };
        let Some(resp) = lsp.take_response(id) else {
            return;
        };
        self.lsp_pending_definition = None;
        let result = resp
            .get("result")
            .cloned()
            .unwrap_or(serde_json::Value::Null);
        let loc = if result.is_array() {
            result.as_array().and_then(|a| a.first()).cloned()
        } else if result.is_object() {
            Some(result)
        } else {
            None
        };
        let Some(loc) = loc else {
            self.status = "No definition".into();
            return;
        };
        let uri = loc
            .get("uri")
            .and_then(|v| v.as_str())
            .or_else(|| loc.pointer("/targetUri").and_then(|v| v.as_str()));
        let line = loc
            .pointer("/range/start/line")
            .and_then(|v| v.as_u64())
            .or_else(|| {
                loc.pointer("/targetSelectionRange/start/line")
                    .and_then(|v| v.as_u64())
            })
            .unwrap_or(0) as usize;
        let col = loc
            .pointer("/range/start/character")
            .and_then(|v| v.as_u64())
            .or_else(|| {
                loc.pointer("/targetSelectionRange/start/character")
                    .and_then(|v| v.as_u64())
            })
            .unwrap_or(0) as usize;
        let Some(uri) = uri else {
            self.status = "No definition location".into();
            return;
        };
        let path = std::path::PathBuf::from(uri.strip_prefix("file://").unwrap_or(uri));
        self.open_file_in_editor(path, cx);
        let mut off = 0usize;
        let mut cur_line = 0usize;
        let mut cur_col = 0usize;
        for ch in self.editor.text.chars() {
            if cur_line == line && cur_col == col {
                break;
            }
            off += ch.len_utf8();
            if ch == '\n' {
                cur_line += 1;
                cur_col = 0;
            } else {
                cur_col += 1;
            }
            if cur_line > line {
                break;
            }
        }
        self.editor.cursor = off.min(self.editor.text.len());
        self.editor.selection_anchor = None;
        self.status = "Jumped to definition".into();
    }

    fn request_lsp_completion(&mut self) {
        let Some(lsp) = &self.lsp else {
            self.status = "No LSP".into();
            return;
        };
        let Some(path) = &self.editor_path else {
            self.status = "No file for completion".into();
            return;
        };
        let uri = format!("file://{}", path.display());
        let (line, character) = self.cursor_line_col();
        match lsp.completion(&uri, line, character) {
            Ok(id) => {
                self.lsp_pending_completion = Some(id);
                self.status = "Completion requested".into();
            }
            Err(e) => self.status = format!("Completion failed: {e}"),
        }
    }

    fn poll_lsp_completion(&mut self) {
        let Some(id) = self.lsp_pending_completion else {
            return;
        };
        let Some(lsp) = &self.lsp else {
            return;
        };
        let Some(resp) = lsp.take_response(id) else {
            return;
        };
        self.lsp_pending_completion = None;
        let result = resp
            .get("result")
            .cloned()
            .unwrap_or(serde_json::Value::Null);
        let items = if let Some(arr) = result.as_array() {
            arr.clone()
        } else if let Some(arr) = result.get("items").and_then(|v| v.as_array()) {
            arr.clone()
        } else {
            Vec::new()
        };
        self.lsp_completions = items
            .iter()
            .filter_map(|it| {
                it.get("label")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
            })
            .take(50)
            .collect();
        if self.lsp_completions.is_empty() {
            self.lsp_completions.push("(no completions)".into());
        }
        self.lsp_completion_selected = 0;
        self.show_lsp_completion = true;
    }

    fn request_lsp_format(&mut self) {
        let Some(lsp) = &self.lsp else {
            self.status = "No LSP".into();
            return;
        };
        let Some(path) = &self.editor_path else {
            self.status = "No file for format".into();
            return;
        };
        let uri = format!("file://{}", path.display());
        match lsp.formatting(&uri, 2, true) {
            Ok(id) => {
                self.lsp_pending_format = Some(id);
                self.status = "Format requested".into();
            }
            Err(e) => self.status = format!("Format failed: {e}"),
        }
    }

    fn poll_lsp_format(&mut self) {
        let Some(id) = self.lsp_pending_format else {
            return;
        };
        let Some(lsp) = &self.lsp else {
            return;
        };
        let Some(resp) = lsp.take_response(id) else {
            return;
        };
        self.lsp_pending_format = None;
        let Some(edits) = resp.get("result").and_then(|v| v.as_array()) else {
            self.status = "Format: no edits".into();
            return;
        };
        // Convert line/character to byte offsets and apply from the end.
        let text = self.editor.text.clone();
        let mut byte_edits: Vec<(usize, usize, String)> = Vec::new();
        for e in edits {
            let start = e.pointer("/range/start").and_then(|v| {
                Some((
                    v.get("line")?.as_u64()? as usize,
                    v.get("character")?.as_u64()? as usize,
                ))
            });
            let end = e.pointer("/range/end").and_then(|v| {
                Some((
                    v.get("line")?.as_u64()? as usize,
                    v.get("character")?.as_u64()? as usize,
                ))
            });
            let new_text = e.get("newText").and_then(|v| v.as_str()).unwrap_or("");
            if let (Some((sl, sc)), Some((el, ec))) = (start, end) {
                byte_edits.push((
                    keel_editor::offset_at(&text, sl, sc),
                    keel_editor::offset_at(&text, el, ec),
                    new_text.to_string(),
                ));
            }
        }
        byte_edits.sort_by_key(|a| std::cmp::Reverse(a.0));
        let mut new_text = text;
        for (start, end, replacement) in byte_edits {
            if start <= end && end <= new_text.len() {
                new_text.replace_range(start..end, &replacement);
            }
        }
        let had_edits = self.editor.text != new_text;
        self.editor.text = new_text;
        self.editor.cursor = self.editor.cursor.min(self.editor.text.len());
        self.editor.selection_anchor = None;
        self.status = if had_edits {
            "Formatted".into()
        } else {
            "Format: no changes".into()
        };
    }

    fn request_lsp_references(&mut self) {
        let Some(lsp) = &self.lsp else {
            self.status = "No LSP".into();
            return;
        };
        let Some(path) = &self.editor_path else {
            self.status = "No file for references".into();
            return;
        };
        let uri = format!("file://{}", path.display());
        let (line, character) = self.cursor_line_col();
        match lsp.references(&uri, line, character, true) {
            Ok(id) => {
                self.lsp_pending_references = Some(id);
                self.status = "References requested".into();
            }
            Err(e) => self.status = format!("References failed: {e}"),
        }
    }

    fn poll_lsp_references(&mut self) {
        let Some(id) = self.lsp_pending_references else {
            return;
        };
        let Some(lsp) = &self.lsp else {
            return;
        };
        let Some(resp) = lsp.take_response(id) else {
            return;
        };
        self.lsp_pending_references = None;
        let arr = resp
            .get("result")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        self.lsp_references = arr
            .iter()
            .filter_map(|loc| {
                let uri = loc.get("uri")?.as_str()?;
                let line = loc.pointer("/range/start/line")?.as_u64()? + 1;
                Some(format!("{uri}:{line}"))
            })
            .take(100)
            .collect();
        if self.lsp_references.is_empty() {
            self.lsp_references.push("(no references)".into());
        }
        self.diff_lines = self
            .lsp_references
            .iter()
            .map(|t| keel_diff::DiffLine {
                kind: keel_diff::DiffKind::Context,
                text: t.clone(),
            })
            .collect();
        self.show_diff = true;
        if let Some(p) = self.layout.panels.iter_mut().find(|p| p.id == "bottom") {
            p.visible = true;
        }
        self.status = format!("References: {}", self.lsp_references.len());
    }

    fn apply_workspace_edit(&mut self, edit: &serde_json::Value) -> usize {
        use std::collections::BTreeMap;
        type RawEdit = (usize, usize, usize, usize, String);
        let mut raw: BTreeMap<String, Vec<RawEdit>> = BTreeMap::new();
        let mut push_edits = |uri: &str, arr: &Vec<serde_json::Value>| {
            let entry = raw.entry(uri.to_string()).or_default();
            for e in arr {
                let sl = e
                    .pointer("/range/start/line")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as usize;
                let sc = e
                    .pointer("/range/start/character")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as usize;
                let el = e
                    .pointer("/range/end/line")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as usize;
                let ec = e
                    .pointer("/range/end/character")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as usize;
                let t = e
                    .get("newText")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                entry.push((sl, sc, el, ec, t));
            }
        };
        if let Some(changes) = edit.get("changes").and_then(|v| v.as_object()) {
            for (uri, edits) in changes {
                if let Some(arr) = edits.as_array() {
                    push_edits(uri, arr);
                }
            }
        }
        if let Some(docs) = edit.get("documentChanges").and_then(|v| v.as_array()) {
            for d in docs {
                let Some(uri) = d.pointer("/textDocument/uri").and_then(|v| v.as_str()) else {
                    continue;
                };
                if let Some(arr) = d.get("edits").and_then(|v| v.as_array()) {
                    push_edits(uri, arr);
                }
            }
        }
        let mut count = 0usize;
        for (uri, edits) in raw {
            let path = std::path::PathBuf::from(uri.strip_prefix("file://").unwrap_or(&uri));
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let mut byte_edits: Vec<(usize, usize, String)> = edits
                .into_iter()
                .map(|(sl, sc, el, ec, t)| {
                    (
                        keel_editor::offset_at(&text, sl, sc),
                        keel_editor::offset_at(&text, el, ec),
                        t,
                    )
                })
                .collect();
            byte_edits.sort_by_key(|e| std::cmp::Reverse(e.0));
            let mut new_text = text;
            for (s0, e0, t) in byte_edits {
                if s0 <= e0 && e0 <= new_text.len() {
                    new_text.replace_range(s0..e0, &t);
                    count += 1;
                }
            }
            let _ = std::fs::write(&path, &new_text);
            if self.editor_path.as_ref() == Some(&path) {
                self.editor.text = new_text;
                self.editor.cursor = self.editor.cursor.min(self.editor.text.len());
                self.editor.selection_anchor = None;
            }
        }
        self.refresh_diff();
        count
    }

    fn request_lsp_rename(&mut self) {
        let Some(lsp) = &self.lsp else {
            self.status = "No LSP".into();
            return;
        };
        let Some(path) = &self.editor_path else {
            self.status = "No file for rename".into();
            return;
        };
        let uri = format!("file://{}", path.display());
        let (line, character) = self.cursor_line_col();
        let new_name = self.rename_input.clone();
        if new_name.trim().is_empty() {
            self.status = "Rename: empty name".into();
            return;
        }
        match lsp.rename(&uri, line, character, &new_name) {
            Ok(id) => {
                self.lsp_pending_rename = Some(id);
                self.status = "Rename requested".into();
            }
            Err(e) => self.status = format!("Rename failed: {e}"),
        }
    }

    fn poll_lsp_rename(&mut self) {
        let Some(id) = self.lsp_pending_rename else {
            return;
        };
        let Some(lsp) = &self.lsp else {
            return;
        };
        let Some(resp) = lsp.take_response(id) else {
            return;
        };
        self.lsp_pending_rename = None;
        if resp.get("error").is_some() {
            self.status = "Rename error from server".into();
            return;
        }
        let Some(result) = resp.get("result") else {
            self.status = "Rename: no edit".into();
            return;
        };
        if result.is_null() {
            self.status = "Rename: no edit".into();
            return;
        }
        let n = self.apply_workspace_edit(result);
        self.status = format!("Rename applied: {n} edits");
    }

    fn request_lsp_code_actions(&mut self) {
        let Some(lsp) = &self.lsp else {
            self.status = "No LSP".into();
            return;
        };
        let Some(path) = &self.editor_path else {
            self.status = "No file for code actions".into();
            return;
        };
        let uri = format!("file://{}", path.display());
        let (line, character) = self.cursor_line_col();
        let diags: Vec<serde_json::Value> = lsp
            .diagnostics
            .lock()
            .unwrap()
            .iter()
            .filter(|d| d.line == line)
            .map(|d| {
                serde_json::json!({
                    "range": {"start": {"line": d.line, "character": 0}, "end": {"line": d.line, "character": 0}},
                    "message": d.message,
                    "severity": d.severity
                })
            })
            .collect();
        match lsp.code_actions(&uri, line, character, serde_json::Value::Array(diags)) {
            Ok(id) => {
                self.lsp_pending_code_actions = Some(id);
                self.status = "Code actions requested".into();
            }
            Err(e) => self.status = format!("Code actions failed: {e}"),
        }
    }

    fn poll_lsp_code_actions(&mut self) {
        let Some(id) = self.lsp_pending_code_actions else {
            return;
        };
        let Some(lsp) = &self.lsp else {
            return;
        };
        let Some(resp) = lsp.take_response(id) else {
            return;
        };
        self.lsp_pending_code_actions = None;
        let arr = resp
            .get("result")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        self.lsp_code_actions = arr
            .iter()
            .filter_map(|a| {
                let title = a.get("title").and_then(|v| v.as_str())?.to_string();
                let edit = a.get("edit").cloned();
                Some((title, edit))
            })
            .collect();
        if self.lsp_code_actions.is_empty() {
            self.lsp_code_actions
                .push(("(no code actions)".into(), None));
        }
        self.lsp_code_action_selected = 0;
        self.show_lsp_code_actions = true;
    }

    fn request_lsp_symbols(&mut self) {
        let Some(lsp) = &self.lsp else {
            self.status = "No LSP".into();
            return;
        };
        let Some(path) = &self.editor_path else {
            self.status = "No file for symbols".into();
            return;
        };
        let uri = format!("file://{}", path.display());
        match lsp.document_symbols(&uri) {
            Ok(id) => self.lsp_pending_symbols = Some(id),
            Err(e) => self.status = format!("Symbols failed: {e}"),
        }
    }

    fn poll_lsp_symbols(&mut self) {
        let Some(id) = self.lsp_pending_symbols else {
            return;
        };
        let Some(lsp) = &self.lsp else {
            return;
        };
        let Some(resp) = lsp.take_response(id) else {
            return;
        };
        self.lsp_pending_symbols = None;
        let arr = resp
            .get("result")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        fn walk(v: &serde_json::Value, out: &mut Vec<(String, usize, usize)>) {
            if let Some(arr) = v.as_array() {
                for item in arr {
                    walk(item, out);
                }
                return;
            }
            let name = v.get("name").and_then(|n| n.as_str()).unwrap_or("");
            let range = v
                .get("selectionRange")
                .or_else(|| v.pointer("/location/range"));
            let line = range
                .and_then(|r| r.pointer("/start/line"))
                .and_then(|l| l.as_u64())
                .unwrap_or(0) as usize;
            let ch = range
                .and_then(|r| r.pointer("/start/character"))
                .and_then(|l| l.as_u64())
                .unwrap_or(0) as usize;
            if !name.is_empty() {
                out.push((name.to_string(), line, ch));
            }
            if let Some(children) = v.get("children") {
                walk(children, out);
            }
        }
        let mut out = Vec::new();
        walk(&serde_json::Value::Array(arr), &mut out);
        out.sort_by_key(|(_, l, _)| *l);
        self.lsp_symbols = out;
        if self.show_goto && matches!(self.goto_mode, GotoMode::Symbol) {
            self.refresh_goto_results();
            self.status = format!("Symbols: {}", self.lsp_symbols.len());
        }
    }

    fn open_git_diff(&mut self, path: &str, staged: bool) {
        let Some(root) = self.workspace.as_ref().map(|w| w.root.clone()) else {
            return;
        };
        let mut raw = keel_git::diff_file(&root, path, staged);
        if raw.is_empty() && !staged {
            raw = keel_git::diff_file(&root, path, false);
        }
        if raw.is_empty() {
            raw = std::fs::read_to_string(root.join(path))
                .unwrap_or_default()
                .lines()
                .map(|l| format!("+{l}"))
                .collect::<Vec<_>>()
                .join("\n");
        }
        let is_patch = raw.lines().any(|l| l.starts_with("@@"));
        self.diff_lines = raw
            .lines()
            .map(|line| {
                let kind = if line.starts_with('+') && !line.starts_with("+++") {
                    keel_diff::DiffKind::Add
                } else if line.starts_with('-') && !line.starts_with("---") {
                    keel_diff::DiffKind::Remove
                } else {
                    keel_diff::DiffKind::Context
                };
                keel_diff::DiffLine {
                    kind,
                    text: line.to_string(),
                }
            })
            .collect();
        self.git_diff_hunk_offsets.clear();
        if is_patch {
            let mut idx = 0usize;
            let mut start: Option<usize> = None;
            for line in raw.lines() {
                if line.starts_with("@@") {
                    if let Some(st) = start {
                        self.git_diff_hunk_offsets.push((st, idx));
                    }
                    start = Some(idx);
                }
                idx += 1;
            }
            if let Some(st) = start {
                self.git_diff_hunk_offsets.push((st, idx));
            }
        }
        self.git_diff_patch = if is_patch { Some(raw) } else { None };
        self.git_diff_path = Some(path.to_string());
        self.git_diff_staged = staged;
        self.diff_selected_hunk = 0;
        self.show_diff = true;
        self.show_git_panel = false;
        if let Some(p) = self.layout.panels.iter_mut().find(|p| p.id == "bottom") {
            p.visible = true;
        }
        self.status = format!("Diff: {path}");
    }

    fn stage_selected_hunk(&mut self, unstage: bool) {
        let Some(patch) = self.git_diff_patch.clone() else {
            self.status = "No git patch for this diff".into();
            return;
        };
        let Some(path) = self.git_diff_path.clone() else {
            return;
        };
        let Some(root) = self.workspace.as_ref().map(|w| w.root.clone()) else {
            return;
        };
        if patch.lines().count() != self.diff_lines.len() {
            self.status = "Diff changed; reopen the diff".into();
            return;
        }
        if unstage && !self.git_diff_staged {
            self.status = "Diff is unstaged".into();
            return;
        }
        if !unstage && self.git_diff_staged {
            self.status = "Diff is staged; press u to unstage".into();
            return;
        }
        let (header, hunks) = keel_git::split_patch(&patch);
        if hunks.is_empty() {
            self.status = "No hunks".into();
            return;
        }
        let sel = self.diff_selected_hunk.min(hunks.len() - 1);
        match keel_git::apply_patch(&root, &header, &hunks[sel], true, unstage) {
            Ok(()) => {
                self.refresh_git_status();
                self.open_git_diff(&path, self.git_diff_staged);
                self.status = if unstage {
                    "Unstaged hunk".into()
                } else {
                    "Staged hunk".into()
                };
            }
            Err(e) => self.status = format!("Hunk apply failed: {e}"),
        }
    }

    fn refresh_diff(&mut self) {
        self.diff_lines.clear();
        let Some(path) = self.editor_path.clone() else {
            return;
        };
        let Some(ws) = &self.workspace else {
            return;
        };
        let rel = path.strip_prefix(&ws.root).unwrap_or(&path);
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&ws.root)
            .args(["show", &format!("HEAD:{}", rel.to_string_lossy())])
            .output();
        let old = match out {
            Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).to_string(),
            _ => String::new(),
        };
        let new = self.editor.text.clone();
        self.diff_lines = keel_diff::diff_lines(&old, &new);
        let line_count = new.split('\n').count();
        self.gutter_marks = keel_diff::gutter_marks(&self.diff_lines, line_count);
    }
    fn refresh_git_status(&mut self) {
        if let Some(ws) = &self.workspace {
            self.git_status = keel_git::status(&ws.root);
        } else {
            self.git_status = GitStatus::default();
        }
        let n = self.git_status.entries.len();
        if n == 0 {
            self.git_panel_selected = 0;
        } else if self.git_panel_selected >= n {
            self.git_panel_selected = n - 1;
        }
    }

    fn save_active_file(&mut self, cx: &mut Context<Self>) {
        if let Some(path) = self.editor_path.clone() {
            let out_text = if self.editor_crlf {
                self.editor.text.replace('\n', "\r\n")
            } else {
                self.editor.text.clone()
            };
            match std::fs::write(&path, &out_text) {
                Ok(_) => {
                    self.saved_text = self.editor.text.clone();
                    self.pending_close_tab = false;
                    self.status = format!("Saved {}", path.display());
                    self.notifications.push(Severity::Info, self.status.clone());
                    self.refresh_git_status();
                    self.refresh_diff();
                    if let Some(lsp) = &self.lsp {
                        let uri = format!("file://{}", path.display());
                        self.lsp_version += 1;
                        let _ = lsp.did_change(&uri, self.lsp_version, &self.editor.text);
                        let _ = lsp.did_save(&uri, &self.editor.text);
                    }
                    if let Some(ws) = &self.workspace {
                        let base = std::env::var_os("XDG_DATA_HOME")
                            .map(std::path::PathBuf::from)
                            .or_else(|| {
                                std::env::var_os("HOME")
                                    .map(|h| std::path::PathBuf::from(h).join(".local/share"))
                            })
                            .unwrap_or_else(|| std::path::PathBuf::from("."));
                        let _ = keel_local_history::record_snapshot(
                            &base,
                            &ws.root,
                            &path,
                            self.editor.text.as_bytes(),
                        );
                    }
                }
                Err(e) => self.status = format!("Save failed: {e}"),
            }
        } else {
            self.save_theme(cx);
        }
        cx.notify();
    }
    fn save_theme(&mut self, cx: &mut Context<Self>) {
        let theme = cx.global::<KeelTheme>().clone();
        let path = edited_theme_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match serde_json::to_string_pretty(&theme.file) {
            Ok(json) => match std::fs::write(&path, json) {
                Ok(_) => self.status = format!("Saved to {}", path.display()),
                Err(e) => {
                    self.status = format!("Save failed: {e}");
                    self.notifications
                        .push(Severity::Error, self.status.clone());
                }
            },
            Err(e) => self.status = format!("Serialize failed: {e}"),
        }
        cx.notify();
    }

    fn open_workspace_path(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        match Workspace::open(&path) {
            Ok(ws) => {
                self.recents.add_or_touch(&ws);
                let _ = self.recents.save();
                self.status = format!("Opened workspace: {}", ws.name);
                if let Err(e) = self.filetree.set_root(&ws.root) {
                    self.status = format!("Opened workspace: {} (file tree error: {e})", ws.name);
                }
                self.workspace = Some(ws);
                self.mode = ViewMode::Workspace;
                self.refresh_git_status();
                self.run_history = keel_run::RunHistory::load(
                    self.workspace
                        .as_ref()
                        .unwrap()
                        .root
                        .join(".keel/run-history.txt"),
                );
                self.run_history_idx = self.run_history.commands.len();
                self.restore_session(cx);
            }
            Err(e) => {
                self.status = format!("Open failed: {e}");
                self.recents.refresh_availability();
            }
        }
        cx.notify();
    }

    fn remove_recent(&mut self, path: &str, cx: &mut Context<Self>) {
        self.recents.remove(path);
        let _ = self.recents.save();
        self.status = format!("Removed recent: {path}");
        cx.notify();
    }

    fn filtered_settings(&self) -> Vec<SettingEntry> {
        let f = self.settings_filter.to_lowercase();
        settings_catalog()
            .into_iter()
            .filter(|e| {
                f.is_empty()
                    || e.category.to_lowercase().contains(&f)
                    || e.key.to_lowercase().contains(&f)
            })
            .collect()
    }

    fn current_setting_value(&self, entry: &SettingEntry) -> String {
        match entry.kind {
            SettingKind::Theme => self
                .settings
                .get("theme")
                .and_then(|v| v.as_str())
                .unwrap_or("dark")
                .to_string(),
            SettingKind::FontSize => self
                .settings
                .get("editor.fontSize")
                .and_then(|v| v.as_i64())
                .unwrap_or(14)
                .to_string(),
            SettingKind::Accent => self
                .settings
                .get("appearance.accent")
                .and_then(|v| v.as_str())
                .unwrap_or("blue")
                .to_string(),
            SettingKind::Number(key) => self
                .settings
                .get(key)
                .and_then(|v| v.as_i64())
                .unwrap_or(2)
                .to_string(),
            SettingKind::Bool(key) => self
                .settings
                .get(key)
                .and_then(|v| v.as_bool())
                .unwrap_or(true)
                .to_string(),
        }
    }

    fn activate_selected_setting(&mut self, cx: &mut Context<Self>) {
        let entries = self.filtered_settings();
        let Some(entry) = entries.get(self.settings_selected).cloned() else {
            return;
        };
        match entry.kind {
            SettingKind::Theme => self.cycle_theme(cx),
            SettingKind::FontSize => {
                let cur = self
                    .settings
                    .get("editor.fontSize")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(14);
                let next = if cur >= 24 { 12 } else { cur + 1 };
                self.settings.set_user("editor.fontSize", Value::from(next));
                let _ = self.settings.save_user();
                self.status = format!("editor.fontSize = {next}");
                cx.notify();
            }
            SettingKind::Accent => self.cycle_accent(cx),
            SettingKind::Number(key) => {
                let cur = self.settings.get(key).and_then(|v| v.as_i64()).unwrap_or(2);
                let next = if cur >= 8 { 1 } else { cur + 1 };
                self.settings.set_user(key, Value::from(next));
                self.status = format!("{key} = {next}");
            }
            SettingKind::Bool(key) => {
                let cur = self
                    .settings
                    .get(key)
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true);
                let next = !cur;
                self.settings.set_user(key, Value::from(next));
                let _ = self.settings.save_user();
                self.status = format!("{key} = {next}");
                cx.notify();
            }
        }
    }

    fn on_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let key_char = event.keystroke.key_char.as_deref().unwrap_or("");

        if let Some((_, ref mut input)) = self.file_op {
            match key {
                "escape" => {
                    self.file_op = None;
                    self.status = "File op cancelled".into();
                }
                "enter" => {
                    self.execute_file_op(cx);
                    return;
                }
                "backspace" => {
                    input.pop();
                }
                _ => {
                    if key_char.len() == 1 {
                        let c = key_char.chars().next().unwrap();
                        if !c.is_control() {
                            input.push(c);
                        }
                    } else if key == "space" {
                        input.push(' ');
                    }
                }
            }
            cx.notify();
            return;
        }

        if self.show_goto {
            match key {
                "escape" => {
                    self.show_goto = false;
                    self.status = "Goto closed".into();
                }
                "up" => {
                    self.goto_selected = self.goto_selected.saturating_sub(1);
                }
                "down" => {
                    if !self.goto_results.is_empty() {
                        self.goto_selected =
                            (self.goto_selected + 1).min(self.goto_results.len() - 1);
                    }
                }
                "enter" => {
                    self.activate_goto(cx);
                    return;
                }
                "backspace" => {
                    self.goto_query.pop();
                    self.goto_selected = 0;
                    self.refresh_goto_results();
                }
                _ => {
                    if key_char.len() == 1 {
                        let c = key_char.chars().next().unwrap();
                        if !c.is_control() {
                            self.goto_query.push(c);
                            self.goto_selected = 0;
                            self.refresh_goto_results();
                        }
                    } else if key == "space" {
                        self.goto_query.push(' ');
                        self.goto_selected = 0;
                        self.refresh_goto_results();
                    }
                }
            }
            cx.notify();
            return;
        }

        if self.show_find {
            match key {
                "escape" => {
                    self.show_find = false;
                    self.find_focus = 0;
                    self.status = "Find closed".into();
                }
                "tab" => {
                    self.find_focus = (self.find_focus + 1) % 3;
                }
                "up" => {
                    self.find_selected = self.find_selected.saturating_sub(1);
                }
                "down" => {
                    if !self.find_results.is_empty() {
                        self.find_selected =
                            (self.find_selected + 1).min(self.find_results.len() - 1);
                    }
                }
                "enter" => {
                    if event.keystroke.modifiers.control {
                        self.replace_find_hit();
                    } else {
                        match self.find_focus {
                            1 => self.replace_all_in_path(),
                            2 => self.refresh_find(),
                            _ => {
                                self.activate_find(cx);
                                return;
                            }
                        }
                    }
                }
                "backspace" => match self.find_focus {
                    1 => {
                        self.find_replace_query.pop();
                    }
                    2 => {
                        self.find_filter.pop();
                        self.refresh_find();
                    }
                    _ => {
                        self.find_query.pop();
                        self.refresh_find();
                    }
                },
                _ => {
                    if event.keystroke.modifiers.alt && key.eq_ignore_ascii_case("c") {
                        self.find_case_sensitive = !self.find_case_sensitive;
                        self.refresh_find();
                    } else if event.keystroke.modifiers.alt && key.eq_ignore_ascii_case("x") {
                        self.find_regex = !self.find_regex;
                        self.refresh_find();
                    } else if event.keystroke.modifiers.alt && key.eq_ignore_ascii_case("r") {
                        self.replace_all_in_path();
                    } else {
                        let ch = if key_char.len() == 1 {
                            key_char.chars().next().filter(|c| !c.is_control())
                        } else if key == "space" {
                            Some(' ')
                        } else {
                            None
                        };
                        if let Some(c) = ch {
                            match self.find_focus {
                                1 => self.find_replace_query.push(c),
                                2 => {
                                    self.find_filter.push(c);
                                    self.refresh_find();
                                }
                                _ => {
                                    self.find_query.push(c);
                                    self.refresh_find();
                                }
                            }
                        }
                    }
                }
            }
            cx.notify();
            return;
        }

        if self.show_editor_find {
            match key {
                "escape" => {
                    self.show_editor_find = false;
                    self.show_editor_replace = false;
                    self.editor_find_focus_replace = false;
                    self.status = "Find closed".into();
                }
                "tab" => {
                    if self.show_editor_replace {
                        self.editor_find_focus_replace = !self.editor_find_focus_replace;
                    }
                }
                "enter" => {
                    if self.show_editor_replace && self.editor_find_focus_replace {
                        if event.keystroke.modifiers.shift {
                            self.replace_all_matches();
                        } else {
                            self.replace_current_match();
                        }
                    } else if !self.editor_find_matches.is_empty() {
                        self.editor_find_index =
                            (self.editor_find_index + 1) % self.editor_find_matches.len();
                        self.jump_editor_find();
                    }
                }
                "backspace" => {
                    if self.show_editor_replace && self.editor_find_focus_replace {
                        self.editor_replace_query.pop();
                    } else {
                        self.editor_find_query.pop();
                        self.refresh_editor_find();
                        self.jump_editor_find();
                    }
                }
                _ => {
                    if key_char.len() == 1 {
                        let c = key_char.chars().next().unwrap();
                        if !c.is_control() {
                            if self.show_editor_replace && self.editor_find_focus_replace {
                                self.editor_replace_query.push(c);
                            } else {
                                self.editor_find_query.push(c);
                                self.refresh_editor_find();
                                self.jump_editor_find();
                            }
                        }
                    } else if key == "space" {
                        if self.show_editor_replace && self.editor_find_focus_replace {
                            self.editor_replace_query.push(' ');
                        } else {
                            self.editor_find_query.push(' ');
                            self.refresh_editor_find();
                            self.jump_editor_find();
                        }
                    }
                }
            }
            cx.notify();
            return;
        }

        if self.show_rename {
            match key {
                "escape" => {
                    self.show_rename = false;
                    self.status = "Rename cancelled".into();
                }
                "enter" => {
                    self.show_rename = false;
                    self.request_lsp_rename();
                }
                "backspace" => {
                    self.rename_input.pop();
                }
                _ => {
                    if key_char.len() == 1 {
                        let c = key_char.chars().next().unwrap();
                        if !c.is_control() {
                            self.rename_input.push(c);
                        }
                    } else if key == "space" {
                        self.rename_input.push(' ');
                    }
                }
            }
            cx.notify();
            return;
        }

        if self.show_diff && !event.keystroke.modifiers.control && !event.keystroke.modifiers.alt {
            let hunk_count = if self.git_diff_hunk_offsets.is_empty() {
                keel_diff::hunks(&self.diff_lines).len()
            } else {
                self.git_diff_hunk_offsets.len()
            };
            match key {
                "escape" => {
                    self.show_diff = false;
                    self.git_diff_patch = None;
                    self.status = "Diff closed".into();
                    cx.notify();
                    return;
                }
                "n" | "down" => {
                    if hunk_count > 0 {
                        self.diff_selected_hunk = (self.diff_selected_hunk + 1).min(hunk_count - 1);
                    }
                    cx.notify();
                    return;
                }
                "p" | "up" => {
                    self.diff_selected_hunk = self.diff_selected_hunk.saturating_sub(1);
                    cx.notify();
                    return;
                }
                "v" => {
                    self.diff_side_by_side = !self.diff_side_by_side;
                    cx.notify();
                    return;
                }
                "s" => {
                    self.stage_selected_hunk(false);
                    cx.notify();
                    return;
                }
                "u" => {
                    self.stage_selected_hunk(true);
                    cx.notify();
                    return;
                }
                _ => {}
            }
        }

        if self.filetree_menu.is_some() && key == "escape" {
            self.filetree_menu = None;
            cx.notify();
            return;
        }

        if self.show_shortcuts && key == "escape" {
            self.show_shortcuts = false;
            cx.notify();
            return;
        }

        if self.show_notifications {
            let all = self.notifications.all().to_vec();
            match key {
                "escape" => self.show_notifications = false,
                "up" => self.notification_selected = self.notification_selected.saturating_sub(1),
                "down" => {
                    if !all.is_empty() {
                        self.notification_selected =
                            (self.notification_selected + 1).min(all.len() - 1);
                    }
                }
                "enter" => {
                    if let Some(n) = all.get(self.notification_selected) {
                        self.notifications.dismiss(n.id);
                    }
                }
                _ => {}
            }
            cx.notify();
            return;
        }

        if self.show_history {
            match key {
                "escape" => {
                    self.show_history = false;
                    self.status = "History closed".into();
                }
                "up" => {
                    self.history_selected = self.history_selected.saturating_sub(1);
                }
                "down" => {
                    if !self.history_snapshots.is_empty() {
                        self.history_selected =
                            (self.history_selected + 1).min(self.history_snapshots.len() - 1);
                    }
                }
                "enter" => {
                    self.activate_history(cx);
                    return;
                }
                "d" => {
                    if let Some(snap) = self.history_snapshots.get(self.history_selected).cloned() {
                        let old = std::fs::read_to_string(&snap.path).unwrap_or_default();
                        let new = self.editor.text.clone();
                        self.diff_lines = keel_diff::diff_lines(&old, &new);
                        self.show_diff = true;
                        self.show_history = false;
                        if let Some(p) = self.layout.panels.iter_mut().find(|p| p.id == "bottom") {
                            p.visible = true;
                        }
                        self.status = format!("History diff vs snapshot {}", snap.timestamp_ms);
                    }
                }
                _ => {}
            }
            cx.notify();
            return;
        }
        if self.show_lsp_hover && key == "escape" {
            if let (Some(id), Some(lsp)) = (self.lsp_pending_hover, &self.lsp) {
                lsp.cancel(id);
            }
            self.show_lsp_hover = false;
            self.lsp_hover = None;
            self.lsp_pending_hover = None;
            self.status = "Hover closed".into();
            cx.notify();
            return;
        }
        if self.show_lsp_code_actions {
            match key {
                "escape" => {
                    if let (Some(id), Some(lsp)) = (self.lsp_pending_code_actions, &self.lsp) {
                        lsp.cancel(id);
                    }
                    self.show_lsp_code_actions = false;
                    self.lsp_code_actions.clear();
                    self.status = "Code actions closed".into();
                }
                "up" => {
                    self.lsp_code_action_selected = self.lsp_code_action_selected.saturating_sub(1);
                }
                "down" => {
                    if !self.lsp_code_actions.is_empty() {
                        self.lsp_code_action_selected = (self.lsp_code_action_selected + 1)
                            .min(self.lsp_code_actions.len() - 1);
                    }
                }
                "enter" => {
                    if let Some((_, Some(edit))) = self
                        .lsp_code_actions
                        .get(self.lsp_code_action_selected)
                        .cloned()
                    {
                        let n = self.apply_workspace_edit(&edit);
                        self.status = format!("Code action applied: {n} edits");
                    } else {
                        self.status = "Code action has no edit".into();
                    }
                    self.show_lsp_code_actions = false;
                    self.lsp_code_actions.clear();
                }
                _ => {}
            }
            cx.notify();
            return;
        }

        if self.show_lsp_completion {
            match key {
                "escape" => {
                    if let (Some(id), Some(lsp)) = (self.lsp_pending_completion, &self.lsp) {
                        lsp.cancel(id);
                    }
                    self.show_lsp_completion = false;
                    self.lsp_completions.clear();
                    self.lsp_pending_completion = None;
                    self.status = "Completion closed".into();
                }
                "up" => {
                    self.lsp_completion_selected = self.lsp_completion_selected.saturating_sub(1);
                }
                "down" => {
                    if !self.lsp_completions.is_empty() {
                        self.lsp_completion_selected =
                            (self.lsp_completion_selected + 1).min(self.lsp_completions.len() - 1);
                    }
                }
                "enter" => {
                    if let Some(item) = self
                        .lsp_completions
                        .get(self.lsp_completion_selected)
                        .cloned()
                    {
                        if item != "(no completions)" {
                            self.editor.insert(&item);
                        }
                        self.show_lsp_completion = false;
                        self.lsp_completions.clear();
                        self.lsp_completion_selected = 0;
                        self.status = "Completion applied".into();
                    }
                }
                _ => {}
            }
            cx.notify();
            return;
        }

        if self.show_terminal {
            match key {
                "escape" => {
                    self.show_terminal = false;
                    self.status = "Terminal closed".into();
                }
                "pageup" => {
                    if event.keystroke.modifiers.shift {
                        self.terminal_scroll += 10;
                    } else if !self.terminals.is_empty() {
                        self.terminal_active = if self.terminal_active == 0 {
                            self.terminals.len() - 1
                        } else {
                            self.terminal_active - 1
                        };
                    }
                }
                "pagedown" => {
                    if event.keystroke.modifiers.shift {
                        self.terminal_scroll = self.terminal_scroll.saturating_sub(10);
                    } else if !self.terminals.is_empty() {
                        self.terminal_active = (self.terminal_active + 1) % self.terminals.len();
                    }
                }
                "enter" => {
                    self.terminal_scroll = 0;
                    let alive = self
                        .active_terminal()
                        .map(|t| t.is_alive())
                        .unwrap_or(false);
                    if !alive {
                        self.restart_terminal();
                    } else if let Some(t) = self.active_terminal() {
                        t.write_input(b"\n");
                    }
                }
                "backspace" => {
                    if let Some(t) = self.active_terminal() {
                        t.write_input(&[0x7f]);
                    }
                }
                "tab" => {
                    if let Some(t) = self.active_terminal() {
                        t.write_input(b"\t");
                    }
                }
                "space" => {
                    if let Some(t) = self.active_terminal() {
                        t.write_input(b" ");
                    }
                }
                _ => {
                    self.terminal_scroll = 0;
                    if event.keystroke.modifiers.control
                        && event.keystroke.modifiers.shift
                        && key.eq_ignore_ascii_case("n")
                    {
                        self.spawn_terminal();
                    } else if event.keystroke.modifiers.control
                        && event.keystroke.modifiers.shift
                        && key.eq_ignore_ascii_case("w")
                    {
                        self.close_terminal();
                    } else if event.keystroke.modifiers.control && key.eq_ignore_ascii_case("l") {
                        if let Some(t) = self.active_terminal() {
                            t.clear();
                            t.write_input(&[0x0c]);
                        }
                    } else if event.keystroke.modifiers.control
                        && event.keystroke.modifiers.shift
                        && key.eq_ignore_ascii_case("v")
                    {
                        if let Some(item) = cx.read_from_clipboard()
                            && let Some(text) = item.text()
                            && let Some(t) = self.active_terminal()
                        {
                            t.write_input(text.as_bytes());
                        }
                    } else if event.keystroke.modifiers.control && key.len() == 1 {
                        let b = key.as_bytes()[0];
                        if b.is_ascii_lowercase()
                            && let Some(t) = self.active_terminal()
                        {
                            t.write_input(&[b - b'a' + 1]);
                        }
                    } else if key_char.len() == 1 {
                        let c = key_char.chars().next().unwrap();
                        if !c.is_control()
                            && let Some(t) = self.active_terminal()
                        {
                            t.write_input(c.to_string().as_bytes());
                        }
                    }
                }
            }
            cx.notify();
            return;
        }

        if self.show_git_panel {
            let git_entries: Vec<keel_git::GitStatusEntry> = self.git_status.entries.clone();
            if self.git_branch_mode {
                match key {
                    "escape" => self.git_branch_mode = false,
                    "up" => self.git_branch_selected = self.git_branch_selected.saturating_sub(1),
                    "down" => {
                        if !self.git_branches.is_empty() {
                            self.git_branch_selected =
                                (self.git_branch_selected + 1).min(self.git_branches.len() - 1);
                        }
                    }
                    "enter" => {
                        if let (Some(root), Some(br)) = (
                            self.workspace.as_ref().map(|w| w.root.clone()),
                            self.git_branches.get(self.git_branch_selected).cloned(),
                        ) {
                            match keel_git::checkout(&root, &br) {
                                Ok(()) => {
                                    self.refresh_git_status();
                                    self.git_branch_mode = false;
                                    self.status = format!("Checked out {br}");
                                    let _ = self.filetree.refresh();
                                }
                                Err(e) => self.status = format!("Checkout failed: {e}"),
                            }
                        }
                    }
                    _ => {}
                }
                cx.notify();
                return;
            }
            match key {
                "escape" => {
                    self.show_git_panel = false;
                    self.git_panel_file_focus = false;
                    self.status = "Git panel closed".into();
                }
                "tab" => {
                    self.git_panel_file_focus = !self.git_panel_file_focus;
                }
                "up" => {
                    if self.git_panel_file_focus {
                        self.git_panel_selected = self.git_panel_selected.saturating_sub(1);
                    }
                }
                "down" => {
                    if self.git_panel_file_focus && !git_entries.is_empty() {
                        self.git_panel_selected =
                            (self.git_panel_selected + 1).min(git_entries.len() - 1);
                    }
                }
                "enter" => {
                    if self.git_panel_file_focus {
                        if let (Some(ws), Some(entry)) =
                            (&self.workspace, git_entries.get(self.git_panel_selected))
                        {
                            let is_staged = entry.x != ' ' && entry.x != '?';
                            let res = if is_staged {
                                keel_git::unstage(&ws.root, &entry.path)
                            } else {
                                keel_git::stage(&ws.root, &entry.path)
                            };
                            match res {
                                Ok(()) => {
                                    self.refresh_git_status();
                                    let n = self.git_status.entries.len();
                                    if n == 0 {
                                        self.git_panel_selected = 0;
                                    } else if self.git_panel_selected >= n {
                                        self.git_panel_selected = n - 1;
                                    }
                                    self.status = if is_staged {
                                        "Unstaged file".into()
                                    } else {
                                        "Staged file".into()
                                    };
                                }
                                Err(e) => self.status = format!("Git stage failed: {e}"),
                            }
                        }
                    } else if let Some(root) = self.workspace.as_ref().map(|w| w.root.clone()) {
                        let msg = self.git_commit_msg.trim().to_string();
                        if !msg.is_empty() {
                            let staged = self
                                .git_status
                                .entries
                                .iter()
                                .any(|e| e.x != ' ' && e.x != '?');
                            if !staged {
                                let _ = keel_git::stage_all(&root);
                                self.refresh_git_status();
                            }
                            let c = std::process::Command::new("git")
                                .arg("-C")
                                .arg(&root)
                                .args(["commit", "-m", &msg])
                                .output();
                            match c {
                                Ok(o) if o.status.success() => {
                                    self.status = "Git commit ok".into();
                                    self.git_commit_msg.clear();
                                    self.refresh_git_status();
                                }
                                Ok(o) => {
                                    self.status = format!(
                                        "Git commit failed: {}",
                                        String::from_utf8_lossy(&o.stderr)
                                            .lines()
                                            .next()
                                            .unwrap_or("")
                                    );
                                }
                                Err(e) => {
                                    self.status = format!("Git commit failed: {e}");
                                }
                            }
                        }
                    }
                }
                "backspace" => {
                    if !self.git_panel_file_focus {
                        self.git_commit_msg.pop();
                    }
                }
                _ => {
                    if self.git_panel_file_focus {
                        if key.eq_ignore_ascii_case("s")
                            && let (Some(ws), Some(entry)) =
                                (&self.workspace, git_entries.get(self.git_panel_selected))
                        {
                            if let Err(e) = keel_git::stage(&ws.root, &entry.path) {
                                self.status = format!("Stage failed: {e}");
                            } else {
                                self.refresh_git_status();
                                self.status = "Staged file".into();
                            }
                        } else if key.eq_ignore_ascii_case("u")
                            && let (Some(ws), Some(entry)) =
                                (&self.workspace, git_entries.get(self.git_panel_selected))
                        {
                            if let Err(e) = keel_git::unstage(&ws.root, &entry.path) {
                                self.status = format!("Unstage failed: {e}");
                            } else {
                                self.refresh_git_status();
                                self.status = "Unstaged file".into();
                            }
                        } else if key.eq_ignore_ascii_case("a")
                            && let Some(ws) = &self.workspace
                        {
                            if let Err(e) = keel_git::stage_all(&ws.root) {
                                self.status = format!("Stage all failed: {e}");
                            } else {
                                self.refresh_git_status();
                                self.status = "Staged all".into();
                            }
                        } else if key.eq_ignore_ascii_case("d")
                            && let Some(entry) = git_entries.get(self.git_panel_selected).cloned()
                        {
                            let staged = entry.x != ' ' && entry.x != '?';
                            self.open_git_diff(&entry.path, staged);
                        } else if key.eq_ignore_ascii_case("o")
                            && let (Some(ws), Some(entry)) =
                                (&self.workspace, git_entries.get(self.git_panel_selected))
                        {
                            let path = ws.root.join(&entry.path);
                            self.open_file_in_editor(path, cx);
                            return;
                        } else if key.eq_ignore_ascii_case("r") {
                            self.refresh_git_status();
                            self.status = "Git status refreshed".into();
                        } else if (key == "1" || key == "2")
                            && let (Some(root), Some(entry)) = (
                                self.workspace.as_ref().map(|w| w.root.clone()),
                                git_entries.get(self.git_panel_selected).cloned(),
                            )
                        {
                            let res = if key == "1" {
                                keel_git::accept_ours(&root, &entry.path)
                            } else {
                                keel_git::accept_theirs(&root, &entry.path)
                            };
                            match res {
                                Ok(()) => {
                                    self.refresh_git_status();
                                    self.status = "Conflict resolved".into();
                                    let path = root.join(&entry.path);
                                    if self.editor_path.as_ref() == Some(&path) {
                                        self.open_file_in_editor(path, cx);
                                        return;
                                    }
                                }
                                Err(e) => self.status = format!("Resolve failed: {e}"),
                            }
                        } else if key.eq_ignore_ascii_case("l")
                            && let Some(ws) = &self.workspace
                        {
                            let lines = keel_git::log_head(&ws.root, 30);
                            self.diff_lines = lines
                                .into_iter()
                                .map(|t| keel_diff::DiffLine {
                                    kind: keel_diff::DiffKind::Context,
                                    text: t,
                                })
                                .collect();
                            self.show_diff = true;
                            self.show_git_panel = false;
                            if let Some(p) =
                                self.layout.panels.iter_mut().find(|p| p.id == "bottom")
                            {
                                p.visible = true;
                            }
                            self.status = "Git log".into();
                        } else if key.eq_ignore_ascii_case("b")
                            && let Some(ws) = &self.workspace
                        {
                            if event.keystroke.modifiers.shift
                                && let Some(entry) = git_entries.get(self.git_panel_selected)
                            {
                                let lines = keel_git::blame_file(&ws.root, &entry.path, 120);
                                self.diff_lines = lines
                                    .into_iter()
                                    .map(|t| keel_diff::DiffLine {
                                        kind: keel_diff::DiffKind::Context,
                                        text: t,
                                    })
                                    .collect();
                                self.show_diff = true;
                                self.show_git_panel = false;
                                if let Some(p) =
                                    self.layout.panels.iter_mut().find(|p| p.id == "bottom")
                                {
                                    p.visible = true;
                                }
                                self.status = "Git blame".into();
                            } else {
                                self.git_branches = keel_git::branches(&ws.root);
                                self.git_branch_selected = self
                                    .git_branches
                                    .iter()
                                    .position(|b| {
                                        Some(b.as_str()) == self.git_status.branch.as_deref()
                                    })
                                    .unwrap_or(0);
                                self.git_branch_mode = true;
                                self.status = "Branches: Enter checkout, Esc cancel".into();
                            }
                        }
                    } else if key_char.len() == 1 {
                        let c = key_char.chars().next().unwrap();
                        if !c.is_control() {
                            self.git_commit_msg.push(c);
                        }
                    } else if key == "space" {
                        self.git_commit_msg.push(' ');
                    }
                }
            }
            cx.notify();
            return;
        }

        if self.show_run {
            match key {
                "escape" => {
                    self.show_run = false;
                    self.status = "Run closed".into();
                }
                "enter" => {
                    let cmd = self.run_input.clone();
                    let cwd = self.workspace.as_ref().map(|w| w.root.clone());
                    if !cmd.trim().is_empty() {
                        self.run_history.remember(&cmd);
                        if let Some(root) = self.workspace.as_ref().map(|w| w.root.clone()) {
                            let _ = self.run_history.save(root.join(".keel/run-history.txt"));
                        }
                        self.run_history_idx = self.run_history.commands.len();
                    }
                    self.run_manager.start("sh", &["-c".to_string(), cmd], cwd);
                    self.status = "Run started".into();
                }
                "up" => {
                    if let Some(cmd) = self.run_history.prev(&mut self.run_history_idx) {
                        self.run_input = cmd;
                    }
                }
                "down" => {
                    if let Some(cmd) = self.run_history.next(&mut self.run_history_idx) {
                        self.run_input = cmd;
                    }
                }
                "backspace" => {
                    self.run_input.pop();
                }
                _ => {
                    if event.keystroke.modifiers.control && key.eq_ignore_ascii_case("c") {
                        self.run_manager.stop();
                        self.status = "Run stopped".into();
                    } else if key_char.len() == 1 {
                        let c = key_char.chars().next().unwrap();
                        if !c.is_control() {
                            self.run_input.push(c);
                        }
                    } else if key == "space" {
                        self.run_input.push(' ');
                    }
                }
            }
            cx.notify();
            return;
        }

        if self.show_settings {
            match key {
                "escape" => {
                    self.show_settings = false;
                    self.status = "Settings closed".to_string();
                }
                "up" => {
                    self.settings_selected = self.settings_selected.saturating_sub(1);
                }
                "down" => {
                    let len = self.filtered_settings().len();
                    if len > 0 {
                        self.settings_selected = (self.settings_selected + 1).min(len - 1);
                    }
                }
                "enter" => self.activate_selected_setting(cx),
                "backspace" => {
                    self.settings_filter.pop();
                    self.settings_selected = 0;
                }
                _ => {
                    if key_char.len() == 1 {
                        let c = key_char.chars().next().unwrap();
                        if c.is_alphanumeric() || c == '.' || c == '_' || c == ' ' {
                            self.settings_filter.push(c);
                            self.settings_selected = 0;
                        }
                    }
                }
            }
            cx.notify();
            return;
        }

        if matches!(self.mode, ViewMode::Welcome) {
            match key {
                "enter" => {
                    let p = self.open_path_input.trim().to_string();
                    if !p.is_empty() {
                        self.open_workspace_path(PathBuf::from(p), cx);
                    } else if let Some(r) = self.recents.entries().get(self.welcome_selected) {
                        if !r.unavailable {
                            let path = PathBuf::from(r.path.clone());
                            self.open_workspace_path(path, cx);
                        } else {
                            self.status = "Recent path unavailable".to_string();
                            cx.notify();
                        }
                    }
                }
                "up" => {
                    self.welcome_selected = self.welcome_selected.saturating_sub(1);
                    cx.notify();
                }
                "down" => {
                    let n = self.recents.entries().len();
                    if n > 0 {
                        self.welcome_selected = (self.welcome_selected + 1).min(n - 1);
                    }
                    cx.notify();
                }
                "backspace" => {
                    self.open_path_input.pop();
                    cx.notify();
                }
                "escape" => {
                    self.open_path_input.clear();
                    cx.notify();
                }
                _ => {
                    if key == "," {
                        self.show_settings = true;
                        self.settings_filter.clear();
                        self.settings_selected = 0;
                        self.status = "Settings opened".to_string();
                        cx.notify();
                    } else if key_char.len() == 1 {
                        let c = key_char.chars().next().unwrap();
                        if !c.is_control() {
                            self.open_path_input.push(c);
                            cx.notify();
                        }
                    } else if key == "space" {
                        self.open_path_input.push(' ');
                        cx.notify();
                    }
                }
            }
            return;
        }

        let ctrl = event.keystroke.modifiers.control;
        let alt = event.keystroke.modifiers.alt;
        let shift = event.keystroke.modifiers.shift;
        if ctrl && shift && key.eq_ignore_ascii_case("d") {
            self.show_diff = !self.show_diff;
            self.refresh_diff();
            cx.notify();
            return;
        }
        if ctrl && shift && key.eq_ignore_ascii_case("f") {
            self.show_find = !self.show_find;
            if self.show_find {
                self.refresh_find();
            }
            cx.notify();
            return;
        }
        if ctrl && shift && key.eq_ignore_ascii_case("r") {
            self.show_run = !self.show_run;
            cx.notify();
            return;
        }
        if ctrl && shift && key.eq_ignore_ascii_case("t") {
            self.show_terminal = !self.show_terminal;
            if self.show_terminal {
                self.ensure_terminal();
            }
            cx.notify();
            return;
        }
        if key == "f8" {
            self.show_notifications = !self.show_notifications;
            cx.notify();
            return;
        }
        if key == "f1" {
            self.show_shortcuts = !self.show_shortcuts;
            cx.notify();
            return;
        }
        if ctrl && shift && key.eq_ignore_ascii_case("g") {
            self.show_git_panel = !self.show_git_panel;
            cx.notify();
            return;
        }
        if ctrl && shift && key.eq_ignore_ascii_case("h") {
            self.show_history = !self.show_history;
            if self.show_history {
                self.refresh_history();
            }
            cx.notify();
            return;
        }
        if ctrl && shift && key.eq_ignore_ascii_case("m") {
            self.show_markdown_preview = !self.show_markdown_preview;
            cx.notify();
            return;
        }
        if ctrl
            && !shift
            && key.eq_ignore_ascii_case("f")
            && !self.show_find
            && !self.show_goto
            && !self.show_settings
            && !self.show_history
            && !self.show_run
            && !self.show_terminal
        {
            self.show_editor_find = !self.show_editor_find;
            if !self.show_editor_find {
                self.show_editor_replace = false;
                self.editor_find_focus_replace = false;
            }
            self.refresh_editor_find();
            cx.notify();
            return;
        }
        if ctrl && key.eq_ignore_ascii_case("s") {
            self.save_active_file(cx);
            return;
        }
        if self.image_path.is_some() {
            match key {
                "equal" | "plus" => {
                    self.image_zoom = (self.image_zoom * 1.25).min(8.0);
                    cx.notify();
                    return;
                }
                "minus" => {
                    self.image_zoom = (self.image_zoom / 1.25).max(0.1);
                    cx.notify();
                    return;
                }
                "0" => {
                    self.image_zoom = 1.0;
                    cx.notify();
                    return;
                }
                _ => {}
            }
        }
        if alt && shift && (key == "left" || key == "right") {
            if let Some(g) = self.layout.editor.first_group_mut()
                && let Some(active) = g.active_tab.clone()
            {
                let delta = if key == "left" { -1 } else { 1 };
                if g.move_tab(&active, delta) {
                    self.save_layout();
                }
            }
            cx.notify();
            return;
        }
        if ctrl && shift && (key == "[" || key == "{") {
            self.toggle_fold(true);
            cx.notify();
            return;
        }
        if ctrl && shift && (key == "]" || key == "}") {
            self.toggle_fold(false);
            cx.notify();
            return;
        }
        if ctrl && shift && key.eq_ignore_ascii_case("k") {
            self.editor.delete_line();
            cx.notify();
            return;
        }
        if alt && shift && key.eq_ignore_ascii_case("down") {
            self.editor.duplicate_line();
            cx.notify();
            return;
        }
        if ctrl && shift && key.eq_ignore_ascii_case("up") {
            self.editor.move_line_up();
            cx.notify();
            return;
        }
        if ctrl && shift && key.eq_ignore_ascii_case("down") {
            self.editor.move_line_down();
            cx.notify();
            return;
        }
        if ctrl && key.eq_ignore_ascii_case("j") {
            self.editor.join_lines();
            cx.notify();
            return;
        }
        if event.keystroke.modifiers.alt && key.eq_ignore_ascii_case("up") {
            self.editor.add_cursor_above();
            cx.notify();
            return;
        }
        if event.keystroke.modifiers.alt && key.eq_ignore_ascii_case("down") {
            self.editor.add_cursor_below();
            cx.notify();
            return;
        }
        if key == "escape" && !self.editor.extra_cursors.is_empty() {
            self.editor.clear_extra_cursors();
            cx.notify();
            return;
        }
        if event.keystroke.modifiers.alt && key.eq_ignore_ascii_case("h") {
            self.request_lsp_hover();
            self.show_lsp_hover = true;
            if let Some(p) = self.layout.panels.iter_mut().find(|p| p.id == "bottom") {
                p.visible = true;
            }
            cx.notify();
            return;
        }
        if event.keystroke.modifiers.alt && key.eq_ignore_ascii_case("d") {
            self.request_lsp_definition();
            cx.notify();
            return;
        }
        if ctrl && event.keystroke.modifiers.alt && key.eq_ignore_ascii_case("l") {
            self.request_lsp_format();
            cx.notify();
            return;
        }
        if event.keystroke.modifiers.alt && shift && key.eq_ignore_ascii_case("f") {
            self.request_lsp_references();
            cx.notify();
            return;
        }
        if key == "f2" {
            self.show_rename = true;
            self.rename_input.clear();
            self.status = "Rename: type new name, Enter apply, Esc cancel".into();
            cx.notify();
            return;
        }
        if event.keystroke.modifiers.alt && key == "enter" {
            self.request_lsp_code_actions();
            cx.notify();
            return;
        }
        if ctrl && key == "space" {
            self.request_lsp_completion();
            if let Some(p) = self.layout.panels.iter_mut().find(|p| p.id == "bottom") {
                p.visible = true;
            }
            cx.notify();
            return;
        }
        if ctrl && key.eq_ignore_ascii_case("z") {
            self.editor.undo();
            cx.notify();
            return;
        }
        if ctrl && key.eq_ignore_ascii_case("y") {
            self.editor.redo();
            cx.notify();
            return;
        }
        if ctrl && key.eq_ignore_ascii_case("l") {
            self.layout.toggle_panel("left");
            self.save_layout();
            self.status = "Toggled left panel".into();
            cx.notify();
            return;
        }
        if ctrl && key.eq_ignore_ascii_case("r") {
            self.layout.toggle_panel("right");
            self.save_layout();
            self.status = "Toggled right panel".into();
            cx.notify();
            return;
        }
        if ctrl && key.eq_ignore_ascii_case("b") {
            self.layout.toggle_panel("bottom");
            self.save_layout();
            self.status = "Toggled bottom panel".into();
            cx.notify();
            return;
        }
        if ctrl && key.eq_ignore_ascii_case("g") && !event.keystroke.modifiers.shift {
            self.open_goto(GotoMode::File, cx);
            self.goto_query = ":".to_string();
            self.refresh_goto_results();
            cx.notify();
            return;
        }
        if ctrl && shift && key.eq_ignore_ascii_case("o") {
            self.request_lsp_symbols();
            self.open_goto(GotoMode::Symbol, cx);
            return;
        }
        if ctrl && key.eq_ignore_ascii_case("p") {
            if event.keystroke.modifiers.shift {
                self.open_goto(GotoMode::Action, cx);
            } else {
                self.open_goto(GotoMode::File, cx);
            }
            return;
        }
        if ctrl && key.eq_ignore_ascii_case("n") {
            let id = format!("tab-{}", self.next_tab);
            self.next_tab += 1;
            if let Some(g) = self.layout.editor.first_group_mut() {
                g.open_tab(Tab {
                    id: id.clone(),
                    title: id.clone(),
                });
            }
            self.status = "Opened tab".into();
            cx.notify();
            return;
        }
        if ctrl && key.eq_ignore_ascii_case("w") {
            let dirty = self.editor.text != self.saved_text;
            if dirty && !self.pending_close_tab {
                self.pending_close_tab = true;
                self.status = "Unsaved changes: Ctrl+W again to discard, Ctrl+S to save".into();
            } else {
                self.pending_close_tab = false;
                if let Some(g) = self.layout.editor.first_group_mut()
                    && let Some(active) = g.active_tab.clone()
                {
                    self.layout.editor.close_tab(&active);
                    self.save_layout();
                    self.status = "Closed tab".into();
                }
            }
            cx.notify();
            return;
        }
        if ctrl && key == "tab" {
            if let Some(g) = self.layout.editor.first_group_mut()
                && !g.tabs.is_empty()
            {
                let cur = g.active_tab.clone();
                let idx = cur
                    .as_ref()
                    .and_then(|id| g.tabs.iter().position(|t| &t.id == id))
                    .unwrap_or(0);
                let next = if event.keystroke.modifiers.shift {
                    if idx == 0 { g.tabs.len() - 1 } else { idx - 1 }
                } else {
                    (idx + 1) % g.tabs.len()
                };
                let next_id = g.tabs[next].id.clone();
                g.activate_tab(&next_id);
                if let Some(tab) = g.tabs.iter().find(|t| t.id == next_id) {
                    let p = PathBuf::from(&tab.id);
                    if p.exists() {
                        self.open_file_in_editor(p, cx);
                        return;
                    }
                }
            }
            cx.notify();
            return;
        }
        if ctrl && key == "," {
            self.show_settings = true;
            self.settings_filter.clear();
            self.settings_selected = 0;
            self.status = "Settings opened".into();
            cx.notify();
            return;
        }
        if ctrl && key.eq_ignore_ascii_case("w") {
            self.mode = ViewMode::Welcome;
            self.status = "Welcome screen".into();
            cx.notify();
            return;
        }
        if alt && key.eq_ignore_ascii_case("t") {
            self.cycle_theme(cx);
            return;
        }
        if alt && key.eq_ignore_ascii_case("c") {
            self.cycle_background_color(cx);
            return;
        }
        if alt && key.eq_ignore_ascii_case("a") {
            self.cycle_accent(cx);
            return;
        }

        let shift = event.keystroke.modifiers.shift;
        if ctrl && key.eq_ignore_ascii_case("a") {
            self.editor.selection_anchor = Some(0);
            self.editor.cursor = self.editor.text.len();
            cx.notify();
            return;
        }
        if ctrl && key.eq_ignore_ascii_case("c") {
            if let Some(range) = self.editor.selection_range() {
                let text = self.editor.text[range].to_string();
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
            }
            cx.notify();
            return;
        }
        if ctrl && key.eq_ignore_ascii_case("x") {
            if let Some(range) = self.editor.selection_range() {
                let text = self.editor.text[range.clone()].to_string();
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
                self.editor.insert("");
            }
            cx.notify();
            return;
        }
        if ctrl && key.eq_ignore_ascii_case("v") {
            if let Some(item) = cx.read_from_clipboard()
                && let Some(text) = item.text()
            {
                self.editor.insert(&text);
            }
            cx.notify();
            return;
        }
        if ctrl && (key == "/" || key_char == "/") {
            let c = self.editor.cursor.min(self.editor.text.len());
            let line_start = self.editor.text[..c]
                .rfind('\n')
                .map(|i| i + 1)
                .unwrap_or(0);
            let line_end = self.editor.text[c..]
                .find('\n')
                .map(|i| c + i)
                .unwrap_or(self.editor.text.len());
            let line = self.editor.text[line_start..line_end].to_string();
            let ext = self
                .editor_path
                .as_ref()
                .and_then(|p| p.extension().and_then(|e| e.to_str()))
                .unwrap_or("");
            let comment = match ext {
                "py" | "sh" | "toml" | "rb" | "yaml" | "yml" => "# ",
                _ => "// ",
            };
            let saved = self.editor.cursor;
            if line.trim_start().starts_with(comment.trim()) {
                // uncomment
                if let Some(pos) = line.find(comment.trim()) {
                    let remove_len = if line[pos..].starts_with(comment) {
                        comment.len()
                    } else {
                        comment.trim().len()
                    };
                    self.editor.selection_anchor = Some(line_start + pos);
                    self.editor.cursor = line_start + pos + remove_len;
                    self.editor.insert("");
                    self.editor.cursor = saved.saturating_sub(remove_len).max(line_start);
                }
            } else {
                self.editor.selection_anchor = None;
                self.editor.cursor = line_start;
                self.editor.insert(comment);
                self.editor.cursor = saved + comment.len();
            }
            cx.notify();
            return;
        }
        match key {
            "backspace" => {
                if ctrl {
                    let left = keel_editor::word_left(&self.editor.text, self.editor.cursor);
                    self.editor.selection_anchor = Some(left);
                    self.editor.insert("");
                } else {
                    self.editor.backspace_multi();
                }
            }
            "delete" => {
                if ctrl {
                    let right = keel_editor::word_right(&self.editor.text, self.editor.cursor);
                    self.editor.selection_anchor = Some(right);
                    self.editor.insert("");
                } else {
                    self.editor.delete();
                }
            }
            "enter" => {
                if self.editor.extra_cursors.is_empty() {
                    self.editor.newline_auto_indent();
                } else {
                    self.editor.insert_multi("\n");
                }
            }
            "left" => {
                if shift && self.editor.selection_anchor.is_none() {
                    self.editor.selection_anchor = Some(self.editor.cursor);
                }
                self.editor.cursor = if ctrl {
                    keel_editor::word_left(&self.editor.text, self.editor.cursor)
                } else {
                    prev_boundary(&self.editor.text, self.editor.cursor)
                };
                if !shift {
                    self.editor.selection_anchor = None;
                }
            }
            "right" => {
                if shift && self.editor.selection_anchor.is_none() {
                    self.editor.selection_anchor = Some(self.editor.cursor);
                }
                self.editor.cursor = if ctrl {
                    keel_editor::word_right(&self.editor.text, self.editor.cursor)
                } else {
                    next_boundary(&self.editor.text, self.editor.cursor)
                };
                if !shift {
                    self.editor.selection_anchor = None;
                }
            }
            "pageup" => {
                self.editor_scroll = self.editor_scroll.saturating_sub(50);
            }
            "pagedown" => {
                self.editor_scroll = self.editor_scroll.saturating_add(50);
            }
            "home" => {
                if shift && self.editor.selection_anchor.is_none() {
                    self.editor.selection_anchor = Some(self.editor.cursor);
                }
                let c = self.editor.cursor.min(self.editor.text.len());
                let line_start = self.editor.text[..c]
                    .rfind('\n')
                    .map(|i| i + 1)
                    .unwrap_or(0);
                self.editor.cursor = line_start;
                if !shift {
                    self.editor.selection_anchor = None;
                }
            }
            "end" => {
                if shift && self.editor.selection_anchor.is_none() {
                    self.editor.selection_anchor = Some(self.editor.cursor);
                }
                let c = self.editor.cursor.min(self.editor.text.len());
                let line_end = self.editor.text[c..]
                    .find('\n')
                    .map(|i| c + i)
                    .unwrap_or(self.editor.text.len());
                self.editor.cursor = line_end;
                if !shift {
                    self.editor.selection_anchor = None;
                }
            }
            "up" | "down" => {
                if shift && self.editor.selection_anchor.is_none() {
                    self.editor.selection_anchor = Some(self.editor.cursor);
                }
                let text = &self.editor.text;
                let c = self.editor.cursor.min(text.len());
                let line_start = text[..c].rfind('\n').map(|i| i + 1).unwrap_or(0);
                let col = text[line_start..c].chars().count();
                if key == "up" {
                    if line_start > 0 {
                        let prev_end = line_start - 1;
                        let prev_start = text[..prev_end].rfind('\n').map(|i| i + 1).unwrap_or(0);
                        let prev_line = &text[prev_start..prev_end];
                        let mut off = prev_start;
                        for (new_col, ch) in prev_line.chars().enumerate() {
                            if new_col == col {
                                break;
                            }
                            off += ch.len_utf8();
                        }
                        self.editor.cursor = off;
                    }
                } else {
                    let line_end = text[c..].find('\n').map(|i| c + i).unwrap_or(text.len());
                    if line_end < text.len() {
                        let next_start = line_end + 1;
                        let next_end = text[next_start..]
                            .find('\n')
                            .map(|i| next_start + i)
                            .unwrap_or(text.len());
                        let next_line = &text[next_start..next_end];
                        let mut off = next_start;
                        for (new_col, ch) in next_line.chars().enumerate() {
                            if new_col == col {
                                break;
                            }
                            off += ch.len_utf8();
                        }
                        self.editor.cursor = off;
                    }
                }
                if !shift {
                    self.editor.selection_anchor = None;
                }
            }
            "space" => self.editor.insert(" "),
            "tab" => {
                let tab_size = self
                    .settings
                    .get("editor.tabSize")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(2)
                    .clamp(1, 8) as usize;
                let indent = " ".repeat(tab_size);
                let c = self.editor.cursor.min(self.editor.text.len());
                let line_start = self.editor.text[..c]
                    .rfind('\n')
                    .map(|i| i + 1)
                    .unwrap_or(0);
                let saved = self.editor.cursor;
                if shift {
                    let line = &self.editor.text[line_start..];
                    let remove = line
                        .chars()
                        .take(tab_size)
                        .take_while(|ch| *ch == ' ')
                        .count();
                    if remove > 0 {
                        self.editor.selection_anchor = Some(line_start);
                        self.editor.cursor = line_start + remove;
                        self.editor.insert("");
                        self.editor.cursor = saved.saturating_sub(remove).max(line_start);
                    }
                } else {
                    self.editor.selection_anchor = None;
                    self.editor.cursor = line_start;
                    self.editor.insert(&indent);
                    self.editor.cursor = saved + tab_size;
                }
            }
            _ => {
                if !ctrl && !alt && key_char.len() == 1 {
                    let c = key_char.chars().next().unwrap();
                    if !c.is_control() {
                        if self.editor.extra_cursors.is_empty() {
                            self.editor.type_char(c);
                        } else {
                            let mut buf = [0u8; 4];
                            let str_c = c.encode_utf8(&mut buf).to_string();
                            self.editor.insert_multi(&str_c);
                        }
                    }
                } else {
                    return;
                }
            }
        }
        cx.notify();
    }

    fn open_goto(&mut self, mode: GotoMode, cx: &mut Context<Self>) {
        self.show_goto = true;
        self.goto_mode = mode;
        self.goto_query.clear();
        self.goto_selected = 0;
        self.refresh_goto_results();
        self.status = match mode {
            GotoMode::File => "Go to file".into(),
            GotoMode::Action => "Go to action".into(),
            GotoMode::Symbol => "Go to symbol".into(),
        };
        cx.notify();
    }

    fn refresh_goto_results(&mut self) {
        let q = self.goto_query.to_lowercase();
        let mut results = Vec::new();
        match self.goto_mode {
            GotoMode::File => {
                let line_q = q.trim_start_matches(':');
                if !line_q.is_empty() && line_q.chars().all(|c| c.is_ascii_digit()) {
                    results.push(format!("line:{line_q}"));
                }
                let mut scored: Vec<(i32, String)> = Vec::new();
                if q.is_empty() {
                    for r in &self.recent_files {
                        scored.push((1000, r.to_string_lossy().to_string()));
                    }
                }
                if let Some(ws) = &self.workspace {
                    let mut files = Vec::new();
                    collect_files(&ws.root, &mut files, 0);
                    for f in files {
                        let rel = f
                            .strip_prefix(&ws.root)
                            .unwrap_or(&f)
                            .to_string_lossy()
                            .to_string();
                        if let Some(score) = keel_search::fuzzy_match(&q, &rel) {
                            scored.push((score, rel));
                        }
                    }
                }
                scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.len().cmp(&b.1.len())));
                let mut seen = std::collections::HashSet::new();
                for (_, rel) in scored {
                    if seen.insert(rel.clone()) {
                        results.push(rel);
                    }
                    if results.len() >= 50 {
                        break;
                    }
                }
            }
            GotoMode::Symbol => {
                for (name, line, _) in &self.lsp_symbols {
                    let entry = format!("{name}:{}:{}", line + 1, 0);
                    if keel_search::fuzzy_match(&q, name).is_some() {
                        results.push(entry);
                    }
                }
            }
            GotoMode::Action => {
                for cmd in [
                    "keel:new-file",
                    "keel:new-folder",
                    "keel:delete-selected",
                    "keel:rename-selected",
                    "keel:delete-line",
                    "keel:duplicate-line",
                    "keel:refresh-filetree",
                    "keel:lsp-restart",
                    "keel:toggle-left-panel",
                    "keel:toggle-bottom-panel",
                    "keel:open-settings",
                    "keel:find",
                    "keel:find-in-path",
                    "keel:git-panel",
                    "keel:terminal",
                    "keel:run",
                    "keel:history",
                    "keel:notifications",
                    "keel:markdown-preview",
                    "keel:diff",
                    "keel:save",
                    "keel:undo",
                    "keel:redo",
                ] {
                    if q.is_empty() || cmd.contains(&q) {
                        results.push(cmd.to_string());
                    }
                }
                for id in keel_actions::load_reference_action_ids().lines() {
                    let id = id.trim();
                    if id.is_empty() {
                        continue;
                    }
                    if q.is_empty() || id.to_lowercase().contains(&q) {
                        results.push(id.to_string());
                    }
                    if results.len() >= 50 {
                        break;
                    }
                }
            }
        }
        self.goto_results = results;
        if self.goto_selected >= self.goto_results.len() {
            self.goto_selected = 0;
        }
    }

    fn activate_goto(&mut self, cx: &mut Context<Self>) {
        let Some(sel) = self.goto_results.get(self.goto_selected).cloned() else {
            return;
        };
        match self.goto_mode {
            GotoMode::File => {
                if let Some(n) = sel
                    .strip_prefix("line:")
                    .and_then(|n| n.parse::<usize>().ok())
                {
                    let mut off = 0usize;
                    let mut target = 0usize;
                    for (i, line) in self.editor.text.split('\n').enumerate() {
                        if i + 1 == n {
                            target = off;
                            break;
                        }
                        off += line.len() + 1;
                        target = off.min(self.editor.text.len());
                    }
                    self.editor.cursor = target.min(self.editor.text.len());
                    self.editor.selection_anchor = None;
                    self.show_goto = false;
                    cx.notify();
                    return;
                }
                if let Some(ws) = &self.workspace {
                    let path = ws.root.join(&sel);
                    self.show_goto = false;
                    self.open_file_in_editor(path, cx);
                    return;
                }
            }
            GotoMode::Symbol => {
                let mut parts = sel.rsplitn(3, ':');
                let _char = parts
                    .next()
                    .and_then(|c| c.parse::<usize>().ok())
                    .unwrap_or(0);
                let line = parts
                    .next()
                    .and_then(|l| l.parse::<usize>().ok())
                    .unwrap_or(1);
                let off = keel_editor::offset_at(&self.editor.text, line.saturating_sub(1), 0);
                self.editor.cursor = off.min(self.editor.text.len());
                self.editor.selection_anchor = None;
                self.show_goto = false;
                cx.notify();
                return;
            }
            GotoMode::Action => {
                self.show_goto = false;
                match sel.as_str() {
                    "keel:new-file" => {
                        self.file_op = Some((FileOpKind::NewFile, String::new()));
                        self.status = "New file: type name, Enter create, Esc cancel".into();
                    }
                    "keel:new-folder" => {
                        self.file_op = Some((FileOpKind::NewDir, String::new()));
                        self.status = "New folder: type name, Enter create, Esc cancel".into();
                    }
                    "keel:rename-selected" => {
                        let name = self
                            .selected_file
                            .as_ref()
                            .or(self.editor_path.as_ref())
                            .and_then(|p| p.file_name())
                            .and_then(|s| s.to_str())
                            .unwrap_or("")
                            .to_string();
                        self.file_op = Some((FileOpKind::Rename, name));
                        self.status = "Rename: edit name, Enter apply, Esc cancel".into();
                    }
                    "keel:delete-line" => {
                        self.editor.delete_line();
                    }
                    "keel:duplicate-line" => {
                        self.editor.duplicate_line();
                    }
                    "keel:refresh-filetree" => {
                        let _ = self.filetree.refresh();
                        self.status = "File tree refreshed".into();
                    }
                    "keel:lsp-restart" => {
                        self.restart_lsp();
                    }
                    "keel:toggle-left-panel" => {
                        self.layout.toggle_panel("left");
                        self.save_layout();
                    }
                    "keel:toggle-bottom-panel" => {
                        self.layout.toggle_panel("bottom");
                        self.save_layout();
                    }
                    "keel:open-settings" => {
                        self.show_settings = true;
                        self.settings_filter.clear();
                        self.settings_selected = 0;
                    }
                    "keel:find" => {
                        self.show_editor_find = true;
                        self.refresh_editor_find();
                    }
                    "keel:find-in-path" => {
                        self.show_find = !self.show_find;
                        if self.show_find {
                            self.refresh_find();
                        }
                    }
                    "keel:git-panel" => {
                        self.show_git_panel = !self.show_git_panel;
                    }
                    "keel:terminal" => {
                        self.show_terminal = !self.show_terminal;
                        if self.show_terminal {
                            self.ensure_terminal();
                        }
                    }
                    "keel:run" => {
                        self.show_run = !self.show_run;
                    }
                    "keel:history" => {
                        self.show_history = !self.show_history;
                        if self.show_history {
                            self.refresh_history();
                        }
                    }
                    "keel:notifications" => {
                        self.show_notifications = !self.show_notifications;
                    }
                    "keel:markdown-preview" => {
                        self.show_markdown_preview = !self.show_markdown_preview;
                    }
                    "keel:diff" => {
                        self.show_diff = !self.show_diff;
                        self.refresh_diff();
                    }
                    "keel:save" => {
                        self.save_active_file(cx);
                    }
                    "keel:undo" => {
                        self.editor.undo();
                    }
                    "keel:redo" => {
                        self.editor.redo();
                    }
                    "keel:delete-selected" => {
                        if let Some(path) = self.selected_file.clone().or(self.editor_path.clone())
                        {
                            match self.filetree.delete_path(&path) {
                                Ok(_) => {
                                    self.status = format!("Deleted {}", path.display());
                                    self.notifications.push(Severity::Info, self.status.clone());
                                    if self.editor_path.as_ref() == Some(&path) {
                                        self.editor = keel_editor::EditorBuffer::new(String::new());
                                        self.editor_path = None;
                                        self.image_path = None;
                                    }
                                }
                                Err(e) => {
                                    self.status = format!("Delete failed: {e}");
                                    self.notifications
                                        .push(Severity::Error, self.status.clone());
                                }
                            }
                        }
                    }
                    "save-file" => {
                        self.save_active_file(cx);
                        return;
                    }
                    "save-file-as" => {
                        self.file_op = Some((
                            FileOpKind::SaveAs,
                            self.editor_path
                                .as_ref()
                                .map(|p| p.to_string_lossy().to_string())
                                .unwrap_or_default(),
                        ));
                        self.status = "Save as: edit path, Enter save".into();
                        cx.notify();
                        return;
                    }
                    "save-all" => {
                        self.save_active_file(cx);
                        return;
                    }
                    "open-settings" => {
                        self.show_settings = true;
                        self.settings_filter.clear();
                        self.settings_selected = 0;
                        cx.notify();
                        return;
                    }
                    "toggle-left-panel" => {
                        self.layout.toggle_panel("left");
                        self.save_layout();
                        cx.notify();
                        return;
                    }
                    "toggle-right-panel" => {
                        self.layout.toggle_panel("right");
                        self.save_layout();
                        cx.notify();
                        return;
                    }
                    "toggle-bottom-panel" => {
                        self.layout.toggle_panel("bottom");
                        self.save_layout();
                        cx.notify();
                        return;
                    }
                    "terminal/toggle" => {
                        self.show_terminal = !self.show_terminal;
                        if self.show_terminal {
                            self.ensure_terminal();
                        }
                        cx.notify();
                        return;
                    }
                    "find" => {
                        self.show_editor_find = true;
                        self.refresh_editor_find();
                        cx.notify();
                        return;
                    }
                    "find-in-path" => {
                        self.show_find = !self.show_find;
                        if self.show_find {
                            self.refresh_find();
                        }
                        cx.notify();
                        return;
                    }
                    _ => {
                        self.status = format!("Action: {sel} (not bound)");
                    }
                }
            }
        }
        cx.notify();
    }

    fn render_goto_panel(&self, panel_bg: Rgba) -> impl IntoElement {
        let mut panel = div()
            .mt(px(12.0))
            .p(px(12.0))
            .bg(rgb(((panel_bg.r as u32) << 16)
                | ((panel_bg.g as u32) << 8)
                | panel_bg.b as u32))
            .flex()
            .flex_col()
            .gap_1();
        let mode = match self.goto_mode {
            GotoMode::File => "Files",
            GotoMode::Action => "Actions",
            GotoMode::Symbol => "Symbols",
        };
        panel = panel.child(format!(
            "Go to {mode} (Esc close, Enter open, type to filter)"
        ));
        panel = panel.child(format!("Query: {}", self.goto_query));
        let start = self.goto_selected.saturating_sub(5);
        let end = (start + 25).min(self.goto_results.len());
        if start > 0 {
            panel = panel.child(format!("  ... {} more above", start));
        }
        for (i, r) in self.goto_results.iter().enumerate().take(end).skip(start) {
            let prefix = if i == self.goto_selected { "> " } else { "  " };
            panel = panel.child(format!("{prefix}{r}"));
        }
        if end < self.goto_results.len() {
            panel = panel.child(format!(
                "  ... {} more below",
                self.goto_results.len() - end
            ));
        }
        if self.goto_results.is_empty() {
            panel = panel.child("  (no results)");
        }
        panel
    }

    fn render_find_panel(&self, panel_bg: Rgba) -> impl IntoElement {
        let mut panel = div()
            .mt(px(12.0))
            .p(px(12.0))
            .bg(rgb(((panel_bg.r as u32) << 16)
                | ((panel_bg.g as u32) << 8)
                | panel_bg.b as u32))
            .flex()
            .flex_col()
            .gap_1();
        let case = if self.find_case_sensitive {
            "on"
        } else {
            "off"
        };
        let regex = if self.find_regex { "on" } else { "off" };
        panel = panel.child(format!(
            "Find in Path (Esc close, Tab switch, Enter open/replace/filter, Ctrl+Enter replace hit, Alt+C case:{case}, Alt+X regex:{regex}, Alt+R replace-all)"
        ));
        let marker = |i: usize| if self.find_focus == i { ">" } else { " " };
        panel = panel.child(format!("{} Query: {}", marker(0), self.find_query));
        panel = panel.child(format!(
            "{} Replace: {}",
            marker(1),
            self.find_replace_query
        ));
        panel = panel.child(format!(
            "{} Filter (e.g. *.rs): {}",
            marker(2),
            self.find_filter
        ));
        let fstart = self.find_selected.saturating_sub(5);
        let fend = (fstart + 25).min(self.find_results.len());
        for (i, h) in self.find_results.iter().enumerate().take(fend).skip(fstart) {
            let prefix = if i == self.find_selected { "> " } else { "  " };
            let p = h
                .path
                .strip_prefix(
                    self.workspace
                        .as_ref()
                        .map(|w| w.root.as_path())
                        .unwrap_or(std::path::Path::new("")),
                )
                .unwrap_or(&h.path)
                .display();
            panel = panel.child(format!("{prefix}{p}:{}: {}", h.line, h.text));
        }
        if self.find_results.is_empty() {
            panel = panel.child("  (no results)");
        }
        panel
    }

    fn render_shortcuts_panel(&self, panel_bg: Rgba) -> impl IntoElement {
        let lines = [
            "Keyboard Shortcuts (F1 toggle, Esc close)",
            "Goto: Ctrl+P files | Ctrl+Shift+P actions | Ctrl+Shift+O symbols | Ctrl+G line",
            "Find: Ctrl+F in editor | Ctrl+H replace | Ctrl+Shift+F in path",
            "  find-in-path: Tab query/replace/filter | Alt+C case | Alt+X regex | Alt+R replace all | Ctrl+Enter replace hit",
            "Edit: Ctrl+S save | Ctrl+Shift+S save as | Ctrl+Z/Y undo/redo | Ctrl+A/C/X/V select/clipboard",
            "  Tab/Shift+Tab indent | Ctrl+/ comment | Ctrl+Shift+K delete line | Alt+Shift+Down duplicate line",
            "  Ctrl+Shift+Up/Down move line | Ctrl+J join lines",
            "  Ctrl+Shift+[ / ] fold/unfold | Alt+Up/Down add cursor | Esc clear cursors | PgUp/PgDn scroll",
            "Tabs: Ctrl+W close | Ctrl+Tab cycle | Alt+Shift+Left/Right reorder",
            "Panels: Ctrl+L left | Ctrl+R right | Ctrl+B bottom | Ctrl+, settings",
            "Tools: Ctrl+Shift+T terminal | Ctrl+Shift+R run | Ctrl+Shift+G git | Ctrl+Shift+H history",
            "  Ctrl+Shift+M markdown preview | Ctrl+Shift+D diff | F8 notifications",
            "LSP: Alt+H hover | Alt+D definition | Ctrl+Space completion | Alt+Enter code actions",
            "  Ctrl+Alt+L format | Alt+Shift+F references | F2 rename",
            "Terminal: PgUp/PgDn sessions | Shift+PgUp/PgDn scrollback | Ctrl+Shift+N/W new/close | Ctrl+Shift+V paste",
            "Git panel: Tab focus | Enter stage/unstage/commit | s/u/a/d/o/r/l/b/B | 1/2 resolve conflict",
            "Diff: n/p hunk | v side-by-side | s/u stage/unstage hunk",
        ];
        let mut panel = div()
            .mt(px(12.0))
            .p(px(12.0))
            .bg(rgb(((panel_bg.r as u32) << 16)
                | ((panel_bg.g as u32) << 8)
                | panel_bg.b as u32))
            .flex()
            .flex_col()
            .gap_1();
        for l in lines {
            panel = panel.child(l.to_string());
        }
        panel
    }

    fn render_history_panel(&self, panel_bg: Rgba) -> impl IntoElement {
        let mut panel = div()
            .mt(px(12.0))
            .p(px(12.0))
            .bg(rgb(((panel_bg.r as u32) << 16)
                | ((panel_bg.g as u32) << 8)
                | panel_bg.b as u32))
            .flex()
            .flex_col()
            .gap_1();
        panel = panel.child("Local History (Esc close, Enter restore, d diff)");
        for (i, s) in self.history_snapshots.iter().rev().take(50).enumerate() {
            let idx = self
                .history_snapshots
                .len()
                .saturating_sub(1)
                .saturating_sub(i);
            let prefix = if idx == self.history_selected {
                "> "
            } else {
                "  "
            };
            panel = panel.child(format!("{prefix}{} - {}", s.timestamp_ms, s.path.display()));
        }
        if self.history_snapshots.is_empty() {
            panel = panel.child("  (no snapshots)");
        }
        panel
    }
    fn render_settings_panel(&self, panel_bg: Rgba) -> impl IntoElement {
        let entries = self.filtered_settings();
        let filter = self.settings_filter.clone();
        let selected = self.settings_selected;
        let mut panel = div()
            .mt(px(12.0))
            .p(px(12.0))
            .bg(rgb(((panel_bg.r as u32) << 16)
                | ((panel_bg.g as u32) << 8)
                | panel_bg.b as u32))
            .flex()
            .flex_col()
            .gap_1()
            .child("Settings (Esc close, Up/Down select, Enter change, type to filter)")
            .child(format!("Filter: {filter}"));
        let sstart = selected.saturating_sub(5);
        let send = (sstart + 25).min(entries.len());
        for (i, entry) in entries.iter().enumerate().take(send).skip(sstart) {
            let value = self.current_setting_value(entry);
            let prefix = if i == selected { "> " } else { "  " };
            panel = panel.child(format!(
                "{prefix}[{}] {} = {}",
                entry.category, entry.key, value
            ));
        }
        if entries.is_empty() {
            panel = panel.child("  (no matching settings)");
        }
        panel
    }

    fn render_welcome(
        &mut self,
        cx: &mut Context<Self>,
        panel_bg: Rgba,
        fg: Rgba,
    ) -> impl IntoElement {
        let status = self.status.clone();
        let input = self.open_path_input.clone();
        let mut col = div()
            .flex()
            .flex_col()
            .gap_2()
            .child("Keel")
            .child("Welcome. Open a folder to start.")
            .child(format!("Open path: {input}"))
            .child("Type a path and press Enter to open. Press , for settings.")
            .child(status)
            .child(div().mt(px(8.0)).child("Recent workspaces:"));

        let recents = self.recents.entries().to_vec();
        if recents.is_empty() {
            col = col.child("  (no recent workspaces)");
        } else {
            let selected = self.welcome_selected;
            for (idx, r) in recents.iter().enumerate() {
                let p = r.path.clone();
                let p2 = r.path.clone();
                let unavailable = r.unavailable;
                let marker = if idx == selected { ">" } else { " " };
                let label = if unavailable {
                    format!("{marker} [unavailable] {} ({})", r.name, r.path)
                } else {
                    format!("{marker} {} ({})", r.name, r.path)
                };
                let row = div()
                    .id(SharedString::from(format!("recent-{idx}")))
                    .flex()
                    .flex_row()
                    .gap_2()
                    .child(label)
                    .child(
                        div()
                            .id(SharedString::from(format!("remove-{idx}")))
                            .px(px(6.0))
                            .bg(rgb(((panel_bg.r as u32) << 16)
                                | ((panel_bg.g as u32) << 8)
                                | panel_bg.b as u32))
                            .child("Remove")
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _e: &MouseDownEvent, _w, cx| {
                                    this.remove_recent(&p2, cx);
                                }),
                            ),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _e: &MouseDownEvent, _w, cx| {
                            if !unavailable {
                                this.open_workspace_path(PathBuf::from(p.clone()), cx);
                            } else {
                                this.status = "Recent path unavailable".to_string();
                                cx.notify();
                            }
                        }),
                    );
                col = col.child(row);
            }
        }

        let _ = fg;
        col
    }

    fn render_layout_node(node: &LayoutNode) -> gpui::AnyElement {
        match node {
            LayoutNode::Group(g) => {
                let mut col = div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .p(px(8.0))
                    .border_1()
                    .border_color(rgb(0x444444));
                col = col.child(format!("Group {}", g.id));
                for t in &g.tabs {
                    let active = g.active_tab.as_deref() == Some(t.id.as_str());
                    let prefix = if active { "*" } else { " " };
                    col = col.child(format!("{prefix} {}", t.title));
                }
                if g.tabs.is_empty() {
                    col = col.child("(empty)");
                }
                col.into_any_element()
            }
            LayoutNode::Split { axis, children, .. } => {
                let mut row = div().flex().gap_2().p(px(4.0));
                row = match axis {
                    SplitAxis::Horizontal => row.flex_col(),
                    SplitAxis::Vertical => row.flex_row(),
                };
                for c in children {
                    row = row.child(div().flex_1().child(Self::render_layout_node(c)));
                }
                row.into_any_element()
            }
        }
    }

    fn open_file_in_editor(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("file")
            .to_string();
        let id = path.to_string_lossy().to_string();
        if let Some(g) = self.layout.editor.first_group_mut() {
            g.open_tab(Tab {
                id: id.clone(),
                title: name,
            });
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        let is_image = matches!(
            ext.as_str(),
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg"
        );
        self.image_path = None;
        self.image_zoom = 1.0;
        self.editor_scroll = 0;
        self.folded_lines.clear();
        let _ = self.filetree.reveal(&path);
        self.selected_file = Some(path.clone());
        self.recent_files.retain(|p| p != &path);
        self.recent_files.insert(0, path.clone());
        self.recent_files.truncate(20);
        if is_image {
            self.editor = EditorBuffer::new(String::new());
            self.editor_path = Some(path.clone());
            self.image_path = Some(path.clone());
            self.status = format!("Opened image {}", path.display());
        } else {
            match std::fs::read_to_string(&path) {
                Ok(text) => {
                    self.editor_crlf = text.contains("\r\n");
                    let text = if self.editor_crlf {
                        text.replace("\r\n", "\n")
                    } else {
                        text
                    };
                    self.saved_text = text.clone();
                    self.editor = EditorBuffer::new(text);
                    self.editor_path = Some(path.clone());
                    self.status = format!("Opened {}", path.display());
                }
                Err(e) => {
                    self.editor = EditorBuffer::new(String::new());
                    self.editor_path = Some(path.clone());
                    self.status = format!("Open error: {e}");
                }
            }
        }
        self.selected_file = Some(path.clone());
        self.refresh_diff();
        self.ensure_lsp_for(&path);
        self.save_layout();
        if let Some(lsp) = &self.lsp {
            let uri = format!("file://{}", path.display());
            let lang = path.extension().and_then(|e| e.to_str()).unwrap_or("text");
            let _ = lsp.did_open(&uri, lang, &self.editor.text);
        }
        cx.notify();
    }

    fn toggle_filetree_path(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if let Err(e) = self.filetree.toggle(&path) {
            self.status = format!("File tree error: {e}");
        }
        cx.notify();
    }
    fn render_workspace(&mut self, cx: &mut Context<Self>, fg: Rgba) -> impl IntoElement {
        self.poll_lsp_hover();
        self.poll_lsp_definition(cx);
        self.poll_lsp_completion();
        self.poll_lsp_format();
        self.poll_lsp_references();
        self.poll_lsp_rename();
        self.poll_lsp_code_actions();
        self.poll_lsp_symbols();
        self.ensure_cursor_visible();
        if self.show_terminal {
            let (w, h) = self.viewport_size;
            if w > 0.0 && h > 0.0 {
                let cols = ((w * 0.85) / 8.0).clamp(20.0, 400.0) as u16;
                let rows = ((h * 0.2) / 18.0).clamp(5.0, 200.0) as u16;
                if (cols, rows) != self.terminal_size {
                    self.terminal_size = (cols, rows);
                    if let Some(t) = self.active_terminal() {
                        t.resize(rows, cols);
                    }
                }
            }
        }
        let theme = self.active_theme(cx).clone();
        let name = theme.file.meta.theme_name.clone();
        let status = self.status.clone();
        let ws_name = self
            .workspace
            .as_ref()
            .map(|w| w.name.clone())
            .unwrap_or_else(|| "(no workspace)".to_string());
        let fg_rgb = rgb(((fg.r as u32) << 16) | ((fg.g as u32) << 8) | fg.b as u32);
        let panel_bg = theme
            .color("background.secondary")
            .unwrap_or(Rgba::new(45, 45, 45, 255));
        let panel_bg_rgb =
            rgb(((panel_bg.r as u32) << 16) | ((panel_bg.g as u32) << 8) | panel_bg.b as u32);

        let left_visible = self
            .layout
            .panels
            .iter()
            .any(|p| p.id == "left" && p.visible);
        let right_visible = self
            .layout
            .panels
            .iter()
            .any(|p| p.id == "right" && p.visible);
        let bottom_visible = self
            .layout
            .panels
            .iter()
            .any(|p| p.id == "bottom" && p.visible);

        let file_label = self
            .editor_path
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "(no file)".to_string());
        let mut editor_col = div()
            .flex()
            .flex_col()
            .flex_1()
            .border_1()
            .border_color(rgb(0x444444))
            .p(px(8.0))
            .gap_0();
        editor_col = editor_col.child(format!("File: {file_label}"));
        // Tab bar
        let tab_infos: Vec<(String, String, bool)> = self
            .layout
            .editor
            .first_group()
            .map(|g| {
                g.tabs
                    .iter()
                    .map(|t| {
                        (
                            t.id.clone(),
                            t.title.clone(),
                            g.active_tab.as_deref() == Some(t.id.as_str()),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        if !tab_infos.is_empty() {
            let dirty = self.editor.text != self.saved_text;
            let active_path = self
                .editor_path
                .as_ref()
                .map(|p| p.to_string_lossy().to_string());
            let mut tab_row = div().flex().flex_row().gap_2().pb_1();
            for (id, title, _active) in tab_infos {
                let is_active = active_path.as_deref() == Some(id.as_str());
                let marker = if is_active && dirty { "● " } else { "" };
                let label = format!("{marker}{title}");
                let text_color = if is_active { fg_rgb } else { rgb(0x999999) };
                let path = PathBuf::from(&id);
                let close_id = id.clone();
                tab_row = tab_row.child(
                    div()
                        .flex()
                        .flex_row()
                        .border_1()
                        .border_color(rgb(0x444444))
                        .text_color(text_color)
                        .child(div().px_2().py_1().child(label).on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _e: &MouseDownEvent, _w, cx| {
                                if path.exists() {
                                    this.open_file_in_editor(path.clone(), cx);
                                }
                            }),
                        ))
                        .child(div().px_1().py_1().child("×").on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _e: &MouseDownEvent, _w, cx| {
                                this.layout.editor.close_tab(&close_id);
                                this.save_layout();
                                cx.notify();
                            }),
                        )),
                );
            }
            editor_col = editor_col.child(tab_row);
        }
        if let Some(img_path) = &self.image_path {
            let meta = std::fs::metadata(img_path).map(|m| m.len()).unwrap_or(0);
            editor_col = editor_col.child(format!(
                "Size: {meta} bytes  Zoom: {:.0}% (+/- adjust, 0 reset)",
                self.image_zoom * 100.0
            ));
            let w = (800.0 * self.image_zoom).clamp(50.0, 4000.0);
            let h = (600.0 * self.image_zoom).clamp(50.0, 4000.0);
            editor_col = editor_col.child(img(img_path.clone()).max_w(px(w)).max_h(px(h)));
        } else {
            let text = self.editor.text.clone();
            let hl_colors: std::collections::BTreeMap<String, keel_editor::highlight::HColor> =
                theme
                    .colors
                    .iter()
                    .map(|(k, c)| {
                        (
                            k.clone(),
                            keel_editor::highlight::HColor {
                                r: c.r,
                                g: c.g,
                                b: c.b,
                                a: c.a,
                            },
                        )
                    })
                    .collect();
            let hl_lines = keel_editor::highlight::highlight_with_colors(
                &text,
                self.editor_path.as_deref(),
                &hl_colors,
            );
            let mut line_start = 0usize;
            let raw_lines: Vec<&str> = text.split('\n').collect();
            let diags: Vec<keel_lsp::Diagnostic> = self
                .lsp
                .as_ref()
                .map(|l| l.diagnostics.lock().unwrap().clone())
                .unwrap_or_default();
            let sel = self.editor.selection_range();
            let all_cursors = self.editor.all_cursors();
            let show_line_numbers = self
                .settings
                .get("editor.lineNumbers")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            const VIEW_LINES: usize = 60;
            let first_visible = self.editor_scroll.min(raw_lines.len().saturating_sub(1));
            let last_visible = (first_visible + VIEW_LINES).min(raw_lines.len());
            let folds = keel_editor::fold_regions(&text);
            let mut hidden = vec![false; raw_lines.len()];
            for (start, end) in &folds {
                if self.folded_lines.contains(start) {
                    for h in hidden.iter_mut().take(*end + 1).skip(start + 1) {
                        *h = true;
                    }
                }
            }
            for (i, line) in raw_lines.iter().enumerate() {
                if i < first_visible || i >= last_visible {
                    line_start += line.len() + 1;
                    continue;
                }
                if hidden.get(i).copied().unwrap_or(false) {
                    line_start += line.len() + 1;
                    continue;
                }
                let line_end = line_start + line.len();
                let mut row = div().flex().flex_row();
                let has_diag = diags.iter().any(|d| d.line == i as u32);
                if show_line_numbers {
                    let fold_marker = if folds.iter().any(|(fs, _)| *fs == i) {
                        if self.folded_lines.contains(&i) {
                            "▸"
                        } else {
                            "▾"
                        }
                    } else {
                        " "
                    };
                    let gm = self.gutter_marks.get(i).copied().unwrap_or(' ');
                    let ln_label = if has_diag {
                        format!("{:>4}{fold_marker}{gm}! ", i + 1)
                    } else {
                        format!("{:>4}{fold_marker}{gm} ", i + 1)
                    };
                    row = row.child(ln_label);
                }
                let spans = hl_lines.get(i).cloned().unwrap_or_default();
                let mut col_off = 0usize;
                for sp in &spans {
                    let span_abs_start = line_start + col_off;
                    let span_abs_end = span_abs_start + sp.text.len();
                    let color = rgb(((sp.color.r as u32) << 16)
                        | ((sp.color.g as u32) << 8)
                        | sp.color.b as u32);
                    // split by selection
                    let mut segments: Vec<(usize, usize, bool)> = Vec::new();
                    if let Some(sr) = &sel {
                        let s0 = sr.start.max(span_abs_start);
                        let s1 = sr.end.min(span_abs_end);
                        if s0 < s1 {
                            if span_abs_start < s0 {
                                segments.push((span_abs_start, s0, false));
                            }
                            segments.push((s0, s1, true));
                            if s1 < span_abs_end {
                                segments.push((s1, span_abs_end, false));
                            }
                        } else {
                            segments.push((span_abs_start, span_abs_end, false));
                        }
                    } else {
                        segments.push((span_abs_start, span_abs_end, false));
                    }
                    for (seg_start, seg_end, selected) in segments {
                        let mut t = sp.text[seg_start - span_abs_start..seg_end - span_abs_start]
                            .to_string();
                        // insert a caret at each cursor inside this segment
                        let mut offs: Vec<usize> = all_cursors
                            .iter()
                            .filter(|c| **c >= seg_start && **c <= seg_end)
                            .map(|c| c - seg_start)
                            .collect();
                        offs.sort_unstable();
                        offs.dedup();
                        for o in offs.into_iter().rev() {
                            if o <= t.len() {
                                t.insert(o, '|');
                            }
                        }
                        let mut d = div().text_color(color).child(t);
                        if selected {
                            d = d.bg(rgb(0x264f78));
                        }
                        row = row.child(d);
                    }
                    col_off += sp.text.len();
                }
                if spans.is_empty() {
                    let mut t = String::new();
                    for c in all_cursors
                        .iter()
                        .filter(|c| **c >= line_start && **c <= line_end)
                    {
                        let r = c - line_start;
                        if r <= t.len() {
                            t.insert(r, '|');
                        }
                    }
                    if !t.is_empty() {
                        row = row.child(t);
                    }
                }
                editor_col = editor_col.child(row);
                line_start = line_end + 1;
            }
            if text.is_empty() {
                editor_col = editor_col.child("   1 |");
            }
            let is_md = self
                .editor_path
                .as_ref()
                .and_then(|p| p.extension().and_then(|e| e.to_str()))
                .map(|e| e.eq_ignore_ascii_case("md"))
                .unwrap_or(false);
            if self.show_markdown_preview && is_md {
                editor_col = editor_col.child(div().mt(px(8.0)).child("--- Markdown Preview ---"));
                for b in keel_markdown::render_blocks(&text) {
                    match b {
                        keel_markdown::Block::Heading(lvl, s) => {
                            editor_col = editor_col.child(format!("H{}: {}", lvl, s))
                        }
                        keel_markdown::Block::Paragraph(s) => editor_col = editor_col.child(s),
                        keel_markdown::Block::Code(s) => {
                            editor_col = editor_col.child(format!("```\n{}\n```", s))
                        }
                        keel_markdown::Block::ListItem(s) => editor_col = editor_col.child(s),
                        keel_markdown::Block::Quote(t) => {
                            editor_col = editor_col.child(format!("> {t}"))
                        }
                        keel_markdown::Block::Image(alt, src) => {
                            editor_col = editor_col.child(format!("[image: {alt}] {src}"))
                        }
                        keel_markdown::Block::Rule => editor_col = editor_col.child("---"),
                    }
                }
            }
        }

        let mut center = div()
            .flex()
            .flex_col()
            .flex_1()
            .gap_2()
            .child(format!(
                "Keel - {ws_name}  |  Theme: {name}  |  Git: {} ({})  |  LSP diags: {}  |  MD Preview: {} (Ctrl+Shift+M)",
                self.git_status.branch.as_deref().unwrap_or("-"),
                self.git_status.entries.len(),
                self.lsp.as_ref().map(|l| l.diagnostics.lock().unwrap().len()).unwrap_or(0),
                if self.show_markdown_preview { "on" } else { "off" }
            ))
            .child(editor_col)
            .child(Self::render_layout_node(&self.layout.editor));

        if bottom_visible
            || self.show_diff
            || self.show_notifications
            || self.show_rename
            || self.show_lsp_hover
            || self.show_lsp_completion
            || self.show_lsp_code_actions
            || self.show_run
            || self.show_terminal
            || self.show_git_panel
        {
            let mut panel = div()
                .border_1()
                .border_color(rgb(0x444444))
                .p(px(8.0))
                .flex()
                .flex_col()
                .gap_0();
            if self.show_git_panel {
                let focus = if self.git_panel_file_focus {
                    "files"
                } else {
                    "message"
                };
                panel = panel.child(format!(
                    "Git Panel (Tab focus:{focus}, Enter stage/unstage/commit, s/u/a/d/o/r/l/b/B, 1/2 resolve conflict, Esc close)"
                ));
                panel = panel.child(format!(
                    "Branch: {}  Changed: {}",
                    self.git_status.branch.as_deref().unwrap_or("-"),
                    self.git_status.entries.len()
                ));
                if self.git_branch_mode {
                    panel = panel.child("Branches (Enter checkout, Esc cancel):");
                    for (i, b) in self.git_branches.iter().take(30).enumerate() {
                        let marker = if i == self.git_branch_selected {
                            "> "
                        } else {
                            "  "
                        };
                        let cur = if Some(b.as_str()) == self.git_status.branch.as_deref() {
                            " *"
                        } else {
                            ""
                        };
                        panel = panel.child(format!("{marker}{b}{cur}"));
                    }
                }
                for (i, e) in self.git_status.entries.iter().take(20).enumerate() {
                    let marker = if self.git_panel_file_focus && i == self.git_panel_selected {
                        ">"
                    } else {
                        " "
                    };
                    let staged = e.x != ' ' && e.x != '?';
                    let tag = if keel_git::is_conflicted(e) {
                        "C"
                    } else if staged {
                        "S"
                    } else {
                        "U"
                    };
                    panel = panel.child(format!("{marker}[{tag}] {}{} {}", e.x, e.y, e.path));
                }
                let msg_prefix = if self.git_panel_file_focus { " " } else { ">" };
                panel = panel.child(format!(
                    "{msg_prefix}Commit message: {}",
                    self.git_commit_msg
                ));
            } else if self.show_terminal {
                let alive = self
                    .active_terminal()
                    .map(|t| t.is_alive())
                    .unwrap_or(false);
                panel = panel.child(format!(
                    "Terminal [{}/{}] (Ctrl+Shift+T toggle, PgUp/PgDn switch, Ctrl+Shift+V paste, Esc close){}",
                    self.terminal_active + 1,
                    self.terminals.len(),
                    if alive { "" } else { " [exited - Enter restarts]" }
                ));
                let raw = self
                    .active_terminal()
                    .map(|t| t.snapshot())
                    .unwrap_or_default();
                let parsed = keel_terminal::parse_ansi(&raw);
                let total = parsed.len();
                let max_scroll = total.saturating_sub(1);
                let scroll = self.terminal_scroll.min(max_scroll);
                if scroll > 0 {
                    panel = panel.child(format!(
                        "[scrolled back {scroll} lines - Shift+PgDn to return]"
                    ));
                }
                let end = total - scroll;
                let start = end.saturating_sub(200);
                for line in &parsed[start..end] {
                    let mut row = div().flex().flex_row();
                    for span in line {
                        let mut d = div().child(span.text.clone());
                        if let Some((r, g, b)) = span.style.fg {
                            d = d
                                .text_color(rgb(((r as u32) << 16) | ((g as u32) << 8) | b as u32));
                        }
                        if span.style.bold {
                            d = d.font_weight(gpui::FontWeight::BOLD);
                        }
                        row = row.child(d);
                    }
                    panel = panel.child(row);
                }
            } else if self.show_run {
                let (st, out) = self.run_manager.snapshot();
                let st_s = match st {
                    keel_run::RunState::Idle => "idle".to_string(),
                    keel_run::RunState::Running => "running".to_string(),
                    keel_run::RunState::Finished(c) => format!("exit {c}"),
                    keel_run::RunState::Failed(e) => format!("failed: {e}"),
                };
                panel = panel.child(format!(
                    "Run (Ctrl+Shift+R toggle, Enter run, Up/Down history, Ctrl+C stop) [{st_s}]"
                ));
                panel = panel.child(format!("> {}", self.run_input));
                for line in out
                    .lines()
                    .rev()
                    .take(200)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                {
                    panel = panel.child(line.to_string());
                }
            } else if self.show_rename {
                panel = panel.child(format!(
                    "Rename: {}_  (Enter apply, Esc cancel)",
                    self.rename_input
                ));
            } else if self.show_lsp_hover {
                panel = panel.child("LSP Hover (Esc close)");
                let text = self
                    .lsp_hover
                    .clone()
                    .unwrap_or_else(|| "Waiting for hover...".into());
                for line in text.lines().take(60) {
                    panel = panel.child(line.to_string());
                }
            } else if self.show_lsp_completion {
                panel = panel.child(format!(
                    "LSP Completion (Enter apply, Esc close): {} items",
                    self.lsp_completions.len()
                ));
                for (i, item) in self.lsp_completions.iter().take(60).enumerate() {
                    let marker = if i == self.lsp_completion_selected {
                        "> "
                    } else {
                        "  "
                    };
                    panel = panel.child(format!("{marker}{item}"));
                }
            } else if self.show_lsp_code_actions {
                panel = panel.child(format!(
                    "Code Actions (Enter apply, Esc close): {} items",
                    self.lsp_code_actions.len()
                ));
                for (i, (title, _)) in self.lsp_code_actions.iter().take(60).enumerate() {
                    let marker = if i == self.lsp_code_action_selected {
                        "> "
                    } else {
                        "  "
                    };
                    panel = panel.child(format!("{marker}{title}"));
                }
            } else if self.show_notifications {
                panel = panel.child("Notifications (F8 toggle, Enter dismiss, Esc close)");
                let all = self.notifications.all();
                for (i, n) in all.iter().enumerate().rev().take(50) {
                    let marker = if i == self.notification_selected {
                        "> "
                    } else {
                        "  "
                    };
                    let sev = match n.severity {
                        Severity::Info => "INFO",
                        Severity::Warning => "WARN",
                        Severity::Error => "ERR",
                    };
                    let dis = if n.dismissed { " (dismissed)" } else { "" };
                    panel = panel.child(format!("{marker}[{sev}] {}{dis}", n.message));
                }
            } else if self.show_diff {
                let spans = if self.git_diff_hunk_offsets.is_empty() {
                    keel_diff::hunks(&self.diff_lines)
                } else {
                    self.git_diff_hunk_offsets.clone()
                };
                let sel = self.diff_selected_hunk.min(spans.len().saturating_sub(1));
                let git_ops = if self.git_diff_patch.is_some() {
                    if self.git_diff_staged {
                        ", s/u hunks (u unstages)"
                    } else {
                        ", s/u hunks (s stages)"
                    }
                } else {
                    ""
                };
                panel = panel.child(format!(
                    "Diff ({} lines, {} hunks, n/p navigate, v side-by-side{git_ops}, Esc close)",
                    self.diff_lines.len(),
                    spans.len()
                ));
                if self.diff_side_by_side {
                    for (left, right) in keel_diff::side_by_side(&self.diff_lines).iter().take(300)
                    {
                        let lc = left
                            .as_ref()
                            .map(|l| match l.kind {
                                keel_diff::DiffKind::Remove => rgb(0xef5350),
                                _ => rgb(0xcccccc),
                            })
                            .unwrap_or(rgb(0x777777));
                        let rc = right
                            .as_ref()
                            .map(|l| match l.kind {
                                keel_diff::DiffKind::Add => rgb(0x4caf50),
                                _ => rgb(0xcccccc),
                            })
                            .unwrap_or(rgb(0x777777));
                        let lt = left.as_ref().map(|l| l.text.clone()).unwrap_or_default();
                        let rt = right.as_ref().map(|l| l.text.clone()).unwrap_or_default();
                        panel = panel.child(
                            div()
                                .flex()
                                .flex_row()
                                .gap_2()
                                .child(div().flex_1().text_color(lc).child(lt))
                                .child(div().flex_1().text_color(rc).child(rt)),
                        );
                    }
                } else {
                    for (i, l) in self.diff_lines.iter().take(400).enumerate() {
                        let (prefix, color) = match l.kind {
                            keel_diff::DiffKind::Add => ("+", rgb(0x4caf50)),
                            keel_diff::DiffKind::Remove => ("-", rgb(0xef5350)),
                            keel_diff::DiffKind::Context => (" ", rgb(0xcccccc)),
                        };
                        let in_sel = spans
                            .get(sel)
                            .map(|(s, e)| i >= *s && i < *e)
                            .unwrap_or(false);
                        let marker = if in_sel { ">" } else { " " };
                        panel = panel.child(
                            div()
                                .text_color(color)
                                .child(format!("{marker}{prefix}{}", l.text)),
                        );
                    }
                }
            } else {
                let diags: Vec<keel_lsp::Diagnostic> = self
                    .lsp
                    .as_ref()
                    .map(|l| l.diagnostics.lock().unwrap().clone())
                    .unwrap_or_default();
                if diags.is_empty() {
                    panel = panel.child("Bottom Panel");
                } else {
                    panel = panel.child(format!("Diagnostics ({})", diags.len()));
                    for d in diags.iter().take(20) {
                        panel = panel.child(format!("  Ln {}: {}", d.line + 1, d.message));
                    }
                }
            }
            center = center.child(panel);
        }

        let mut body = div().flex().flex_row().gap_2().flex_1();
        if left_visible {
            let mut left = div()
                .w(px(self.layout.left_width))
                .border_1()
                .border_color(rgb(0x444444))
                .p(px(8.0))
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div().flex().flex_row().gap_2().child("Files").child(
                        div()
                            .id("hidden-toggle")
                            .text_color(rgb(0x999999))
                            .child(format!(
                                "[hidden: {}]",
                                if self.filetree.show_hidden {
                                    "on"
                                } else {
                                    "off"
                                }
                            ))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _e: &MouseDownEvent, _w, cx| {
                                    let next = !this.filetree.show_hidden;
                                    let _ = this.filetree.set_show_hidden(next);
                                    this.status = format!(
                                        "Hidden files {}",
                                        if next { "shown" } else { "hidden" }
                                    );
                                    cx.notify();
                                }),
                            ),
                    ),
                );
            if let Some(menu_path) = self.filetree_menu.clone() {
                let mut menu = div()
                    .p(px(6.0))
                    .border_1()
                    .border_color(rgb(0x555555))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(format!("{}", menu_path.display()));
                for (label, kind) in [
                    ("New File", 0u8),
                    ("New Folder", 1),
                    ("Rename", 2),
                    ("Delete", 3),
                ] {
                    let target = menu_path.clone();
                    menu = menu.child(
                        div()
                            .id(SharedString::from(format!("ft-menu-{kind}")))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _e: &MouseDownEvent, _w, cx| {
                                    match kind {
                                        0 => {
                                            this.file_op =
                                                Some((FileOpKind::NewFile, String::new()));
                                            this.status =
                                                "New file: type name, Enter create, Esc cancel"
                                                    .into();
                                        }
                                        1 => {
                                            this.file_op =
                                                Some((FileOpKind::NewDir, String::new()));
                                            this.status =
                                                "New folder: type name, Enter create, Esc cancel"
                                                    .into();
                                        }
                                        2 => {
                                            let name = target
                                                .file_name()
                                                .and_then(|n| n.to_str())
                                                .unwrap_or("")
                                                .to_string();
                                            this.file_op = Some((FileOpKind::Rename, name));
                                            this.status =
                                                "Rename: edit name, Enter apply, Esc cancel".into();
                                        }
                                        _ => match this.filetree.delete_path(&target) {
                                            Ok(_) => {
                                                this.status =
                                                    format!("Deleted {}", target.display());
                                                if this.editor_path.as_ref() == Some(&target) {
                                                    this.editor = keel_editor::EditorBuffer::new(
                                                        String::new(),
                                                    );
                                                    this.editor_path = None;
                                                }
                                            }
                                            Err(e) => this.status = format!("Delete failed: {e}"),
                                        },
                                    }
                                    this.filetree_menu = None;
                                    cx.notify();
                                }),
                            )
                            .child(label),
                    );
                }
                left = left.child(menu);
            }
            let rows = self.filetree.visible_rows();
            let git_map: std::collections::HashMap<String, String> = self
                .git_status
                .entries
                .iter()
                .map(|e| (e.path.clone(), format!("{}{}", e.x, e.y)))
                .collect();
            let ws_root = self.workspace.as_ref().map(|w| w.root.clone());
            for (idx, row) in rows.iter().enumerate() {
                let p = row.path.clone();
                let p2 = row.path.clone();
                let is_dir = row.is_dir;
                let expanded = row.expanded;
                let indent = row.depth as f32 * 12.0;
                let icon = if is_dir { ICON_FOLDER } else { ICON_FILE };
                let name = row.name.clone();
                let selected = self.selected_file.as_ref() == Some(&row.path);
                let rel = ws_root
                    .as_ref()
                    .and_then(|r| row.path.strip_prefix(r).ok())
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_default();
                let git_mark = git_map.get(&rel).cloned().unwrap_or_default();
                let label = if git_mark.is_empty() {
                    name
                } else {
                    format!("{name} [{git_mark}]")
                };
                let mut line = div()
                    .id(SharedString::from(format!("ft-{idx}")))
                    .flex()
                    .flex_row()
                    .gap_1()
                    .items_center()
                    .pl(px(indent))
                    .child(svg().data(icon).size(px(14.0)).text_color(fg_rgb))
                    .child(format!(
                        "{}{}",
                        if is_dir {
                            if expanded { "▾ " } else { "▸ " }
                        } else {
                            ""
                        },
                        label
                    ));
                if selected {
                    line = line.bg(panel_bg_rgb);
                }
                line = line.on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _e: &MouseDownEvent, _w, cx| {
                        if is_dir {
                            this.toggle_filetree_path(p.clone(), cx);
                        } else {
                            this.open_file_in_editor(p2.clone(), cx);
                        }
                    }),
                );
                let p3 = row.path.clone();
                line = line.on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, _e: &MouseDownEvent, _w, cx| {
                        this.selected_file = Some(p3.clone());
                        this.filetree_menu = Some(p3.clone());
                        cx.notify();
                    }),
                );
                left = left.child(line);
            }
            if rows.is_empty() {
                left = left.child("(no workspace)");
            }
            let handle_left = div()
                .id("split-left")
                .w(px(4.0))
                .h_full()
                .bg(rgb(0x333333))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, e: &MouseDownEvent, _w, _cx| {
                        this.panel_drag =
                            Some((f32::from(e.position.x), this.layout.left_width, true));
                    }),
                );
            body = body.child(left);
            body = body.child(handle_left);
        }
        body = body.child(center);
        if right_visible {
            let handle_right = div()
                .id("split-right")
                .w(px(4.0))
                .h_full()
                .bg(rgb(0x333333))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, e: &MouseDownEvent, _w, _cx| {
                        this.panel_drag =
                            Some((f32::from(e.position.x), this.layout.right_width, false));
                    }),
                );
            body = body.child(handle_right);
        }
        if right_visible {
            body = body.child(
                div()
                    .w(px(self.layout.right_width))
                    .border_1()
                    .border_color(rgb(0x444444))
                    .p(px(8.0))
                    .child("Right Panel"),
            );
        }

        div()
            .flex()
            .flex_col()
            .gap_2()
            .size_full()
            .child(body)
            .child(status)
            .child("Ctrl+S: save | Ctrl+P: goto file | Ctrl+Shift+P: actions | Ctrl+Z/Y: undo/redo | Ctrl+L/R/B: panels | Ctrl+W: welcome | Ctrl+,: settings")
    }
}

impl Render for KeelRoot {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let vs = window.viewport_size();
        self.viewport_size = (f32::from(vs.width), f32::from(vs.height));
        let theme = self.active_theme(cx).clone();
        let bg = theme
            .color("background.primary")
            .unwrap_or(Rgba::new(30, 30, 30, 255));
        let fg = theme
            .color("text.primary")
            .unwrap_or(Rgba::new(255, 255, 255, 255));
        let panel_bg = theme
            .color("background.secondary")
            .unwrap_or(Rgba::new(45, 45, 45, 255));

        let font_size = self
            .settings
            .get("editor.fontSize")
            .and_then(|v| v.as_i64())
            .unwrap_or(14) as f32;

        let mut root = div()
            .id("root")
            .track_focus(&self.focus_handle)
            .size_full()
            .bg(rgb(((bg.r as u32) << 16)
                | ((bg.g as u32) << 8)
                | bg.b as u32))
            .text_color(rgb(((fg.r as u32) << 16)
                | ((fg.g as u32) << 8)
                | fg.b as u32))
            .font_family(SharedString::from("JetBrains Mono"))
            .text_size(px(font_size))
            .flex()
            .flex_col()
            .p(px(24.0));

        let content = match self.mode {
            ViewMode::Welcome => self.render_welcome(cx, panel_bg, fg).into_any_element(),
            ViewMode::Workspace => self.render_workspace(cx, fg).into_any_element(),
        };
        root = root.child(content);

        if self.show_settings {
            root = root.child(self.render_settings_panel(panel_bg));
        }
        if self.show_goto {
            root = root.child(self.render_goto_panel(panel_bg));
        }
        if self.show_find {
            root = root.child(self.render_find_panel(panel_bg));
        }
        if self.show_shortcuts {
            root = root.child(self.render_shortcuts_panel(panel_bg));
        }
        if self.show_history {
            root = root.child(self.render_history_panel(panel_bg));
        }
        if self.show_editor_find {
            let count = self.editor_find_matches.len();
            let idx = if count == 0 {
                0
            } else {
                self.editor_find_index + 1
            };
            let find_label = if self.show_editor_replace && !self.editor_find_focus_replace {
                format!("Find: [{}]", self.editor_find_query)
            } else {
                format!("Find: {}", self.editor_find_query)
            };
            let repl = if self.show_editor_replace {
                if self.editor_find_focus_replace {
                    format!("  Replace: [{}]", self.editor_replace_query)
                } else {
                    format!("  Replace: {}", self.editor_replace_query)
                }
            } else {
                String::new()
            };
            root = root.child(
                div().mt(px(8.0)).p(px(8.0))
                    .bg(rgb(((panel_bg.r as u32) << 16) | ((panel_bg.g as u32) << 8) | panel_bg.b as u32))
                    .child(format!("{find_label}{repl}  ({idx}/{count})  Esc close, Enter next/replace, Tab switch")),
            );
        }
        if let Some((kind, input)) = &self.file_op {
            let label = match kind {
                FileOpKind::NewFile => "New file",
                FileOpKind::NewDir => "New folder",
                FileOpKind::Rename => "Rename",
                FileOpKind::SaveAs => "Save as",
            };
            root = root.child(
                div()
                    .mt(px(8.0))
                    .p(px(8.0))
                    .bg(rgb(((panel_bg.r as u32) << 16)
                        | ((panel_bg.g as u32) << 8)
                        | panel_bg.b as u32))
                    .child(format!("{label}: {input}  (Enter apply, Esc cancel)")),
            );
        }
        let cursor = self.editor.cursor.min(self.editor.text.len());
        let before = &self.editor.text[..cursor];
        let ln = before.bytes().filter(|b| *b == b'\n').count() + 1;
        let col = before
            .rsplit('\n')
            .next()
            .map(|s| s.chars().count() + 1)
            .unwrap_or(1);
        root = root.child(format!("Status: {} | Ln {} Col {}", self.status, ln, col));
        let mut notif_col = div().flex().flex_col().gap_1();
        let active: Vec<_> = self.notifications.active().collect();
        for n in active.iter().rev().take(3) {
            let label = match n.severity {
                Severity::Info => "INFO",
                Severity::Warning => "WARN",
                Severity::Error => "ERR",
            };
            notif_col = notif_col.child(format!("[{label}] {}", n.message));
        }
        root = root.child(notif_col);

        root.on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
            this.on_key(event, cx);
        }))
        .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _window, cx| {
            if let Some((start_x, start_w, is_left)) = this.panel_drag {
                if event.pressed_button == Some(MouseButton::Left) {
                    let delta = f32::from(event.position.x) - start_x;
                    let w = (start_w + delta).clamp(160.0, 700.0);
                    if is_left {
                        this.layout.left_width = w;
                    } else {
                        this.layout.right_width = w;
                    }
                    cx.notify();
                } else {
                    this.panel_drag = None;
                }
            }
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|this, _event: &MouseUpEvent, _window, cx| {
                if this.panel_drag.take().is_some() {
                    this.save_layout();
                    cx.notify();
                }
            }),
        )
    }
}

fn collect_files(dir: &PathBuf, out: &mut Vec<PathBuf>, depth: usize) {
    if depth > 8 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = rd.filter_map(|e| e.ok()).collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let p = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || name == "target" || name == "node_modules" {
            continue;
        }
        let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
        if is_dir {
            collect_files(&p, out, depth + 1);
        } else {
            out.push(p);
        }
        if out.len() >= 1000 {
            return;
        }
    }
}
fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        load_fonts(cx);
        let themes = bundled_themes();
        let default_theme = themes[0].clone();
        cx.set_global(default_theme);

        let bounds = Bounds::centered(None, size(px(1200.0), px(800.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: None,
                ..Default::default()
            },
            |window, cx| {
                let view = cx.new(|cx| {
                    cx.observe_global::<KeelTheme>(|_this, cx| cx.notify())
                        .detach();
                    let mut settings = SettingsStore::new(
                        Some(user_settings_path()),
                        Some(workspace_settings_path()),
                    );
                    let mut status = "Ready".to_string();
                    if let Err(e) = settings.load() {
                        status = format!("Settings load error: {e}");
                    }

                    let mut recents = RecentWorkspaces::new(Some(recents_path()));
                    if let Err(e) = recents.load() {
                        status = format!("Recents load error: {e}");
                    }

                    let mut root = KeelRoot {
                        themes,
                        index: 0,
                        edit_color_index: 0,
                        status,
                        settings,
                        show_settings: false,
                        settings_filter: String::new(),
                        settings_selected: 0,
                        mode: ViewMode::Welcome,
                        workspace: None,
                        recents,
                        open_path_input: String::new(),
                        welcome_selected: 0,
                        focus_handle: cx.focus_handle(),
                        layout: WorkspaceLayout::load_from_file(layout_path())
                            .unwrap_or_else(|_| WorkspaceLayout::new_single_group("g1")),
                        next_tab: 1,
                        filetree: FileTree::new(),
                        selected_file: None,
                        recent_files: Vec::new(),
                        filetree_menu: None,
                        panel_drag: None,
                        editor: EditorBuffer::new(String::new()),
                        editor_path: None,
                        show_goto: false,
                        goto_query: String::new(),
                        goto_results: Vec::new(),
                        goto_mode: GotoMode::File,
                        goto_selected: 0,
                        notifications: NotificationCenter::new(),
                        show_notifications: false,
                        notification_selected: 0,
                        show_shortcuts: false,
                        image_path: None,
                        image_zoom: 1.0,
                        show_markdown_preview: false,
                        git_status: GitStatus::default(),
                        show_diff: false,
                        diff_lines: Vec::new(),
                        diff_selected_hunk: 0,
                        diff_side_by_side: false,
                        editor_scroll: 0,
                        saved_text: String::new(),
                        pending_close_tab: false,
                        editor_crlf: false,
                        folded_lines: std::collections::HashSet::new(),
                        gutter_marks: Vec::new(),
                        show_find: false,
                        find_query: String::new(),
                        find_replace_query: String::new(),
                        find_focus: 0,
                        find_filter: String::new(),
                        find_results: Vec::new(),
                        find_selected: 0,
                        find_case_sensitive: false,
                        find_regex: false,
                        show_run: false,
                        run_input: String::new(),
                        run_history: keel_run::RunHistory::default(),
                        run_history_idx: 0,
                        run_manager: keel_run::RunManager::new(),
                        show_terminal: false,
                        terminals: Vec::new(),
                        terminal_active: 0,
                        viewport_size: (0.0, 0.0),
                        terminal_size: (80, 24),
                        terminal_scroll: 0,
                        lsp: None,
                        lsp_version: 1,
                        lsp_hover: None,
                        lsp_pending_hover: None,
                        lsp_pending_definition: None,
                        lsp_pending_completion: None,
                        lsp_completions: Vec::new(),
                        lsp_completion_selected: 0,
                        lsp_pending_format: None,
                        lsp_pending_references: None,
                        lsp_references: Vec::new(),
                        lsp_pending_rename: None,
                        show_rename: false,
                        rename_input: String::new(),
                        lsp_pending_code_actions: None,
                        lsp_pending_symbols: None,
                        lsp_symbols: Vec::new(),
                        lsp_code_actions: Vec::new(),
                        lsp_code_action_selected: 0,
                        show_lsp_code_actions: false,
                        show_lsp_completion: false,
                        show_lsp_hover: false,
                        show_history: false,
                        history_snapshots: Vec::new(),
                        history_selected: 0,
                        show_editor_find: false,
                        editor_find_query: String::new(),
                        editor_find_matches: Vec::new(),
                        editor_find_index: 0,
                        file_op: None,
                        show_editor_replace: false,
                        editor_replace_query: String::new(),
                        editor_find_focus_replace: false,
                        show_git_panel: false,
                        git_commit_msg: String::new(),
                        git_panel_selected: 0,
                        git_panel_file_focus: false,
                        git_branch_mode: false,
                        git_branch_selected: 0,
                        git_branches: Vec::new(),
                        git_diff_patch: None,
                        git_diff_path: None,
                        git_diff_staged: false,
                        git_diff_hunk_offsets: Vec::new(),
                    };
                    root.refresh_git_status();
                    root.start_fs_poll(cx);

                    if let Some(theme_name) = root
                        .settings
                        .get("theme")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string())
                    {
                        root.apply_theme_by_name(&theme_name, cx);
                    }
                    root.apply_saved_accent(cx);

                    // CLI arg: open workspace if provided
                    let arg = std::env::args().nth(1).map(PathBuf::from);
                    if let Some(path) = arg {
                        root.open_workspace_path(path, cx);
                    }

                    root
                });
                let fh = view.read(cx).focus_handle.clone();
                window.focus(&fh, cx);
                view
            },
        )
        .expect("failed to open window");
        cx.activate(true);
    });
}
