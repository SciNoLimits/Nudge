#!/bin/sh
set -eu
[ -x "$HOME/.local/bin/nudge" ] && "$HOME/.local/bin/nudge" setup --remove
rm -rf "$HOME/.local/bin/nudge" "${XDG_CACHE_HOME:-$HOME/.cache}/nudge"
echo "Removed. Settings remain in ~/.config/nudge."
