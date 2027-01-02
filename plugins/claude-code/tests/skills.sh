#!/usr/bin/env bash
# The plugin's skills, which teach an agent to use Boom, each at its path
# (booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills).
# The script lists the files of skills/ and reads none of them: no task
# reads the words of a skill
# (no-task-reads-markdown). The pinned Claude Code's strict validation in
# claude-code:typecheck reads them. Each case that fails prints
# `claude-code: skills: <what>`, and every case runs.
#
# `skills.sh [<plugin>]`: the plugin's folder, this one where none is named.
# With none named, it also runs itself over a copy that lacks the guide to
# context maps, and holds that run to its failure.

set -u
here=$(cd "$(dirname "$0")" && pwd)
plugin=${1:-$(cd "$here/.." && pwd)}

failed=0
for file in \
  using-boom/SKILL.md \
  proposing-claims/SKILL.md \
  proposing-claims/kinds.md \
  proposing-claims/context-maps.md \
  writing-decisions/SKILL.md \
  writing-narratives/SKILL.md; do
  if [ ! -f "$plugin/skills/$file" ]; then
    echo "claude-code: skills: no skills/$file" >&2
    failed=1
  fi
done

# A plugin without the guide.
if [ "$#" -eq 0 ]; then
  guide=skills/proposing-claims/context-maps.md
  scratch=$(mktemp -d) || exit 1
  trap 'rm -rf "$scratch"' EXIT
  cp -R "$plugin/skills" "$scratch/skills"
  rm -f "$scratch/$guide"
  said=$(bash "$here/skills.sh" "$scratch" 2>&1 >/dev/null)
  code=$?
  if [ "$code" -ne 1 ]; then
    echo "claude-code: skills: a plugin without $guide exits $code, not 1" >&2
    failed=1
  fi
  if [ "$said" != "claude-code: skills: no $guide" ]; then
    echo "claude-code: skills: a plugin without $guide says: $said" >&2
    failed=1
  fi
fi

if [ "$failed" -ne 0 ]; then
  exit 1
fi
echo "claude-code: skills: each skill is at its path"
