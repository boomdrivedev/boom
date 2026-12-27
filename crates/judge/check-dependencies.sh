#!/bin/sh
# boom's judge takes no SQLite binding, no async runtime and no network
# client, for the machine or for wasm32-unknown-unknown, so it builds
# wherever a page or a cloud object runs it
# (booms-judge-crate-takes-no-sqlite-runtime-or-network;
# booms-judge-is-one-crate-that-the-page-runs-as-webassembly). It reads
# the packages of the crate's normal dependencies, by cargo tree, and
# names each such package that it finds. The same read of boom must find
# rusqlite and tokio, which boom takes, so a read that finds nothing never
# passes.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"

banned='rusqlite libsqlite3-sys tokio mio socket2 hyper reqwest'

# The names of the packages that the crate $1's normal dependencies take,
# one a line, for the target $2 where it names one, else the machine.
packages() {
  if [ $# -eq 2 ]; then
    cargo tree --locked -p "$1" -e normal --prefix none --target "$2"
  else
    cargo tree --locked -p "$1" -e normal --prefix none
  fi | awk '{ print $1 }' | sort -u
}

failed=0
for target in machine wasm32-unknown-unknown; do
  if [ "$target" = machine ]; then
    found=$(packages boom-judge)
  else
    found=$(packages boom-judge "$target")
  fi
  for package in $banned; do
    if printf '%s\n' "$found" | grep -qx "$package"; then
      echo "check-dependencies: boom-judge takes $package for $target" >&2
      failed=1
    fi
  done
done

found=$(packages boom)
for package in rusqlite tokio; do
  printf '%s\n' "$found" | grep -qx "$package" || {
    echo "check-dependencies: the read of boom finds no $package, which boom takes: the read finds nothing" >&2
    failed=1
  }
done

[ "$failed" -eq 0 ] || exit 1
echo "boom-judge takes none of $banned, for the machine or wasm32-unknown-unknown, and boom takes rusqlite and tokio"
