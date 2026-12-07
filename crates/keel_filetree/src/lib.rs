use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileNode {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub expanded: bool,
    pub depth: usize,
    pub children: Vec<FileNode>,
    pub children_loaded: bool,
}

impl FileNode {
    pub fn dir(path: PathBuf, depth: usize) -> Self {
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        Self {
            path,
            name,
            is_dir: true,
            expanded: false,
            depth,
            children: Vec::new(),
            children_loaded: false,
        }
    }

    pub fn file(path: PathBuf, depth: usize) -> Self {
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        Self {
            path,
            name,
            is_dir: false,
            expanded: false,
            depth,
            children: Vec::new(),
            children_loaded: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct FileTree {
    pub root: Option<FileNode>,
    pub show_hidden: bool,
}

impl Default for FileTree {
    fn default() -> Self {
        Self::new()
    }
}

impl FileTree {
    pub fn new() -> Self {
        Self {
            root: None,
            show_hidden: false,
        }
    }

    pub fn set_show_hidden(&mut self, show: bool) -> io::Result<()> {
        self.show_hidden = show;
        self.refresh()
    }

    pub fn set_root(&mut self, path: impl AsRef<Path>) -> io::Result<()> {
        let path = path.as_ref().to_path_buf();
        let mut node = FileNode::dir(path, 0);
        node.expanded = true;
        load_children(&mut node, self.show_hidden)?;
        node.children_loaded = true;
        self.root = Some(node);
        Ok(())
    }

    pub fn toggle(&mut self, path: &Path) -> io::Result<()> {
        let hidden = self.show_hidden;
        if let Some(root) = self.root.as_mut() {
            toggle_node(root, path, hidden)?;
        }
        Ok(())
    }

    pub fn visible_rows(&self) -> Vec<FileRow> {
        let mut rows = Vec::new();
        if let Some(root) = &self.root {
            collect_rows(root, &mut rows);
        }
        rows
    }

    pub fn refresh(&mut self) -> io::Result<()> {
        let hidden = self.show_hidden;
        if let Some(root) = self.root.as_mut() {
            refresh_node(root, hidden)?;
        }
        Ok(())
    }

    pub fn reveal(&mut self, path: &Path) -> io::Result<()> {
        if let Some(root) = self.root.as_mut() {
            reveal_node(root, path)?;
        }
        Ok(())
    }

    pub fn create_file(&mut self, path: impl AsRef<Path>) -> io::Result<()> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, "")?;
        self.refresh()
    }

    pub fn create_dir(&mut self, path: impl AsRef<Path>) -> io::Result<()> {
        fs::create_dir_all(path.as_ref())?;
        self.refresh()
    }

    pub fn delete_path(&mut self, path: impl AsRef<Path>) -> io::Result<()> {
        let path = path.as_ref();
        let meta = fs::symlink_metadata(path)?;
        if meta.is_dir() {
            fs::remove_dir_all(path)?;
        } else {
            fs::remove_file(path)?;
        }
        self.refresh()
    }

    pub fn rename_path(&mut self, from: impl AsRef<Path>, to: impl AsRef<Path>) -> io::Result<()> {
        fs::rename(from.as_ref(), to.as_ref())?;
        self.refresh()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRow {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub expanded: bool,
    pub depth: usize,
}

fn load_children(node: &mut FileNode, show_hidden: bool) -> io::Result<()> {
    if !node.is_dir {
        return Ok(());
    }
    let mut entries: Vec<_> = match fs::read_dir(&node.path) {
        Ok(rd) => rd
            .filter_map(|e| e.ok())
            .filter(|e| show_hidden || !e.file_name().to_string_lossy().starts_with('.'))
            .collect(),
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => return Ok(()),
        Err(e) => return Err(e),
    };
    entries.sort_by(|a, b| {
        let ad = a.file_type().map(|t| t.is_dir()).unwrap_or(false);
        let bd = b.file_type().map(|t| t.is_dir()).unwrap_or(false);
        bd.cmp(&ad).then_with(|| {
            a.file_name()
                .to_string_lossy()
                .to_lowercase()
                .cmp(&b.file_name().to_string_lossy().to_lowercase())
        })
    });
    node.children = entries
        .into_iter()
        .map(|e| {
            let p = e.path();
            let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
            if is_dir {
                FileNode::dir(p, node.depth + 1)
            } else {
                FileNode::file(p, node.depth + 1)
            }
        })
        .collect();
    node.children_loaded = true;
    Ok(())
}

fn toggle_node(node: &mut FileNode, path: &Path, show_hidden: bool) -> io::Result<bool> {
    if node.path == path {
        if node.is_dir {
            node.expanded = !node.expanded;
            if node.expanded && !node.children_loaded {
                load_children(node, show_hidden)?;
            }
        }
        return Ok(true);
    }
    if node.is_dir && node.expanded {
        for child in &mut node.children {
            if toggle_node(child, path, show_hidden)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn collect_rows(node: &FileNode, rows: &mut Vec<FileRow>) {
    rows.push(FileRow {
        path: node.path.clone(),
        name: node.name.clone(),
        is_dir: node.is_dir,
        expanded: node.expanded,
        depth: node.depth,
    });
    if node.is_dir && node.expanded {
        for c in &node.children {
            collect_rows(c, rows);
        }
    }
}

fn reveal_node(node: &mut FileNode, target: &Path) -> io::Result<bool> {
    if node.path == target {
        return Ok(true);
    }
    if !node.is_dir {
        return Ok(false);
    }
    // Check if target is under this node
    let is_ancestor = target.starts_with(&node.path);
    if !is_ancestor {
        return Ok(false);
    }
    if !node.children_loaded {
        load_children(node, false)?;
    }
    node.expanded = true;
    for child in &mut node.children {
        if reveal_node(child, target)? {
            return Ok(true);
        }
    }
    Ok(is_ancestor)
}

fn refresh_node(node: &mut FileNode, show_hidden: bool) -> io::Result<()> {
    if !node.is_dir {
        return Ok(());
    }
    if !node.children_loaded {
        return Ok(());
    }
    let old_expanded: std::collections::BTreeMap<PathBuf, bool> = node
        .children
        .iter()
        .filter(|c| c.is_dir)
        .map(|c| (c.path.clone(), c.expanded))
        .collect();
    load_children(node, show_hidden)?;
    for c in &mut node.children {
        if c.is_dir
            && let Some(expanded) = old_expanded.get(&c.path)
        {
            c.expanded = *expanded;
            if c.expanded {
                load_children(c, show_hidden)?;
                refresh_node(c, show_hidden)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn tmp(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let p = std::env::temp_dir().join(format!("keel_ft_{name}_{nanos}"));
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn filetree_lazy_expand_and_rows() {
        let root = tmp("lazy");
        fs::create_dir_all(root.join("dir")).unwrap();
        fs::write(root.join("dir/a.txt"), "a").unwrap();
        fs::write(root.join("b.txt"), "b").unwrap();
        let mut ft = FileTree::new();
        ft.set_root(&root).unwrap();
        let rows = ft.visible_rows();
        // root + dir + b.txt
        assert!(rows.iter().any(|r| r.name == "dir" && r.is_dir));
        assert!(rows.iter().any(|r| r.name == "b.txt"));
        // dir not expanded, so a.txt not visible
        assert!(!rows.iter().any(|r| r.name == "a.txt"));
        ft.toggle(&root.join("dir")).unwrap();
        let rows = ft.visible_rows();
        assert!(rows.iter().any(|r| r.name == "a.txt"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn hidden_files_filtered() {
        let root = tmp("hidden");
        fs::write(root.join(".secret"), "s").unwrap();
        fs::write(root.join("visible.txt"), "v").unwrap();
        let mut ft = FileTree::new();
        ft.set_root(&root).unwrap();
        let rows = ft.visible_rows();
        assert!(rows.iter().any(|r| r.name == "visible.txt"));
        assert!(!rows.iter().any(|r| r.name == ".secret"));
        ft.set_show_hidden(true).unwrap();
        let rows = ft.visible_rows();
        assert!(rows.iter().any(|r| r.name == ".secret"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn create_rename_delete() {
        let root = tmp("ops");
        let mut ft = FileTree::new();
        ft.set_root(&root).unwrap();
        let f = root.join("a.txt");
        ft.create_file(&f).unwrap();
        assert!(f.exists());
        let f2 = root.join("b.txt");
        ft.rename_path(&f, &f2).unwrap();
        assert!(!f.exists());
        assert!(f2.exists());
        let d = root.join("sub");
        ft.create_dir(&d).unwrap();
        assert!(d.is_dir());
        ft.delete_path(&f2).unwrap();
        assert!(!f2.exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn reveal_expands_ancestors() {
        let root = tmp("reveal");
        fs::create_dir_all(root.join("a/b")).unwrap();
        let f = root.join("a/b/c.txt");
        fs::write(&f, "c").unwrap();
        let mut ft = FileTree::new();
        ft.set_root(&root).unwrap();
        ft.reveal(&f).unwrap();
        let rows = ft.visible_rows();
        assert!(rows.iter().any(|r| r.path == f));
        let _ = fs::remove_dir_all(root);
    }
}
