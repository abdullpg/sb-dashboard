#!/bin/sh
# Build from source and create a vault. Usage: ./setup.sh <folder> [--lang en|id] [--autostart]
set -eu
command -v cargo >/dev/null || { echo "Install Rust first: https://rustup.rs"; exit 1; }
repo=$(cd "$(dirname "$0")" && pwd)
CARGO_TARGET_DIR="$repo/target" cargo build --release --manifest-path "$repo/Cargo.toml"
exec "$repo/target/release/sb-dashboard" init "$@"
