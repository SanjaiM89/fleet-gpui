use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SplitAxis {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tab {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabGroup {
    pub id: String,
    pub tabs: Vec<Tab>,
    pub active_tab: Option<String>,
}

impl TabGroup {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            tabs: Vec::new(),
            active_tab: None,
        }
    }

    pub fn open_tab(&mut self, tab: Tab) {
        let id = tab.id.clone();
        if let Some(existing) = self.tabs.iter_mut().find(|t| t.id == tab.id) {
            existing.title = tab.title;
        } else {
            self.tabs.push(tab);
        }
        self.active_tab = Some(id);
    }

    pub fn close_tab(&mut self, tab_id: &str) -> bool {
        let Some(pos) = self.tabs.iter().position(|t| t.id == tab_id) else {
            return false;
        };
        self.tabs.remove(pos);
        if self.active_tab.as_deref() == Some(tab_id) {
            self.active_tab = self
                .tabs
                .get(pos.min(self.tabs.len().saturating_sub(1)))
                .map(|t| t.id.clone());
        }
        true
    }

    pub fn activate_tab(&mut self, tab_id: &str) -> bool {
        if self.tabs.iter().any(|t| t.id == tab_id) {
            self.active_tab = Some(tab_id.to_string());
            true
        } else {
            false
        }
    }

    /// Move a tab by `delta` positions (negative = left), clamping at the edges.
    pub fn move_tab(&mut self, tab_id: &str, delta: isize) -> bool {
        let Some(pos) = self.tabs.iter().position(|t| t.id == tab_id) else {
            return false;
        };
        let target = (pos as isize + delta).clamp(0, self.tabs.len() as isize - 1) as usize;
        if target == pos {
            return false;
        }
        let tab = self.tabs.remove(pos);
        self.tabs.insert(target, tab);
        true
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LayoutNode {
    Split {
        axis: SplitAxis,
        children: Vec<LayoutNode>,
        // ratios len == children.len(), sum ~ 1.0
        ratios: Vec<f32>,
    },
    Group(TabGroup),
}

impl LayoutNode {
    pub fn group(id: impl Into<String>) -> Self {
        LayoutNode::Group(TabGroup::new(id))
    }

    pub fn first_group(&self) -> Option<&TabGroup> {
        match self {
            LayoutNode::Group(g) => Some(g),
            LayoutNode::Split { children, .. } => children.iter().find_map(|c| c.first_group()),
        }
    }

    pub fn first_group_mut(&mut self) -> Option<&mut TabGroup> {
        match self {
            LayoutNode::Group(g) => Some(g),
            LayoutNode::Split { children, .. } => {
                for c in children {
                    if let Some(g) = c.first_group_mut() {
                        return Some(g);
                    }
                }
                None
            }
        }
    }

    pub fn find_group_mut(&mut self, group_id: &str) -> Option<&mut TabGroup> {
        match self {
            LayoutNode::Group(g) if g.id == group_id => Some(g),
            LayoutNode::Group(_) => None,
            LayoutNode::Split { children, .. } => {
                for c in children {
                    if let Some(g) = c.find_group_mut(group_id) {
                        return Some(g);
                    }
                }
                None
            }
        }
    }

    pub fn split_group(&mut self, group_id: &str, axis: SplitAxis, new_group: TabGroup) -> bool {
        match self {
            LayoutNode::Group(g) if g.id == group_id => {
                let old = LayoutNode::Group(g.clone());
                *self = LayoutNode::Split {
                    axis,
                    children: vec![old, LayoutNode::Group(new_group)],
                    ratios: vec![0.5, 0.5],
                };
                true
            }
            LayoutNode::Group(_) => false,
            LayoutNode::Split { children, .. } => {
                for c in children {
                    if c.split_group(group_id, axis, new_group.clone()) {
                        return true;
                    }
                }
                false
            }
        }
    }

    /// Closes tab in any group. Collapses empty groups unless it would remove the last group.
    pub fn close_tab(&mut self, tab_id: &str) -> bool {
        let closed = self.close_tab_inner(tab_id);
        if closed {
            self.collapse_empty();
        }
        closed
    }

    fn close_tab_inner(&mut self, tab_id: &str) -> bool {
        match self {
            LayoutNode::Group(g) => g.close_tab(tab_id),
            LayoutNode::Split { children, .. } => {
                children.iter_mut().any(|c| c.close_tab_inner(tab_id))
            }
        }
    }

    fn collapse_empty(&mut self) {
        if let LayoutNode::Split {
            children, ratios, ..
        } = self
        {
            for c in children.iter_mut() {
                c.collapse_empty();
            }
            let mut i = 0;
            while i < children.len() {
                let is_empty_group =
                    matches!(&children[i], LayoutNode::Group(g) if g.tabs.is_empty());
                let is_empty_split =
                    matches!(&children[i], LayoutNode::Split { children: c, .. } if c.is_empty());
                if (is_empty_group || is_empty_split) && children.len() > 1 {
                    children.remove(i);
                    if i < ratios.len() {
                        ratios.remove(i);
                    }
                } else {
                    i += 1;
                }
            }
            Self::normalize_ratios(ratios);
            if children.len() == 1 {
                *self = children.remove(0);
            }
        }
    }

    fn normalize_ratios(ratios: &mut [f32]) {
        let sum: f32 = ratios.iter().sum();
        if sum > 0.0 {
            for r in ratios.iter_mut() {
                *r /= sum;
            }
        } else if !ratios.is_empty() {
            let v = 1.0 / ratios.len() as f32;
            for r in ratios.iter_mut() {
                *r = v;
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PanelPosition {
    Left,
    Right,
    Bottom,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolPanel {
    pub id: String,
    pub title: String,
    pub position: PanelPosition,
    pub visible: bool,
}

fn default_left_width() -> f32 {
    280.0
}

fn default_right_width() -> f32 {
    220.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceLayout {
    pub editor: LayoutNode,
    pub panels: Vec<ToolPanel>,
    #[serde(default = "default_left_width")]
    pub left_width: f32,
    #[serde(default = "default_right_width")]
    pub right_width: f32,
}

impl WorkspaceLayout {
    pub fn new_single_group(group_id: impl Into<String>) -> Self {
        Self {
            editor: LayoutNode::group(group_id),
            left_width: default_left_width(),
            right_width: default_right_width(),
            panels: vec![
                ToolPanel {
                    id: "left".into(),
                    title: "Left".into(),
                    position: PanelPosition::Left,
                    visible: true,
                },
                ToolPanel {
                    id: "right".into(),
                    title: "Right".into(),
                    position: PanelPosition::Right,
                    visible: false,
                },
                ToolPanel {
                    id: "bottom".into(),
                    title: "Bottom".into(),
                    position: PanelPosition::Bottom,
                    visible: false,
                },
            ],
        }
    }

    pub fn toggle_panel(&mut self, id: &str) -> bool {
        if let Some(p) = self.panels.iter_mut().find(|p| p.id == id) {
            p.visible = !p.visible;
            true
        } else {
            false
        }
    }

    pub fn save_to_file(&self, path: impl AsRef<std::path::Path>) -> std::io::Result<()> {
        if let Some(parent) = path.as_ref().parent() {
            std::fs::create_dir_all(parent)?;
        }
        let s = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        std::fs::write(path, s)
    }

    pub fn load_from_file(path: impl AsRef<std::path::Path>) -> std::io::Result<Self> {
        let s = std::fs::read_to_string(path)?;
        serde_json::from_str(&s).map_err(std::io::Error::other)
    }
}

/// Persisted editor session: open tab paths, active tab, cursor and scroll.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SessionState {
    pub workspace: Option<String>,
    pub tabs: Vec<String>,
    pub active: Option<String>,
    pub cursor: usize,
    pub scroll: usize,
}

impl SessionState {
    pub fn save_to_file(&self, path: impl AsRef<std::path::Path>) -> std::io::Result<()> {
        if let Some(parent) = path.as_ref().parent() {
            std::fs::create_dir_all(parent)?;
        }
        let s = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        std::fs::write(path, s)
    }

    pub fn load_from_file(path: impl AsRef<std::path::Path>) -> std::io::Result<Self> {
        let s = std::fs::read_to_string(path)?;
        serde_json::from_str(&s).map_err(std::io::Error::other)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_tab_reorders() {
        let mut g = TabGroup::new("g1");
        g.open_tab(Tab {
            id: "a".into(),
            title: "A".into(),
        });
        g.open_tab(Tab {
            id: "b".into(),
            title: "B".into(),
        });
        g.open_tab(Tab {
            id: "c".into(),
            title: "C".into(),
        });
        assert!(g.move_tab("c", -1));
        assert_eq!(
            g.tabs.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(),
            vec!["a", "c", "b"]
        );
        assert!(!g.move_tab("a", -1));
        assert!(g.move_tab("a", 1));
        assert_eq!(g.tabs[0].id, "c");
    }

    #[test]
    fn layout_file_round_trip_and_legacy_defaults() {
        let dir = std::env::temp_dir().join(format!("keel-layout-{}", std::process::id()));
        let path = dir.join("layout.json");
        let mut l = WorkspaceLayout::new_single_group("g1");
        l.left_width = 321.0;
        l.right_width = 123.0;
        l.save_to_file(&path).unwrap();
        let loaded = WorkspaceLayout::load_from_file(&path).unwrap();
        assert_eq!(loaded, l);
        // Legacy file without width fields loads with defaults
        let mut v = serde_json::to_value(&l).unwrap();
        v.as_object_mut().unwrap().remove("left_width");
        v.as_object_mut().unwrap().remove("right_width");
        std::fs::write(&path, serde_json::to_string(&v).unwrap()).unwrap();
        let legacy = WorkspaceLayout::load_from_file(&path).unwrap();
        assert_eq!(legacy.left_width, 280.0);
        assert_eq!(legacy.right_width, 220.0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn session_state_round_trip() {
        let dir = std::env::temp_dir().join(format!("keel-session-{}", std::process::id()));
        let path = dir.join("session.json");
        let st = SessionState {
            workspace: Some("/ws".into()),
            tabs: vec!["/a.rs".into(), "/b.rs".into()],
            active: Some("/b.rs".into()),
            cursor: 42,
            scroll: 3,
        };
        st.save_to_file(&path).unwrap();
        let loaded = SessionState::load_from_file(&path).unwrap();
        assert_eq!(st, loaded);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn tab_open_close_and_active() {
        let mut g = TabGroup::new("g1");
        g.open_tab(Tab {
            id: "a".into(),
            title: "A".into(),
        });
        g.open_tab(Tab {
            id: "b".into(),
            title: "B".into(),
        });
        assert_eq!(g.active_tab.as_deref(), Some("b"));
        assert!(g.close_tab("b"));
        assert_eq!(g.active_tab.as_deref(), Some("a"));
    }

    #[test]
    fn split_and_collapse_empty_group() {
        let mut layout = LayoutNode::group("g1");
        if let Some(g) = layout.find_group_mut("g1") {
            g.open_tab(Tab {
                id: "root".into(),
                title: "Root".into(),
            });
        }
        layout.split_group("g1", SplitAxis::Vertical, TabGroup::new("g2"));
        if let Some(g) = layout.find_group_mut("g2") {
            g.open_tab(Tab {
                id: "t1".into(),
                title: "T1".into(),
            });
        }
        assert!(layout.close_tab("t1"));
        // g2 became empty and should collapse, leaving g1
        match &layout {
            LayoutNode::Group(g) => assert_eq!(g.id, "g1"),
            _ => panic!("expected collapsed to single group"),
        }
    }

    #[test]
    fn layout_panels_toggle() {
        let mut wl = WorkspaceLayout::new_single_group("g1");
        assert!(wl.panels.iter().any(|p| p.id == "left" && p.visible));
        wl.toggle_panel("left");
        assert!(wl.panels.iter().any(|p| p.id == "left" && !p.visible));
    }
}
