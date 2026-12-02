use gpui::{
    App, Bounds, Context, InteractiveElement, KeyDownEvent, StatefulInteractiveElement, Window,
    WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};
use keel_theme::{ThemeFile, theme_global::KeelTheme};

const DARK: &str = include_str!("../../../assets/imported/themes/dark.json");
const DARK_PURPLE: &str = include_str!("../../../assets/imported/themes/dark_purple.json");
const LIGHT: &str = include_str!("../../../assets/imported/themes/light.json");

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

struct KeelRoot {
    themes: Vec<KeelTheme>,
    index: usize,
}

impl KeelRoot {
    fn active_theme<'a>(&'a self, cx: &'a App) -> &'a KeelTheme {
        cx.global::<KeelTheme>()
    }

    fn cycle_theme(&mut self, cx: &mut Context<Self>) {
        self.index = (self.index + 1) % self.themes.len();
        let next = self.themes[self.index].clone();
        cx.set_global(next);
        cx.notify();
    }
}

impl Render for KeelRoot {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.active_theme(cx);
        let bg = theme
            .color("background.primary")
            .unwrap_or(keel_theme::Rgba::new(30, 30, 30, 255));
        let fg = theme
            .color("text.primary")
            .unwrap_or(keel_theme::Rgba::new(255, 255, 255, 255));
        let name = theme.file.meta.theme_name.clone();

        div()
            .id("root")
            .size_full()
            .bg(rgb(((bg.r as u32) << 16)
                | ((bg.g as u32) << 8)
                | bg.b as u32))
            .text_color(rgb(((fg.r as u32) << 16)
                | ((fg.g as u32) << 8)
                | fg.b as u32))
            .flex()
            .items_center()
            .justify_center()
            .child(format!("Keel - {name} (click or press T to switch theme)"))
            .on_click(cx.listener(|this, _, _window, cx| {
                this.cycle_theme(cx);
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                let key = event.keystroke.key.as_str();
                if key.eq_ignore_ascii_case("t") {
                    this.cycle_theme(cx);
                }
            }))
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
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
                    KeelRoot { themes, index: 0 }
                })
            },
        )
        .expect("failed to open window");
        cx.activate(true);
    });
}
