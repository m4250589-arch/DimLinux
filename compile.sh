#!/bin/sh
set -eu
mkdir -p root/usr/bin root/usr/share/applications root/etc/xdg/autostart
cp dim.desktop root/usr/share/applications/
cp dim.desktop root/etc/xdg/autostart/
chmod +x hook
rustc --edition=2021 -O -C strip=symbols -C link-arg=-l:libgtk-3.so.0 -C link-arg=-l:libgobject-2.0.so.0 dim.rs -o root/usr/bin/dim
