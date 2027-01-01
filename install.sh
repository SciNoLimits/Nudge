#!/bin/sh
set -eu

cd "$(dirname "$0")"

# Check dependencies
for cmd in cargo rustc install; do
    if ! command -v "$cmd" >/dev/null 2>&1; then
        echo "Error: $cmd is required." >&2
        echo "Install Rust using https://rustup.rs" >&2
        exit 1
    fi
done

# Build Nudge
echo "Building Nudge..."
cargo build --release

# Install binary
BIN_DIR="$HOME/.local/bin"
install -Dm755 target/release/nudge "$BIN_DIR/nudge"

# Install required Nerd Font
FONT_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/fonts"
FONT_FILE="$FONT_DIR/SymbolsNerdFontMono-Regular.ttf"

if [ ! -f fonts/SymbolsNerdFontMono-Regular.ttf ]; then
    echo "Error: Bundled Nudge font not found." >&2
    exit 1
fi

echo "Installing Nudge's required font..."

install -Dm644 fonts/SymbolsNerdFontMono-Regular.ttf "$FONT_FILE"

if command -v fc-cache >/dev/null 2>&1; then
    fc-cache -f "$FONT_DIR" >/dev/null 2>&1 || true
fi

# Configure shell integration
echo "Configuring shell integration..."
"$BIN_DIR/nudge" setup

# Check PATH
case ":$PATH:" in
    *":$BIN_DIR:"*) ;;
    *)
        echo ""
        echo "Warning: $BIN_DIR is not in your PATH."
        echo "Add this to your shell configuration:"
        echo 'export PATH="$HOME/.local/bin:$PATH"'
        ;;
esac

echo ""
echo "Nudge installed successfully!"
echo "Open a new terminal to start using Nudge."