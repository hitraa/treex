use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use ignore::WalkBuilder;
use serde::Serialize;

use crate::cli::{Cli, SortBy};
use crate::error::TreexError;
use crate::filter::PatternFilter;

/// Kind of filesystem entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryKind {
    Directory,
    File,
    Symlink,
}

/// A single node in the resolved directory tree.
#[derive(Debug, Clone, Serialize)]
pub struct TreeNode {
    pub name: String,
    pub path: String,
    pub kind: EntryKind,
    pub size: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symlink_target: Option<String>,
    #[serde(skip)]
    pub is_broken_symlink: bool,
    #[serde(skip)]
    pub is_executable: bool,
    #[serde(skip)]
    pub modified: Option<SystemTime>,
    #[serde(skip)]
    pub mode: Option<u32>,
    #[serde(skip)]
    pub readonly: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub truncated_count: Option<usize>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<TreeNode>,
}

/// Aggregated counts for the summary footer.
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct TreeStats {
    pub directories: usize,
    pub files: usize,
}

/// Walk `cli.path` and construct a sorted, filtered `TreeNode` root.
pub fn build_tree(cli: &Cli) -> Result<(TreeNode, TreeStats), TreexError> {
    if !cli.path.exists() {
        return Err(TreexError::InvalidPath(format!(
            "path does not exist: {}",
            cli.path.display()
        )));
    }
    if !cli.path.is_dir() {
        return Err(TreexError::InvalidPath(format!(
            "PATH must be a directory: {}",
            cli.path.display()
        )));
    }

    let root_canonical = fs::canonicalize(&cli.path)?;
    let filter = PatternFilter::new(&cli.ignore, &cli.pattern)?;

    let mut builder = WalkBuilder::new(&root_canonical);
    builder
        .hidden(!cli.all)
        .follow_links(cli.follow_links)
        .git_ignore(!cli.no_gitignore)
        .git_global(!cli.no_gitignore)
        .git_exclude(!cli.no_gitignore)
        .ignore(!cli.no_gitignore)
        .parents(!cli.no_gitignore);

    if let Some(depth) = cli.level {
        builder.max_depth(Some(depth));
    }

    // Collect entries keyed by relative path components so we can assemble a clean tree.
    let mut raw_entries: Vec<RawEntry> = Vec::new();

    for result in builder.build() {
        let entry = match result {
            Ok(e) => e,
            Err(err) => {
                eprintln!("treex: warning: {err}");
                continue;
            }
        };

        let entry_path = entry.path();
        if entry_path == root_canonical {
            continue;
        }

        let Ok(rel) = entry_path.strip_prefix(&root_canonical) else {
            continue;
        };

        let rel_str = rel.to_string_lossy().replace('\\', "/");
        let name = entry.file_name().to_string_lossy().into_owned();

        // Skip .git directory by default unless --no-gitignore is explicitly set.
        if !cli.no_gitignore && name == ".git" {
            continue;
        }

        if filter.is_ignored(&rel_str, &name) {
            continue;
        }

        let symlink_meta = fs::symlink_metadata(entry_path);
        let is_symlink = symlink_meta
            .as_ref()
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false);

        let is_dir = if cli.follow_links {
            entry_path.is_dir()
        } else {
            !is_symlink && symlink_meta.as_ref().map(|m| m.is_dir()).unwrap_or(false)
        };

        let kind = if is_symlink && !cli.follow_links {
            EntryKind::Symlink
        } else if is_dir {
            EntryKind::Directory
        } else {
            EntryKind::File
        };

        if cli.dirs_only && !cli.du && kind != EntryKind::Directory {
            continue;
        }

        if kind != EntryKind::Directory && !filter.is_included(&rel_str, &name) {
            continue;
        }

        let meta = if cli.follow_links {
            fs::metadata(entry_path).ok()
        } else {
            symlink_meta.ok()
        };

        let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
        let modified = meta.as_ref().and_then(|m| m.modified().ok());
        let readonly = meta
            .as_ref()
            .map(|m| m.permissions().readonly())
            .unwrap_or(false);
        let (mode, is_executable) = extract_unix_perms(meta.as_ref(), kind);

        let (symlink_target, is_broken_symlink) = if kind == EntryKind::Symlink {
            let target = fs::read_link(entry_path)
                .ok()
                .map(|p| p.to_string_lossy().into_owned());
            let broken = fs::metadata(entry_path).is_err();
            (target, broken)
        } else {
            (None, false)
        };

        let display_path = build_display_path(&cli.path, rel);

        raw_entries.push(RawEntry {
            rel_components: rel
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect(),
            node: TreeNode {
                name,
                path: display_path,
                kind,
                size,
                symlink_target,
                is_broken_symlink,
                is_executable,
                modified,
                mode,
                readonly,
                truncated_count: None,
                children: Vec::new(),
            },
        });
    }

    let root_display = cli.path.to_string_lossy().into_owned();
    let root_meta = fs::metadata(&root_canonical).ok();
    let mut root = TreeNode {
        name: root_display.clone(),
        path: root_display,
        kind: EntryKind::Directory,
        size: root_meta.as_ref().map(|m| m.len()).unwrap_or(0),
        symlink_target: None,
        is_broken_symlink: false,
        is_executable: false,
        modified: root_meta.as_ref().and_then(|m| m.modified().ok()),
        mode: None,
        readonly: false,
        truncated_count: None,
        children: Vec::new(),
    };

    assemble_tree(&mut root, raw_entries);

    if cli.du {
        compute_recursive_sizes(&mut root);
    }

    if cli.dirs_only && cli.du {
        retain_dirs_only(&mut root);
    }

    if cli.prune || filter.has_include_filter() {
        prune_empty_dirs(&mut root);
    }

    if let Some(limit) = cli.filelimit {
        apply_filelimit(&mut root, limit);
    }

    sort_tree(&mut root, cli.sort, !cli.no_dirs_first, cli.reverse);

    let mut stats = TreeStats::default();
    count_stats(&root, &mut stats);

    Ok((root, stats))
}

struct RawEntry {
    rel_components: Vec<String>,
    node: TreeNode,
}

fn build_display_path(base: &Path, rel: &Path) -> String {
    let mut combined = PathBuf::from(base);
    combined.push(rel);
    combined.to_string_lossy().into_owned()
}

fn assemble_tree(root: &mut TreeNode, entries: Vec<RawEntry>) {
    // Sort by depth so parents are inserted before children.
    let mut by_depth: BTreeMap<usize, Vec<RawEntry>> = BTreeMap::new();
    for entry in entries {
        by_depth
            .entry(entry.rel_components.len())
            .or_default()
            .push(entry);
    }

    for (_depth, level_entries) in by_depth {
        for entry in level_entries {
            insert_node(root, &entry.rel_components, entry.node);
        }
    }
}

fn insert_node(current: &mut TreeNode, components: &[String], node: TreeNode) {
    if components.len() == 1 {
        if !current.children.iter().any(|c| c.name == node.name) {
            current.children.push(node);
        }
        return;
    }

    let head = &components[0];
    if let Some(child) = current.children.iter_mut().find(|c| c.name == *head) {
        insert_node(child, &components[1..], node);
    }
}

fn retain_dirs_only(node: &mut TreeNode) {
    node.children.retain(|c| c.kind == EntryKind::Directory);
    for child in &mut node.children {
        retain_dirs_only(child);
    }
}

fn compute_recursive_sizes(node: &mut TreeNode) -> u64 {
    if node.kind != EntryKind::Directory {
        return node.size;
    }
    let mut total = 0u64;
    for child in &mut node.children {
        total = total.saturating_add(compute_recursive_sizes(child));
    }
    node.size = total;
    total
}

fn prune_empty_dirs(node: &mut TreeNode) {
    for child in &mut node.children {
        if child.kind == EntryKind::Directory {
            prune_empty_dirs(child);
        }
    }
    node.children
        .retain(|c| c.kind != EntryKind::Directory || !c.children.is_empty());
}

fn apply_filelimit(node: &mut TreeNode, limit: usize) {
    if node.kind != EntryKind::Directory {
        return;
    }
    if node.children.len() > limit {
        let total = node.children.len();
        node.children.clear();
        node.truncated_count = Some(total);
        return;
    }
    for child in &mut node.children {
        apply_filelimit(child, limit);
    }
}

fn sort_tree(node: &mut TreeNode, sort_by: SortBy, dirs_first: bool, reverse: bool) {
    for child in &mut node.children {
        if child.kind == EntryKind::Directory {
            sort_tree(child, sort_by, dirs_first, reverse);
        }
    }

    node.children.sort_by(|a, b| {
        if dirs_first {
            let a_dir = a.kind == EntryKind::Directory;
            let b_dir = b.kind == EntryKind::Directory;
            if a_dir != b_dir {
                return if a_dir {
                    Ordering::Less
                } else {
                    Ordering::Greater
                };
            }
        }

        let ord = match sort_by {
            SortBy::Name => a
                .name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then_with(|| a.name.cmp(&b.name)),
            SortBy::Size => a.size.cmp(&b.size).then_with(|| a.name.cmp(&b.name)),
            SortBy::Mtime => a
                .modified
                .cmp(&b.modified)
                .then_with(|| a.name.cmp(&b.name)),
            SortBy::Ext => {
                let ext_a = Path::new(&a.name)
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                let ext_b = Path::new(&b.name)
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                ext_a.cmp(&ext_b).then_with(|| a.name.cmp(&b.name))
            }
        };

        if reverse {
            ord.reverse()
        } else {
            ord
        }
    });
}

fn count_stats(node: &TreeNode, stats: &mut TreeStats) {
    for child in &node.children {
        if child.kind == EntryKind::Directory {
            stats.directories += 1;
            count_stats(child, stats);
        } else {
            stats.files += 1;
        }
    }
}

#[cfg(unix)]
fn extract_unix_perms(meta: Option<&fs::Metadata>, kind: EntryKind) -> (Option<u32>, bool) {
    use std::os::unix::fs::PermissionsExt;
    let Some(m) = meta else {
        return (None, false);
    };
    let mode = m.permissions().mode();
    let is_exec = kind == EntryKind::File && (mode & 0o111 != 0);
    (Some(mode), is_exec)
}

#[cfg(not(unix))]
fn extract_unix_perms(_meta: Option<&fs::Metadata>, _kind: EntryKind) -> (Option<u32>, bool) {
    (None, false)
}
