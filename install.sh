#!/bin/sh
set -eu
src=$(cd "$(dirname "$0")" && pwd)
dest="$HOME/.local/share/nudge"
command -v python3 >/dev/null || { echo "python3 is required" >&2; exit 1; }
mkdir -p "$dest"
cp "$src/nudge.py" "$src/nudge.bash" "$src/nudge.zsh" "$src/commands.spec" "$dest/"
for sh in bash zsh; do
  rc="$HOME/.${sh}rc"
  command -v $sh >/dev/null && [ -f "$rc" ] || continue
  grep -qF "nudge/nudge.$sh" "$rc" || printf '\n[ -f "%s" ] && . "%s"\n' "$dest/nudge.$sh" "$dest/nudge.$sh" >>"$rc"
  echo "Enabled for $sh"
done
echo "Open a new terminal."
