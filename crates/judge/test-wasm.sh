#!/bin/sh
# Builds boom's judge as the WebAssembly module that a page loads, for
# size, with the module's one recipe (build-wasm.sh), into wasm/boom-judge
# of the target directory, and holds the module to the example ledgers in bun,
# whose SQLite holds its tables in memory
# (booms-webassembly-judge-is-held-to-the-examples-by-bun;
# boom-publishes-example-ledgers-that-its-tests-replay). It hands its
# arguments to `bun test`, such as `-t "<a test's name>"`.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"

target=$(cargo metadata --format-version 1 --no-deps | jq -r .target_directory)
module="$target/wasm/boom-judge"
sh crates/judge/build-wasm.sh "$module"
BOOM_JUDGE_WASM="$module" bun test "$@" crates/judge/tests/wasm
