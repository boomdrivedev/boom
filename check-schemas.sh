#!/bin/sh
# The schemas task, root:schemas: boom keeps no schema file of its own
# (a-tool-builds-each-schema-only-from-its-pinned-set). It reads each JSON
# file that git tracks, in whatever folder, and fails one that names an
# event's permission, `x-permission`, at its root: weir takes no file of a
# store's event without that key, so the key tells one whatever its folder
# is called. It fails a file that does not parse too
# (a-gate-check-fails-what-it-cannot-read). It names each file that it
# fails.
#
#   sh check-schemas.sh
set -u

list=$(mktemp "${SLUICE_TMP:-${TMPDIR:-/tmp}}/boom-schemas.XXXXXX") || exit 1
trap 'rm -f "$list"' EXIT
if ! git ls-files -z -- '*.json' >"$list"; then
  echo "schemas: git could not list the tree's files" >&2
  exit 1
fi

# The program is one word for sh -c, whose $0 and $@ are its own.
# shellcheck disable=SC2016
xargs -0 sh -c '
  failed=0
  for file; do
    if ! own=$(jq --slurp "if length == 1 then .[0] | type == \"object\" and has(\"x-permission\") else error(\"not one value\") end" <"$file" 2>/dev/null); then
      echo "schemas: $file does not parse as JSON" >&2
      failed=1
    elif [ "$own" = true ]; then
      echo "schemas: $file is an event of a store'\''s schema: boom builds its events from the set that devenv.yaml pins, and a new event is a change of the set that boomdrivedev/schemas publishes" >&2
      failed=1
    fi
  done
  exit "$failed"
' schemas <"$list" || exit 1
echo "schemas: $(tr -cd '\0' <"$list" | wc -c | tr -d ' ') JSON files, none of them a schema file of boom's own"
