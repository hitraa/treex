#!/usr/bin/env sh
# Universal Unix installer for treex (Linux & macOS)
# Usage: curl -fsSL https://github.com/hitraa/treex/releases/latest/download/install.sh | sh

set -eu

REPO="hitraa/treex"
BIN_NAME="treex"
INSTALL_DIR="${TREEX_INSTALL_DIR:-/usr/local/bin}"

OS=$(uname -s)
ARCH=$(uname -m)

case "$OS" in
  Linux)
    case "$ARCH" in
      x86_64|amd64) TARGET="x86_64-unknown-linux-musl" ;;
      aarch64|arm64) TARGET="aarch64-unknown-linux-gnu" ;;
      *) echo "Unsupported Linux architecture: $ARCH" >&2; exit 1 ;;
    esac
    ;;
  Darwin)
    case "$ARCH" in
      x86_64) TARGET="x86_64-apple-darwin" ;;
      arm64) TARGET="aarch64-apple-darwin" ;;
      *) echo "Unsupported macOS architecture: $ARCH" >&2; exit 1 ;;
    esac
    ;;
  *)
    echo "Unsupported OS: $OS" >&2
    exit 1
    ;;
esac

if [ -n "${TREEX_VERSION:-}" ]; then
  TAG="v${TREEX_VERSION#v}"
  BASE_URL="https://github.com/${REPO}/releases/download/${TAG}"
else
  TAG=$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" | grep -m1 '"tag_name"' | sed 's/.*"tag_name": *"\([^"]*\)".*/\1/')
  BASE_URL="https://github.com/${REPO}/releases/download/${TAG}"
fi

ARCHIVE="${BIN_NAME}-${TAG}-${TARGET}.tar.gz"
TMP_DIR=$(mktemp -d)
trap 'rm -rf "$TMP_DIR"' EXIT

echo "Downloading ${ARCHIVE}..."
curl -fsSL "${BASE_URL}/${ARCHIVE}" -o "${TMP_DIR}/${ARCHIVE}"
tar -xzf "${TMP_DIR}/${ARCHIVE}" -C "${TMP_DIR}"

BIN_SRC="${TMP_DIR}/${BIN_NAME}-${TAG}-${TARGET}/${BIN_NAME}"

if [ -w "$INSTALL_DIR" ]; then
  install -m 755 "$BIN_SRC" "${INSTALL_DIR}/${BIN_NAME}"
else
  echo "Installing to ${INSTALL_DIR} (requires sudo)..."
  sudo install -m 755 "$BIN_SRC" "${INSTALL_DIR}/${BIN_NAME}"
fi

echo "Installed ${BIN_NAME} $(${INSTALL_DIR}/${BIN_NAME} --version) to ${INSTALL_DIR}/${BIN_NAME}"
