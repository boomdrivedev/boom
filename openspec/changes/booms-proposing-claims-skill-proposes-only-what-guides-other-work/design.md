## Context

The plugin's skill `proposing-claims` teaches each kind of claim, Plain, a claim that names no plan, the level, the links, drafts and batches (`booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills@3405c214c3da`). It does not say which findings become claims at all. Its `kinds.md` says that a decision is "a choice that the system follows", which fits every choice of every change.

boom's `CLAUDE.md` and `openspec/config.yaml` each hold one sentence on what goes to Boom, citing `boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`. The other tools' instructions hold their own words on it, or none.

No task reads a skill's words (`no-task-reads-markdown@a25dda6425d7`). `claude-code:typecheck` validates the plugin strictly with the pinned Claude Code, which reads each skill's frontmatter. `root:terms` reads the files that a change touches for the old words of the accepted terms.

The claims that this design applies:

- `boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work@4d6946a8e551`: what Boom holds. The brief names `@4dcc6e3ee1d4`. The person's accepted version `4d6946a8e551` amends it, and its words are the brief's words, so this design follows `4d6946a8e551`.
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: one tool owns the answer, and the others cite it.
- `no-task-reads-markdown@a25dda6425d7`: no check reads the skill's words.

## Goals / Non-Goals

**Goals:**

- Every agent that loads `proposing-claims` decides whether a finding is a claim before it decides the kind.
- The skill is the one text of the family that teaches what Boom holds. Every other instruction points to it.

**Non-Goals:**

- No change to `boom propose`, its warnings or any check. Boom refuses no claim for its subject.
- No change to the instructions of flume, sluice or boomdrive-cloud. Each repository points to the skill in its own change.
- No sweep of the claims that wait or stand. The person's sweep of 2026-12-16 did that.

## Decisions

### 1. A section "What Boom holds" in `SKILL.md`, before "Before you propose"

The section says, in Plain and in this order:

1. Boom holds mostly invariants: the rules that make each repository's OpenSpec designs come out as the person wants. An invariant stays true after the change that found it is archived.
2. Boom holds a decision only where it binds the whole system or a context, which can span repositories, or where the person wants it outside OpenSpec.
3. What one change builds and decides goes into that change's OpenSpec design, never into a decision record of its own. A claim that repeats a requirement of a spec belongs to OpenSpec, even when it reads as a rule.
4. The test: would an agent that does a different change in this scope make a mistake without the claim? Where the answer is no, the finding is not a claim.
5. The best claim records the lesson of a mistake, and its body names the mistake that it prevents.
6. What never becomes a claim: a function, an encoding, a key name, a cache key, a test layout, the fields of an event, the version number of a store, the columns of a table, the flags of a command, and the name and layout of a file.

The section cites the claim by name and says the rule in the skill's own words, with no copy of the claim's body. A term and a narrative keep their place: a term where many changes of its repository use it, and a narrative where it explains a design that guides other work.

"Before you propose" starts with a new step 1: decide which of the three the finding is, an invariant that guides other work in its scope, a decision of the whole system or a context, or a decision that the person wants outside OpenSpec. Where it is none, write it into the change's OpenSpec design and propose nothing. The steps after it keep their order.

- Not taken: the rule in `kinds.md` alone. An agent opens `kinds.md` only after it has chosen a kind, which is too late.
- Not taken: the rule in `using-boom`. Agents that only read claims load it too, and the rule is about proposing. `using-boom` points to `proposing-claims` instead.

### 2. The skill's description names the choice

The description gets a trigger: an agent loads the skill when it decides whether a finding goes to Boom or to a change's OpenSpec design. Without it, an agent that writes a design loads the skill only once it has already chosen to propose. The description stays under the 1,024 characters that Claude Code allows, and `claude-code:typecheck` holds the frontmatter valid.

### 3. `kinds.md` says what each kind is for under the rule

`invariant` is for a rule that every piece of work in its scope keeps. `decision` is for a choice that binds the whole system or a context, or one that the person keeps outside OpenSpec. Each points to "What Boom holds" for the test. The rest of `kinds.md` does not change. An open question of a narrative stays a proposed decision (`writing-narratives`), since the narrative explains a design that guides other work.

### 4. boom's own instructions point to the skill

`CLAUDE.md`'s "Rules and decisions" and the design rule of `openspec/config.yaml` keep their one sentence and the claim's name, and add that `boom:proposing-claims` says what Boom holds. The sentence stays because `openspec/config.yaml` reaches each stage's agent before the agent loads a skill.

- Not taken: remove the sentence. A stage that never loads the skill then gets no cue.
- Not taken: keep the sentence with no pointer. Two texts of boom then teach the rule, and they drift once the person amends the claim.

### 5. The other tools cite the skill, each in its own repository

flume's, sluice's and boomdrive-cloud's instructions point to `boom:proposing-claims` and keep no words of their own on what Boom holds (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`). boom owns the answer, since boom owns the claim and the skill that every agent loads before it proposes. This change does not reach those repositories.

### 6. No new claim

The skill as the one owner is a case of `a-rule-two-tools-apply-has-one-owner`. What the skill says is `boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`. Neither needs a new claim, and this change proposes none.

### 7. Checks

Each task that changes a skill names `claude-code:typecheck` and `root:terms`. The task that changes `openspec/config.yaml` names `root:changes`, which reads that file with each open change. The task that changes `CLAUDE.md` names `root:terms`. No check reads the words of a skill or a page, so the reviewer reads them against the claim.

## Risks / Trade-offs

- [No check reads what the skill says] → The reviewer reads the section against the claim, and the spec names what the skill says.
- [The skill drifts from the claim when the person amends the claim] → The skill cites the claim by name and teaches its test, not its whole body. A new version of the claim is the cause to edit the skill.
- [An agent reads "mostly invariants" as "never a decision"] → The section names each case where a decision goes to Boom.
- [A place keeps the old skill until its flake takes boom's new revision] → Boom's flake gives the plugin at boom's revision. Each place takes it when its input moves, as for any skill change.
