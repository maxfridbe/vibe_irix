#!/usr/bin/env bash
# Run from any directory. C is used only to verify the upstream geometry oracle.
set -euo pipefail
source "$(dirname "$0")/common.sh"
cargo test --locked --manifest-path crates/clay-layout/Cargo.toml
cargo clippy --locked --manifest-path crates/clay-layout/Cargo.toml --all-targets -- -D warnings
cargo fmt --manifest-path crates/clay-layout/Cargo.toml --check
clay_check_dir=$(mktemp -d)
trap 'rm -rf "$clay_check_dir"' EXIT
cc -std=c99 -O2 crates/clay-layout/tests/oracle.c -lm -o "$clay_check_dir/oracle"
"$clay_check_dir/oracle" > "$clay_check_dir/oracle.txt"
diff -u crates/clay-layout/tests/oracle.txt "$clay_check_dir/oracle.txt"
