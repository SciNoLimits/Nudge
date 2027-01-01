#!/bin/sh
set -eu

BIN="$HOME/.local/bin/nudge"
CACHE_DIR="${XDG_CACHE_HOME:-$HOME/.cache}/nudge"

# Remove shell integration
if [ -x "$BIN" ]; then
    "$BIN" setup --remove
fi

# Remove Nudge binary and cache
rm -f "$BIN"
rm -rf "$CACHE_DIR"

echo "Nudge has been uninstalled."
echo "User configuration remains in ~/.config/nudge."