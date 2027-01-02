#!/bin/sh
# Every tool the gate runs is the version the tree pins, on every host
# (tools-at-their-pinned-versions): rustc, cargo, clippy and rustfmt the
# build .prototools pins, which rust-toolchain.toml names too, with its
# target wasm32-unknown-unknown; the wasm-bindgen CLI, the release that
# devenv.nix pins and Cargo.lock locks for the crate; wasm-opt, the
# binaryen release that devenv.nix takes from the flake and asserts; OpenSpec
# and Vale, which the pages' writers run and no task does
# (booms-tasks-read-no-markdown-and-its-writers-keep-what-a-page-says),
# the releases devenv.nix pins; and the plugin's tools, Claude Code and jq, the
# flake's, nix and statix, the crates' cargo-deny, headwater's gh, and the site's bun, which
# .prototools pins too for the pool and timber's job, the versions
# devenv.nix pins and asserts. A tool
# found outside its pin, a runner's rustup default say, fails here rather
# than holding the tree to another version's rules.
set -eu

fail() {
  echo "check-toolchain: $*" >&2
  exit 1
}

pin=$(sed -n 's/^rust *= *"\(.*\)"$/\1/p' .prototools)
[ -n "$pin" ] || fail ".prototools pins no rust"
channel=$(sed -n 's/^channel *= *"\(.*\)"$/\1/p' rust-toolchain.toml)
[ "$channel" = "$pin" ] || fail "rust-toolchain.toml names ${channel:-no channel}, .prototools pins $pin"

rustc=$(rustc -vV)
[ "$(printf '%s\n' "$rustc" | sed -n 's/^release: //p')" = "$pin" ] ||
  fail "rustc is not $pin: $(rustc --version)"
[ "$(cargo -vV | sed -n 's/^release: //p')" = "$pin" ] ||
  fail "cargo is not $pin: $(cargo --version)"

# clippy and rustfmt carry the commit of the rustc they ship with.
commit=$(printf '%s\n' "$rustc" | sed -n 's/^commit-hash: \(.\{9\}\).*/\1/p')
same() {
  case $2 in
  *"($commit"*) ;;
  *) fail "$1 is not $pin's: $2" ;;
  esac
}
same clippy "$(cargo clippy --version)"
same rustfmt "$(rustfmt --version)"
echo "rustc, cargo, clippy and rustfmt are $pin"

# The releases devenv.nix pins, each by the version its derivation names.
pinned() {
  version=$(sed -n "s/^ *$1 = \"\(.*\)\";$/\1/p" devenv.nix)
  [ -n "$version" ] || fail "devenv.nix pins no $1"
  printf '%s\n' "$version"
}
release() {
  name=$1
  version=$2
  shift 2
  said=$("$@" 2>&1) || fail "$name did not answer $*: $said"
  case " $said " in
  *[!0-9.]"$version"[!0-9.]*) echo "$name is $version" ;;
  *) fail "$name is not $version: $said" ;;
  esac
}
release openspec "$(pinned openspecVersion)" openspec --version
release vale "$(pinned valeVersion)" vale --version

# The pinned Rust builds boom's judge as a WebAssembly module, and the
# wasm-bindgen CLI that devenv.nix pins writes its bindings: the release
# of the crate wasm-bindgen that Cargo.lock locks, as the CLI reads only
# a module that the same release of the crate built
# (booms-judge-is-one-crate-that-the-page-runs-as-webassembly).
rustup target list --installed | grep -qx wasm32-unknown-unknown ||
  fail "the pinned Rust $pin has no target wasm32-unknown-unknown: run rustup toolchain install"
echo "rust $pin has the target wasm32-unknown-unknown"
bindgen=$(awk '
  /^\[\[package\]\]$/ { name = "" }
  /^name = / { name = $3 }
  name == "\"wasm-bindgen\"" && /^version = / { gsub(/"/, "", $3); print $3; exit }
' Cargo.lock)
[ -n "$bindgen" ] || fail "Cargo.lock locks no wasm-bindgen"
release wasm-bindgen "$bindgen" wasm-bindgen --version

# wasm-opt, which builds the module for size: the binaryen release that
# devenv.nix takes from the flake's nixpkgs and asserts, the one that the
# flake's boom-judge-wasm runs (booms-webassembly-judge-is-built-for-size).
binaryen=$(sed -n 's/^ *assert flakePkgs\.binaryen\.version == "\(.*\)";$/\1/p' devenv.nix)
[ -n "$binaryen" ] || fail "devenv.nix asserts no version of binaryen"
release wasm-opt "$binaryen" wasm-opt --version

# The plugin's checks' tools
# (a-boom-release-is-a-tag-on-a-release-commit-and-its-flake-gives-boom-and-its-plugin-at-one-version):
# Claude Code, the release devenv.nix derives, asked through
# plugins/claude.sh so it reads and writes nothing of the user's, and jq,
# the version devenv.nix asserts of nixpkgs' build.
asserted() {
  version=$(sed -n "s/^ *assert pkgs\.$1\.version == \"\(.*\)\";$/\1/p" devenv.nix)
  [ -n "$version" ] || fail "devenv.nix asserts no version of $1"
  printf '%s\n' "$version"
}
release claude "$(pinned claudeVersion)" bash plugins/claude.sh --version
release jq "$(asserted jq)" jq --version

# cargo-deny, which boom:lint and judge:lint run over the licence of each
# crate that the build resolves (a-tools-dependencies-leave-its-license-free),
# the version devenv.nix asserts of nixpkgs' build.
release cargo-deny "$(asserted cargo-deny)" cargo deny --version

# gh, through which headwater asks GitHub in root:pins, the version
# devenv.nix asserts of nixpkgs' build. It reads a folder of settings that is
# not there, so the check opens no sign-in of the person's.
release gh "$(asserted gh)" env GH_CONFIG_DIR=/nonexistent/gh gh --version

# bun, which runs the site's checks and wrote site/bun.lock, the version
# devenv.nix asserts of nixpkgs' build, which .prototools pins too: proto
# installs that pin on the pool that builds the site's archive and in
# timber.yml's job that deploys it, so the two pins name one release.
bun_pin=$(sed -n 's/^bun *= *"\(.*\)"$/\1/p' .prototools)
[ -n "$bun_pin" ] || fail ".prototools pins no bun"
[ "$bun_pin" = "$(asserted bun)" ] || fail ".prototools pins bun $bun_pin, devenv.nix asserts $(asserted bun)"
release bun "$(asserted bun)" bun --version

# The flake's checks' tools
# (a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision):
# the nix nix:typecheck and nix:test evaluate with, by its path, and
# statix, which nix:lint runs. statix answers no --version, so the one on PATH is held to its pin by the name
# of the store path it runs from, which nixpkgs names by its version.
[ -n "${BOOM_FLAKE_NIX:-}" ] || fail "BOOM_FLAKE_NIX is not set: run in devenv shell"
release nix "$(asserted nix)" "$BOOM_FLAKE_NIX" --version
statix=$(asserted statix)
found=$(command -v statix) || fail "no statix on PATH; devenv.nix pins $statix"
found=$(readlink -f "$found")
case $found in
*-statix-"$statix"/bin/statix) echo "statix is $statix" ;;
*) fail "statix is not $statix: $found" ;;
esac
