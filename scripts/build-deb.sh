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
mkdir -p "$root/DEBIAN" dist
cat > "$root/DEBIAN/control" <<CONTROL
Package: nudge
Version: $ver
Architecture: $arch
Maintainer: SciNoLimits <https://github.com/SciNoLimits>
Depends: libc6 (>= $libc), coreutils
Recommends: man-db
Section: shells
Priority: optional
Description: Popup autocomplete for bash and zsh
 Run "nudge setup" once to enable it for your user.
CONTROL
dpkg-deb --root-owner-group --build "$root" "dist/nudge_${ver}_${arch}.deb"
