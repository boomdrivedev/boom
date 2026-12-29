# Proposal

## Why

Design work proposes each context with its responsibility and each
relationship, and a new version of each as the design moves
(`design-work-draws-and-revises-the-context-map`). Boom now takes both,
gives them and writes the map, and nothing in its plugin teaches an agent
what a context is, what a map says, or how to draw or change one. The
skills do not name the kind `relationship` at all.

## What Changes

- The skill `proposing-claims` gains a guide, `context-maps.md`. It says
  what a context is and when to draw one, what a context map says, the
  seven patterns and how to choose one, and how to draw the map and change
  it in a design. Its example is a part of the map of the family's own
  tools.
- `proposing-claims` says that a context is a part of the system with one
  responsibility and its own words. It sends an agent that proposes a
  context or a relationship to the guide first.
- `proposing-claims` and its `kinds.md` teach the kind `relationship`:
  what it says, its fields, what it binds and how it is accepted with its
  contexts.
- `using-boom` names `relationship` among the kinds, and says how an agent
  reads the whole map. `writing-narratives` sends an agent that draws a
  map in a narrative to the guide.
- `README.md` and `CLAUDE.md` name the guide.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `claude-code-plugin`: the plugin holds a guide to contexts and context
  maps, in the skill `proposing-claims`, which sends an agent there before
  it proposes a context or a relationship.

## Impact

- `plugins/claude-code/skills/`: a new `proposing-claims/context-maps.md`,
  and `proposing-claims/SKILL.md`, `proposing-claims/kinds.md`,
  `using-boom/SKILL.md` and `writing-narratives/SKILL.md`.
- `plugins/claude-code/tests/skills.sh`: the guide at its path.
- `README.md` and `CLAUDE.md`.
- No command, event, table or page of Boom changes.
- The guide teaches the commands of the boom of this bolt. The plugin and
  the program come from one flake at one revision
  (`plugins-come-from-the-tools-flake`), so an agent gets both together.

Left out, each with who holds it:

- The accepts of the family's contexts, and the proposals of their
  relationships: the contexts wait in Boom on a person, and design work
  proposes the relationships.
- The command that takes a relationship or a context out of force, a
  person's `boom deprecate`: a piece of work of its own, as the change
  `boom-holds-each-relationship-between-two-contexts` says.
