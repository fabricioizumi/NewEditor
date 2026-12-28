#!/bin/bash
# Build and package script for Tree Editor

set -e

echo "Building Tree Editor..."

# Linux release
cargo build --release
mkdir -p dist/linux-x86_64
cp target/release/tree-editor dist/linux-x86_64/
cp README.md dist/linux-x86_64/

# For Windows, requires cross or mingw
# rustup target add x86_64-pc-windows-gnu
# cargo build --release --target x86_64-pc-windows-gnu
# cp target/x86_64-pc-windows-gnu/release/tree-editor.exe dist/windows-x86_64/

echo "Linux binary ready in dist/linux-x86_64/"
echo "See README.md for full cross-compilation instructions."
