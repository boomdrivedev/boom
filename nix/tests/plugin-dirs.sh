#!/bin/sh
# The shell lines' cases, "Each login's sessions load the plugin" of the
# host-module spec (design 6 of the change booms-flake-gives-a-host-module),
# which nix/check.sh test runs after the evaluated ones: each runs
# nix/modules/plugin-dirs.sh by sh in a scratch folder of its own, with the
# plugin's folder under it, so no case reads the host's own
# CLAUDE_CODE_PLUGIN_DIRS or /run/current-system. It prints each failure as
# one line, nix: plugin-dirs: <case>: <what>, and nothing where every case
# holds. boomdrivedev/timber's nix/tests/activate.sh at d76c28e8, for these
# lines.
set -eu

lines=$(cd "$(dirname "$0")/../modules" && pwd)/plugin-dirs.sh
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
cases=0

# A case's folder, and the plugin's folder under it, made where `$1` is
# `made` and missing otherwise.
fresh() {
  cases=$((cases + 1))
  dir=$scratch/$cases
  folder=$dir/share/boom/claude-code
  mkdir -p "$dir"
  if [ "$1" = made ]; then
    mkdir -p "$folder"
  fi
}

# The lines run by sh in the case's folder, as the module's extraInit runs
# them: boom_plugin the case's plugin folder, then the lines, with
# CLAUDE_CODE_PLUGIN_DIRS exported as `$1`, or unset where `$1` is `unset`.
# `seen` is what a process started after them sees of the variable, `unset`
# where it sees none; `left` is `set` where the lines leave boom_plugin set.
run() {
  (
    cd "$dir"
    # The child's own words, expanded by the child.
    # shellcheck disable=SC2016
    given=$1 lines=$lines folder=$folder sh -c '
      if [ "$given" = unset ]; then
        unset CLAUDE_CODE_PLUGIN_DIRS
      else
        CLAUDE_CODE_PLUGIN_DIRS=$given
        export CLAUDE_CODE_PLUGIN_DIRS
      fi
      boom_plugin=$folder
      . "$lines"
      sh -c "printf %s \"\${CLAUDE_CODE_PLUGIN_DIRS-unset}\"" >seen
      printf %s "${boom_plugin+set}" >left
    '
  )
  seen=$(cat "$dir/seen")
  left=$(cat "$dir/left")
}

# A failure of the case `$1`, saying `$2`, where the test after them fails.
expect() {
  named=$1
  what=$2
  shift 2
  if ! "$@"; then
    echo "nix: plugin-dirs: $named: $what"
  fi
}

# The lines leave boom_plugin unset, whatever the case.
unsetsItsOwn() {
  expect "$1" "the lines leave boom_plugin set" [ -z "$left" ]
}

named="No folders there"
fresh made
run unset
expect "$named" "the lines give CLAUDE_CODE_PLUGIN_DIRS $seen, not $folder, exported" \
  [ "$seen" = "$folder" ]
unsetsItsOwn "$named"

named="Other folders there"
fresh made
run /a:/b
expect "$named" "the lines give CLAUDE_CODE_PLUGIN_DIRS $seen, not $folder:/a:/b" \
  [ "$seen" = "$folder:/a:/b" ]
unsetsItsOwn "$named"

named="The folder already there"
fresh made
run "/a:$folder"
expect "$named" "the lines give CLAUDE_CODE_PLUGIN_DIRS $seen, not /a:$folder as it was" \
  [ "$seen" = "/a:$folder" ]
unsetsItsOwn "$named"

named="No folder on the host"
fresh missing
run unset
expect "$named" "the lines with no folder give CLAUDE_CODE_PLUGIN_DIRS $seen, not none" \
  [ "$seen" = unset ]
unsetsItsOwn "$named"
