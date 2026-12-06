use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::process::Command;

use tempfile::TempDir;

use treex::filter::{expand_patterns, PatternFilter};
use treex::format::human_size;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_treex"))
}

fn create_file(dir: &Path, rel: &str, content: &[u8]) {
    let path = dir.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    let mut f = File::create(path).unwrap();
    f.write_all(content).unwrap();
}

#[test]
fn unit_expand_patterns_handles_parens_and_pipes() {
    let raw = vec![
        "(node_modules|*.log|build/)".to_string(),
        "*.tmp".to_string(),
    ];
    assert_eq!(
        expand_patterns(&raw),
        vec!["node_modules", "*.log", "build", "*.tmp"]
    );
}

#[test]
fn unit_pattern_filter_matches_name_and_rel_path() {
    let filter = PatternFilter::new(&["(dist|*.log)".to_string()], &["*.rs".to_string()]).unwrap();
    assert!(filter.is_ignored("dist", "dist"));
    assert!(filter.is_ignored("logs/app.log", "app.log"));
    assert!(!filter.is_ignored("src/main.rs", "main.rs"));
    assert!(filter.is_included("src/main.rs", "main.rs"));
    assert!(!filter.is_included("README.md", "README.md"));
}

#[test]
fn unit_human_size_formats_units() {
    assert_eq!(human_size(0), "0B");
    assert_eq!(human_size(512), "512B");
    assert_eq!(human_size(1024), "1.0KiB");
    assert_eq!(human_size(1536), "1.5KiB");
    assert_eq!(human_size(1024 * 1024), "1.0MiB");
}

#[test]
fn cli_version_matches_cargo_pkg_version() {
    let out = bin().arg("--version").output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        stdout.trim(),
        format!("treex {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn cli_basic_tree_and_dirs_first() {
    let tmp = TempDir::new().unwrap();
    create_file(tmp.path(), "b_file.txt", b"hello");
    create_file(tmp.path(), "a_dir/nested.rs", b"fn main() {}");

    let out = bin()
        .arg(tmp.path())
        .args(["--color", "never"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);

    // a_dir should appear before b_file.txt
    let dir_pos = stdout.find("a_dir").unwrap();
    let file_pos = stdout.find("b_file.txt").unwrap();
    assert!(dir_pos < file_pos);
    assert!(stdout.contains("1 directory, 2 files"));
}

#[test]
fn cli_hidden_files_and_dirs_only() {
    let tmp = TempDir::new().unwrap();
    create_file(tmp.path(), ".env", b"SECRET=1");
    create_file(tmp.path(), "visible.txt", b"ok");
    create_file(tmp.path(), "sub/inner.txt", b"ok");

    // Default: hidden excluded
    let out = bin()
        .arg(tmp.path())
        .args(["--color", "never"])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.contains(".env"));
    assert!(stdout.contains("visible.txt"));

    // With -a: hidden included
    let out_all = bin()
        .arg(tmp.path())
        .args(["-a", "--color", "never"])
        .output()
        .unwrap();
    let stdout_all = String::from_utf8_lossy(&out_all.stdout);
    assert!(stdout_all.contains(".env"));

    // With -d: directories only
    let out_dirs = bin()
        .arg(tmp.path())
        .args(["-d", "--color", "never"])
        .output()
        .unwrap();
    let stdout_dirs = String::from_utf8_lossy(&out_dirs.stdout);
    assert!(stdout_dirs.contains("sub"));
    assert!(!stdout_dirs.contains("visible.txt"));
    assert!(stdout_dirs.contains("1 directory, 0 files"));
}

#[test]
fn cli_nested_gitignore_and_negation() {
    let tmp = TempDir::new().unwrap();
    fs::create_dir(tmp.path().join(".git")).unwrap();
    create_file(tmp.path(), ".gitignore", b"*.log\n");
    create_file(tmp.path(), "app.log", b"ignored");
    create_file(tmp.path(), "sub/.gitignore", b"*.tmp\n!keep.tmp\n");
    create_file(tmp.path(), "sub/drop.tmp", b"ignored");
    create_file(tmp.path(), "sub/keep.tmp", b"kept");
    create_file(tmp.path(), "sub/main.rs", b"fn main() {}");

    let out = bin()
        .arg(tmp.path())
        .args(["--color", "never"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.contains("app.log"));
    assert!(!stdout.contains("drop.tmp"));
    assert!(stdout.contains("keep.tmp"));
    assert!(stdout.contains("main.rs"));

    // --no-gitignore disables .gitignore rules
    let out_no_gi = bin()
        .arg(tmp.path())
        .args(["--no-gitignore", "--color", "never"])
        .output()
        .unwrap();
    let stdout_no_gi = String::from_utf8_lossy(&out_no_gi.stdout);
    assert!(stdout_no_gi.contains("app.log"));
    assert!(stdout_no_gi.contains("drop.tmp"));
}

#[test]
fn cli_ignore_and_include_patterns_with_prune() {
    let tmp = TempDir::new().unwrap();
    create_file(tmp.path(), "src/main.rs", b"fn main() {}");
    create_file(tmp.path(), "src/notes.md", b"# notes");
    create_file(tmp.path(), "docs/guide.md", b"# guide");
    create_file(tmp.path(), "node_modules/pkg/index.js", b"");

    let out = bin()
        .arg(tmp.path())
        .args([
            "-I",
            "(node_modules|*.md)",
            "-P",
            "*.rs",
            "--prune",
            "--color",
            "never",
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("main.rs"));
    assert!(!stdout.contains("notes.md"));
    assert!(!stdout.contains("docs")); // pruned empty dir
    assert!(!stdout.contains("node_modules"));
}

#[test]
fn cli_du_computes_recursive_dir_size() {
    let tmp = TempDir::new().unwrap();
    create_file(tmp.path(), "data/a.bin", &[b'x'; 2048]);
    create_file(tmp.path(), "data/b.bin", &[b'y'; 1024]);

    let out = bin()
        .arg(tmp.path())
        .args(["-d", "--du", "--color", "never"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("data  [3.0KiB]"));
}

#[test]
fn cli_level_filelimit_and_ascii_charset() {
    let tmp = TempDir::new().unwrap();
    create_file(tmp.path(), "a/b/c/deep.txt", b"1");
    for i in 0..5 {
        create_file(tmp.path(), &format!("many/f{i}.txt"), b"x");
    }

    let out_lvl = bin()
        .arg(tmp.path())
        .args(["-L", "2", "--charset", "ascii", "--color", "never"])
        .output()
        .unwrap();
    let stdout_lvl = String::from_utf8_lossy(&out_lvl.stdout);
    assert!(stdout_lvl.contains("|-- ") || stdout_lvl.contains("`-- "));
    assert!(!stdout_lvl.contains("deep.txt"));

    let out_lim = bin()
        .arg(tmp.path())
        .args(["--filelimit", "3", "--color", "never"])
        .output()
        .unwrap();
    let stdout_lim = String::from_utf8_lossy(&out_lim.stdout);
    assert!(stdout_lim.contains("[... 5 entries omitted]"));
}

#[test]
fn cli_json_and_markdown_formats() {
    let tmp = TempDir::new().unwrap();
    create_file(tmp.path(), "src/lib.rs", b"pub fn x() {}");

    let out_json = bin().arg(tmp.path()).arg("--json").output().unwrap();
    assert!(out_json.status.success());
    let parsed: serde_json::Value = serde_json::from_slice(&out_json.stdout).unwrap();
    assert_eq!(parsed["stats"]["directories"], 1);
    assert_eq!(parsed["stats"]["files"], 1);

    let out_md = bin().arg(tmp.path()).arg("--markdown").output().unwrap();
    assert!(out_md.status.success());
    let md = String::from_utf8_lossy(&out_md.stdout);
    assert!(md.contains("- **src/**"));
    assert!(md.contains("- `lib.rs`"));
}

#[cfg(unix)]
#[test]
fn cli_symlinks_display_and_broken_indicator() {
    use std::os::unix::fs::symlink;

    let tmp = TempDir::new().unwrap();
    create_file(tmp.path(), "real.txt", b"hello");
    symlink(tmp.path().join("real.txt"), tmp.path().join("good_link")).unwrap();
    symlink(tmp.path().join("missing.txt"), tmp.path().join("bad_link")).unwrap();

    let out = bin()
        .arg(tmp.path())
        .args(["--color", "never"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("good_link -> "));
    assert!(stdout.contains("bad_link -> "));
    assert!(stdout.contains("[broken]"));
}

#[test]
fn cli_errors_on_nonexistent_or_non_directory_path() {
    let tmp = TempDir::new().unwrap();
    let missing = tmp.path().join("does_not_exist");
    let out = bin().arg(&missing).output().unwrap();
    assert!(!out.status.success());

    let file_path = tmp.path().join("file.txt");
    create_file(tmp.path(), "file.txt", b"hi");
    let out_file = bin().arg(&file_path).output().unwrap();
    assert!(!out_file.status.success());
}
