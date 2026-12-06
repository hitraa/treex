use std::path::PathBuf;

use clap::{Parser, ValueEnum};

/// Fast, lightweight, cross-platform, git-aware directory tree CLI.
#[derive(Debug, Parser)]
#[command(
    name = "treex",
    version,
    about = "A fast, lightweight, cross-platform, git-aware directory tree CLI",
    long_about = None
)]
pub struct Cli {
    /// Target directory path to display
    #[arg(value_name = "PATH", default_value = ".")]
    pub path: PathBuf,

    /// Show hidden files and directories
    #[arg(short = 'a', long = "all")]
    pub all: bool,

    /// List directories only
    #[arg(short = 'd', long = "dirs")]
    pub dirs_only: bool,

    /// Maximum display depth of the directory tree
    #[arg(short = 'L', long = "level", value_name = "N")]
    pub level: Option<usize>,

    /// Ignore files/directories matching glob pattern(s), e.g. -I '(node_modules|*.log)'
    #[arg(short = 'I', long = "ignore", value_name = "PATTERN")]
    pub ignore: Vec<String>,

    /// Include only files matching glob pattern(s), e.g. -P '*.rs'
    #[arg(short = 'P', long = "pattern", value_name = "PATTERN")]
    pub pattern: Vec<String>,

    /// Print the full path prefix for each file
    #[arg(short = 'f', long = "full-path")]
    pub full_path: bool,

    /// Print the human-readable size of each entry
    #[arg(short = 's', long = "size")]
    pub size: bool,

    /// Compute recursive directory sizes (implies -s)
    #[arg(long = "du")]
    pub du: bool,

    /// Show file permissions
    #[arg(short = 'p', long = "perms")]
    pub perms: bool,

    /// Show last modification time
    #[arg(short = 'D', long = "date")]
    pub date: bool,

    /// Follow symbolic links
    #[arg(short = 'l', long = "follow")]
    pub follow_links: bool,

    /// Do not apply .gitignore / .ignore rules
    #[arg(long = "no-gitignore")]
    pub no_gitignore: bool,

    /// Prune empty directories from output
    #[arg(long = "prune")]
    pub prune: bool,

    /// Do not descend into directories with more than N entries
    #[arg(long = "filelimit", value_name = "N")]
    pub filelimit: Option<usize>,

    /// Sort entries by field
    #[arg(long = "sort", value_enum, default_value_t = SortBy::Name)]
    pub sort: SortBy,

    /// Reverse the sort order
    #[arg(short = 'r', long = "reverse")]
    pub reverse: bool,

    /// Group directories before files (use --no-dirs-first to mix)
    #[arg(long = "no-dirs-first")]
    pub no_dirs_first: bool,

    /// Show Nerd Font icons next to entries
    #[arg(long = "icons")]
    pub icons: bool,

    /// When to use terminal colors
    #[arg(long = "color", value_enum, default_value_t = ColorMode::Auto)]
    pub color: ColorMode,

    /// Line-drawing character set
    #[arg(long = "charset", value_enum, default_value_t = Charset::Unicode)]
    pub charset: Charset,

    /// Output format
    #[arg(long = "format", value_enum, default_value_t = OutputFormat::Tree)]
    pub format: OutputFormat,

    /// Shorthand for --format json
    #[arg(long = "json", conflicts_with_all = ["format", "markdown"])]
    pub json: bool,

    /// Shorthand for --format markdown
    #[arg(long = "markdown", conflicts_with_all = ["format", "json"])]
    pub markdown: bool,

    /// Omit the summary report footer
    #[arg(long = "noreport")]
    pub noreport: bool,
}

impl Cli {
    /// Resolve the effective output format considering shorthand flags.
    pub fn effective_format(&self) -> OutputFormat {
        if self.json {
            OutputFormat::Json
        } else if self.markdown {
            OutputFormat::Markdown
        } else {
            self.format
        }
    }

    /// Whether sizes should be displayed.
    pub fn show_size(&self) -> bool {
        self.size || self.du
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum SortBy {
    Name,
    Size,
    Mtime,
    Ext,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ColorMode {
    Auto,
    Always,
    Never,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Charset {
    Unicode,
    Ascii,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum OutputFormat {
    Tree,
    Json,
    Markdown,
}
