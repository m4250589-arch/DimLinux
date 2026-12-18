#!/bin/sh
set -eu
cd "$(dirname "$0")"
if [ ! -f DimLinux-0.1.iso ]; then
    if [ -f DimLinux-0.2.iso ]; then python3 upgrade.py; else python3 build.py; fi
fi
sha256sum -c SHA256SUMS
if [ -r /dev/kvm ] && [ -w /dev/kvm ]; then
    set -- -accel kvm -cpu host
else
    echo 'KVM недоступен. Программная эмуляция может занять несколько минут.'
    set -- -accel tcg -cpu max
fi
exec qemu-system-x86_64 "$@" -m 4096 -smp 4 -vga std -nic user,model=e1000 -boot d -cdrom DimLinux-0.1.iso
