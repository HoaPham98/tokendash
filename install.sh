#!/usr/bin/env sh
set -eu

REPO="HoaPham98/tokendash"
VERSION="${TOKENDASH_VERSION:-latest}"

need_cmd() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "Error: required command '$1' is not installed." >&2
    exit 1
  fi
}

need_cmd curl
need_cmd uname

OS="$(uname -s)"
ARCH="$(uname -m)"

if [ "$VERSION" = "latest" ]; then
  API_URL="https://api.github.com/repos/$REPO/releases/latest"
else
  case "$VERSION" in
    v*) TAG="$VERSION" ;;
    *) TAG="v$VERSION" ;;
  esac
  API_URL="https://api.github.com/repos/$REPO/releases/tags/$TAG"
fi

echo "==> Fetching TokenDash release metadata ($VERSION)..."
RELEASE_JSON="$(curl -fsSL -H "User-Agent: tokendash-installer" "$API_URL")"

extract_urls() {
  printf '%s\n' "$RELEASE_JSON" | grep -o '"browser_download_url": *"[^"]*"' | sed 's/.*"browser_download_url": *"\([^"]*\)".*/\1/'
}

TMP_DIR="$(mktemp -d)"
cleanup() {
  rm -rf "$TMP_DIR"
}
trap cleanup EXIT

case "$OS" in
  Darwin)
    need_cmd tar
    case "$ARCH" in
      arm64|aarch64)
        ASSET_URL="$(extract_urls | grep -E 'aarch64\.app\.tar\.gz$' | head -n 1 || true)"
        ;;
      x86_64|amd64)
        ASSET_URL="$(extract_urls | grep -E 'x64\.app\.tar\.gz$' | head -n 1 || true)"
        ;;
      *)
        echo "Error: unsupported macOS architecture '$ARCH'." >&2
        exit 1
        ;;
    esac

    if [ -z "$ASSET_URL" ]; then
      ASSET_URL="$(extract_urls | grep -E '\.app\.tar\.gz$' | head -n 1 || true)"
    fi

    if [ -z "$ASSET_URL" ]; then
      echo "Error: could not find a macOS .app.tar.gz release asset." >&2
      exit 1
    fi

    ARCHIVE_PATH="$TMP_DIR/tokendash.app.tar.gz"
    echo "==> Downloading $ASSET_URL..."
    curl -fsSL -L -o "$ARCHIVE_PATH" "$ASSET_URL"

    EXTRACT_DIR="$TMP_DIR/extracted"
    mkdir -p "$EXTRACT_DIR"
    tar -xzf "$ARCHIVE_PATH" -C "$EXTRACT_DIR"

    APP_BUNDLE="$(find "$EXTRACT_DIR" -maxdepth 2 -name '*.app' -type d | head -n 1)"
    if [ -z "$APP_BUNDLE" ]; then
      echo "Error: no .app bundle found inside downloaded archive." >&2
      exit 1
    fi

    DEST_APP="/Applications/TokenDash.app"
    echo "==> Installing to $DEST_APP..."
    if [ -w "/Applications" ]; then
      rm -rf "$DEST_APP"
      cp -R "$APP_BUNDLE" "$DEST_APP"
      xattr -dr com.apple.quarantine "$DEST_APP" 2>/dev/null || true
    else
      sudo rm -rf "$DEST_APP"
      sudo cp -R "$APP_BUNDLE" "$DEST_APP"
      sudo xattr -dr com.apple.quarantine "$DEST_APP" 2>/dev/null || true
    fi

    echo "==> TokenDash installed successfully!"
    echo "    Open with: open -a TokenDash"
    echo "    Web dashboard (when running): http://127.0.0.1:3848"
    ;;

  Linux)
    case "$ARCH" in
      x86_64|amd64)
        ASSET_URL="$(extract_urls | grep -E '\.AppImage$' | head -n 1 || true)"
        ;;
      *)
        echo "Error: unsupported Linux architecture '$ARCH' (only x86_64 AppImage is published)." >&2
        exit 1
        ;;
    esac

    if [ -z "$ASSET_URL" ]; then
      echo "Error: could not find a Linux .AppImage release asset." >&2
      exit 1
    fi

    BIN_DIR="${HOME}/.local/bin"
    APP_DIR="${HOME}/.local/share/applications"
    mkdir -p "$BIN_DIR" "$APP_DIR"

    TARGET_BIN="$BIN_DIR/tokendash"
    echo "==> Downloading $ASSET_URL..."
    curl -fsSL -L -o "$TARGET_BIN" "$ASSET_URL"
    chmod +x "$TARGET_BIN"

    DESKTOP_FILE="$APP_DIR/tokendash.desktop"
    cat > "$DESKTOP_FILE" <<EOF
[Desktop Entry]
Name=TokenDash
Comment=Cross-platform local AI usage & cost analytics dashboard
Exec=$TARGET_BIN
Type=Application
Categories=Utility;Development;
Terminal=false
EOF

    echo "==> TokenDash installed successfully!"
    echo "    Binary: $TARGET_BIN"
    echo "    Desktop entry: $DESKTOP_FILE"
    echo "    Run: $TARGET_BIN"
    echo "    Web dashboard (when running): http://127.0.0.1:3848"
    ;;

  *)
    echo "Error: unsupported operating system '$OS'. On Windows, use install.ps1." >&2
    exit 1
    ;;
esac
