use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveResult {
    Action(String),
    Pending,
    None,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KeymapFile {
    pub keymap: Vec<KeymapEntry>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct KeymapEntry {
    pub action: String,
    #[serde(default)]
    pub key: Option<String>,
    #[serde(default)]
    pub mac: Option<String>,
    #[serde(default)]
    pub windows: Option<String>,
    #[serde(default)]
    pub linux: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Mac,
    Windows,
    Linux,
}

impl KeymapEntry {
    pub fn binding_for(&self, platform: Platform) -> Option<&str> {
        match platform {
            Platform::Mac => self.mac.as_deref().or(self.key.as_deref()),
            Platform::Windows => self.windows.as_deref().or(self.key.as_deref()),
            Platform::Linux => self.linux.as_deref().or(self.key.as_deref()),
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct Keymap {
    // sequence (space-joined normalized) -> action
    bindings: BTreeMap<String, String>,
    // prefixes that have longer chords
    prefixes: BTreeMap<String, usize>,
}

fn normalize_stroke(s: &str) -> String {
    s.trim().to_lowercase()
}

fn normalize_chord(s: &str) -> String {
    s.split_whitespace()
        .map(normalize_stroke)
        .collect::<Vec<_>>()
        .join(" ")
}

impl Keymap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_jsonc(text: &str, platform: Platform) -> Result<Self, serde_json::Error> {
        let stripped = strip_jsonc_comments(text);
        let file: KeymapFile = serde_json::from_str(&stripped)?;
        let mut km = Keymap::new();
        for entry in file.keymap {
            if let Some(binding) = entry.binding_for(platform) {
                km.bind(binding, &entry.action);
            }
        }
        Ok(km)
    }

    pub fn bind(&mut self, chord: &str, action: &str) {
        let norm = normalize_chord(chord);
        if norm.is_empty() {
            return;
        }
        // conflict resolution: later binding wins
        self.bindings.insert(norm.clone(), action.to_string());
        self.rebuild_prefixes();
    }

    fn rebuild_prefixes(&mut self) {
        self.prefixes.clear();
        for k in self.bindings.keys() {
            let parts: Vec<&str> = k.split_whitespace().collect();
            for i in 1..parts.len() {
                let prefix = parts[..i].join(" ");
                *self.prefixes.entry(prefix).or_insert(0) += 1;
            }
        }
    }

    pub fn resolve(&self, chord: &str) -> ResolveResult {
        let norm = normalize_chord(chord);
        if norm.is_empty() {
            return ResolveResult::None;
        }
        if let Some(action) = self.bindings.get(&norm) {
            return ResolveResult::Action(action.clone());
        }
        if self.prefixes.contains_key(&norm) {
            return ResolveResult::Pending;
        }
        ResolveResult::None
    }

    pub fn len(&self) -> usize {
        self.bindings.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bindings.is_empty()
    }
}

fn strip_jsonc_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut in_string = false;
    let mut escape = false;
    while let Some(c) = chars.next() {
        if in_string {
            out.push(c);
            if escape {
                escape = false;
            } else if c == '\\' {
                escape = true;
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }
        if c == '"' {
            in_string = true;
            out.push(c);
            continue;
        }
        if c == '/'
            && let Some('/') = chars.peek().copied()
        {
            // line comment
            chars.next();
            for nc in chars.by_ref() {
                if nc == '\n' {
                    out.push('\n');
                    break;
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}

pub fn load_bundled_fleet() -> Keymap {
    Keymap::from_jsonc(
        include_str!("../../../assets/imported/keymaps/fleet.json"),
        Platform::Linux,
    )
    .expect("bundled fleet keymap")
}

pub fn load_bundled_intellij() -> Keymap {
    Keymap::from_jsonc(
        include_str!("../../../assets/imported/keymaps/intellij.json"),
        Platform::Linux,
    )
    .expect("bundled intellij keymap")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_chord_single_key() {
        let mut km = Keymap::new();
        km.bind("ctrl-s", "file/save");
        assert_eq!(
            km.resolve("ctrl-s"),
            ResolveResult::Action("file/save".into())
        );
        assert_eq!(km.resolve("ctrl-x"), ResolveResult::None);
    }

    #[test]
    fn resolve_chord_sequence() {
        let mut km = Keymap::new();
        km.bind("ctrl-k ctrl-c", "comment/line");
        assert_eq!(km.resolve("ctrl-k"), ResolveResult::Pending);
        assert_eq!(
            km.resolve("ctrl-k ctrl-c"),
            ResolveResult::Action("comment/line".into())
        );
    }

    #[test]
    fn resolve_chord_platform_modifier_remap() {
        let json = r#"{"keymap":[{"mac":"cmd-s","key":"ctrl-s","action":"file/save"}]}"#;
        let mac = Keymap::from_jsonc(json, Platform::Mac).unwrap();
        let linux = Keymap::from_jsonc(json, Platform::Linux).unwrap();
        assert_eq!(
            mac.resolve("cmd-s"),
            ResolveResult::Action("file/save".into())
        );
        assert_eq!(
            linux.resolve("ctrl-s"),
            ResolveResult::Action("file/save".into())
        );
    }

    #[test]
    fn resolve_chord_conflict_resolution_last_wins() {
        let mut km = Keymap::new();
        km.bind("ctrl-s", "file/save");
        km.bind("ctrl-s", "file/save-as");
        assert_eq!(
            km.resolve("ctrl-s"),
            ResolveResult::Action("file/save-as".into())
        );
    }

    #[test]
    fn bundled_keymaps_load() {
        let fleet = load_bundled_fleet();
        let intellij = load_bundled_intellij();
        assert!(fleet.len() > 100);
        assert!(intellij.len() > 100);
    }
}
