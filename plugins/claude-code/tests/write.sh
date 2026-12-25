#!/usr/bin/env bash
# The plugin's PreToolUse hook, run as Claude Code runs it: its command,
# read from hooks/hooks.json, by `sh -c`, with Claude Code's event on its
# standard input. A `boom` of the script's own proves that the hook calls
# boom by its command line from PATH and hands it the event. It builds
# nothing: what the hook says through the boom the tree builds is proven in
# crates/boom-program/tests/end_to_end/hooks.rs and terms.rs, which run this
# command. Each case that fails prints `claude-code: <case>: <what>`, and
# every case runs.

set -u
here=$(cd "$(dirname "$0")" && pwd)
plugin=$(cd "$here/.." && pwd)

# The hook's matcher and command, as Claude Code reads them: the one
# command hook of PreToolUse.
hooks=$(jq -c '[.hooks.PreToolUse[]? | {matcher, commands: [.hooks[]? | select(.type == "command") | .command]}]' "$plugin/hooks/hooks.json")
if [ "$(printf '%s' "$hooks" | jq 'length')" != 1 ] ||
  [ "$(printf '%s' "$hooks" | jq '.[0].commands | length')" != 1 ]; then
  echo "claude-code: hooks: PreToolUse holds not one command hook: $hooks" >&2
  exit 1
fi
matcher=$(printf '%s' "$hooks" | jq -r '.[0].matcher')
command=$(printf '%s' "$hooks" | jq -r '.[0].commands[0]')

# Under sluice's sandbox only SLUICE_TMP is writable beside the checkout.
scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/boom-claude-write.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
scratch=$(cd "$scratch" && pwd -P)

# A boom of the script's own, recording how it was called and what it
# read.
fake=$scratch/fake
record=$scratch/record
mkdir -p "$fake" "$record"
cat >"$fake/boom" <<SCRIPT
#!/bin/sh
printf '%s\n' "\$*" >"$record/args"
cat >"$record/input"
SCRIPT
chmod +x "$fake/boom"

failures=0
fail() { # case what
  echo "claude-code: $1: $2" >&2
  failures=$((failures + 1))
}

# Runs the hook's command on an event with a folder first on PATH, its
# store's home a scratch folder of its own: sets code and err.
hook() { # name folder bin event
  data=$scratch/data-$1
  mkdir -p "$data" "$scratch/home-$1"
  (
    cd "$2" &&
      printf '%s' "$4" | PATH="$3:$PATH" XDG_DATA_HOME="$data" HOME="$scratch/home-$1" \
        XDG_STATE_HOME="$scratch/state-$1" BOOM_REPOSITORY="" sh -c "$command" >"$scratch/out-$1" 2>"$scratch/err-$1"
  )
  code=$?
  err=$(cat "$scratch/err-$1")
}

scenario="The hook matches the tools that write a file's text"
[ "$matcher" = "Write|Edit|MultiEdit" ] || fail "$scenario" "its matcher is $matcher"

shop=$scratch/shop
mkdir -p "$shop"
event=$(jq -cn --arg file "$shop/README.md" \
  '{session_id: "s-1", hook_event_name: "PreToolUse", tool_name: "Write", tool_input: {file_path: $file, content: "The owner signs.\n"}}')

scenario="The hook runs boom"
hook runs "$shop" "$fake" "$event"
[ "$code" = 0 ] || fail "$scenario" "exited $code, not 0: $err"
args=$(cat "$record/args" 2>/dev/null)
[ "$args" = "hook pre-tool-use" ] ||
  fail "$scenario" "boom was called as '${args:-nothing}', not 'hook pre-tool-use'"
input=$(cat "$record/input" 2>/dev/null)
[ "$input" = "$event" ] || fail "$scenario" "boom read '${input:-nothing}', not the event"

[ "$failures" = 0 ] || exit 1
echo "claude-code: the write hook passes every case"
