#!/bin/sh
set -eu
for rc in "$HOME/.bashrc" "$HOME/.zshrc"; do
  [ -f "$rc" ] && sed -i '/# nudge$/d' "$rc"
done
rm -rf "$HOME/.local/bin/nudge" "${XDG_CACHE_HOME:-$HOME/.cache}/nudge"
echo "Removed. Settings remain in ~/.config/nudge."
