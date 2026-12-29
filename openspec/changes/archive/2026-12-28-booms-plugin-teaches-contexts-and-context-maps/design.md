# Design

## Context

See proposal.md for why. What shapes the approach:

- The plugin has three skills. `proposing-claims` is a `SKILL.md` and
  `kinds.md`, which it links. A skill's further files are read only when
  the skill sends the agent to them.
- `kinds.md` has a section for a context, with its responsibility, its
  body and its globs, and none for a relationship. Its text gives
  `boom show sluice` as an accepted context, and `sluice` waits on a
  person.
- `boom propose relationship` takes the flags and the refusals that
  `context-relationships` specifies, and `boom propose context` those of
  `context-claims`.
- The map of the family's tools stands in Boom as proposed contexts and
  the proposed narrative
  `what-each-context-of-the-family-is-responsible-for@d6f901e945dd`,
  whose tables give each relationship with its patterns and its reason. No
  relationship is proposed as a claim yet.
- No task reads the words of a Markdown file (`no-task-reads-markdown`).
- boom's repository is public, and the skills work in any repository that
  Boom serves, with no other tool
  (`booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills`).

## Goals / Non-Goals

**Goals:**

- An agent that has read the guide alone proposes a context and a
  relationship that Boom takes and a person can accept as written.
- One home for how to draw a map, which each skill points to.

**Non-Goals:**

- A command, a hook or a page that draws or checks a map.
- The proposal of any context or relationship of the family.

## Decisions

### 1. The guide is a file of `proposing-claims`

It is `plugins/claude-code/skills/proposing-claims/context-maps.md`,
beside `kinds.md`. An agent that proposes a context loads this skill
already, and the guide costs the others nothing.

- Not taken: a skill of its own. The accepted decision names the plugin's
  skills, and a flume stage loads each by name, so a new skill needs a new
  version of that decision and a change of each kind.
- Not taken: the text in `kinds.md`. Each agent that proposes an invariant
  would read a method that it does not use.

`kinds.md` keeps the fields of each kind. The guide has how to reason, and
links the fields rather than giving them again.

### 2. What the guide says

In Plain, in this order, in one file of 300 lines or fewer:

1. **What a context is.** A part of the system with one responsibility and
   its own words. It is no folder, team or layer. A repository's default
   context is named as the repository, with the glob `<repository>:**`,
   and owns each path that no narrower context owns
   (`each-repository-has-a-default-context`). A context can hold paths of
   several repositories.
2. **When to draw one.** Where a responsibility or the rules differ from
   the rest of the repository
   (`a-context-states-what-it-is-responsible-for`). One word with two
   meanings is a sign of two contexts. Words that several contexts share
   bind a context drawn for them
   (`a-contexts-language-is-the-terms-that-bind-it`). A need that the map
   already gives a context goes there, and gets no second context
   (`a-capability-is-built-once-in-the-context-responsible-for-it`).
3. **What a map says.** Each context with its responsibility, and each
   relationship: which side's changes reach the other, by which pattern,
   which terms cross, and why. Upstream is the side whose model the other
   must follow. It is not the side that calls, nor the side that work
   leaves first. Two contexts with no relationship share no model.
4. **The seven patterns,** in a table: the spelling that `--pattern`
   takes, what it says, the sides or equals, and when to choose it. After
   it, the roles of each side, that each pattern adds its own role, and
   that a downstream side has one role at least. The questions that choose
   come in order: is there a model that crosses; do both own it; whose
   change reaches whom; what does the upstream offer; does the downstream
   translate. A shared kernel is only a model that both own and change
   together. A model that one side owns is a published language or a
   supplier's.
5. **Read the map.** `boom repo show` gives the repositories,
   `boom query --repository <name>` each repository's accepted contexts
   and relationships, `boom show <context>` one context with its
   relationships, and `boom search --proposed --all --limit <n>` the
   versions that wait. A design reads the whole map before it places a
   need (`design-and-planning-read-the-whole-context-map`).
6. **Draw the map in a design.** Name the context responsible for each
   need. Propose the contexts, then the terms that cross, then the
   relationships, then the narrative that includes them all and shows the
   map as a Mermaid diagram, so one accept takes them. An accept of a
   relationship needs both contexts accepted, before it or with it.
7. **Change the map.** Decision 4.
8. **The example.** Decision 3.
9. **Mistakes.** A context for each folder; a statement that lists code;
   an arrow in the direction of the call; a shared kernel for a library
   that one side owns; a relationship with no reason; a map kept in a
   file.

### 3. The example is a part of the family's own map

The guide shows seven contexts and five relationships of the map in
`what-each-context-of-the-family-is-responsible-for@d6f901e945dd`. Each
statement is the context's own, word for word:

| Context | Version |
|---|---|
| `boom` | `0a3cef597f35` |
| `rollway` | `7c80b24321a8` |
| `flume` | `f4cb485c9854` |
| `timber` | `4998b2e84d9c` |
| `headwater` | `29031786383e` |
| `weir` | `e171810bc38a` |
| `the-policy` | `0902ef384593` |

The relationships, in the line that Boom writes for each:

```text
boom -> rollway: open host service; boom offers a published language; rollway conforms
flume -> rollway: open host service; flume offers a published language; rollway keeps an anticorruption layer; kind crosses, flume defines it
timber -> headwater: open host service; timber offers a published language; headwater keeps an anticorruption layer; channel crosses, timber defines it
weir -> boom: customer and supplier
the-policy -> boom: published language; boom conforms
```

`kind` and `channel` are accepted terms. A word that crosses and is no
term yet, such as `claim`, shows the step before: propose the term for the
context that defines it. The guide gives:

- one context whole, `boom`, as the command and its body file;
- one relationship whole, `flume -> rollway`, as the command, with its
  reason: Flume runs work for any caller and learns no word of planning,
  and Rollway keeps its own model of the work;
- the map as one Mermaid diagram, its arrows from upstream to downstream;
- why the policy is a context and no tool: it has a responsibility of its
  own, and `unit` and `plan` mean something else there than in Rollway;
- a change of the map (decision 4).

This part of the map has no two equals. So the guide shows those with the
shop of the other examples: `checkout -- core-utils: shared kernel`.

The guide says that the example shows the form, and that Boom holds the
map: an agent reads what stands with the commands of part 5, never from
the guide (`views-computed-from-the-ledger`, which rules out a program
that reads a committed map as input; no program reads this one). The
example holds all that a reader needs, so it serves an agent whose Boom
holds none of these contexts.

The example leaves out the cloud, whose statement is of a hosted service
(`nothing-commercial`), and gives of the policy's globs only
`boomdrive:policies/**`, of a public repository
(`public-design-names-no-client` holds for the rest).

- Not taken: the whole map. Fourteen contexts and more than forty
  relationships teach no more than five do, and go out of date sooner.
- Not taken: the shop alone. The work asks for our tools' own map, and a
  real map shows the choices that an invented one hides.

### 4. What a change of the map is

The guide gives each case with its acts, from what Boom takes:

| The design | The agent proposes |
|---|---|
| Moves a responsibility | A version of each of the two contexts with `--amends`: the statement, the body and the globs of both |
| Splits a context | The new context with its globs and its terms, a version of the old one, and the relationship between the two |
| Joins two contexts | A version of the one that stays, with both responsibilities and all globs |
| Changes how two relate | A version of the relationship, with `--amends` |
| Finds a second model that crosses | A second relationship of the pair. Then each of the two names its terms, and a term crosses in one alone |
| Finds a need that no context is responsible for | A new context, or a wider responsibility for one that exists |

- An amendment holds only what the command gives, so it names each glob,
  each side, each role, each term and each source again. `boom show
  <name>@<version>` gives them.
- The new versions of one change name what forced them with `--cause`, or
  go into the design's narrative, so a person takes them in one accept.
- A new accepted version of a context leaves its relationships accepted.
  `boom show` marks the edge out of date, and the agent reads whether the
  relationship still holds.
- An agent takes no context and no relationship out of force:
  `boom supersede` takes an invariant, a decision or an assumption alone.
  The agent tells the person which one is over, and why. The guide names
  no `boom deprecate`, which this boom does not have.
- Boom refuses a move of a term from one context to another. In a split,
  the agent proposes the word anew for the new context, and tells the
  person which term of the old context is over.

The example's change is a real one of this map. A draft of it had sluice
and Timber downstream of the policy. An accepted decision says that Boom
alone reads the policy files
(`boom-checks-each-policy-and-the-format-is-a-schema-of-the-clouds-set`),
so the map has `the-policy -> boom` in their place.

### 5. What the skills say

- **`proposing-claims/SKILL.md`.** A short section, "A context, a
  relationship and the map", says that a context is a part of the system
  with one responsibility and its own words, and that an agent reads
  `context-maps.md` before it proposes a context or a relationship. The
  table of kinds gains `relationship`, and its row for `context` says the
  same words. "Bind the claim" says that a context binds the repositories
  of its globs, and a relationship those of its two contexts, with no
  flag. The front matter's description names a relationship and a context
  map, so an agent loads the skill for either.
- **`kinds.md`.** A section `relationship`, after `context`: what it is
  for, its fields, how to write it, one example with its line. `context`
  opens with the same definition and links the guide. Its sentence on an
  accepted example goes.
- **`using-boom/SKILL.md`.** `relationship` in the list of kinds, in the
  kinds that a note may be on, and in what an agent loads
  `proposing-claims` for. The table of reads gains the relationships of a
  context, and a row that sends a reader of the whole map to the guide.
- **`writing-narratives/SKILL.md`.** One sentence in "Show the design": a
  narrative that draws a context map follows the guide.

`README.md`'s paragraph on the skills and `CLAUDE.md`'s each gain one
sentence on the guide.

### 6. What proves it

`tests/skills.sh` gains the guide's path, and still reads no skill. To
prove that it fails without the guide, the script takes the plugin's
folder as an optional argument, and runs itself over a copy that lacks the
file. The strict validation of `claude-code:typecheck` covers the rest. The
words are held by who writes them and by the verify stage. The `rg` that a
task names is run by hand, in no gate task (`no-task-reads-markdown`).

### No claim is proposed

Each rule that the guide teaches is an accepted claim already, and the
rest is how this change writes its files
(`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`).

## Risks / Trade-offs

- [The family's contexts are accepted with other words than the example's]
  → The guide says that it shows the form and that Boom holds the map, and
  its example teaches the same with older words.
- [An agent reads the skill and passes over the guide] → The skill's
  section, its table, `kinds.md` and `using-boom` each name the guide where
  the agent meets a context or a relationship.
- [The guide and `kinds.md` say one thing two ways] → `kinds.md` holds the
  fields, the guide the reasoning, and each links the other.
