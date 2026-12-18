#!/bin/sh
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
rustc --edition=2021 --test laptop.rs -o "$tmp/test"
"$tmp/test"
sh -n hook
sh -n run.sh
root/usr/bin/dim --laptop > "$tmp/info"
grep -q 'Аккумулятор' "$tmp/info"
grep -q 'Процессор' "$tmp/info"
grep -q 'Температуры' "$tmp/info"
dpkg-deb -x dimlinux-center_0.1.0-1_amd64.deb "$tmp/unpack"
diff -r root "$tmp/unpack"
python3 - <<'PY'
import json,pathlib
ranges=json.load(open('ranges.json'))
assert sum(n for _,n in ranges)==4203216896
assert sum(n for i,n in ranges if i==-1)==pathlib.Path('data.bin').stat().st_size
for name in ('build','upgrade','remix'):
    compile(open(name+'.py').read(),name,'exec')
for name in ('Build-Windows.cmd','Upgrade-Windows.cmd','build.ps1','upgrade.ps1'):
    assert open('SHA256SUMS').read().split()[0] in open(name).read()
print('Package and archive checks passed.')
PY
