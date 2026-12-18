#!/bin/sh
set -eu
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cp -a root/. "$tmp/"
mkdir "$tmp/DEBIAN"
cat > "$tmp/DEBIAN/control" <<'CONTROL'
Package: dimlinux-center
Version: 0.1.0-1
Section: utils
Priority: optional
Architecture: amd64
Maintainer: DimLinux Project <dimlinux@example.invalid>
Depends: libc6 (>= 2.39), libgcc-s1, libgtk-3-0t64, libglib2.0-0t64, kdialog, pciutils, util-linux, network-manager
Recommends: konsole, kate, systemsettings, plasma-discover, dolphin, firefox-esr
Description: DimLinux desktop launcher and laptop diagnostics
 GTK desktop center for KDE Plasma with local hardware reports.
CONTROL
echo /etc/xdg/autostart/dim.desktop > "$tmp/DEBIAN/conffiles"
dpkg-deb --root-owner-group --build "$tmp" dimlinux-center_0.1.0-1_amd64.deb
