# term-claims Specification

## Purpose
What a term is: a word and its meaning in one context, one repository or
the whole system. A term is a claim that a person accepts, with the old
words that it replaces. The old words stay in the log. Boom gives them to
the person who accepts. Boom never gives them to an agent that loads its
words (`a-term-binds-one-repository`,
`a-contexts-language-is-the-terms-that-bind-it`,
`status-read-from-events` and `views-computed-from-the-ledger`).

## Requirements

### Requirement: A term names a word and its meaning

A claim of the kind `term` SHALL have its word as its name, and the meaning of the word as its statement. A term version MAY have a body and MAY have `replaces`. A term SHALL bind one context, one repository or the whole system. Boom SHALL refuse a first term version that binds two repositories or more, or that names no binding in a folder of no repository. An amendment of a term SHALL bind what its base binds, or move the term to one context.

#### Scenario: A term proposed

- **WHEN** `boom propose term owner "A person who grants roles and registers keys in a store." --repository boom --replaces keeper --provenance run-1` runs <!-- boom: allow keeper -->
- **THEN** boom exits 0, and `boom show owner --json` gives a term with one proposed version that binds `boom`

#### Scenario: A term of the whole system

- **WHEN** `boom propose term link "One hop of a lineage." --system --replaces hop --provenance run-1` runs
- **THEN** boom exits 0, and `boom show link --json` gives a term with no `repository`, whose proposed version binds no repository and no context

#### Scenario: A term with no repository

- **WHEN** an agent proposes a term with no `--repository` and no `--system`, in a folder that declares no repository
- **THEN** boom exits 2 and says that a term binds one context, one repository or the whole system, and boom appends nothing

#### Scenario: A term for two repositories

- **WHEN** an agent proposes a term with `--repository boom --repository sluice`
- **THEN** boom exits 2 and says that a term binds one context, one repository or the whole system, and boom appends nothing

#### Scenario: One word in two repositories

- **WHEN** the term `owner` is accepted for `boom`, and an agent proposes the term `owner` for `sluice` with another meaning
- **THEN** boom exits 0, and `boom show owner --json` gives two terms, one for `boom` and one for `sluice`

#### Scenario: A term with no replaces

- **WHEN** `boom propose term operator "The person who runs a host." --repository boomdrive --provenance run-1` runs
- **THEN** boom exits 0, and the entry of the proposal holds no `replaces`

#### Scenario: An amendment of a term of the whole system

- **WHEN** the term `link` of the whole system is proposed, and an agent proposes the term `link` with `--amends <its version>` and no binding
- **THEN** boom exits 0, and the new version binds the whole system

#### Scenario: An amendment across bindings

- **WHEN** the term `link` of the whole system is proposed, and an agent proposes the term `link` with `--amends <its version>` and `--repository boom`
- **THEN** boom exits 2 and says that a term amends a version of its own binding, and boom appends nothing

### Requirement: What a term replaces

Each word in `replaces` SHALL be one line, and SHALL NOT be empty. It SHALL NOT be the word of its term. Boom SHALL keep each word of `replaces` one time, in lowercase, in the order of the alphabet. Boom SHALL refuse `replaces` on a claim of another kind. A word in `replaces` MAY be two or more words, such as `drive log`.

#### Scenario: Replaces on an invariant

- **WHEN** an agent proposes an invariant with `--replaces keeper` <!-- boom: allow keeper -->
- **THEN** boom exits 2 and says that only a term replaces words, and boom appends nothing

#### Scenario: A term that replaces its own word

- **WHEN** an agent proposes the term `owner` with `--replaces Owner`
- **THEN** boom exits 2 and says that a term does not replace its own word, and boom appends nothing

#### Scenario: The same words in another order

- **WHEN** an agent proposes the term `owner` with `--replaces keeper --replaces Warden`, and then with `--replaces warden --replaces keeper` <!-- boom: allow keeper -->
- **THEN** both runs give the same version, and its `replaces` is `["keeper", "warden"]` <!-- boom: allow keeper -->

### Requirement: The old words stay in the log

Boom SHALL keep `replaces` in the entry of the proposal, and SHALL give it in `boom show` and `boom log`. `boom query` and `boom search` SHALL NOT give `replaces`. `boom search` SHALL NOT find a claim by a word of `replaces`. Boom SHALL write no list of old words into a repository.

#### Scenario: Shown to the person who accepts

- **WHEN** `boom show owner@<version> --json` runs for a term version that replaces `keeper` <!-- boom: allow keeper -->
- **THEN** it gives `replaces` `["keeper"]` <!-- boom: allow keeper -->

#### Scenario: Not given to an agent

- **WHEN** a person accepts that term for `boom`, and `boom query --repository boom --json` runs
- **THEN** the answer gives the term `owner` with its meaning, and no byte of the answer is `keeper` <!-- boom: allow keeper -->

#### Scenario: Not searched

- **WHEN** a person accepts that term for `boom`, and no other field of an accepted claim for `boom` holds `keeper` <!-- boom: allow keeper -->
- **THEN** `boom search keeper --repository boom --json` gives no claim <!-- boom: allow keeper -->

### Requirement: The term of a repository stands over the term of the whole system

Where one word has a standing term of the whole system and a standing term of a repository, boom SHALL give the term of the repository for that repository, and SHALL NOT give the term of the whole system for it. `boom query`, `boom search` with `--repository`, the hooks and `boom terms check` SHALL follow this. Each other repository SHALL get the term of the whole system. `boom search --all` SHALL give both terms.

#### Scenario: The term of the whole system in a repository

- **WHEN** the term `link` of the whole system is accepted, and `boom query --repository sluice --json` runs
- **THEN** the answer gives the term `link` with its meaning

#### Scenario: A repository with its own term

- **WHEN** the term `link` of the whole system and the term `link` of `boom`, with another meaning, are accepted, and `boom query --repository boom --json` runs
- **THEN** the answer gives one term `link`, with the meaning of the term of `boom`

#### Scenario: Searched in a repository and in all

- **WHEN** the term `link` of the whole system and the term `link` of `boom` are accepted, and `boom search link --repository boom --json` and `boom search link --all --json` run
- **THEN** the search of `boom` gives the term of `boom` only, and the search of all gives both terms

### Requirement: A term binds the one context that defines it

`boom propose term <word> <meaning> --context <name>` SHALL bind the term to that context, as a claim of another kind binds one. One word MAY have a term in each of several contexts, each with its own meaning and its own versions. An aggregate or an event SHALL be a term of its context, with no mark of its own. With `--json`, `boom show`, `boom query` and `boom search` SHALL give the name of a term's context as `context`, and `null` for each other term.

#### Scenario: A term of a context

- **WHEN** `billing` is an accepted context, and `boom propose term refund "Money given back for an order." --context billing --provenance run-1` runs
- **THEN** boom exits 0, the entry holds `attach` with `contexts` `["billing@<version>"]` and no `repositories`, and `boom show refund --json` gives one term with `context` `billing` and `repository` `null`

#### Scenario: One word in two contexts

- **WHEN** the term `plan` is accepted for the context `planning`, and an agent proposes the term `plan` for the context `billing` with another meaning
- **THEN** boom exits 0, and `boom show plan --json` gives two terms, one with `context` `billing` and one with `context` `planning`, each with its own versions

#### Scenario: An event of a context

- **WHEN** an agent proposes the term `order-placed` with the meaning "A customer has paid for a cart." for the context `checkout`
- **THEN** boom exits 0, and the version is of the kind `term` with no other mark

#### Scenario: An amendment that names no binding

- **WHEN** the term `refund` of `billing` is accepted, and an agent proposes the term `refund` with `--amends <its version>` and no binding
- **THEN** boom exits 0, and the new version binds `billing` at its accepted version

### Requirement: Boom refuses a term that binds two contexts

Boom SHALL refuse a version of a term that binds two contexts or more. The refusal SHALL name each of them, and SHALL say to draw a context for the words that they share and to bind the term to that context. Boom SHALL refuse a version of a term that binds a context and a repository. It SHALL append nothing.

#### Scenario: A term for two contexts

- **WHEN** an agent proposes the term `price` with `--context catalog --context checkout`
- **THEN** boom exits 2, names `catalog` and `checkout`, says to draw a context for the words that they share and to bind `price` to it, and appends nothing

#### Scenario: An amendment for two contexts

- **WHEN** the term `price` of `shop` is accepted, and an agent proposes it with `--amends <its version> --context catalog --context checkout`
- **THEN** boom exits 2 with the same words, and the term of `shop` stays accepted

#### Scenario: A term for a context and a repository

- **WHEN** an agent proposes the term `price` with `--context catalog --repository shop`
- **THEN** boom exits 2, says that a term binds one context, one repository or the whole system, and appends nothing

#### Scenario: A shared word in a context drawn for it

- **WHEN** the context `core-utils` is accepted, and an agent proposes the term `price` with `--context core-utils`
- **THEN** boom exits 0, and the term binds `core-utils`

#### Scenario: Two contexts in another program's entry

- **WHEN** another program commits a `v1.Proposed` event of rule set 13 that holds a term bound to `catalog` and `checkout`
- **THEN** the entry counts for nothing, and `boom log --json` gives the refusal with both names

### Requirement: A term moves to the context that defines it

An amendment of a term's accepted version that binds a repository or the whole system MAY bind one context in its place. The new version SHALL be of the term of that context, and SHALL answer each open note on the term that it moves. The accepted version SHALL stay in force while the new one waits. Boom SHALL refuse a move whose base is not accepted, a move to a context that has an accepted term of the word, and every other change of what a term binds.

#### Scenario: A term moved from its repository

- **WHEN** the term `refund@<v1>` of `shop` is accepted, and an agent proposes `refund` with `--amends <v1> --context billing`
- **THEN** boom exits 0, the new version of the term of `billing` has `<v1>` as its base, and `boom query --repository shop` still gives `refund@<v1>`

#### Scenario: A term moved from the whole system

- **WHEN** the term `link@<v1>` of the whole system is accepted, and an agent proposes `link` with `--amends <v1> --context lineage`
- **THEN** boom exits 0, and the new version binds `lineage`

#### Scenario: A move of a draft

- **WHEN** the term `refund@<v1>` of `shop` waits, and an agent proposes `refund` with `--amends <v1> --context billing`
- **THEN** boom exits 2, says that only an accepted term moves and that a term of `billing` can be proposed with no `--amends`, and appends nothing

#### Scenario: A move to a context that has the word

- **WHEN** a term `refund@<b>` of `billing` is accepted, and an agent proposes `refund` with `--amends <v1 of shop> --context billing`
- **THEN** boom exits 2, names `refund@<b>` as the version to amend, and appends nothing

#### Scenario: A move from one context to another

- **WHEN** the term `refund` of `billing` is accepted, and an agent proposes it with `--amends <its version> --context checkout`
- **THEN** boom exits 2, says that a term amends a version of its own binding or moves to one context from a repository or the whole system, and appends nothing

#### Scenario: A move that leaves a note open

- **WHEN** a person's note on `refund@<v1>` of `shop` is open, and an agent proposes the move with no `--answers`
- **THEN** boom exits 2 and names the note, and appends nothing

#### Scenario: A new draft of a move

- **WHEN** a move `<v2>` waits, and an agent proposes `refund` with `--amends <v2>` and no binding
- **THEN** `<v2>` is superseded, and the new draft binds `billing` and is the version that a person accepts

### Requirement: The accept of a moved term retires the wider term

A person's accept of a moved term SHALL take the accepted version that it moves out of force, as superseded, in the same entry. Boom SHALL refuse the accept where that version is no longer accepted, naming the accepted one, and where the context has no accepted version and the accept names none. One accept SHALL NOT take two versions that each replace the same accepted version. Each refusal SHALL come before a key signs.

#### Scenario: A move accepted

- **WHEN** a person accepts the move of `refund@<v1>` from `shop` to `billing`
- **THEN** the version of `billing` is accepted, `refund@<v1>` is superseded, and the term of `shop` has no accepted version

#### Scenario: A term that changed while its move waited

- **WHEN** the move of `refund@<v1>` waits, and a person accepts `refund@<v2>` of `shop`
- **THEN** an accept of the move exits 2 and names `refund@<v2>` as the accepted version, and `refund@<v2>` stays accepted

#### Scenario: A context that waits

- **WHEN** the move of `refund@<v1>` binds `billing`, whose only version waits
- **THEN** an accept of the move alone exits 2 and names `billing`, and one accept of the move and of that version of `billing` counts

#### Scenario: Two moves of one term

- **WHEN** two moves of `refund@<v1>` wait, one to `billing` and one to `checkout`, and a person accepts both in one entry
- **THEN** boom exits 2, names both moves and `refund@<v1>`, and appends nothing

#### Scenario: A move that waits on its context

- **WHEN** a move waits on a context with no accepted version, a person accepts the context, and the batches that wait are read
- **THEN** the batch of the move gives its accept, and gives no refusal

### Requirement: The narrowest term of a word stands for a file

For a file of a context whose accepted term has a word, boom SHALL give that term, and SHALL NOT give the term of the repository or of the whole system for that word. Where the file falls in two contexts that each have a term of the word, boom SHALL give both. `boom query --path`, `boom hook pre-tool-use` and `boom terms check` SHALL follow this. An answer that names no file SHALL hide no term for a context's term.

#### Scenario: A file of the context

- **WHEN** the term `plan` is accepted for `shop` and for the context `billing`, and `boom query --path shop:src/billing/refund.rs --json` runs on a file of `billing`
- **THEN** `claims` gives one term `plan`, that of `billing`

#### Scenario: A file outside the context

- **WHEN** `boom query --path shop:README.md --json` runs in that store, on a file in no context
- **THEN** `claims` gives one term `plan`, that of `shop`

#### Scenario: Two files, one in the context

- **WHEN** `boom query --path shop:src/billing/refund.rs --path shop:README.md --json` runs in that store
- **THEN** `claims` gives both terms `plan`

#### Scenario: A file of two contexts

- **WHEN** the term `plan` is accepted for `billing` and for `planning`, and a file falls in both
- **THEN** `boom query --path` gives both terms

#### Scenario: The repository with no file

- **WHEN** `boom query --repository shop --json` and `boom rules --repository shop` run in the first store
- **THEN** each gives the term `plan` of `shop`

#### Scenario: Searched in the repository

- **WHEN** `boom search plan --repository shop --json` runs in the first store
- **THEN** it gives the term of `shop` and the term of `billing`

### Requirement: An accepted term of a repository stays in force

Boom SHALL void, hide or change no accepted version of a term because terms can bind a context. An accepted term that binds a repository or the whole system SHALL stay accepted, with its fingerprint, until a person's accept replaces or moves it. A new version of it MAY bind what it binds.

#### Scenario: A store from before terms of contexts

- **WHEN** a store holds accepted terms of a repository and of the whole system that a boom of rule set 12 wrote, and this boom builds its tables again
- **THEN** each term is accepted with the fingerprint that its entry names, and `boom query` gives it

#### Scenario: A new version for the same repository

- **WHEN** the term `refund` of `shop` is accepted, and an agent proposes it with `--amends <its version>` and no binding
- **THEN** boom exits 0, and the new version binds `shop`
