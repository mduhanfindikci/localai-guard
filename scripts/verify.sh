#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
if [ -f "$ROOT_DIR/Cargo.toml" ]; then
  MANIFEST_ARGS=(--manifest-path "$ROOT_DIR/Cargo.toml")
else
  MANIFEST_ARGS=(--manifest-path "$ROOT_DIR/app/src-tauri/Cargo.toml")
fi

echo "==> [1/3] cargo fmt --all -- --check"
cargo fmt "${MANIFEST_ARGS[@]}" --all -- --check

echo "==> [2/3] cargo clippy --workspace --all-targets -- -D warnings"
cargo clippy "${MANIFEST_ARGS[@]}" --workspace --all-targets -- -D warnings

echo "==> [3/3] cargo test --workspace"
cargo test "${MANIFEST_ARGS[@]}" --workspace

echo "OK: All Rust quality gates passed."
