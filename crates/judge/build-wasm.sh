#!/bin/sh
# Builds boom's judge as the WebAssembly module that a page loads, in
# release from the lock, and writes its bindings for a JavaScript host
# into the folder that its one argument names, with the wasm-bindgen CLI
# that devenv.nix and the flake pin. It is the module's one recipe: the
# module's test and the flake's package boom-judge-wasm both build with
# it, so the module that the cloud runs is the one that the test replays
# (booms-flake-gives-booms-webassembly-judge-as-a-package).
set -eu
if [ "$#" -ne 1 ]; then
  echo "usage: crates/judge/build-wasm.sh <folder>" >&2
  exit 2
fi
case $1 in
/*) out=$1 ;;
*) out="$PWD/$1" ;;
esac
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"

cargo build --release --locked -p boom-judge --target wasm32-unknown-unknown
target=$(cargo metadata --format-version 1 --no-deps | jq -r .target_directory)
wasm-bindgen --target web --out-dir "$out" \
  "$target/wasm32-unknown-unknown/release/boom_judge.wasm"
