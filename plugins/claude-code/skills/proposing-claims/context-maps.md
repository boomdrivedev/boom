# Contexts and context maps

Read this before you propose a context or a relationship, and before you
draw or change a context map. [The kinds](kinds.md) gives the fields of
each. This guide says how to choose them.

## What a context is

A context is a part of the system with one responsibility and
its own words. Inside it, each word has one meaning. Another context can
use the same word for another thing.

A context is not a folder, a team or a layer. It owns path globs, so Boom
can give its claims for a file, but the globs follow the responsibility.
The paths of one context can be in several repositories.

Each repository has a default context
(`each-repository-has-a-default-context`). It has the name of the
repository and the glob `<repository>:**`. It owns each path that no
narrower context owns.

## When to draw a context

Draw a context where a responsibility differs from the rest of the
repository, or where the rules differ
(`a-context-states-what-it-is-responsible-for`). These are signs of one:

- One word has two meanings. Each meaning belongs to a context of its own.
- Several contexts share words. The words bind a context that you draw for
  them, such as `core-utils`
  (`a-contexts-language-is-the-terms-that-bind-it`).
- A design has a need, and no context is responsible for it.

Draw no context for a need that the map already gives to one. The work
goes to that context, and each other context uses it through a
relationship
(`a-capability-is-built-once-in-the-context-responsible-for-it`). Draw
none for a folder whose responsibility and rules are those of its
repository.

## What a context map says

A context map gives each context with its responsibility, and each
relationship between two contexts. A relationship says:

- which side's changes reach the other;
- by which pattern;
- which terms cross, and which side defines each;
- why the two relate so.

**Upstream** is the side whose changes reach the other. The downstream
side must follow the upstream's model. Upstream is not the side that
calls, and not the side that the work leaves. When Rollway starts work in
Flume, Rollway calls. Flume is upstream, because a change of Flume's model
reaches Rollway.

Two contexts with no relationship share no model. Domain-driven design
calls that separate ways. Boom has no pattern for it, so propose nothing.

## The seven patterns

| `--pattern` | It says | Joins | Choose it when |
|---|---|---|---|
| `partnership` | The two plan their changes together, and succeed or fail together | Two equals | Neither side can deliver without the other |
| `shared_kernel` | The two own a part of the model together | Two equals | Both change that part, and only together |
| `customer_supplier` | The upstream plans for what the downstream needs | Two sides | The downstream has a say in the upstream's plan |
| `conformist` | The downstream takes the upstream's model as it is | Two sides | The upstream does not change for the downstream, and its words fit |
| `anticorruption_layer` | The downstream translates the upstream's model into its own | Two sides | The downstream must keep its own model |
| `open_host_service` | The upstream offers one way in, for each context that needs it | Two sides | Several contexts use the upstream in the same way |
| `published_language` | The upstream publishes the words or the format that cross | Two sides | What crosses is a documented form, such as an event or a file |

Name two equals with `--between`, two times, and give no role. Name two
sides with `--upstream` and `--downstream`. Each side can have more roles
than its pattern gives:

- `--upstream-role`: `supplier`, `open_host_service`, `published_language`
- `--downstream-role`: `customer`, `conformist`, `anticorruption_layer`

Boom adds the role of the pattern to its side, and `supplier` and
`customer` for `customer_supplier`. A downstream side has one role at
least. So `open_host_service` and `published_language` need a
`--downstream-role`: say whether the downstream conforms or translates.

Ask these questions in this order:

1. Does a model cross? If none does, there is no relationship.
2. Do both sides own what crosses, and change it only together? It is a
   `shared_kernel`. If they own no model together but plan together, it is
   a `partnership`. A model that one side owns is never a shared kernel.
3. Whose change reaches the other? That side is upstream.
4. What does the upstream offer: one way in for all, a published form, or
   a place in its plan?
5. Does the downstream take the model as it is, or translate it?

The pattern is the answer that says most of why the two relate. The other
answers are roles.

## Read the map

Read the whole map before you say where a need belongs
(`design-and-planning-read-the-whole-context-map`):

| To find | Run |
|---|---|
| The repositories | `boom repo show` |
| The accepted contexts and relationships of a repository | `boom query --repository <name>`, for each repository |
| One context, with its accepted relationships | `boom show <context>` |
| The versions that wait, those of contexts and relationships among them | `boom search --proposed --all --limit <n>` |

`boom search` gives 10 matches with no `--limit`. Its first line says how
many versions wait. Give a limit of that number or more.

## Draw the map in a design

1. Name the context that is responsible for each need of the design.
2. Propose each new context, and a new version of each context whose
   responsibility changes.
3. Propose each term that crosses, with `--context <name>` for the context
   that defines it.
4. Propose each relationship. Its statement says why the two relate so.
   Name each claim that holds it with `--source`.
5. Propose the narrative of the design, with `--includes` for each of
   them. Show the map in it as a Mermaid diagram. Load
   `writing-narratives` for it.

One accept of the narrative takes them all. A person can accept a
relationship only when both contexts are accepted, before it or in the
same accept. A context that waits can be named in a relationship.

## Change the map

A map changes with the design
(`design-work-draws-and-revises-the-context-map`):

| The design | You propose |
|---|---|
| Moves a responsibility | A version of each of the two contexts with `--amends`: the statement, the body and the globs of both |
| Splits a context | The new context with its globs and its terms, a version of the old context, and the relationship between the two |
| Joins two contexts | A version of the one that stays, with both responsibilities and all the globs |
| Changes how two contexts relate | A version of the relationship, with `--amends` |
| Finds a second model that crosses | A second relationship of the pair. Each of the two then names its terms, and a term crosses in one of them alone |
| Finds a need that no context is responsible for | A new context, or a wider responsibility for one that exists |

- An amendment holds only what its command gives. Name again the body,
  each glob, each tier, each side, each role, each term and each source
  that stays.
  `boom show <name>@<version>` gives them.
- Give the new versions of one change `--cause <claim>`, the claim that
  forced them, or include them in the narrative of the design. A person
  then takes them in one accept.
- A new accepted version of a context leaves its relationships accepted.
  `boom show` marks the context out of date in each. Read whether the
  relationship still holds, and amend it where it does not.
- Boom refuses to move a term from one context to another. In a split,
  propose the word anew with `--context <new context>`, and tell the
  person which term of the old context is over.
- You take no accepted context and no accepted relationship out of force.
  `boom supersede` takes neither. Tell the person which one is over, and
  why. Withdraw your own version that still waits with `boom withdraw`.

## Example: a part of the map of Boomdrive's tools

This example shows the form. Boom holds the map: read what stands with the
commands of "Read the map", never from here. Your Boom can hold none of
these contexts.

| Context | What it is responsible for |
|---|---|
| `boom` | Boom keeps the claims that people accept, with their versions and their words. It says which of them hold in each repository. |
| `rollway` | Rollway plans the work. It turns claims that do not hold into proposals of bolts and units, keeps their order, and records a person's yes to each. |
| `flume` | Flume runs agents. Each works in a place of its own, stage by stage, on the accounts and streams of its host. |
| `timber` | Timber delivers what landed. It versions, signs and publishes each component, moves its channels, and applies them to installations. |
| `headwater` | Headwater follows dependencies. It says which newer versions a repository can take, and moves its pins to them. |
| `weir` | Weir holds what every tool shares: the stores and their sync, signatures, the form of a kind, and the words that all of them use. |
| `the-policy` | The policy says how much care each path gets: its risk tier, how much is planned, and which checks and approvals each gate requires. |

`the-policy` is a context and no tool. It has a responsibility of its own,
and words of its own: a `unit` is the smallest test there, and a piece of
approved work in Rollway. A `plan` is what an agent writes before it
builds there, and the bolts and units of a drive in Rollway. One of its
globs is `boomdrive:policies/**`.

One context whole, with `boom.md` as its body:

```markdown
**It offers its neighbours:**
- each claim at its version
- the rules for a file
- what does not hold
- the words of each context

**It leaves to them:**
- the plan to Rollway
- the work to Flume
- the requirements of a gate to the policy
```

```console
$ boom propose context boom \
    "Boom keeps the claims that people accept, with their versions and their words. It says which of them hold in each repository." \
    --body boom.md \
    --path 'boom:**' \
    --provenance "<your place and session>"
```

One relationship whole. Its statement is the reason:

```console
$ boom propose relationship rollway-translates-what-flume-runs \
    "Flume runs work for any caller and learns no word of planning, and Rollway keeps its own model of the work." \
    --pattern open_host_service \
    --upstream flume --upstream-role published_language \
    --downstream rollway --downstream-role anticorruption_layer \
    --term kind=flume \
    --provenance "<your place and session>"
```

Boom writes each relationship of this part in one line:

```text
boom -> rollway: open host service; boom offers a published language; rollway conforms
flume -> rollway: open host service; flume offers a published language; rollway keeps an anticorruption layer; kind crosses, flume defines it
timber -> headwater: open host service; timber offers a published language; headwater keeps an anticorruption layer; channel crosses, timber defines it
weir -> boom: customer and supplier
the-policy -> boom: published language; boom conforms
```

`kind` and `channel` are terms. The word `claim` crosses from Boom to
Rollway too, and is no term yet, so the line does not give it. To name it,
propose the term `claim` with `--context boom`, and then a version of the
relationship with `--term claim=boom`.

The same part as a diagram. Each arrow runs from upstream to downstream:

```mermaid
flowchart LR
  weir -->|"customer and supplier"| boom
  policy["the-policy"] -->|"published language / conformist"| boom
  boom -->|"open host service, published language / conformist"| rollway
  flume -->|"open host service, published language / anticorruption layer"| rollway
  timber -->|"open host service, published language / anticorruption layer"| headwater
```

This part has no two equals. A shop shows them: `checkout` and
`core-utils` own the form of an amount together, and change it only
together. The line of `--pattern shared_kernel --between checkout
--between core-utils` is:

```text
checkout -- core-utils: shared kernel
```

**A change of this map.** A draft of the map had sluice, which lands work,
and Timber downstream of the policy, since each works at a gate. An
accepted decision says that Boom alone reads the policy files
(`boom-checks-each-policy-and-the-format-is-a-schema-of-the-clouds-set`).
So no change of the policy's format reaches sluice or Timber, and the map
has `the-policy -> boom` in the place of the two.

## Mistakes

- A context for each folder. A folder with no responsibility of its own is
  part of the context around it.
- A statement that lists code. Say what the context is responsible for.
- An arrow in the direction of the call. The arrow starts at the side
  whose changes reach the other.
- A shared kernel for a library that one side owns. That side publishes a
  language, or is a supplier.
- A relationship with no reason. Its statement says why the two relate so,
  and does not repeat the pattern.
- A map kept in a file. Boom holds the map, and a narrative explains it.
