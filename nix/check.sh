#!/bin/sh
# The nix project's type check and test
# (a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision):
# the nix devenv.nix pins, BOOM_FLAKE_NIX, evaluates nix/tests, offline and
# read-only, against a dummy store whose store directory is none of the
# host's. So it computes every path and writes none, reads the flake's
# inputs where the devenv shell fetched them (BOOM_FLAKE_INPUTS) as plain
# files, and needs neither the network nor the nix daemon, which the gate's
# sandbox denies. It reads the trees of Cargo.lock's git sources where the
# shell fetched them too (BOOM_GIT_TREES), whose hashes the type check holds
# to the git crates' by sluice's check (BOOM_GIT_CRATES_CHECK;
# a-tools-flake-takes-each-git-dependency-from-its-lock). Its configuration,
# caches and state are a scratch folder's, never the host's or the home's.
# The test also runs the module's shell lines' cases,
# nix/tests/plugin-dirs.sh, by sh in scratch folders, after the evaluated
# ones. Each failure is one line, nix: <case>: <what>.
#
# timber's nix/check.sh at boomdrivedev/timber 1adfecc7, for boom's
# inputs, nix and store, and for the shell lines' cases in place of
# timber's activation's.
set -eu

case ${1:-} in
typecheck | test) check=$1 ;;
*)
  echo "usage: sh nix/check.sh typecheck|test" >&2
  exit 2
  ;;
esac

if [ -z "${BOOM_FLAKE_NIX:-}" ]; then
  echo "nix: $check: BOOM_FLAKE_NIX is not set: the devenv shell sets it" >&2
  exit 1
fi
if [ -z "${BOOM_FLAKE_INPUTS:-}" ]; then
  echo "nix: $check: BOOM_FLAKE_INPUTS is not set: the devenv shell sets it" >&2
  exit 1
fi
if [ -z "${BOOM_GIT_TREES:-}" ]; then
  echo "nix: $check: BOOM_GIT_TREES is not set: the devenv shell sets it" >&2
  exit 1
fi
if [ -z "${BOOM_GIT_CRATES_CHECK:-}" ]; then
  echo "nix: $check: BOOM_GIT_CRATES_CHECK is not set: the devenv shell sets it" >&2
  exit 1
fi

scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
mkdir "$scratch/conf"
unset NIX_CONFIG NIX_PATH
NIX_CONF_DIR="$scratch/conf"
NIX_USER_CONF_FILES="$scratch/conf/nix.conf"
XDG_CACHE_HOME="$scratch/cache"
XDG_CONFIG_HOME="$scratch/config"
XDG_DATA_HOME="$scratch/data"
XDG_STATE_HOME="$scratch/state"
export NIX_CONF_DIR NIX_USER_CONF_FILES XDG_CACHE_HOME XDG_CONFIG_HOME \
  XDG_DATA_HOME XDG_STATE_HOME

failures=$("$BOOM_FLAKE_NIX" eval --raw --offline --read-only --impure \
  --store 'dummy://?store=/boom-check/store' \
  --extra-experimental-features nix-command \
  --file nix/tests "$check")
if [ "$check" = test ]; then
  lines=$(sh nix/tests/plugin-dirs.sh)
  failures=$(printf '%s\n%s\n' "$failures" "$lines" | sed '/^$/d')
fi

if [ -n "$failures" ]; then
  printf '%s\n' "$failures"
  exit 1
fi
echo "nix: $check: every case holds"
