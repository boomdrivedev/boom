#!/bin/sh
# Builds boom's judge as the WebAssembly module that a page loads, in
# release, writes its bindings for a JavaScript host with the
# wasm-bindgen CLI that devenv.nix pins, and holds the module to the
# example ledgers in bun, whose SQLite holds its tables in memory
# (booms-webassembly-judge-is-held-to-the-examples-by-bun;
# boom-publishes-example-ledgers-that-its-tests-replay).
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"

cargo build --release -p boom-judge --target wasm32-unknown-unknown
target=$(cargo metadata --format-version 1 --no-deps | jq -r .target_directory)
module="$target/wasm/boom-judge"
wasm-bindgen --target web --out-dir "$module" \
  "$target/wasm32-unknown-unknown/release/boom_judge.wasm"
BOOM_JUDGE_WASM="$module" bun test crates/judge/tests/wasm
