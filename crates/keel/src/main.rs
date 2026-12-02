use gpui::{
    App, Bounds, Context, InteractiveElement, KeyDownEvent, SharedString,
    StatefulInteractiveElement, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb,
    size, svg,
};
use keel_theme::{Rgba, ThemeFile, theme_global::KeelTheme};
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

fn save_path() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".config/keel/edited-theme.json")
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
}

impl KeelRoot {
    fn active_theme<'a>(&'a self, cx: &'a App) -> &'a KeelTheme {
        cx.global::<KeelTheme>()
    }

    fn cycle_theme(&mut self, cx: &mut Context<Self>) {
        self.index = (self.index + 1) % self.themes.len();
        let next = self.themes[self.index].clone();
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
        let path = save_path();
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
        let name = theme.file.meta.theme_name.clone();
        let status = self.status.clone();
        let bg_hex = theme
            .file
            .colors
            .get("background.primary")
            .cloned()
            .unwrap_or_else(|| "#1E1E1E".to_string());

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
            .flex()
            .flex_col()
            .gap_3()
            .items_center()
            .justify_center()
            .child(format!("Keel - {name}"))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap_2()
                    .items_center()
                    .child(
                        svg()
                            .data(ICON_FOLDER)
                            .size(px(20.0))
                            .text_color(rgb(((fg.r as u32) << 16)
                                | ((fg.g as u32) << 8)
                                | fg.b as u32)),
                    )
                    .child("src")
                    .child(
                        svg()
                            .data(ICON_FILE)
                            .size(px(20.0))
                            .text_color(rgb(((fg.r as u32) << 16)
                                | ((fg.g as u32) << 8)
                                | fg.b as u32)),
                    )
                    .child("main.rs"),
            )
            .child(format!("background.primary: {bg_hex}"))
            .child(status)
            .child("Click/T: switch theme | C: edit background.primary | S: save theme")
            .on_click(cx.listener(|this, _, _window, cx| {
                this.cycle_theme(cx);
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                let key = event.keystroke.key.as_str();
                if key.eq_ignore_ascii_case("t") {
                    this.cycle_theme(cx);
                } else if key.eq_ignore_ascii_case("c") {
                    this.cycle_background_color(cx);
                } else if key.eq_ignore_ascii_case("s") {
                    this.save_theme(cx);
                }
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
                    KeelRoot {
                        themes,
                        index: 0,
                        edit_color_index: 0,
                        status: "Ready".to_string(),
                    }
                })
            },
        )
        .expect("failed to open window");
        cx.activate(true);
    });
}
