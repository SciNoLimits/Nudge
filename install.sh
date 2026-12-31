#!/bin/sh
set -eu
cd "$(dirname "$0")"
command -v cargo >/dev/null || { echo "Rust is required: sudo apt install cargo" >&2; exit 1; }
cargo build --release
install -Dm755 target/release/nudge "$HOME/.local/bin/nudge"

FONT_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/fonts"
if [ -f fonts/SymbolsNerdFontMono-Regular.ttf ] \
    && [ ! -f "$FONT_DIR/SymbolsNerdFontMono-Regular.ttf" ] \
    && ! fc-list : family 2>/dev/null | grep -qi "Nerd Font"; then
    install -Dm644 fonts/SymbolsNerdFontMono-Regular.ttf "$FONT_DIR/SymbolsNerdFontMono-Regular.ttf"
    command -v fc-cache >/dev/null 2>&1 && fc-cache -f "$FONT_DIR" >/dev/null 2>&1 || true
fi

"$HOME/.local/bin/nudge" setup
echo "Done. Open a new terminal."
