use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeMeta {
    #[serde(rename = "theme.name")]
    pub theme_name: String,
    #[serde(rename = "theme.kind")]
    pub theme_kind: String,
    #[serde(rename = "theme.version")]
    pub theme_version: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TextAttribute {
    #[serde(rename = "foregroundColor", skip_serializing_if = "Option::is_none")]
    pub foreground_color: Option<String>,
    #[serde(rename = "backgroundColor", skip_serializing_if = "Option::is_none")]
    pub background_color: Option<String>,
    #[serde(rename = "fontStyle", skip_serializing_if = "Option::is_none")]
    pub font_style: Option<String>,
    #[serde(rename = "fontWeight", skip_serializing_if = "Option::is_none")]
    pub font_weight: Option<String>,
    #[serde(rename = "textDecoration", skip_serializing_if = "Option::is_none")]
    pub text_decoration: Option<serde_json::Value>,
    #[serde(rename = "border", skip_serializing_if = "Option::is_none")]
    pub border: Option<serde_json::Value>,
    #[serde(rename = "scrollbarMarkColor", skip_serializing_if = "Option::is_none")]
    pub scrollbar_mark_color: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThemeFile {
    pub meta: ThemeMeta,
    pub colors: BTreeMap<String, String>,
    #[serde(rename = "textAttributes")]
    pub text_attributes: BTreeMap<String, TextAttribute>,
    pub palette: BTreeMap<String, String>,
}

impl ThemeFile {
    pub fn from_json_str(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }

    pub fn to_json_value(&self) -> Result<serde_json::Value, serde_json::Error> {
        serde_json::to_value(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn fleet_ref() -> PathBuf {
        PathBuf::from(
            std::env::var("FLEET_REF")
                .expect("FLEET_REF env var required for theme round-trip tests"),
        )
    }

    fn theme_path(name: &str) -> PathBuf {
        fleet_ref()
            .join("reconstructed/src/fleet.themes/fleet/themes")
            .join(name)
    }

    fn round_trip(name: &str) {
        let path = theme_path(name);
        let original = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        let original_value: serde_json::Value =
            serde_json::from_str(&original).expect("parse original json");
        let theme = ThemeFile::from_json_str(&original).expect("parse theme struct");
        let round_tripped = theme.to_json_value().expect("serialize theme struct");
        assert_eq!(
            round_tripped, original_value,
            "semantic round-trip mismatch for {name}"
        );
    }

    #[test]
    fn theme_round_trip_dark() {
        round_trip("dark.json");
    }

    #[test]
    fn theme_round_trip_dark_purple() {
        round_trip("dark_purple.json");
    }

    #[test]
    fn theme_round_trip_light() {
        round_trip("light.json");
    }
}
