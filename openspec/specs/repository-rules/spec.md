# repository-rules Specification

## Purpose
What an agent working in a repository gets from boom: every claim that
stands for that repository, in the words a person accepted, computed
from the store's log each time it is asked and written nowhere in the
repository, so no one edits by hand the rules an agent reads (record
0005; record 0008; core.1, core.2).

## Requirements

### Requirement: The repository is named or declared

Boom SHALL find the repository of a session from the first of these that gives one:
- the name that `--repository` gives
- the name that `BOOM_REPOSITORY` gives
- the repository whose registered remote matches a remote of the git repository that holds the working folder

Boom SHALL NOT read `.config/boom.toml`. Boom SHALL refuse a name from `BOOM_REPOSITORY` that the store does not register, and two repositories that match. Where it finds none, it SHALL refuse and say how to name one.

#### Scenario: Declared by the repository

- **WHEN** `boom query` runs in a worktree whose git remote `origin` is `git@github.com:boomdrivedev/sluice.git`, and the store registers `sluice` with that remote
- **THEN** it answers for `sluice`

#### Scenario: Named outright

- **WHEN** `boom query --repository ledger` runs in that worktree
- **THEN** it answers for `ledger`

#### Scenario: Named by the launcher

- **WHEN** `boom query` runs in that worktree with `BOOM_REPOSITORY=flume`
- **THEN** it answers for `flume`

#### Scenario: Neither named nor declared

- **WHEN** `boom query` runs with no `--repository` and no `BOOM_REPOSITORY`, in a repository whose remotes match no registered remote
- **THEN** it exits 2 and says to name the repository with `--repository` or to register its remote with `boom repo add`, and the log is as it was

#### Scenario: A declaration above the repository

- **WHEN** a `.config/boom.toml` that holds `repository = "shop"` lies in the repository, and its remotes match no registered remote
- **THEN** `boom query` reads no repository from the file, and exits 2

#### Scenario: Outside a repository

- **WHEN** `boom query` runs with no `--repository` and no `BOOM_REPOSITORY`, in a folder with no `.git` in it or above it
- **THEN** it exits 2

#### Scenario: A declaration it cannot read

- **WHEN** `boom query` runs with `BOOM_REPOSITORY=nowhere`, and the store registers no `nowhere`
- **THEN** it exits 2 and names `nowhere`

#### Scenario: Two repositories match

- **WHEN** a repository has the remotes of two registered repositories
- **THEN** `boom query` exits 2 and names both

### Requirement: git says which repository holds a folder

Boom SHALL ask git which repository holds the working folder and which remotes its configuration names, so a bare repository and a worktree of one answer as any other clone. Where no repository holds the folder `<name>` and it holds the bare clone `<name>.git`, boom SHALL answer for that clone (`flume-hosts-clone-is-the-hosts-one-clone-of-a-repository`). Where git does not run, or refuses the repository, boom SHALL exit 3 with git's words.

#### Scenario: A bare clone and its worktree

- **WHEN** `boom query` runs in a bare clone whose git remote `origin` is `git@github.com:boomdrivedev/sluice.git`, whatever its folder's name, and in a worktree of that clone, and the store registers `sluice` with that remote
- **THEN** it answers for `sluice` in each

#### Scenario: The folder of a host's one clone

- **WHEN** `boom query` runs in the folder `<root>/boomdrivedev/sluice`, which holds the bare clone `sluice.git` of the repository registered as `sluice` and no `.git`
- **THEN** it answers for `sluice`

#### Scenario: A repository that git cannot read

- **WHEN** `boom query` runs with no `--repository` and no `BOOM_REPOSITORY`, in a repository whose configuration git cannot read
- **THEN** it exits 3 with git's words

### Requirement: Every claim that stands for the repository

`boom query` SHALL give each claim whose accepted version binds the repository or the whole system. It SHALL give each claim one time, with its kind, name, version, statement, scenarios, body fingerprint, `repositories`, `contexts`, accepter and accept entry. It SHALL NOT give `replaces`. It SHALL NOT give a version that is proposed, rejected, superseded or deprecated. Without `--path`, `claims` SHALL NOT hold a claim that binds only other repositories or only contexts.

#### Scenario: What stands for a repository

- **WHEN** a store holds an accepted invariant that binds `shop`, an accepted decision of the whole system, an accepted assumption that binds `ledger`, and a proposed invariant that binds `shop`
- **THEN** `boom query --repository shop --json` gives the invariant and the decision. It does not give the assumption or the proposed invariant

#### Scenario: An amendment waiting

- **WHEN** a version that binds `shop` is accepted, and an agent proposes an amendment of it that no person accepts
- **THEN** `boom query --repository shop` gives the words of the accepted version, not the words of the amendment

#### Scenario: An amendment accepted

- **WHEN** a person then accepts that amendment
- **THEN** `boom query --repository shop` gives the version and words of the amendment, and not the version that it superseded

#### Scenario: A rejected version

- **WHEN** a person rejects the only version of a claim that binds `shop`
- **THEN** `boom query --repository shop` does not give that claim

#### Scenario: A version that came in as history

- **WHEN** a person accepts together an import for `shop` of `0002-amounts-as-floats.md`, superseded by `0003-amounts-in-cents.md`, and of `0003-amounts-in-cents.md`
- **THEN** `boom query --repository shop --json` gives `amounts-in-cents`. It does not give `amounts-as-floats`, whose version is `superseded`

#### Scenario: Nothing stands

- **WHEN** `boom query --repository shop --json` runs on a store where no claim is accepted for `shop`
- **THEN** boom exits 0, and `claims` is empty

#### Scenario: A term of the repository

- **WHEN** a term `refund` that replaces `chargeback` is accepted for `shop`
- **THEN** `boom query --repository shop --json` gives the term `refund` with its meaning as its statement, and no field that holds `chargeback`

#### Scenario: A claim bound to a context only

- **WHEN** an invariant is accepted bound only to the context `shop-billing`, whose glob is `shop:src/billing/**`
- **THEN** `boom query --repository shop --json` does not give it, and `boom query --path shop:src/billing/refund.rs --json` gives it

### Requirement: As the person accepted it

`boom query` SHALL answer from the store's tables. It SHALL read the accepted version of each claim, and no other version. An entry that fails the checks of boom SHALL NOT change the answer. When a program edits a view, `boom verify` SHALL find the change and build the view again. After that, `boom query` SHALL give what the person accepted.

#### Scenario: A statement edited in the views

- **WHEN** another program changes the statement of an accepted version in the `versions` table of the store, and then `boom verify` runs
- **THEN** `boom query` gives the statement that the person accepted

#### Scenario: A status edited in the views

- **WHEN** another program marks a proposed version that binds `shop` as accepted in the `versions` and `claims` tables of the store, and then `boom verify` runs
- **THEN** `boom query --repository shop` does not give that version

#### Scenario: An accept written by hand

- **WHEN** another program commits to the store an `accepted` entry with no signature, for a proposed version that binds `shop`
- **THEN** `boom query --repository shop` does not give that version

#### Scenario: The views and a full replay agree

- **WHEN** the views of a store stay in step through 200 proposals, accepts and rejects, and `boom query --repository shop --json` runs, then runs again after the views are dropped
- **THEN** both runs print the same bytes

### Requirement: Answered in one JSON object, or in words an agent reads

With `--json`, `boom query` SHALL answer `boom-query/3` with `repository`, `head`, `stopped` and `claims`. `head` SHALL hold the `number` and `hash` of the tables' last entry. `claims` SHALL hold the invariants, decisions, assumptions, terms, contexts and relationships, in that order, each kind by name. In words, it SHALL write to standard output one line with the repository, the number of claims and the entry, then each claim. It SHALL append nothing. The same log SHALL give the same answer.

#### Scenario: Answered as JSON

- **WHEN** `boom query --repository shop --json` runs where an invariant and a decision are accepted for `shop`
- **THEN** boom prints one object with `format` `boom-query/3`, `repository` `shop`, the last entry of the log as `head`, and `claims` with the invariant before the decision

#### Scenario: Answered in words

- **WHEN** `boom query --repository shop` runs where 2 claims are accepted for `shop`
- **THEN** boom exits 0. The first line is `Boom: 2 claims for shop, at entry <number>`, with the number of the last entry of the log. A line gives the kind, `<name>@<version>` and statement of each claim. Standard error is empty

#### Scenario: The same log, the same answer

- **WHEN** `boom query --repository shop --json` runs two times, and the views are dropped between the two runs
- **THEN** both runs print the same bytes, and the log does not change

#### Scenario: Terms after the other claims

- **WHEN** `boom query --repository shop` runs where an invariant and the term `refund` are accepted for `shop`
- **THEN** the line of the term comes after the line of the invariant, and gives `term`, `refund@<version>` and its meaning

#### Scenario: Contexts after the terms

- **WHEN** `boom query --repository shop` runs where the term `refund` and the context `shop-billing` are accepted for `shop`
- **THEN** the line of the context comes after the line of the term, and gives `context`, `shop-billing@<version>` and its statement

#### Scenario: Relationships after the contexts

- **WHEN** `boom query --repository shop` runs where the contexts `catalog` and `checkout` and a relationship between them are accepted
- **THEN** the line of the relationship comes after the lines of the contexts, and gives `relationship`, `<name>@<version>` and its statement

### Requirement: Nothing where nothing is declared, when asked

With `--if-declared`, `boom query` SHALL answer as without the flag when it finds the repository of the session and its delivery at session start is on. In three cases, it SHALL make no store, write nothing to standard error, and exit 0. The cases are no store of a drive that no account holds, no repository found, and delivery off. In words, it SHALL print nothing. With `--json`, it SHALL print `boom-query/3` with `repository` and `head` null and `claims` empty. It SHALL refuse `--repository`.

#### Scenario: Declared

- **WHEN** `boom query --if-declared` runs in a worktree of `sluice`, whose delivery at session start is on, in words and with `--json`
- **THEN** each run prints the same bytes as `boom query` there, and exits 0

#### Scenario: Nothing declared

- **WHEN** `boom query --if-declared` runs in a repository whose remotes match no registered remote, or with no store at the path that it would open
- **THEN** boom exits 0, and standard output and standard error are empty. Boom makes no store

#### Scenario: Nothing declared, outside a repository

- **WHEN** `boom query --if-declared` runs in a folder with no `.git` in it or above it
- **THEN** boom exits 0, and both streams are empty

#### Scenario: Delivery off

- **WHEN** `boom query --if-declared` runs in a worktree of `sluice`, whose delivery at session start is off
- **THEN** boom exits 0, and both streams are empty

#### Scenario: Nothing declared, answered as JSON

- **WHEN** `boom query --if-declared --json` runs in a repository whose remotes match no registered remote
- **THEN** boom prints one object with `format` `boom-query/3`, `repository` null, `head` null and `claims` empty, and exits 0

#### Scenario: A declaration it cannot read

- **WHEN** `boom query --if-declared` runs with `BOOM_REPOSITORY=nowhere`, and the store registers no `nowhere`
- **THEN** boom exits 2 and names `nowhere`, and the log does not change

#### Scenario: Named as well

- **WHEN** `boom query --if-declared --repository shop` runs
- **THEN** boom exits 2 and says that the two flags cannot be given together

### Requirement: boom rules prints the rules of a repository

`boom rules` SHALL print each accepted invariant and each accepted term that binds the whole system or the repository, and each accepted invariant that binds a context of the repository. It SHALL find the repository as `boom query` finds it. A rule SHALL be one line, `<name>: <statement>`, whole. The text SHALL hold no body, no version of a rule, no narrative and no outline. The delivery at session start SHALL NOT change it. `boom rules` SHALL append nothing.

#### Scenario: The rules of a repository

- **WHEN** an invariant with a body is accepted for the whole system, the invariant `the-queue-lands-one-at-a-time` and the term `run-log` are accepted for `sluice`, an invariant is accepted for `flume`, and `boom rules` runs in a worktree of `sluice`
- **THEN** boom exits 0 with nothing on standard error. The text gives the first three, each as `<name>: <statement>` on one line, with no version and no line of the body, and does not give the invariant of `flume`

#### Scenario: Another repository named

- **WHEN** `boom rules --repository flume` runs in that worktree
- **THEN** the text gives the invariant of `flume`, and not the two rules of `sluice`

#### Scenario: A version that waits

- **WHEN** an agent proposes an amendment of `the-queue-lands-one-at-a-time` and a new invariant for `sluice`, and `boom rules` runs
- **THEN** the text gives the accepted words of the first, and does not give the second

#### Scenario: A narrative and an outline

- **WHEN** a narrative of `sluice` and an outline that holds it are accepted, and `boom rules` runs
- **THEN** no line of the text names either

#### Scenario: Delivery off

- **WHEN** the delivery of `sluice` at session start is off, and `boom rules` runs in a worktree of `sluice`
- **THEN** it prints the same bytes as with the delivery on

#### Scenario: More rules than a harness shows

- **WHEN** 200 invariants of 150 characters are accepted for `sluice`, and `boom rules` runs
- **THEN** the text gives each of the 200, whole

### Requirement: boom rules opens with three fixed lines

The text of `boom rules` SHALL open with three lines that are alike in every repository. They SHALL say what the text is, that the reader holds the rules from now on, and how to read one rule whole.

#### Scenario: The first lines

- **WHEN** `boom rules` runs for `sluice`, and then for `flume`
- **THEN** each text opens with these lines, and an empty line follows them:
  - ``These are the accepted rules that bind work in this repository. You hold them all from here on.``
  - ``A line is a rule's name and what it says. Before you rely on a rule or cite it, read it whole with `boom show <name>`: it gives the version, what breaks the rule and what does not.``
  - ``A rule that you break or leave out is named, with why.``

### Requirement: The order of the text of boom rules

After its first lines, `boom rules` SHALL print, in this order:

1. the rules of the whole system
2. a line with the repository, the numbers of rules and the newest entry that changed what the text holds, then its rules
3. each context of the repository, with the invariants that bind it
4. each decision, then each assumption, by its name alone

Rules SHALL come as invariants, then terms, each kind by name. A rule of the repository SHALL NOT come again under a context.

#### Scenario: The whole order

- **WHEN** `boom rules` runs for `sluice`, which has one rule of the whole system and two of its own, the context `sluice-host` with one invariant, a decision of the repository, a decision that binds only `sluice-host`, and an assumption
- **THEN** the text gives `The rules of the whole system:` and its rules, `The rules of sluice, 2, beside the 1 of the whole system above and the 1 of its contexts below, at entry <number> of the log:` and its 2 rules, `The rules of the context sluice-host:` and its invariant, `The decisions, by name:` and both names with no statement, and `The assumptions, by name:` and its name

#### Scenario: Nothing of the repository before the rules of the whole system

- **WHEN** `boom rules` runs for `sluice` and for `flume`, and neither has a term of its own for a word of the whole system
- **THEN** the two texts are the same bytes up to the line that names the repository

#### Scenario: A term of the repository in place of the whole system's

- **WHEN** the term `link` is accepted for the whole system and, with another meaning, for `sluice`, and `boom rules` runs for `sluice`
- **THEN** the text gives `link` one time, with the meaning of `sluice`, among the rules of `sluice`

#### Scenario: An invariant of the repository and a context

- **WHEN** an invariant is accepted that binds `sluice` and `sluice-host`
- **THEN** the text gives it one time, among the rules of `sluice`

#### Scenario: A context with no invariant

- **WHEN** the context `sluice-site` is accepted, and no invariant binds it
- **THEN** the text gives `The context sluice-site has no rule of its own.`

#### Scenario: No decision and no assumption

- **WHEN** no decision and no assumption is accepted for the whole system, `sluice` or a context of it
- **THEN** the text gives no line for either kind

### Requirement: The numbers in the text of boom rules

The line of the repository SHALL give the number of the repository's rules, of the whole system's and of its contexts'. No other heading SHALL give a number. A rule of two contexts SHALL come under both, and count one time. Where no rule binds only contexts of the repository, the line SHALL leave their number out.

#### Scenario: A rule of two contexts

- **WHEN** `sluice` has two contexts, one invariant binds both and no repository, and `boom rules` runs for `sluice`
- **THEN** the text gives the invariant under both contexts, and the line of `sluice` counts it one time among the rules of its contexts

#### Scenario: No rule of a context

- **WHEN** no invariant binds a context of `flume`, and `boom rules` runs for `flume`, with one rule of its own and one of the whole system
- **THEN** the line of the repository is `The rules of flume, 1, beside the 1 of the whole system above, at entry <number> of the log:`

### Requirement: The text of boom rules changes only with its claims

`boom rules` SHALL print the same bytes until a claim that it gives changes, or a claim comes into the text or leaves it. The entry that the text names SHALL be the newest one that put a version of such a claim in force or took one out of force, and never the last entry of the log as such.

#### Scenario: Entries that change nothing of the text

- **WHEN** `boom rules` runs for `sluice`, then an agent proposes a version for `sluice`, a person writes a note, and a person accepts an invariant of `flume`, and `boom rules` runs again
- **THEN** both runs print the same bytes

#### Scenario: A rule amended

- **WHEN** a person accepts an amendment of an invariant of `sluice`
- **THEN** the text gives the new words, and names the entry of that accept

#### Scenario: A rule taken out of force

- **WHEN** a person accepts a version of `flume` that supersedes an invariant of `sluice`
- **THEN** the text for `sluice` does not give the invariant, counts one rule fewer, and names the entry of that accept

#### Scenario: A rule that moves to another repository

- **WHEN** a person accepts an amendment that binds an invariant of `sluice` to `flume` alone
- **THEN** the text for `sluice` does not give the invariant, and names the entry of that accept

#### Scenario: The tables built again

- **WHEN** `boom rules` runs two times, and the views are dropped between the two runs
- **THEN** both runs print the same bytes, and the log does not change

### Requirement: boom rules gives the whole text or none

`boom rules` SHALL exit 0 only with the whole text. Where it finds no repository, or the launcher names one that the store does not register, it SHALL exit 2. Where it cannot read the store, it SHALL exit 3. In each case, it SHALL print nothing on standard output, and say why on standard error.

#### Scenario: No repository

- **WHEN** `boom rules` runs with no `--repository` and no `BOOM_REPOSITORY`, in a repository whose remotes match no registered remote
- **THEN** it exits 2, standard output is empty, and standard error says to name the repository with `--repository` or to register its remote with `boom repo add`

#### Scenario: A store that cannot be read

- **WHEN** the tables of the drive's store are not a database, and `boom rules` runs
- **THEN** it exits 3, standard output is empty, and standard error names the store

### Requirement: An entry on standard input says which rules boom rules gives

Where its standard input holds text, `boom rules` SHALL read it as one JSON object, `{"entry": {"from", "of", "kinds"}, "rules"}`. Where standard input is empty or a terminal, it SHALL answer with the whole text of the repository. `of` SHALL be `repository` or `work`. `kinds` SHALL hold one or more of `invariant`, `term`, `decision` and `assumption`. It SHALL read nothing of `from`, nor of a word beside `entry` and `rules`.

#### Scenario: No standard input

- **WHEN** `boom rules` runs with an empty standard input
- **THEN** it prints the whole text of the repository

### Requirement: boom rules refuses an entry that it does not know

`boom rules` SHALL exit 2 on another word in the entry, and on a kind or an `of` that it does not know, naming those that it takes. It SHALL exit 2 on a claim or a version named in `rules` that the store does not hold.

#### Scenario: A kind that boom does not know

- **WHEN** `boom rules` reads an entry with `kinds` `["rule"]`
- **THEN** it exits 2, standard output is empty, and standard error names `invariant`, `term`, `decision` and `assumption`

### Requirement: An entry of a repository gives its kinds alone

With `of` `repository`, `boom rules` SHALL give the text of the repository with the claims of the kinds asked for alone. Where a kind is left out, a line after the three fixed lines SHALL name the kinds given, and the JSON SHALL hold them as `kinds`. The contexts SHALL come only with the invariants. The entry that the text names SHALL be the newest that changed a claim that it gives.

#### Scenario: Some kinds of a repository

- **WHEN** `boom rules` reads an entry with `of` `repository` and `kinds` `["invariant", "decision"]`
- **THEN** the text gives the accepted invariants, one line each, and the decisions by name, and gives no term and no assumption

### Requirement: An entry of a work gives each rule that it names whole

With `of` `work`, `boom rules` SHALL give each claim that `rules` names as `<name>@<version>`, of those kinds, one time, in the order named, with its statement, scenarios and body. The first line of a version that is not accepted SHALL give its status, and the accepted version where there is one. A claim of another kind SHALL come last, by name. It SHALL need no repository. With `--json`, it SHALL answer `boom-work-rules/1` with `rules`, `left_out` and `stopped`.

#### Scenario: The rules of a work

- **WHEN** `boom rules` reads an entry with `of` `work` and `kinds` `["invariant"]`, and `rules` names an accepted invariant with a body, a superseded version of another and a term
- **THEN** the text gives both invariants whole, the first line of the second says that it is superseded and names the accepted version, and the term comes last by its name

### Requirement: The rules answered as JSON

With `--json`, `boom rules` SHALL answer `boom-rules/1` with what the text holds: `repository`, `entry`, `system`, `rules`, `contexts`, `decisions` and `assumptions`, in the order of the text, and `stopped`, `null` or the `number` and `event` of the entry that stopped the tables. A rule SHALL have its `name`, its `kind` and its `statement`. A context SHALL have its `name` and its `rules`. `decisions` and `assumptions` SHALL hold names.

#### Scenario: Answered as JSON

- **WHEN** `boom rules --repository sluice --json` runs where the invariant `the-queue-lands-one-at-a-time` is accepted for `sluice`, and an invariant is accepted for its context `sluice-host`
- **THEN** boom prints one object with `format` `boom-rules/1` and `repository` `sluice`. `rules` holds the first with its statement, `contexts` holds `sluice-host` with the second, and `entry` is the number that the text names

### Requirement: boom query gives each context with its responsibility and its language

`boom query` SHALL give each context of its answer with its statement, the text of its body as `body_text`, and `language`, each accepted term that binds it, by name, with its `name`, `version` and `statement`. `body_text` SHALL be `null` for a context with no body. It SHALL give no old word. In words, under the context's line, it SHALL give the body, then the line `language:` and a line for each term, or `language: no accepted term`.

#### Scenario: A context and its language

- **WHEN** `checkout` is accepted with a body that says what it offers and leaves, the terms `cart` and `order-placed` are accepted for it, and `boom query --repository shop --json` runs
- **THEN** the context `checkout` has its statement, its body's text as `body_text`, and `language` with `cart` and then `order-placed`, each with its version and its meaning, and no other entry of `claims` is one of the two terms

#### Scenario: A context and its language in words

- **WHEN** `boom query --repository shop` runs in that store
- **THEN** under the line of `checkout` come its body, `language:` and a line for `cart` and for `order-placed`, each with its meaning

#### Scenario: A context with no body and no term

- **WHEN** a context is accepted with no body, no accepted term binds it, and `boom query --json` runs for its repository
- **THEN** its `body_text` is `null` and its `language` is empty

#### Scenario: A term's old words

- **WHEN** the term `cart` of `checkout` replaces `basket`, and `boom query --repository shop --json` runs
- **THEN** the answer gives `cart`, and `basket` is nowhere in it

#### Scenario: A term that waits for a context

- **WHEN** the term `cart` of `checkout` waits
- **THEN** `language` of `checkout` does not give it

#### Scenario: The contexts with a path

- **WHEN** `boom query --path shop:src/checkout/cart.rs --json` runs on a file of `checkout`
- **THEN** the context has the same `body_text` and `language`, and `claims` gives the terms of `checkout` too
