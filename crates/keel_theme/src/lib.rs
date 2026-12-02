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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn to_hex(&self) -> String {
        if self.a == 255 {
            format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
        } else {
            format!("#{:02X}{:02X}{:02X}{:02X}", self.r, self.g, self.b, self.a)
        }
    }
}

fn parse_hex_component(s: &str) -> Option<u8> {
    u8::from_str_radix(s, 16).ok()
}

fn parse_hex_color(raw: &str) -> Option<Rgba> {
    let s = raw.strip_prefix('#').unwrap_or(raw);
    match s.len() {
        6 => Some(Rgba::new(
            parse_hex_component(&s[0..2])?,
            parse_hex_component(&s[2..4])?,
            parse_hex_component(&s[4..6])?,
            255,
        )),
        8 => Some(Rgba::new(
            parse_hex_component(&s[0..2])?,
            parse_hex_component(&s[2..4])?,
            parse_hex_component(&s[4..6])?,
            parse_hex_component(&s[6..8])?,
        )),
        7 => Some(Rgba::new(
            parse_hex_component(&s[0..2])?,
            parse_hex_component(&s[2..4])?,
            parse_hex_component(&s[4..6])?,
            255,
        )),
        3 => {
            let r = parse_hex_component(&s[0..1])?;
            let g = parse_hex_component(&s[1..2])?;
            let b = parse_hex_component(&s[2..3])?;
            Some(Rgba::new(r * 17, g * 17, b * 17, 255))
        }
        4 => {
            let r = parse_hex_component(&s[0..1])?;
            let g = parse_hex_component(&s[1..2])?;
            let b = parse_hex_component(&s[2..3])?;
            let a = parse_hex_component(&s[3..4])?;
            Some(Rgba::new(r * 17, g * 17, b * 17, a * 17))
        }
        _ => None,
    }
}

fn parse_alpha_percent(s: &str) -> Option<u8> {
    let pct: f32 = s.trim().trim_end_matches('%').parse().ok()?;
    if !(0.0..=100.0).contains(&pct) {
        return None;
    }
    Some(((pct / 100.0) * 255.0).round() as u8)
}

pub fn resolve_color(value: &str, palette: &BTreeMap<String, String>) -> Option<Rgba> {
    if let Some(pal) = palette.get(value) {
        return resolve_color_literal(pal);
    }
    resolve_color_literal(value)
}

fn resolve_color_literal(value: &str) -> Option<Rgba> {
    let raw = value.trim();
    if raw.is_empty() {
        return None;
    }
    let no_hash = raw.strip_prefix('#').unwrap_or(raw);
    // Handle RRGGBBnn% form
    if no_hash.ends_with('%') {
        if no_hash.len() >= 7 {
            let hex_part = &no_hash[0..6];
            let alpha_part = &no_hash[6..];
            if let (Some(mut c), Some(a)) =
                (parse_hex_color(hex_part), parse_alpha_percent(alpha_part))
            {
                c.a = a;
                return Some(c);
            }
        }
        return None;
    }
    parse_hex_color(no_hash)
}

pub fn resolve_theme_colors(theme: &ThemeFile) -> BTreeMap<String, Rgba> {
    let mut out = BTreeMap::new();
    for (k, v) in &theme.colors {
        if let Some(c) = resolve_color(v, &theme.palette) {
            out.insert(k.clone(), c);
        }
    }
    out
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

    fn resolve_snapshot(name: &str) -> String {
        let path = theme_path(name);
        let original = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        let theme = ThemeFile::from_json_str(&original).expect("parse theme struct");
        let resolved = resolve_theme_colors(&theme);
        let mut lines: Vec<String> = resolved
            .iter()
            .map(|(k, c)| format!("{k}={}", c.to_hex()))
            .collect();
        lines.sort();
        lines.join("\n") + "\n"
    }

    #[test]
    fn palette_resolve() {
        for name in ["dark.json", "dark_purple.json", "light.json"] {
            let snap = resolve_snapshot(name);
            let snap_name = name.replace(".json", ".resolved.txt");
            let snap_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("snapshots")
                .join(&snap_name);
            if std::env::var("UPDATE_SNAPSHOTS").as_deref() == Ok("1") || !snap_path.exists() {
                std::fs::create_dir_all(snap_path.parent().unwrap()).unwrap();
                std::fs::write(&snap_path, &snap).unwrap();
            }
            let expected = std::fs::read_to_string(&snap_path)
                .unwrap_or_else(|e| panic!("read snapshot {}: {e}", snap_path.display()));
            assert_eq!(
                snap, expected,
                "palette resolve snapshot mismatch for {name}"
            );
        }
    }
}
