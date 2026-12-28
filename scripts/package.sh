#!/usr/bin/env bash
# Builds the program for one target, packs it in dist/ as a release ships it, and tries the
# packed copy in an empty folder. By hand, from the repo's root:
#   bash scripts/package.sh x86_64-unknown-linux-musl
set -euo pipefail

target="$1"
name="eldarin-$target"
program=eldarin
if [[ "$target" == *windows* ]]; then program=eldarin.exe; fi

cargo build --release --locked --target "$target"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir -p dist "$work/$name" "$work/unpacked"
cp "target/$target/release/$program" LICENSE NOTICE README.md "$work/$name"
tar -C "$work" -czf - "$name" > "dist/$name.tar.gz"

tar -C "$work/unpacked" -xzf - < "dist/$name.tar.gz"
"$work/unpacked/$name/$program" examples/hello.lang | diff examples/expected/hello.txt -
echo "dist/$name.tar.gz runs"
