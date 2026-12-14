#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
APP="$ROOT/dist/JXOnline.app"

if [[ "${SKIP_BUILD:-0}" == "1" ]]; then
    if [[ -x "$ROOT/target/release/client" ]]; then
        BIN="$ROOT/target/release/client"
    elif [[ -x "$ROOT/target/debug/client" ]]; then
        BIN="$ROOT/target/debug/client"
    else
        echo "SKIP_BUILD=1 but no client binary found (looked in target/release and target/debug); build first with: cargo build -p client" >&2
        exit 1
    fi
else
    cargo build --release -p client --manifest-path "$ROOT/Cargo.toml"
    BIN="$ROOT/target/release/client"
fi

if [[ ! -d "$ROOT/data/client" ]]; then
    echo "data/client not found under $ROOT" >&2
    exit 1
fi

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN" "$APP/Contents/MacOS/client"
chmod +x "$APP/Contents/MacOS/client"

if [[ "${LINK_DATA:-0}" == "1" ]]; then
    ln -s "$ROOT/data/client" "$APP/Contents/Resources/data"
else
    cp -R "$ROOT/data/client" "$APP/Contents/Resources/data"
fi

cp "$SCRIPT_DIR/Info.plist" "$APP/Contents/Info.plist"
if [[ -f "$SCRIPT_DIR/JXOnline.icns" ]]; then
    cp "$SCRIPT_DIR/JXOnline.icns" "$APP/Contents/Resources/JXOnline.icns"
fi

if command -v codesign >/dev/null 2>&1; then
    codesign --force --deep --sign - "$APP" || {
        echo "codesign failed for $APP" >&2
        exit 1
    }
else
    echo "codesign not found; skipping ad-hoc signature" >&2
fi

echo "Built $APP"
echo "Try it:  open \"$APP\""
echo "Or run the binary directly (no data argument needed; pass host:port as the second argument if needed):"
echo "  \"$APP/Contents/MacOS/client\""
du -sh "$APP"
