# Contributing to treex

Thank you for contributing to **treex** at [github.com/hitraa/treex](https://github.com/hitraa/treex) (Hitraa Technologies)!

## Development Setup

Ensure you have Rust 1.75+ installed via [rustup](https://rustup.rs/):

```bash
git clone https://github.com/hitraa/treex.git
cd treex
cargo test --all-targets
```

Before opening a pull request, verify formatting, lints, and tests:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
```

## Commit Convention

This project strictly follows [Conventional Commits](https://www.conventionalcommits.org/):

- `feat:` — a new feature (minor bump)
- `fix:` — a bug fix (patch bump)
- `perf:` — a performance improvement
- `refactor:` — code restructuring without behavior change
- `docs:` — documentation updates
- `test:` — adding or updating tests
- `ci:` — CI/CD workflow changes
- `build:` — build system or dependency changes
- `chore:` — maintenance tasks

Use `!` after the type/scope for breaking changes (e.g., `feat!: change default sort order`).

## Release Process

Releases follow [Semantic Versioning](https://semver.org/):

1. Update `version` in `Cargo.toml` and update `CHANGELOG.md`.
2. Commit with `chore(release): prepare vX.Y.Z`.
3. Create an annotated tag: `git tag -a vX.Y.Z -m "Release vX.Y.Z"`.
4. Push `main` and the tag: `git push origin main --tags`.

The GitHub Actions release workflow automatically verifies the tag matches `Cargo.toml`, builds cross-platform binaries, generates `SHA256SUMS.txt`, and publishes release notes using `git-cliff`.
