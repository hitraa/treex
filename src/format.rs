use std::env;
use std::io::{self, IsTerminal, Write};
use std::path::Path;
use std::time::SystemTime;

use chrono::{DateTime, Local};
use serde::Serialize;

use crate::cli::{Charset, Cli, ColorMode, OutputFormat};
use crate::tree::{EntryKind, TreeNode, TreeStats};

#[derive(Serialize)]
struct JsonReport<'a> {
    root: &'a TreeNode,
    stats: TreeStats,
}

struct BoxChars {
    vertical: &'static str,
    space: &'static str,
    branch: &'static str,
    last: &'static str,
}

const UNICODE_CHARS: BoxChars = BoxChars {
    vertical: "│   ",
    space: "    ",
    branch: "├── ",
    last: "└── ",
};

const ASCII_CHARS: BoxChars = BoxChars {
    vertical: "|   ",
    space: "    ",
    branch: "|-- ",
    last: "`-- ",
};

/// Render the tree to `out` according to `cli` options.
pub fn render(root: &TreeNode, stats: TreeStats, cli: &Cli, out: &mut dyn Write) -> io::Result<()> {
    match cli.effective_format() {
        OutputFormat::Json => {
            let report = JsonReport { root, stats };
            serde_json::to_writer_pretty(&mut *out, &report).map_err(io::Error::other)?;
            writeln!(out)
        }
        OutputFormat::Markdown => render_markdown(root, stats, cli, out),
        OutputFormat::Tree => render_text_tree(root, stats, cli, out),
    }
}

fn render_text_tree(
    root: &TreeNode,
    stats: TreeStats,
    cli: &Cli,
    out: &mut dyn Write,
) -> io::Result<()> {
    let use_color = should_use_color(cli.color);
    let chars = match cli.charset {
        Charset::Unicode => &UNICODE_CHARS,
        Charset::Ascii => &ASCII_CHARS,
    };

    if use_color {
        writeln!(out, "\x1b[1;34m{}\x1b[0m", root.name)?;
    } else {
        writeln!(out, "{}", root.name)?;
    }

    let total = root.children.len();
    for (idx, child) in root.children.iter().enumerate() {
        let is_last = idx + 1 == total && root.truncated_count.is_none();
        render_node(child, "", is_last, cli, chars, use_color, out)?;
    }

    if let Some(count) = root.truncated_count {
        writeln!(out, "{}[... {count} entries omitted]", chars.last)?;
    }

    if !cli.noreport {
        let dir_lbl = if stats.directories == 1 {
            "directory"
        } else {
            "directories"
        };
        let file_lbl = if stats.files == 1 { "file" } else { "files" };
        writeln!(
            out,
            "\n{} {}, {} {}",
            stats.directories, dir_lbl, stats.files, file_lbl
        )?;
    }

    Ok(())
}

fn render_node(
    node: &TreeNode,
    prefix: &str,
    is_last: bool,
    cli: &Cli,
    chars: &BoxChars,
    use_color: bool,
    out: &mut dyn Write,
) -> io::Result<()> {
    let connector = if is_last { chars.last } else { chars.branch };
    write!(out, "{prefix}{connector}")?;

    if cli.perms {
        write!(out, "[{}] ", format_perms(node))?;
    }

    if cli.date {
        write!(out, "[{}] ", format_date(node.modified))?;
    }

    if cli.icons {
        write!(out, "{} ", icon_for(node))?;
    }

    let display_name = if cli.full_path {
        &node.path
    } else {
        &node.name
    };

    write_colored_name(out, node, display_name, use_color)?;

    if let Some(target) = &node.symlink_target {
        if use_color && node.is_broken_symlink {
            write!(out, " -> \x1b[1;31m{target} [broken]\x1b[0m")?;
        } else if node.is_broken_symlink {
            write!(out, " -> {target} [broken]")?;
        } else {
            write!(out, " -> {target}")?;
        }
    }

    if cli.show_size() {
        write!(out, "  [{}]", human_size(node.size))?;
    }

    writeln!(out)?;

    let child_prefix = if is_last {
        format!("{prefix}{}", chars.space)
    } else {
        format!("{prefix}{}", chars.vertical)
    };

    let total = node.children.len();
    for (idx, child) in node.children.iter().enumerate() {
        let child_last = idx + 1 == total && node.truncated_count.is_none();
        render_node(child, &child_prefix, child_last, cli, chars, use_color, out)?;
    }

    if let Some(count) = node.truncated_count {
        writeln!(
            out,
            "{child_prefix}{}[... {count} entries omitted]",
            chars.last
        )?;
    }

    Ok(())
}

fn render_markdown(
    root: &TreeNode,
    stats: TreeStats,
    cli: &Cli,
    out: &mut dyn Write,
) -> io::Result<()> {
    writeln!(out, "- **{}**", root.name)?;
    for child in &root.children {
        render_markdown_node(child, 1, cli, out)?;
    }
    if !cli.noreport {
        let dir_lbl = if stats.directories == 1 {
            "directory"
        } else {
            "directories"
        };
        let file_lbl = if stats.files == 1 { "file" } else { "files" };
        writeln!(
            out,
            "\n_{} {}, {} {}_",
            stats.directories, dir_lbl, stats.files, file_lbl
        )?;
    }
    Ok(())
}

fn render_markdown_node(
    node: &TreeNode,
    depth: usize,
    cli: &Cli,
    out: &mut dyn Write,
) -> io::Result<()> {
    let indent = "  ".repeat(depth);
    let label = if cli.full_path {
        &node.path
    } else {
        &node.name
    };
    let mut extra = String::new();
    if let Some(target) = &node.symlink_target {
        extra.push_str(&format!(" -> `{target}`"));
    }
    if cli.show_size() {
        extra.push_str(&format!(" ({})", human_size(node.size)));
    }
    if node.kind == EntryKind::Directory {
        writeln!(out, "{indent}- **{label}/**{extra}")?;
    } else {
        writeln!(out, "{indent}- `{label}`{extra}")?;
    }
    for child in &node.children {
        render_markdown_node(child, depth + 1, cli, out)?;
    }
    Ok(())
}

fn write_colored_name(
    out: &mut dyn Write,
    node: &TreeNode,
    name: &str,
    use_color: bool,
) -> io::Result<()> {
    if !use_color {
        return write!(out, "{name}");
    }
    let code = match node.kind {
        EntryKind::Directory => "\x1b[1;34m", // bold blue
        EntryKind::Symlink => {
            if node.is_broken_symlink {
                "\x1b[1;31m" // bold red
            } else {
                "\x1b[1;36m" // bold cyan
            }
        }
        EntryKind::File => {
            if node.is_executable {
                "\x1b[1;32m" // bold green
            } else {
                ""
            }
        }
    };
    if code.is_empty() {
        write!(out, "{name}")
    } else {
        write!(out, "{code}{name}\x1b[0m")
    }
}

/// Determine whether ANSI color codes should be emitted.
pub fn should_use_color(mode: ColorMode) -> bool {
    match mode {
        ColorMode::Always => true,
        ColorMode::Never => false,
        ColorMode::Auto => {
            if env::var_os("NO_COLOR").is_some() {
                return false;
            }
            if env::var_os("CLICOLOR_FORCE").is_some_and(|v| v != "0") {
                return true;
            }
            io::stdout().is_terminal()
        }
    }
}

/// Format bytes into human-readable binary units (`B`, `KiB`, `MiB`, ...).
pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
    if bytes < 1024 {
        return format!("{bytes}B");
    }
    let mut val = bytes as f64;
    let mut idx = 0usize;
    while val >= 1024.0 && idx + 1 < UNITS.len() {
        val /= 1024.0;
        idx += 1;
    }
    format!("{val:.1}{}", UNITS[idx])
}

/// Format file permissions cross-platform.
pub fn format_perms(node: &TreeNode) -> String {
    if let Some(mode) = node.mode {
        let file_char = match node.kind {
            EntryKind::Directory => 'd',
            EntryKind::Symlink => 'l',
            EntryKind::File => '-',
        };
        let bits = [
            (0o400, 'r'),
            (0o200, 'w'),
            (0o100, 'x'),
            (0o040, 'r'),
            (0o020, 'w'),
            (0o010, 'x'),
            (0o004, 'r'),
            (0o002, 'w'),
            (0o001, 'x'),
        ];
        let mut s = String::with_capacity(10);
        s.push(file_char);
        for (mask, ch) in bits {
            s.push(if mode & mask != 0 { ch } else { '-' });
        }
        s
    } else if node.readonly {
        "r--".to_string()
    } else {
        "rw-".to_string()
    }
}

/// Format a `SystemTime` as `YYYY-MM-DD HH:MM`.
pub fn format_date(time: Option<SystemTime>) -> String {
    let Some(t) = time else {
        return "---- -- -- --:--".to_string();
    };
    let dt: DateTime<Local> = t.into();
    dt.format("%Y-%m-%d %H:%M").to_string()
}

/// Return a Nerd Font icon for the given entry.
pub fn icon_for(node: &TreeNode) -> &'static str {
    match node.kind {
        EntryKind::Directory => "\u{f07b}", // nf-fa-folder
        EntryKind::Symlink => "\u{f0c1}",   // nf-fa-link
        EntryKind::File => {
            let ext = Path::new(&node.name)
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_lowercase();
            match ext.as_str() {
                "rs" => "\u{e7a8}",
                "py" => "\u{e73c}",
                "js" | "mjs" | "cjs" => "\u{e74e}",
                "ts" | "tsx" => "\u{e628}",
                "go" => "\u{e627}",
                "md" | "markdown" => "\u{e73e}",
                "json" => "\u{e60b}",
                "toml" | "yaml" | "yml" => "\u{e615}",
                "sh" | "bash" | "zsh" => "\u{f489}",
                "lock" => "\u{f023}",
                _ => "\u{f15b}", // nf-fa-file
            }
        }
    }
}
