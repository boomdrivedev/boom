# Verify: booms-proposing-claims-skill-proposes-only-what-guides-other-work

Verified on `change/booms-proposing-claims-skill-proposes-only-what-guides-other-work` at `638cb05b`, against `bolt/booms-skill-proposes-only-guiding-claims` at `3df6ea5`, on 2026-12-17.

## Checks

`sluice exec bolt/booms-skill-proposes-only-guiding-claims`, run once with no command: passed, 4 tasks.

| task | outcome |
|---|---|
| `claude-code:typecheck` | passed. The pinned Claude Code validated the plugin with the skills `boom:proposing-claims`, `boom:using-boom` and `boom:writing-narratives` |
| `nix:lint` | passed |
| `nix:typecheck` | passed, every case holds |
| `root:format` | passed, 316 files, 0 changed |

The plugin directory's own checks named a missing `README.md` and a missing icon in the plugin folder. They do not change the result, and this change touches neither.

## OpenSpec

- `openspec instructions apply --change booms-proposing-claims-skill-proposes-only-what-guides-other-work --json`: state `all_done`, 7 of 7 tasks done.
- `openspec validate booms-proposing-claims-skill-proposes-only-what-guides-other-work --strict`: the change is valid.

## Tasks against the work

| task | holds | where |
|---|---|---|
| 1.1 | yes | `plugins/claude-code/skills/proposing-claims/SKILL.md`, "What Boom holds", before "Before you propose": cites `boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`; mostly invariants; a decision in the two cases; a change's choices in its OpenSpec design and a claim that repeats a spec's requirement belongs to OpenSpec; the test question; the lesson of a mistake; a term and a narrative in their place; the list of what never becomes a claim, each item of the task in it |
| 1.2 | yes | "Before you propose" step 1 asks which of the three the finding is and sends a finding that is none to the change's OpenSpec design; steps 2 to 7 keep their order |
| 1.3 | yes | the description adds "when deciding whether a finding goes to Boom or to a change's OpenSpec design"; 490 characters |
| 1.4 | yes | `kinds.md`: `invariant` is for a rule that every piece of work in its scope keeps, `decision` for a choice that binds the whole system or a context or that the person keeps outside OpenSpec; each links to "What Boom holds"; nothing else changed |
| 2.1 | yes | `using-boom/SKILL.md` says that `proposing-claims` also says whether a finding is a claim at all |
| 2.2 | yes | `CLAUDE.md`, "Rules and decisions", keeps its sentence and the claim's name and adds that `boom:proposing-claims` says what Boom holds |
| 2.3 | yes | the design rule of `openspec/config.yaml` keeps its words and adds the same pointer |

## The spec against the work

`claude-code-plugin`, "The plugin teaches an agent to use Boom" (modified):

- Three skills, each a folder of `skills/` with its `SKILL.md`, and `proposing-claims/kinds.md`: unchanged, they hold.
- `proposing-claims` says what Boom holds and what stays in a change's OpenSpec design: the section "What Boom holds" and step 1 of "Before you propose" say it.
- The pinned Claude Code's strict validation passes with the skills: `claude-code:typecheck` passed above. This proves the scenario "The skills validated".
- No task reads the words of a skill: the change adds no task.
- The scenario "Each skill at its path" is proven by `plugins/claude-code/tests/skills.sh`, which lists the same four files. No file of `skills/` was added, moved or removed. That test is in the layer `check-fast`, and this stage ran no layer beyond the bolt's checks.

## Claims

The change applies two claims, both accepted:

- `boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work@4d6946a8e551`
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`

It proposes no claim, as its design says.

## Outcome

The checks pass and the work holds. The change is archived.
