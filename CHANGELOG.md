# Changelog

All notable changes to `treex` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-12-06

### Features
- Initial cross-platform Rust implementation of `treex`
- Full `.gitignore` support (nested `.gitignore`, `!` negations, `.git/info/exclude`, global excludes)
- Filtering (`-a`, `-d`, `-L`, `-I`, `-P`, `--prune`, `--filelimit`, `--no-gitignore`)
- Sorting and sizing (`--sort`, `-r`, `--no-dirs-first`, `-s`, `--du`)
- Metadata, colors, icons, symlinks, and output formats (`-p`, `-D`, `--icons`, `--color`, `--charset`, `--json`, `--markdown`, `--noreport`)
- Cross-platform CI/CD and automated SemVer release pipeline with `git-cliff`
