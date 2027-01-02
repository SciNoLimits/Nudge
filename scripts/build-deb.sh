#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --release
ver=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
arch=$(dpkg --print-architecture)
libc=$(objdump -T target/release/nudge | grep -o 'GLIBC_[0-9.]*' | cut -d_ -f2 | sort -Vu | tail -1)
root=target/deb
rm -rf "$root"
install -Dm755 target/release/nudge "$root/usr/bin/nudge"
install -Dm644 LICENSE "$root/usr/share/doc/nudge/copyright"
install -Dm644 README.md "$root/usr/share/doc/nudge/README.md"

if [ -f fonts/SymbolsNerdFontMono-Regular.ttf ]; then
    install -Dm644 fonts/SymbolsNerdFontMono-Regular.ttf "$root/usr/share/fonts/truetype/nudge/SymbolsNerdFontMono-Regular.ttf"
fi

mkdir -p "$root/DEBIAN" dist
cat > "$root/DEBIAN/control" <<CONTROL
Package: nudge
Version: $ver
Architecture: $arch
Maintainer: SciNoLimits <https://github.com/SciNoLimits>
Depends: libc6 (>= $libc), coreutils
Recommends: man-db, fontconfig
Section: shells
Priority: optional
Description: Popup autocomplete for bash, zsh and fish
 Run "nudge setup" once to enable it for your user.
CONTROL

cat > "$root/DEBIAN/postinst" <<'POSTINST'
#!/bin/sh
set -e
if command -v fc-cache >/dev/null 2>&1; then
    fc-cache -f /usr/share/fonts/truetype/nudge >/dev/null 2>&1 || true
fi
POSTINST
chmod 0755 "$root/DEBIAN/postinst"

dpkg-deb --root-owner-group --build "$root" "dist/nudge_${ver}_${arch}.deb"
