#!/usr/bin/env bash
# The plugin's SessionStart hook, run as Claude Code runs it: its command,
# read from hooks/hooks.json, by `sh -c` in a session's folder, with the
# event of Claude Code on its standard input. Its standard output is the
# JSON that Claude Code reads. A `boom` of the script's own proves that
# the hook calls boom by its command line from PATH, in the session's
# folder, with the event, and hands on its output as it is. It builds
# nothing: what the hook says through the boom the tree builds is proven in
# crates/boom-program/tests/end_to_end/hooks.rs, which runs this command.
# Each case that fails prints `claude-code: <case>: <what>`, and every case
# runs.

set -u
here=$(cd "$(dirname "$0")" && pwd)
plugin=$(cd "$here/.." && pwd)

# The hook's command, as Claude Code reads it: the one command hook of
# SessionStart.
commands=$(jq -r '[.hooks.SessionStart[]?.hooks[]? | select(.type == "command") | .command]' "$plugin/hooks/hooks.json")
if [ "$(printf '%s' "$commands" | jq length)" != 1 ]; then
  echo "claude-code: hooks: SessionStart holds not one command hook: $commands" >&2
  exit 1
fi
command=$(printf '%s' "$commands" | jq -r '.[0]')

# Under sluice's sandbox only SLUICE_TMP is writable beside the checkout.
scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/boom-claude-session.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
scratch=$(cd "$scratch" && pwd -P)

# A boom of the script's own, recording how it was called and what it
# read, and printing an answer.
answer='{"systemMessage":"Boom: 1 claim for shop, at entry 3"}'
fake=$scratch/fake
record=$scratch/record
mkdir -p "$fake" "$record"
cat >"$fake/boom" <<EOF
#!/bin/sh
printf '%s\n' "\$*" >"$record/args"
pwd -P >"$record/cwd"
cat >"$record/input"
echo '$answer'
EOF
chmod +x "$fake/boom"

failures=0
fail() { # case what
  echo "claude-code: $1: $2" >&2
  failures=$((failures + 1))
}

# The SessionStart event of a session in a folder.
event() { # folder
  jq -cn --arg cwd "$1" \
    '{session_id: "s-1", transcript_path: "/dev/null", cwd: $cwd, hook_event_name: "SessionStart", source: "startup"}'
}

# Runs the hook's command in a folder with a folder first on PATH, and the
# event of a session there on its standard input. Its store's home and its
# state's home are scratch folders of its own: sets code, out and err.
hook() { # name folder bin
  data=$scratch/data-$1
  mkdir -p "$data" "$scratch/home-$1"
  (
    cd "$2" &&
      event "$2" | PATH="$3:$PATH" XDG_DATA_HOME="$data" HOME="$scratch/home-$1" \
        XDG_STATE_HOME="$scratch/state-$1" BOOM_REPOSITORY="" \
        sh -c "$command" >"$scratch/out-$1" 2>"$scratch/err-$1"
  )
  code=$?
  out=$(cat "$scratch/out-$1")
  err=$(cat "$scratch/err-$1")
}

scenario="The hook runs boom"
declared=$scratch/declared
mkdir -p "$declared"
hook runs "$declared" "$fake"
[ "$code" = 0 ] || fail "$scenario" "exited $code, not 0: $err"
args=$(cat "$record/args" 2>/dev/null)
[ "$args" = "hook session-start" ] || fail "$scenario" "boom was called as '${args:-nothing}', not 'hook session-start'"
cwd=$(cat "$record/cwd" 2>/dev/null)
[ "$cwd" = "$declared" ] || fail "$scenario" "boom ran in ${cwd:-no folder}, not $declared"
input=$(cat "$record/input" 2>/dev/null)
[ "$input" = "$(event "$declared")" ] || fail "$scenario" "boom read '${input:-nothing}', not the event"
[ "$out" = "$answer" ] || fail "$scenario" "the hook's output is not boom's answer: $out"

# Claude Code runs a hook that names no matcher at each source of a start.
scenario="Each source of a start"
groups=$(jq -c '.hooks.SessionStart' "$plugin/hooks/hooks.json")
printf '%s' "$groups" | jq -e 'length == 1 and (.[0] | has("matcher") | not)' >/dev/null ||
  fail "$scenario" "SessionStart is not one hook with no matcher: $groups"

[ "$failures" = 0 ] || exit 1
echo "claude-code: the session hook passes every case"
