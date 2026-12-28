## Why

Agents of every tool in the family propose claims to Boom, and most of them proposed the choices of one change. On 2026-12-16, 276 versions waited on the person, and most repeated what an OpenSpec spec already held. The person ruled that Boom holds mostly invariants, which make each repository's OpenSpec designs come out as the person wants, and a decision only for the whole system or a context, or where the person wants it outside OpenSpec (`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work@4d6946a8e551`). Every agent loads boom's skill `proposing-claims` before it proposes, and the skill does not say this. One place says it, and the instructions of the other tools point to that place (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`).

## What Changes

- `plugins/claude-code/skills/proposing-claims/SKILL.md` gets a section "What Boom holds", before "Before you propose":
  - Boom holds mostly invariants: the rules that make each repository's OpenSpec designs come out as the person wants.
  - Boom holds a decision only where it binds the whole system or a context, which can span repositories, or where the person wants it outside OpenSpec.
  - What one change builds and decides goes into that change's OpenSpec design, never into a decision record of its own. A claim that repeats a requirement of a spec belongs to OpenSpec.
  - One question tests each claim: would an agent that does a different change in this scope make a mistake without it?
  - What never becomes a claim: a function, an encoding, a key name, a cache key, a test layout, the fields of an event, the version number of a store, the columns of a table, an algorithm, the flags and words of a command, the name and layout of a file, and how one change built its feature.
- The steps of "Before you propose" start with a step that asks which of these the claim is. Where it is none, the agent writes it into its change's OpenSpec design and proposes nothing.
- The skill's description names the choice between a claim and a change's OpenSpec design, so that an agent loads the skill when it makes that choice.
- `proposing-claims/kinds.md` says what an invariant and a decision are for under the same rule.
- `using-boom/SKILL.md` sends an agent to `proposing-claims` to find out whether a choice is a claim at all.
- boom's `CLAUDE.md` and `openspec/config.yaml` keep their one sentence on what goes to Boom, and point to the skill for the rest.
- No command, no store, no event and no code changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `claude-code-plugin`: the requirement "The plugin teaches an agent to use Boom" says that `proposing-claims` says what Boom holds and what stays in a change's OpenSpec design, for every agent of the family that proposes a claim.

## Impact

- `plugins/claude-code/skills/proposing-claims/SKILL.md` and `kinds.md`, and `plugins/claude-code/skills/using-boom/SKILL.md`: their words only. The pinned Claude Code validates them strictly in `claude-code:typecheck`.
- `CLAUDE.md` and `openspec/config.yaml`: a pointer to the skill.
- Other repositories: flume's, sluice's and boomdrive-cloud's own instructions point to `boom:proposing-claims` and keep no words of their own. Each repository makes that change itself.
- Boom: this change proposes no claim. It applies two accepted claims, `boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work@4d6946a8e551` and `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`.
