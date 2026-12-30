#!/bin/sh
# Build the two Linux archives of a release, in the current directory:
#   winxmerge-linux-x86_64.tar.gz     without Qt (the default)
#   winxmerge-qt-linux-x86_64.tar.gz  with Qt 5, needs qtbase5-dev to build
# Leaves target/release/winxmerge (without Qt) and target/release/winxmerge-qt.
set -eu
cd "$(dirname "$0")/.."

has_qt() { objdump -p "$1" | grep -q 'NEEDED.*libQt'; }

cargo build --release --features desktop,qt
has_qt target/release/winxmerge || { echo "Qt was not found: no Qt binary" >&2; exit 1; }
cp target/release/winxmerge target/release/winxmerge-qt

cargo build --release --features desktop
if has_qt target/release/winxmerge; then echo "the default binary links to Qt" >&2; exit 1; fi

for name in winxmerge winxmerge-qt; do
    tar -czf "$name-linux-x86_64.tar.gz" -C target/release "$name"
done
