# treex

[![CI](https://github.com/hitraa/treex/actions/workflows/ci.yml/badge.svg)](https://github.com/hitraa/treex/actions/workflows/ci.yml)
[![Release](https://github.com/hitraa/treex/actions/workflows/release.yml/badge.svg)](https://github.com/hitraa/treex/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

A fast, lightweight, cross-platform, git-aware directory tree CLI built in Rust, maintained by **Hitraa Technologies** ([@khairnar2960](https://github.com/khairnar2960)).

## Features

- **Cross-platform static binary:** Runs natively on Linux (`gnu` and `musl`), macOS (Intel & Apple Silicon), and Windows.
- **Full `.gitignore` support:** Respects nested `.gitignore` files, `!` negations, `.git/info/exclude`, and global gitignores.
- **Flexible filtering:** `-I` ignore globs (supports both `-I '(node_modules|*.log)'` and repeatable `-I` flags), `-P` include globs, `--prune` empty directories, and `--filelimit`.
- **Sorting & sizing:** `--sort=name|size|mtime|ext`, `-r`/`--reverse`, `--no-dirs-first`, `-s` human-readable sizes, and `--du` recursive directory sizes.
- **Rich metadata & formats:** Colorized output (`NO_COLOR` / `--color`), Nerd Font `--icons`, `-p` permissions, `-D` modified dates, symlink target & broken-link indicators, `--charset=ascii`, `--json`, and `--markdown`.

## Installation

### Native Installers (Linux, macOS, Windows)

Download the installer for your OS from [GitHub Releases](https://github.com/hitraa/treex/releases):

- **Debian / Ubuntu (`.deb`):** `sudo dpkg -i treex_*.deb`
- **Fedora / RHEL / openSUSE (`.rpm`):** `sudo rpm -i treex-*.rpm`
- **macOS (`.pkg`):** Open `treex-v*-*.pkg` (installs to `/usr/local/bin/treex`)
- **Windows (`-setup.exe`):** Run `treex-v*-x86_64-pc-windows-setup.exe` (adds `treex` to `PATH`)
- **Portable Archives:** `.tar.gz` (Linux `gnu`/`musl`, macOS) and `.zip` (Windows), all verified with `SHA256SUMS.txt`.

### Quick Unix Install Script (Linux & macOS)

```bash
curl -fsSL https://github.com/hitraa/treex/releases/latest/download/install.sh | sh
```

### From Source

```bash
cargo install --git https://github.com/hitraa/treex
```

## Usage

```bash
treex [PATH] [OPTIONS]
```

### Common Examples

```bash
# Default git-aware tree
treex

# Limit depth to 2 and show sizes
treex src -L 2 -s

# Recursive directory sizes (directories only)
treex -d --du

# Ignore patterns (compatible with '(a|b)' or repeatable -I)
treex -I '(node_modules|*.log|dist)'

# Include only Rust files and prune empty directories
treex -P '*.rs' --prune

# Export as JSON or Markdown
treex --json
treex --markdown --noreport
```

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) for development setup, Conventional Commit guidelines, and the release process.

## License

MIT © 2026 [Hitraa Technologies](https://github.com/hitraa) — authored by [@khairnar2960](https://github.com/khairnar2960). See [LICENSE](LICENSE) for details.
