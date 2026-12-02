use gpui::{
    App, Bounds, Context, InteractiveElement, KeyDownEvent, SharedString,
    StatefulInteractiveElement, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb,
    size, svg,
};
use keel_settings::SettingsStore;
use keel_theme::{Rgba, ThemeFile, theme_global::KeelTheme};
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
    FontSize,
    Bool(&'static str),
}

fn settings_catalog() -> Vec<SettingEntry> {
    vec![
        SettingEntry {
            category: "Appearance",
            key: "theme",
            kind: SettingKind::Theme,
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

fn load_fonts(cx: &App) {
    let fonts = vec![
        JB_MONO_REGULAR.to_vec().into(),
        JB_MONO_BOLD.to_vec().into(),
        JB_MONO_ITALIC.to_vec().into(),
        JB_MONO_BOLD_ITALIC.to_vec().into(),
    ];
    let _ = cx.text_system().add_fonts(fonts);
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
}

impl KeelRoot {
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
        self.status = format!("Switched to {}", self.active_theme(cx).file.meta.theme_name);
        cx.notify();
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

    fn save_theme(&mut self, cx: &mut Context<Self>) {
        let theme = cx.global::<KeelTheme>().clone();
        let path = edited_theme_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match serde_json::to_string_pretty(&theme.file) {
            Ok(json) => match std::fs::write(&path, json) {
                Ok(_) => self.status = format!("Saved to {}", path.display()),
                Err(e) => self.status = format!("Save failed: {e}"),
            },
            Err(e) => self.status = format!("Serialize failed: {e}"),
        }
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
            SettingKind::Theme => {
                self.cycle_theme(cx);
            }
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
                    let ch = event.keystroke.key_char.as_deref().unwrap_or("");
                    if ch.len() == 1 {
                        let c = ch.chars().next().unwrap();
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

        if key.eq_ignore_ascii_case("t") {
            self.cycle_theme(cx);
        } else if key.eq_ignore_ascii_case("c") {
            self.cycle_background_color(cx);
        } else if key.eq_ignore_ascii_case("s") {
            self.save_theme(cx);
        } else if key == "," {
            self.show_settings = true;
            self.settings_filter.clear();
            self.settings_selected = 0;
            self.status = "Settings opened".to_string();
            cx.notify();
        }
    }
}

impl Render for KeelRoot {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.active_theme(cx);
        let bg = theme
            .color("background.primary")
            .unwrap_or(Rgba::new(30, 30, 30, 255));
        let fg = theme
            .color("text.primary")
            .unwrap_or(Rgba::new(255, 255, 255, 255));
        let panel_bg = theme
            .color("background.secondary")
            .unwrap_or(Rgba::new(45, 45, 45, 255));
        let name = theme.file.meta.theme_name.clone();
        let status = self.status.clone();
        let bg_hex = theme
            .file
            .colors
            .get("background.primary")
            .cloned()
            .unwrap_or_else(|| "#1E1E1E".to_string());

        let font_size = self
            .settings
            .get("editor.fontSize")
            .and_then(|v| v.as_i64())
            .unwrap_or(14) as f32;

        let mut root =
            div()
                .id("root")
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
                .gap_3()
                .p(px(24.0))
                .child(format!("Keel - {name}"))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap_2()
                        .items_center()
                        .child(svg().data(ICON_FOLDER).size(px(20.0)).text_color(rgb(((fg.r
                            as u32)
                            << 16)
                            | ((fg.g as u32) << 8)
                            | fg.b as u32)))
                        .child("src")
                        .child(svg().data(ICON_FILE).size(px(20.0)).text_color(rgb(((fg.r
                            as u32)
                            << 16)
                            | ((fg.g as u32) << 8)
                            | fg.b as u32)))
                        .child("main.rs"),
                )
                .child(format!("background.primary: {bg_hex}"))
                .child(status)
                .child("T: theme | C: edit bg | S: save theme | ,: settings");

        if self.show_settings {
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
            for (i, entry) in entries.iter().enumerate() {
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
            root = root.child(panel);
        }

        root.on_click(cx.listener(|this, _, _window, cx| {
            this.cycle_theme(cx);
        }))
        .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
            this.on_key(event, cx);
        }))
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
            |_window, cx| {
                cx.new(|cx| {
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
                    let mut root = KeelRoot {
                        themes,
                        index: 0,
                        edit_color_index: 0,
                        status,
                        settings,
                        show_settings: false,
                        settings_filter: String::new(),
                        settings_selected: 0,
                    };
                    // apply theme from settings if present
                    if let Some(theme_name) = root
                        .settings
                        .get("theme")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string())
                    {
                        root.apply_theme_by_name(&theme_name, cx);
                    }
                    root
                })
            },
        )
        .expect("failed to open window");
        cx.activate(true);
    });
}
