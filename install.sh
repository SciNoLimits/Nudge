#!/bin/sh
set -eu
cd "$(dirname "$0")"
command -v cargo >/dev/null || { echo "Rust is required: sudo apt install cargo" >&2; exit 1; }
cargo build --release
mkdir -p "$HOME/.local/bin"
install -m 755 target/release/nudge "$HOME/.local/bin/nudge"
for sh in bash zsh; do
  rc="$HOME/.${sh}rc"
  [ -f "$rc" ] || continue
  # remove lines left by the Python version and earlier installs
  sed -i '/nudge\/nudge\.\(bash\|zsh\)/d; /# nudge$/d' "$rc"
  echo "eval \"\$(\"\$HOME/.local/bin/nudge\" init $sh)\" # nudge" >>"$rc"
  echo "Enabled for $sh"
done
rm -rf "$HOME/.local/share/nudge"
echo "Done. Open a new terminal."
