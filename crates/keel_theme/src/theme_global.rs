use crate::{Rgba, ThemeFile, resolve_theme_colors};
use gpui::Global;
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct KeelTheme {
    pub id: String,
    pub file: ThemeFile,
    pub colors: BTreeMap<String, Rgba>,
}

impl KeelTheme {
    pub fn from_theme_file(id: impl Into<String>, file: ThemeFile) -> Self {
        let colors = resolve_theme_colors(&file);
        Self {
            id: id.into(),
            file,
            colors,
        }
    }

    pub fn color(&self, key: &str) -> Option<Rgba> {
        self.colors.get(key).copied()
    }
}

impl Global for KeelTheme {}
