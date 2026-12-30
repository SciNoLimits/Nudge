#!/bin/sh
set -eu
cd "$(dirname "$0")"
command -v cargo >/dev/null || { echo "Rust is required: sudo apt install cargo" >&2; exit 1; }
cargo build --release
install -Dm755 target/release/nudge "$HOME/.local/bin/nudge"
"$HOME/.local/bin/nudge" setup
echo "Done. Open a new terminal."
