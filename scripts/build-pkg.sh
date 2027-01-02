#!/bin/sh
set -eu
cd "$(dirname "$0")/.."

cargo build --release
ver=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
arch=$(uname -m)
[ "$arch" = "arm64" ] && arch="aarch64"

root="target/pkg_root"
rm -rf "$root"
mkdir -p "$root/usr/local/bin" "$root/Library/Fonts" "$root/usr/local/share/doc/nudge" dist

cp target/release/nudge "$root/usr/local/bin/nudge"
chmod 755 "$root/usr/local/bin/nudge"
cp LICENSE "$root/usr/local/share/doc/nudge/LICENSE"
cp README.md "$root/usr/local/share/doc/nudge/README.md"

if [ -f fonts/SymbolsNerdFontMono-Regular.ttf ]; then
    cp fonts/SymbolsNerdFontMono-Regular.ttf "$root/Library/Fonts/SymbolsNerdFontMono-Regular.ttf"
    chmod 644 "$root/Library/Fonts/SymbolsNerdFontMono-Regular.ttf"
fi

pkgbuild \
    --root "$root" \
    --identifier "io.github.scinolimits.nudge" \
    --version "$ver" \
    --install-location "/" \
    "dist/nudge_${ver}_darwin_${arch}.pkg"
