#!/bin/sh
set -eu
for rc in "$HOME/.bashrc" "$HOME/.zshrc"; do
  [ -f "$rc" ] && sed -i '/nudge\/nudge\.\(bash\|zsh\)/d' "$rc"
done
rm -rf "$HOME/.local/share/nudge" "${XDG_CACHE_HOME:-$HOME/.cache}/nudge"
echo "Nudge removed."
