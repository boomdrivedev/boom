# claim-versions Specification

## Purpose
What boom keeps of a claim: one name for life, a version for each
change, each amendment naming the version it amends, and the status of
every version read from the log (record 0005, point 2; interview:
`identity-fixed-at-proposal`, `one-name-space`, `amend-names-its-base`).

## Requirements

### Requirement: A claim and its name

A claim SHALL have one kind: `invariant`, `decision`, `assumption`, `term`, `context`, `narrative`, `outline` or `relationship`. The first proposal SHALL fix the kind and the name. A name SHALL be kebab case: lowercase letters and digits, in words that single hyphens join. Each version SHALL have a statement of one line. A decision and a narrative SHALL also have a body. Another kind MAY have one. A new version SHALL have no scenarios. An old one SHALL keep those of its entry.

#### Scenario: A claim proposed

- **WHEN** `boom propose invariant refund-within-payment "A refund never exceeds what the order was paid." --provenance run-1` runs
- **THEN** boom exits 0, and `boom show refund-within-payment --json` gives an invariant with one proposed version

#### Scenario: A name not in kebab case

- **WHEN** an agent proposes a claim with the name `Refund_Within`
- **THEN** boom exits 2 and says that a name is kebab case, and boom appends nothing

#### Scenario: No scenario

- **WHEN** an agent proposes an invariant with a statement and no other field
- **THEN** boom exits 0, and the proposal's entry holds no scenarios

#### Scenario: A statement of two lines

- **WHEN** an agent proposes a claim whose statement holds a line break
- **THEN** boom exits 2 and says that a statement is one line, and boom appends nothing

#### Scenario: History with no scenario

- **WHEN** an import proposes a superseded decision
- **THEN** boom proposes its version as history, with no scenarios

#### Scenario: A decision with no body

- **WHEN** an agent proposes a decision with no `--body`
- **THEN** boom exits 2, says that a decision needs a body and names each part that it lacks, and boom appends nothing

#### Scenario: An old version with scenarios

- **WHEN** another program commits to the store an old proposal entry that holds a scenario
- **THEN** the entry counts, and `boom show` gives the version with its scenario

#### Scenario: A term with no body

- **WHEN** an agent proposes a term with a meaning and no `--body`, for one repository
- **THEN** boom exits 0

#### Scenario: A context with no body

- **WHEN** an agent proposes a context with a statement, one glob and no `--body`
- **THEN** boom exits 0

#### Scenario: A narrative with its title and body

- **WHEN** an agent proposes a narrative with a title of one line and `--body`
- **THEN** boom exits 0, and `boom show <name> --json` gives the kind `narrative`

#### Scenario: An outline with its title

- **WHEN** an agent proposes an outline with a title of one line, `--view book`, one `--narrative` and no `--body`
- **THEN** boom exits 0, and `boom show <name> --json` gives the kind `outline`

#### Scenario: A relationship with no body

- **WHEN** an agent proposes a relationship between two accepted contexts with a statement, a pattern and no `--body`
- **THEN** boom exits 0, and `boom show <name> --json` gives the kind `relationship`

### Requirement: A version is the fingerprint of its content

Boom SHALL name a version by the first 12 hexadecimal characters of the SHA-256 of its content. The content SHALL be the kind, name, statement, scenarios, body fingerprint and base. It SHALL also hold the history of a version from history, the binding and `replaces` of a term, and the globs of a context. It SHALL hold the edges `source`, `changes`, `origin` and `includes`, and the answers of a narrative. For the same content again, boom SHALL give the same version and append nothing.

#### Scenario: The same proposal twice

- **WHEN** an agent proposes one claim twice, with the same words and body
- **THEN** both runs give the same version, and the log holds one `proposed` entry for it

#### Scenario: One word changed

- **WHEN** an agent proposes a version again with one word of its statement changed
- **THEN** boom gives a second version, with a different fingerprint

#### Scenario: The same words as history

- **WHEN** an import proposes a superseded decision, and `boom propose` proposes its kind, name, statement and body with no history
- **THEN** boom gives two versions, with two fingerprints

#### Scenario: Another old word

- **WHEN** an agent proposes the term `owner` again with the same meaning and one more word in `replaces`
- **THEN** boom gives a second version, with a different fingerprint

#### Scenario: One term in two repositories

- **WHEN** an agent proposes the term `owner` with one meaning for `boom`, and then for `sluice`
- **THEN** boom gives two versions, with two fingerprints

#### Scenario: One more edge

- **WHEN** an agent proposes a claim again with the same words and one more `--source`
- **THEN** boom gives a second version, with a different fingerprint

#### Scenario: One more glob

- **WHEN** an agent proposes a context again with the same statement and one more `--path`
- **THEN** boom gives a second version, with a different fingerprint

#### Scenario: The same words bound to a context

- **WHEN** an agent proposes an invariant bound to `shop`, and the same invariant in the same words is proposed to another store bound to the context `shop-billing`
- **THEN** both answers give the same version

#### Scenario: A version from before terms

- **WHEN** a store holds versions that boom proposed before the kind `term` came, and this boom builds its views again
- **THEN** each version has the fingerprint that its entry names

#### Scenario: A version from before the edges

- **WHEN** a store holds versions that boom proposed before the edges `source`, `changes` and `origin` came, and this boom builds its views again
- **THEN** each version has the fingerprint that its entry names

#### Scenario: A version from before contexts

- **WHEN** a store holds versions that boom proposed before the kind `context` came, and this boom builds its views again
- **THEN** each version has the fingerprint that its entry names

#### Scenario: One more include

- **WHEN** an agent proposes a narrative again with the same title and body and one more `--includes`
- **THEN** boom gives a second version, with a different fingerprint

#### Scenario: A version from before narratives

- **WHEN** a store holds versions that boom proposed before the kind `narrative` came, and this boom builds its views again
- **THEN** each version has the fingerprint that its entry names

#### Scenario: One term in two contexts

- **WHEN** an agent proposes the term `plan` with one meaning for the context `billing`, and then for the context `planning`
- **THEN** boom gives two versions, with two fingerprints

#### Scenario: A term bound to another version of its context

- **WHEN** an agent proposes the term `plan` for `billing@<v1>`, and the same term in the same words is proposed to another store for `billing@<v2>`
- **THEN** both answers give the same version

#### Scenario: A version from before terms of contexts

- **WHEN** a store holds terms that boom proposed before a term could bind a context, and this boom builds its views again
- **THEN** each version has the fingerprint that its entry names

### Requirement: One name space

Two claims of a store SHALL NOT have the same name, except terms of one word, each of which binds another context, another repository or the whole system. Boom SHALL refuse a first version whose name a claim of another kind has, and SHALL name that claim. Boom SHALL refuse a first version whose claim has an accepted version, and SHALL name that version, to be amended. Several first versions MAY wait together while no version of the claim is accepted.

#### Scenario: A name taken by another kind

- **WHEN** an agent proposes a decision `billing` while an invariant `billing` exists
- **THEN** boom exits 2 and names the invariant `billing`, and boom appends nothing

#### Scenario: A name whose claim stands

- **WHEN** an agent proposes a first version of `money-has-currency` while a version of it is accepted
- **THEN** boom exits 2, names the accepted version and says to amend it, and boom appends nothing

#### Scenario: Two first versions waiting

- **WHEN** an agent proposes two first versions of one invariant, with different statements, while no version is accepted
- **THEN** boom appends both, and both wait for a person

#### Scenario: A term with the name of an invariant

- **WHEN** an agent proposes the term `billing` for `shop` while an invariant `billing` exists
- **THEN** boom exits 2 and names the invariant `billing`, and boom appends nothing

#### Scenario: A term of the whole system with the name of an invariant

- **WHEN** an agent proposes the term `billing` with `--system` while an invariant `billing` exists
- **THEN** boom exits 2 and names the invariant `billing`, and boom appends nothing

#### Scenario: A word of the whole system and of a repository

- **WHEN** the term `link` of the whole system is accepted, and an agent proposes the term `link` for `boom`
- **THEN** boom exits 0, and the store holds two terms `link`

#### Scenario: A word of a repository and of its context

- **WHEN** the term `plan` of `shop` is accepted, and an agent proposes the term `plan` with `--context billing` and no `--amends`
- **THEN** boom exits 0, and the store holds two terms `plan`

### Requirement: An amendment names the version it amends

A version that `--amends <version>` proposes SHALL name a version of the same claim as its base, or, for a term that moves to a context, the accepted version that it moves. Boom SHALL refuse an amendment whose base the claim does not have, and SHALL name the claim. An amendment SHALL keep the kind of its claim.

#### Scenario: An amendment proposed

- **WHEN** `boom propose invariant money-has-currency "<new words>" --amends <accepted version> --provenance run-2` runs
- **THEN** boom proposes the new version with that version as its base, and the accepted version stays accepted

#### Scenario: A base the claim does not have

- **WHEN** an amendment names a version that its claim does not have
- **THEN** boom exits 2 and names the claim and the version it does not have, and boom appends nothing

### Requirement: An accept stands only on its base

The base that an accept checks SHALL be the nearest version in the line of bases of the version that a person accepted, or none. Boom SHALL refuse to accept a version unless that base is the accepted version of its claim, or both are none. A refusal SHALL name the accepted version and record nothing. Boom SHALL NOT merge two amendments into one text.

#### Scenario: Two amendments of one base

- **WHEN** an agent proposes two amendments of the accepted version, and a person accepts the first
- **THEN** an accept of the second exits 2 and names the first as the accepted version, and the second stays proposed

#### Scenario: The same words on the new base

- **WHEN** an agent proposes the words of the second amendment again, as an amendment of the new accepted version, and a person accepts it
- **THEN** the new version is accepted, and the second amendment stays proposed

#### Scenario: An amendment of a rejected version

- **WHEN** `<v1>` is accepted, a person rejects `<v2>` that amends `<v1>`, an agent proposes `<v3>` amending `<v2>`, and a person accepts `<v3>`
- **THEN** boom exits 0, `<v3>` is `accepted`, and `<v2>` stays `rejected`

#### Scenario: A draft of a draft on an old base

- **WHEN** `<v2>` amends the draft `<v1>`, a person accepts another first version `<w1>`, and then accepts `<v2>`
- **THEN** boom exits 2 and names `<w1>` as the accepted version, and `<v2>` stays proposed

### Requirement: Each version's status is read from the log

A version's status SHALL come from the log's entries before a stop of the tables:

- `proposed`, until another status.
- `accepted`, after an accept, until a later version of its claim is accepted.
- `superseded`, after a later version of its claim is accepted, or a new draft amends it while proposed.
- `rejected`, after a person rejects it.
- `withdrawn`, after its author withdraws it.
- `deprecated`, after a person takes it out of force with nothing in its place.
- For accepted history, the status of its file.

The log SHALL keep each entry.

#### Scenario: Proposed, standing, replaced

- **WHEN** a person accepts a version, then an agent proposes an amendment of it, and a person accepts the amendment
- **THEN** `boom show <name> --json` gives the first version as `superseded`, the amendment as `accepted`, and the amendment as the accepted version of the claim

#### Scenario: Rejected

- **WHEN** a person rejects a proposed version, with a reason
- **THEN** `boom show <name> --json` gives it as `rejected`, with the person who rejected it and the reason

#### Scenario: Withdrawn

- **WHEN** an agent withdraws a version that an agent proposed, with a reason
- **THEN** `boom show <name> --json` gives it as `withdrawn`, with the entry that withdrew it and the reason, and with no person who accepted or rejected it

#### Scenario: History accepted

- **WHEN** a person accepts a version that came in as history from a file whose status is superseded
- **THEN** `boom show <name> --json` gives that version as `superseded`, and gives the claim no accepted version

### Requirement: A claim shown by its name

`boom show <name>` SHALL give the kind, the accepted version or none, and the newest version with its statement, what it binds and its body. It SHALL then give the other versions as a tree by base, each with its statement, status, base, proposer and decider. `boom show <name>@<version>` SHALL give its statement, scenarios, body and `replaces`. `boom show <number>` SHALL give the version that its entry names. It SHALL refuse an unknown name, version or entry. The JSON SHALL be `boom-show/4`.

#### Scenario: A version shown

- **WHEN** `boom show money-has-currency@<version> --json` runs for a version proposed with a body
- **THEN** it gives `boom-show/4` with the statement, the scenarios, the status and the body of the version

#### Scenario: An unknown name

- **WHEN** `boom show no-such-claim` runs
- **THEN** boom exits 2 and says that no claim has that name

#### Scenario: The newest version first

- **WHEN** a version of `money-has-currency` is accepted, an agent proposes an amendment of it, and `boom show money-has-currency` runs
- **THEN** the first line says `accepted: <accepted version>`. The statement of the amendment comes next, and the accepted version comes after `other versions:`

#### Scenario: An amendment under its base

- **WHEN** `money-has-currency@<v1>` is accepted, a person rejects its amendment `<v2>`, an agent proposes its amendment `<v3>`, and `boom show money-has-currency` runs
- **THEN** after `other versions:`, boom gives `<v1>`, and `<v2>` under it, as the amendment of `<v1>`. With `--json`, each of `versions` names its `base`

#### Scenario: A version shown by its entry

- **WHEN** entry 2 proposes `money-has-currency@<version>`, entry 3 accepts it, and `boom show 2` and `boom show 3` run
- **THEN** each gives what `boom show money-has-currency@<version>` gives

#### Scenario: An entry that names no version

- **WHEN** `boom show 1` runs, and entry 1 registers a person
- **THEN** boom exits 2 and says that entry 1 names no version

#### Scenario: A number that the log does not hold

- **WHEN** `boom show 9` runs on a log of three entries
- **THEN** boom exits 2 and says that the log has no entry 9

### Requirement: A word shown for each repository

For a word with two terms or more, `boom show <word>` SHALL give each term, one after the other: the term of the whole system first, then the term of each repository, in the order of their repositories, then the term of each context, in the order of their contexts. `boom show <word> --repository <name>` SHALL give the term of that repository only. Boom SHALL refuse `--repository` for a repository where the word has no term.

#### Scenario: A word with a term in two repositories

- **WHEN** the term `owner` binds `boom`, another term `owner` binds `sluice`, and `boom show owner --json` runs
- **THEN** it gives two terms, the term of `boom` and then the term of `sluice`

#### Scenario: One repository chosen

- **WHEN** `boom show owner --repository sluice --json` runs
- **THEN** it gives the term of `sluice` only

#### Scenario: A word of the whole system and of a repository shown

- **WHEN** the term `link` binds the whole system, another term `link` binds `boom`, and `boom show link --json` runs
- **THEN** it gives two terms, the term of the whole system with no `repository`, and then the term of `boom`

#### Scenario: A word of a repository and of two contexts shown

- **WHEN** the term `plan` binds `shop`, other terms `plan` bind the contexts `planning` and `billing`, and `boom show plan` runs
- **THEN** it gives the term of `shop`, then that of `billing`, then that of `planning`, each with what it binds

### Requirement: boom supersede proposes a version that supersedes an accepted claim

`boom supersede <name> <new-name> [<statement>] --reason <text>` SHALL propose one version that supersedes the accepted version of `<name>`: an agent's with `--provenance`, or a person's with `--key`. The version SHALL wait as each proposal waits, and `<name>` SHALL stay accepted until a person accepts it. Boom SHALL refuse a `<name>` with no accepted version, a `<new-name>` that is `<name>`, and a run with no `--reason`, and SHALL append nothing. Boom SHALL answer `boom-supersede/1`.

#### Scenario: A proposal that waits

- **WHEN** `billing-owns-invoices@<b1>` is accepted and binds `shop`, and `boom supersede billing-owns-invoices invoice-writers "Only billing and refunds write invoices." --reason "Refunds issue their own credit notes." --provenance run-2` runs
- **THEN** boom exits 0, the log gets one `proposed` entry, `invoice-writers@<w1>` is `proposed`, `billing-owns-invoices@<b1>` stays `accepted`, and `boom query --repository shop` gives `billing-owns-invoices` and not `invoice-writers`

#### Scenario: A supersession answered as JSON

- **WHEN** the same command runs with `--json`
- **THEN** standard output is one JSON object whose `format` is `boom-supersede/1`. It names the claim `invoice-writers`, its version and its status `proposed`, `"supersedes": "billing-owns-invoices"`, the version `<b1>` that it supersedes, the reason, and the command that a person runs to accept it

#### Scenario: A claim with no accepted version

- **WHEN** `cash-only` has one proposed version and none accepted, and an agent runs `boom supersede cash-only bank-transfers "We take bank transfers." --reason "No till takes cash." --provenance run-2`
- **THEN** boom exits 2 and says that `cash-only` has no accepted version to supersede, and boom appends nothing

#### Scenario: A claim that supersedes itself

- **WHEN** an agent runs `boom supersede billing-owns-invoices billing-owns-invoices --reason "a duplicate" --provenance run-2`
- **THEN** boom exits 2 and says that a claim does not supersede itself, and to amend it with `boom propose --amends`, and boom appends nothing

#### Scenario: A supersession with no reason

- **WHEN** an agent runs `boom supersede billing-owns-invoices invoice-writers "Only billing and refunds write invoices." --provenance run-2`
- **THEN** boom exits 2 and says that a supersession gives its reason, with `--reason`, and boom appends nothing

### Requirement: A supersession by a new claim

Where `<new-name>` names no accepted claim, `boom supersede` SHALL propose a first version of `<new-name>`, with `<statement>` and the body of `--body`. Its kind SHALL be `--kind`, or else the kind of `<name>`. It SHALL bind what the accepted version of `<name>` binds. Boom SHALL refuse it with no `<statement>`, and SHALL append nothing.

#### Scenario: A new claim replaces an invariant

- **WHEN** `billing-owns-invoices@<b1>`, an invariant, is accepted and binds `shop`, and an agent runs `boom supersede billing-owns-invoices invoice-writers "Only billing and refunds write invoices." --reason "Refunds issue their own credit notes." --provenance run-2 --json`
- **THEN** boom exits 0, and the answer gives `invoice-writers` as an invariant with no `base`, that binds `shop` and supersedes `billing-owns-invoices@<b1>`

#### Scenario: A new claim of another kind

- **WHEN** an agent runs `boom supersede billing-owns-invoices invoice-writers "Refunds write their own credit notes." --kind decision --body <file> --reason "Refunds issue their own credit notes." --provenance run-2`
- **THEN** boom exits 0, and `invoice-writers` is a decision with the body of `<file>`, that supersedes `billing-owns-invoices@<b1>`

#### Scenario: A new claim with no statement

- **WHEN** an agent runs `boom supersede billing-owns-invoices invoice-writers --reason "Refunds issue their own credit notes." --provenance run-2`, and no claim has the name `invoice-writers`
- **THEN** boom exits 2 and says that a new claim gives its statement, and boom appends nothing

### Requirement: A supersession by an accepted claim of the same kind

Where `<new-name>` is an accepted claim of the same kind as `<name>`, `boom supersede` SHALL propose a version of `<new-name>` that amends its accepted version. The version SHALL copy the statement, the body, the sources and the binding of that version unchanged. `<statement>` or `--body`, where given, SHALL replace the one that it copies. Boom SHALL refuse it where `<new-name>` is of another kind, or `--kind` names another kind, and SHALL append nothing.

#### Scenario: A duplicate retired by the claim to keep

- **WHEN** the invariants `tests-as-units@<k1>`, with a body and two sources, and `tests-as-units-too@<d1>` are accepted and bind the whole system, and an agent runs `boom supersede tests-as-units-too tests-as-units --reason "a duplicate" --provenance run-2 --json`
- **THEN** boom exits 0. The answer gives `tests-as-units@<k2>`, a version that amends `<k1>`, with the statement, the body fingerprint and the two sources of `<k1>`, that binds the whole system and supersedes `tests-as-units-too@<d1>`

#### Scenario: New words for the claim to keep

- **WHEN** the same two claims are accepted, and an agent runs `boom supersede tests-as-units-too tests-as-units "Unit tests prove a tool's logic." --reason "a duplicate" --provenance run-2 --json`
- **THEN** boom exits 0, and the answer gives a version that amends `<k1>` with the new statement and the body and the sources of `<k1>`

#### Scenario: An accepted claim of another kind

- **WHEN** `tests-as-units-too` is an accepted invariant, `amounts-in-cents` is an accepted decision, and an agent runs `boom supersede tests-as-units-too amounts-in-cents --reason "a duplicate" --provenance run-2`
- **THEN** boom exits 2 and says that `amounts-in-cents` is a decision and `tests-as-units-too` an invariant, and boom appends nothing

### Requirement: A version names each accepted claim that it supersedes

A version that supersedes SHALL store `supersedes`: each `<name>@<version>` of another claim, in the order given, no claim twice, each with a reason of one line. All of it SHALL be part of its content, after `cause` and before `intents`. Boom SHALL count the version only where it and each claim that it names are each an invariant, a decision or an assumption, it holds no history, and each version that it names is the accepted version of its claim.

#### Scenario: The reason is part of the content

- **WHEN** an agent runs one supersession two times with one reason, and a third time with another reason
- **THEN** the first two runs give one version, and the log holds one `proposed` entry for it, and the third run gives a second version, with a different fingerprint

#### Scenario: A term superseded

- **WHEN** `owner` is an accepted term, and an agent runs `boom supersede owner registrar "A person who grants roles." --reason "The same person." --provenance run-2`
- **THEN** boom exits 2 and says that only an invariant, a decision or an assumption is superseded, and boom appends nothing

#### Scenario: A reason of two lines

- **WHEN** an agent runs `boom supersede` with a `--reason` that holds a line break
- **THEN** boom exits 2 and says that a reason is one line, and boom appends nothing

#### Scenario: A version no longer accepted, from another program

- **WHEN** `billing-owns-invoices@<b2>` amends `<b1>` and is accepted, and another program commits to the store a proposal of an invariant that supersedes `billing-owns-invoices@<b1>`
- **THEN** the entry counts for nothing, and its judgment names `billing-owns-invoices@<b2>` as the accepted version

#### Scenario: Several claims in the content

- **WHEN** boom computes the version of the invariant `refund-within-payment`, "A refund is never more than what is left of its payment.", that amends `5d1c3b2a9f8e` and supersedes `no-refund-over-the-total@c9eb54c4520d`, "It follows from this one.", then `a-refund-names-its-payment@3f2a9c1d7e4b`, "The payment bounds the refund, so each refund names it."
- **THEN** the version is `2191cdb625f6`

#### Scenario: A supersession that an older boom wrote

- **WHEN** a log holds a `v1.Proposed` of rule set 15 whose `supersedes` is one object with no reason, and a person accepts that version with this boom
- **THEN** the version keeps its fingerprint, the accept counts, and the claim that it names is `superseded`

### Requirement: The accept of a supersession takes each claim it names out of force

When the accept of a version that supersedes counts, each version that it names SHALL take the status `superseded`, and its claim SHALL have no accepted version. The accept SHALL take all of them or none: Boom SHALL refuse it, name the version at fault and record nothing, where one is no longer the accepted version of its claim, or where the accept also names a version of that claim or another version that supersedes it. The log SHALL keep each entry.

#### Scenario: A new claim accepted

- **WHEN** `invoice-writers@<w1>` supersedes `billing-owns-invoices@<b1>`, and a person accepts `invoice-writers@<w1>`
- **THEN** boom exits 0. `invoice-writers@<w1>` is `accepted`, `billing-owns-invoices@<b1>` is `superseded`, and `billing-owns-invoices` has no accepted version. `boom query --repository shop` gives `invoice-writers` and not `billing-owns-invoices`, and `boom log` keeps each entry

#### Scenario: The duplicate leaves force

- **WHEN** `tests-as-units@<k2>` amends `<k1>` and supersedes `tests-as-units-too@<d1>`, and a person accepts `tests-as-units@<k2>`
- **THEN** boom exits 0. `<k2>` is `accepted`, and `<k1>` and `tests-as-units-too@<d1>` are `superseded`. `boom query` gives `tests-as-units@<k2>` and not `tests-as-units-too`, and `boom search` for the words of `<d1>` does not give `tests-as-units-too`

#### Scenario: The claim named moved on

- **WHEN** `invoice-writers@<w1>` supersedes `billing-owns-invoices@<b1>`, then a person accepts `billing-owns-invoices@<b2>` that amends `<b1>`, and then accepts `invoice-writers@<w1>`
- **THEN** boom exits 2 and names `billing-owns-invoices@<b2>` as the accepted version, the key signs nothing, and `invoice-writers@<w1>` stays `proposed`

#### Scenario: One accept names both claims

- **WHEN** `invoice-writers@<w1>` supersedes `billing-owns-invoices@<b1>`, `billing-owns-invoices@<b2>` amends `<b1>`, and a person accepts both in one command
- **THEN** boom exits 2 and names both versions, the key signs nothing, and each stays `proposed`

#### Scenario: One accept retires three claims

- **WHEN** `refund-within-payment@<r1>` supersedes the invariants `no-refund-over-the-total@<n1>` and `a-refund-names-its-payment@<p1>` and the decision `refunds-are-checked-by-hand@<h1>`, all of `shop`, and a person accepts `refund-within-payment@<r1>`
- **THEN** boom exits 0, the key signs one time, the log gets one `accepted` entry, each of the three claims is `superseded` with no accepted version, and `boom query --repository shop` and `boom rules --repository shop` give `refund-within-payment` and none of the three

#### Scenario: One of three moved on

- **WHEN** `refund-within-payment@<r1>` supersedes those three, a person accepts `a-refund-names-its-payment@<p2>` that amends `<p1>`, and then accepts `refund-within-payment@<r1>`
- **THEN** boom exits 2 and names `a-refund-names-its-payment@<p2>` as the accepted version, the key signs nothing, `refund-within-payment@<r1>` stays `proposed`, and the other two claims stay `accepted`

#### Scenario: Two versions that supersede one claim

- **WHEN** `refund-within-payment@<r1>` and `payments-own-refunds@<o1>` each supersede `no-refund-over-the-total@<n1>` beside another claim, and a person accepts both in one command
- **THEN** boom exits 2 and names both versions and `no-refund-over-the-total`, and the key signs nothing

### Requirement: The person reads what a supersession takes out of force

Before the key signs, `boom accept` SHALL name each claim that leaves force by the accept, as `<name>@<version>` with its reason, beside the version that supersedes it, and `boom accept --waiting` SHALL do so for each batch. Its answer SHALL list them under `supersedes`. `boom show <name>@<version>` SHALL give each claim that the version supersedes, with its statement and its reason. `boom show <name>` SHALL give each version that supersedes the claim, with its status.

#### Scenario: The accept lists the claim it supersedes

- **WHEN** `invoice-writers@<w1>` supersedes `billing-owns-invoices@<b1>`, and a person runs `boom accept invoice-writers@<w1> --json`
- **THEN** before the key signs, boom tells the person that the entry takes `invoice-writers@<w1>`, which supersedes `billing-owns-invoices@<b1>`, with the reason. The answer is `boom-accept/3`, and its `supersedes` is a list that gives `billing-owns-invoices`, `<b1>` and the reason

#### Scenario: A superseded claim shown

- **WHEN** a person accepted `invoice-writers@<w1>`, and `boom show billing-owns-invoices --json` runs
- **THEN** it gives no accepted version, `<b1>` as `superseded`, and `invoice-writers@<w1>` as `accepted` under `superseded_by`

#### Scenario: A version that supersedes shown

- **WHEN** `boom show invoice-writers@<w1> --json` runs
- **THEN** it gives `supersedes` as a list of one: `billing-owns-invoices`, `<b1>`, its statement and the reason of the supersession

#### Scenario: Three claims named before the key signs

- **WHEN** `refund-within-payment@<r1>` supersedes three claims, and a person runs `boom accept refund-within-payment@<r1>`
- **THEN** before the key signs, boom names each of the three as `<name>@<version>` with its own reason, in the order that the version names them

#### Scenario: The batches that wait

- **WHEN** that version waits, and `boom accept --waiting` runs with no key, and then with `--json`
- **THEN** the words name each of the three with its reason under the ruling, and the batch's `leaves_force` gives the three, each with its `claim`, `version`, `kind`, `statement`, `reason` and `by`

#### Scenario: Three claims shown

- **WHEN** `boom show refund-within-payment@<r1>` runs while the version waits
- **THEN** it gives each of the three under `supersedes:`, with its statement and its reason, in order

### Requirement: A new draft supersedes the draft it amends

When a version that amends a proposed version counts, boom SHALL give the proposed version the status `superseded`. Boom SHALL refuse an accept or a reject of a draft that a newer draft superseded, SHALL name the newer draft, and SHALL record nothing. Boom SHALL refuse an amendment of such a draft and SHALL name the newer draft. A reject of the newer draft SHALL leave the old draft superseded.

#### Scenario: A draft amended

- **WHEN** `<v1>` is accepted, an agent proposes `<v2>` amending `<v1>`, then `<v3>` amending `<v2>`, and `boom show <name> --json` runs
- **THEN** it gives `<v2>` as `superseded`, `<v3>` as `proposed` and the newest, and `<v1>` as the accepted version

#### Scenario: The newest draft accepted

- **WHEN** `<v1>` is accepted, `<v2>` amends `<v1>`, `<v3>` amends `<v2>`, and a person accepts `<v3>`
- **THEN** boom exits 0, and `<v3>` is `accepted`, and `<v1>` and `<v2>` are `superseded`

#### Scenario: A first draft amended

- **WHEN** no version of a claim is accepted, an agent proposes `<v1>`, then `<v2>` amending `<v1>`, and a person accepts `<v2>`
- **THEN** boom exits 0, `<v2>` is `accepted`, and `<v1>` is `superseded`

#### Scenario: An old draft accepted

- **WHEN** `<v3>` amends the draft `<v2>`, and a person accepts `<v2>`
- **THEN** boom exits 2 and names `<v3>` as the draft that superseded it, and boom appends nothing

#### Scenario: An old draft rejected

- **WHEN** `<v3>` amends the draft `<v2>`, and a person rejects `<v2>`
- **THEN** boom exits 2 and names `<v3>`, and boom appends nothing

#### Scenario: An old draft amended

- **WHEN** `<v3>` amends the draft `<v2>`, and an agent proposes `<v4>` amending `<v2>`
- **THEN** boom exits 2 and names `<v3>` as the draft to amend, and boom appends nothing

#### Scenario: The newer draft rejected

- **WHEN** `<v3>` amends the draft `<v2>`, and a person rejects `<v3>`
- **THEN** `<v3>` is `rejected`, and `<v2>` stays `superseded`

#### Scenario: The notes on an old draft

- **WHEN** a note on the narrative draft `<v2>` is open, and an agent proposes `<v3>` amending `<v2>` with `--answers <note>=<words>`
- **THEN** boom exits 0, `<v2>` is `superseded`, and `boom show <name>` gives the note as answered by `<v3>`

#### Scenario: A log from before this rule

- **WHEN** a store's views were built before this rule, its log holds a draft that a later draft amends, and a command reads the store
- **THEN** boom builds the views again, and gives the old draft as `superseded`

### Requirement: The plan words

The plan words SHALL be `wave`, `phase`, `milestone`, `sprint`, `epic`, `user story`, `roadmap`, `MVP`, `stretch goal`, `nice to have`, `stopgap`, `interim`, `for now`, `until then`, `not built yet`, `happy path`, `sad path`, `unhappy path`, `TODO`, `TBD`, `WIP` and `FIXME`. A plan word SHALL match as an old word of a term matches (`term-check`).

#### Scenario: Another form

- **WHEN** an agent proposes a version whose body holds `Phases` and no other plan word
- **THEN** boom warns of `phase`

#### Scenario: A plan word inside a longer word

- **WHEN** an agent proposes a version whose statement holds `microwave` and no other plan word
- **THEN** standard error holds no warning

#### Scenario: A marker on the line

- **WHEN** an agent proposes a version whose body holds `the user's words: "MVP" boom: allow MVP` on one line, and no other plan word
- **THEN** standard error holds no warning

### Requirement: A proposal warns of plan words

`boom propose` SHALL read the statement and the body of a version for the plan words. For each match, boom SHALL write a warning on standard error that names the word and where it is. With `--json`, the field `plan_words` SHALL give each match. The warning SHALL NOT refuse, and SHALL NOT change what boom appends or how it exits.

#### Scenario: A plan word in the statement

- **WHEN** an agent proposes an invariant whose statement is "In the first wave, boom keeps each entry."
- **THEN** boom exits 0 and appends the version, and standard error names `wave` in the statement

#### Scenario: A plan word in the body

- **WHEN** an agent proposes a decision whose body holds "the happy path" on its line 12
- **THEN** boom exits 0 and appends the version, and standard error names `happy path` in line 12 of the body

#### Scenario: The warnings as JSON

- **WHEN** an agent proposes with `--json` a version whose statement holds `MVP` and whose body holds `Phases` on line 3
- **THEN** the object of `boom-propose/2` gives `plan_words` with `MVP` in the statement and `phase` in line 3 of the body

#### Scenario: No plan word

- **WHEN** an agent proposes with `--json` a version whose statement and body hold no plan word
- **THEN** standard error holds no warning, and `plan_words` is empty

#### Scenario: The same version again

- **WHEN** an agent proposes a version with a plan word, and then proposes the same content again
- **THEN** both runs warn, and the log holds one `proposed` entry for the version

#### Scenario: The MCP tool warns too

- **WHEN** an agent's program calls the MCP tool `propose` with a statement that holds `roadmap`
- **THEN** the result is not an error, and its `boom-propose/2` object gives `roadmap` in `plan_words`

### Requirement: No other field is read for plan words

Boom SHALL read no provenance, no origin and no name of a claim for the plan words, so a version can name the work that it came from (`a-claim-or-narrative-describes-the-system-and-names-no-plan`).

#### Scenario: A plan word in the provenance

- **WHEN** an agent proposes a version with `--provenance "the roadmap session"`, whose statement and body hold no plan word
- **THEN** boom warns of nothing, and `plan_words` is empty

### Requirement: A decision is refused without the parts of one

`boom propose`, the MCP tool `propose` and `boom supersede` with `--body` SHALL read the body of a decision for its parts, and SHALL refuse the version for five things and no other:

- no context;
- fewer than two options;
- no outcome with its reason;
- no consequences;
- a list of what breaks it, or of what does not, under a heading or a line that says so.

Boom SHALL refuse before a key signs, and SHALL append nothing.

#### Scenario: A whole decision

- **WHEN** an agent proposes a decision with a context, two options, the outcome "Chosen option: 1, because the hour is worth more than the sales in cash." and consequences
- **THEN** boom exits 0, and the decision is `proposed`

#### Scenario: A person's decision

- **WHEN** a person proposes with `--key` a decision whose body lacks its parts
- **THEN** boom exits 2, and the key signs nothing

#### Scenario: The MCP tool refuses it too

- **WHEN** an agent's program calls the MCP tool `propose` for a decision whose body lacks its parts
- **THEN** the result is an error that names each part, and boom appends nothing

### Requirement: A part of a decision is its heading with something under it

Boom SHALL find each part of a decision by its heading, in any case, and by something that stands under it. A mark such as `TBD` that stands alone or before a colon, the text that a template leaves and punctuation alone SHALL count as nothing, and such a word inside a sentence SHALL refuse nothing. Boom SHALL ask for no length.

#### Scenario: A part that nobody wrote

- **WHEN** an agent proposes a decision with every part, where `TBD` alone stands under the heading of its consequences
- **THEN** boom exits 2 and says that the consequences are missing, and boom appends nothing

### Requirement: The options and the outcome of a decision

An option of a decision SHALL be an item of a bulleted or a numbered list, a heading of its own or a column of a table. An item that gives a good or a bad side SHALL be no option. An outcome that names its option and says nothing else, such as "Option 1." or "Chosen option: 2", SHALL have no reason. Boom SHALL weigh no word of a reason: any text beside the name of the option passes.

#### Scenario: An outcome that names its option alone

- **WHEN** an agent proposes a decision with every part, whose outcome is "Chosen option: 2" and nothing else
- **THEN** boom exits 2 and says that the outcome gives no reason, and boom appends nothing

### Requirement: The refusal of a decision names every fault at once

The refusal of a decision SHALL name every fault at once, each in one sentence that says what is missing and how it would look, with the line of a part that the body holds. It SHALL quote no word of the body, and SHALL name the skill `boom:writing-decisions`.

#### Scenario: Every fault at once

- **WHEN** an agent proposes a decision whose body is one sentence with no heading
- **THEN** boom exits 2 and names the four parts that it lacks, one line each, and boom appends nothing

### Requirement: A decision that a log holds stays as it is

The judge SHALL hold no entry to the parts of a decision. A version that a log holds SHALL count, wait, be accepted, sync and replay as it stands. An amendment SHALL be read as a new text. A version that `boom supersede` makes with the words of an accepted decision SHALL keep them unread, and the imports SHALL propose each record in the words of its file.

#### Scenario: A decision of an older boom

- **WHEN** a log holds a decision that lacks its parts, and a person accepts it
- **THEN** the decision is `accepted`, and `boom verify` exits 0

#### Scenario: An amendment of a decision of an older boom

- **WHEN** an agent amends that decision with a body that lacks its parts
- **THEN** boom exits 2 and names each part, and boom appends nothing

#### Scenario: A supersession that copies an accepted decision

- **WHEN** an agent runs `boom supersede` with the name of an accepted decision that lacks its parts as the claim to keep, and no `--body`
- **THEN** boom exits 0, and the version has the words of that decision

### Requirement: Boom advises on the outcome of a decision

Where the outcome of a decision does not say `because`, `boom propose` SHALL write one line on standard error that says so. With `--json`, the field `advice` SHALL give that line in a list, which is empty where boom has no advice. The advice SHALL NOT refuse, and SHALL NOT change what boom appends or how it exits.

#### Scenario: An outcome with no reason

- **WHEN** an agent proposes with `--json` a whole decision whose outcome does not say `because`
- **THEN** boom exits 0 and appends the version, and `advice` gives one line that says so

### Requirement: A rule is refused where it says more than a rule

`boom propose`, the MCP tool `propose` and `boom supersede` SHALL read the new words of an invariant, and SHALL refuse the version where:

- its statement is more than two sentences;
- its body holds anything but what breaks the rule, what does not, and the claims that it comes from, each under a heading or a line that says so.

Boom SHALL refuse before a key signs, and SHALL append nothing.

#### Scenario: A rule with its examples

- **WHEN** an agent proposes an invariant of one sentence whose body holds `Breaks the rule:` and `Does not break it:`, each with a list
- **THEN** boom exits 0 and appends the version

### Requirement: The sentences of a rule

A sentence of a rule SHALL end at a full stop, a question mark or an exclamation mark before a space or the end. Boom SHALL count none inside code, after a known short form or a single letter, or at an ellipsis. Where boom is in doubt, the words SHALL pass.

#### Scenario: A short form ends no sentence

- **WHEN** an agent proposes an invariant with the statement "A loaf, e.g. a roll, is baked that day, i.e. today. No. 4 is no loaf of ours."
- **THEN** boom exits 0 and appends the version

### Requirement: The refusal of a rule names both faults at once

The refusal of a rule SHALL name both faults at once, with the line of the first paragraph that is no example, SHALL say `Move how it works into the spec of its part.` and what belongs in a decision, and SHALL name the skill `boom:writing-decisions`. It SHALL quote no word of the version.

#### Scenario: A rule that explains itself

- **WHEN** an agent proposes an invariant of three sentences whose body starts with a paragraph that says how it works
- **THEN** boom exits 2 and names both faults, one line each, and the log stays as it was

### Requirement: A rule that a log holds stays as it is

The judge SHALL hold no entry to what a rule may say. A rule that a log holds SHALL stay as it is, and boom SHALL NOT read a statement or a body that `boom supersede` copies. No accept, reject, note, `boom show`, `boom rules`, `boom search`, sync or import SHALL ask it of a rule, nor the parts of a decision of a decision.

#### Scenario: A rule that waited before the check

- **WHEN** a log holds a proposed invariant of three sentences whose body says how it works, and a person notes it and accepts it
- **THEN** each act is appended, and `boom show`, `boom rules` and `boom search` give the rule with its words as they stand

#### Scenario: An old rule

- **WHEN** a log holds an accepted invariant of three sentences, and an agent runs `boom supersede` of another rule by it with no new statement
- **THEN** boom exits 0 and appends the version with the statement as it stands

### Requirement: The author withdraws a proposed version

`boom withdraw <name>@<version>... --reason <text>` SHALL append one `withdrawn` entry with no signature: an agent's with `--provenance`, or a person's with `--person`. Boom SHALL count it only when each version is proposed and its author withdraws it: an agent, a version that an agent proposed; a person, a version that this person proposed. Boom SHALL judge the entry whole. Boom SHALL refuse a withdrawal with no reason or with `--key`.

#### Scenario: An agent withdraws its proposal

- **WHEN** an agent proposed a version, and `boom withdraw <name>@<version> --reason "a duplicate" --provenance run-2 --json` runs
- **THEN** boom exits 0 and lists the version under `withdrawn`, the log gets one `withdrawn` entry of an agent with no signature, the version is `withdrawn`, and `boom accept --waiting` does not list it

#### Scenario: Several withdrawn together

- **WHEN** an agent proposed three versions, and `boom withdraw` names the three with one reason
- **THEN** boom exits 0, the log gets one `withdrawn` entry that names the three, and each is `withdrawn`

#### Scenario: A person withdraws their proposal

- **WHEN** ada proposed a version with ada's key, and `boom withdraw <name>@<version> --reason "no longer needed" --person ada` runs
- **THEN** boom exits 0, the entry names ada and carries no signature, and the version is `withdrawn`

#### Scenario: Another author's proposal

- **WHEN** ada proposed a version, and an agent, or bo with `--person bo`, withdraws it
- **THEN** boom exits 2 and says that only its author withdraws it, and boom appends nothing

#### Scenario: A version that is not proposed

- **WHEN** a version is accepted, and an agent withdraws it
- **THEN** boom exits 2 and says that only a proposed version is withdrawn, and boom appends nothing

#### Scenario: An old draft withdrawn

- **WHEN** `<v3>` amends the draft `<v2>`, and an agent withdraws `<v2>`
- **THEN** boom exits 2 and names `<v3>` as the draft that superseded it, and boom appends nothing

#### Scenario: One of several refused

- **WHEN** an agent withdraws two versions that an agent proposed and one version that is accepted
- **THEN** boom exits 2 and names the accepted version, and each of the two stays `proposed`

#### Scenario: No reason

- **WHEN** `boom withdraw <name>@<version> --provenance run-2` runs with no `--reason`
- **THEN** boom exits 2 and says that a withdrawal gives its reason, and boom appends nothing

#### Scenario: A key given

- **WHEN** `boom withdraw <name>@<version> --reason "a duplicate" --key <ada's key>` runs
- **THEN** boom exits 2 and says that a withdrawal carries no signature, and boom appends nothing

#### Scenario: Withdrawn again

- **WHEN** an agent withdraws a version, then runs the same withdrawal again
- **THEN** the second run exits 0, and the log does not change

#### Scenario: A withdrawal from another program

- **WHEN** another program commits to the store a `withdrawn` entry of an agent that names a version that a person proposed
- **THEN** the entry counts for nothing, and the version stays `proposed`

### Requirement: A withdrawn version is closed

Boom SHALL refuse an accept, a reject or a withdrawal of a withdrawn version, and SHALL refuse the accept of a narrative that includes one. A withdrawn version SHALL answer no note. A new version MAY amend a withdrawn version, and the withdrawn version SHALL stay `withdrawn`.

#### Scenario: A withdrawn version accepted

- **WHEN** an agent withdrew a version, and a person accepts it or rejects it
- **THEN** boom exits 2 and says that the version is withdrawn, and the key signs nothing

#### Scenario: A narrative that includes a withdrawn version

- **WHEN** a proposed narrative includes a version that an agent withdrew, and a person accepts the narrative
- **THEN** boom exits 2 and names the withdrawn version, and the key signs nothing

#### Scenario: The answer withdrawn

- **WHEN** an agent withdraws the version of a narrative that answered a note
- **THEN** `boom show <name>` gives the note as open again

#### Scenario: A withdrawn version amended

- **WHEN** an agent withdrew `<v1>`, and an agent proposes `<v2>` amending `<v1>`
- **THEN** boom exits 0, `<v2>` is `proposed`, and `<v1>` stays `withdrawn`

### Requirement: A narrative's images are part of its version's content

The content of a narrative's version SHALL hold its images, in the order of the body. A version that names no image SHALL have the content that it had before a version named images, so its fingerprint does not change.

#### Scenario: A version from before images

- **WHEN** a store holds versions of narratives that boom proposed before a version named images, and this boom builds its views again
- **THEN** each version has the fingerprint that its entry names

#### Scenario: Another image

- **WHEN** an agent proposes a narrative again with the same title and a body that names another image file in the same place
- **THEN** boom gives a second version, with a different fingerprint and the other image in its images

### Requirement: boom supersede answers the notes of the claim that it versions

`boom supersede` SHALL take `--answers <note>=<words>`, as `boom propose` does, and the version that it proposes SHALL answer those notes. Where `<new-name>` is an accepted claim, Boom SHALL refuse a supersession that leaves a note of `<new-name>` open, SHALL name each open note, and SHALL append nothing.

#### Scenario: A supersession that answers a note

- **WHEN** `tests-as-units-too@<d1>` and `tests-as-units@<k1>` are accepted invariants, a note on paragraph 0 of `<k1>` is open, and an agent runs `boom supersede tests-as-units-too tests-as-units --answers <note>="It says units now." --reason "a duplicate" --provenance run-2`
- **THEN** boom exits 0, and `boom show tests-as-units` gives the note as answered by the new version, with its words

#### Scenario: A supersession that leaves a note open

- **WHEN** the same two invariants are accepted, a note on paragraph 0 of `<k1>` is open, and an agent runs `boom supersede tests-as-units-too tests-as-units --reason "a duplicate" --provenance run-2`
- **THEN** boom exits 2 and names the open note with its paragraph and its words, and boom appends nothing

### Requirement: boom show gives the event that stopped the tables

With `--json`, each answer of `boom show`, of a claim, a version, a change record or an artifact, SHALL give `stopped`, `null` or the `number` and `event` of the entry that stopped the tables.

#### Scenario: A claim of a stopped store

- **WHEN** a store stopped at entry 3, a `v6.IntentAnswered`, and `boom show money-has-currency --json` runs
- **THEN** boom exits 0, and `stopped` gives `{"number": 3, "event": "v6.IntentAnswered"}`

#### Scenario: A claim of a store that is not stopped

- **WHEN** `boom show money-has-currency --json` runs on a store whose every event boom reads
- **THEN** `stopped` is `null`

### Requirement: boom propose names each claim that a version supersedes

`boom propose` SHALL take `--supersedes <name>@<version>=<reason>`, any number of times, for an invariant, a decision or an assumption, a first version or an amendment. The words after the first `=` SHALL be the reason. Boom SHALL refuse one with no version or no reason, a claim given twice, the version's own claim, and a version that is not its claim's accepted version, SHALL name it, and SHALL append nothing. The answer SHALL list each under `supersedes`.

#### Scenario: Six rules in one amendment

- **WHEN** the store holds six accepted claims of `shop`, four invariants, a decision and an assumption, and an agent runs `boom propose invariant refund-within-payment "<statement>" --amends <r0> --provenance run-2 --json` with one `--supersedes` for each of the six
- **THEN** boom exits 0, the log gets one `proposed` entry whose `supersedes` holds the six in the order given, each with its reason, the answer's `supersedes` lists them, and each of the six stays `accepted`

#### Scenario: A reason that holds an equals sign

- **WHEN** an agent gives `--supersedes no-refund-over-the-total@<n1>="total = payment, so it follows."`
- **THEN** the entry holds the reason `total = payment, so it follows.`

#### Scenario: A claim named two times

- **WHEN** an agent gives `--supersedes no-refund-over-the-total@<n1>=<reason>` two times
- **THEN** boom exits 2 and says that a version supersedes each claim one time, naming `no-refund-over-the-total`, and boom appends nothing

#### Scenario: No version, or no reason

- **WHEN** an agent gives `--supersedes no-refund-over-the-total=<reason>`, and then `--supersedes no-refund-over-the-total@<n1>`
- **THEN** each run exits 2 and gives the form `<name>@<version>=<reason>`, and boom appends nothing

#### Scenario: One claim that is not accepted

- **WHEN** an agent names three claims with `--supersedes`, and the second has only a proposed version
- **THEN** boom exits 2 and names the second as having no accepted version, and boom appends nothing

#### Scenario: A decision that follows from an invariant

- **WHEN** an agent proposes an invariant with `--supersedes refunds-are-checked-by-hand@<h1>=<reason>`, and that claim is an accepted decision
- **THEN** boom exits 0

#### Scenario: Supersedes on a term

- **WHEN** an agent proposes a term with `--supersedes`
- **THEN** boom exits 2 and says that only an invariant, a decision or an assumption is superseded, by one of those kinds, and boom appends nothing

#### Scenario: An elaboration as the origin

- **WHEN** an agent proposes an invariant with `--supersedes no-refund-over-the-total@<n1>=<reason>` and `--origin elaboration:shop/refunds`
- **THEN** boom exits 2 and says that a version that supersedes names no elaboration as its origin, and boom appends nothing

### Requirement: A name that left force comes back as a first version

A claim that left force has no accepted version, and one of its versions stood. Boom SHALL take a first version of it, of its kind, with no `--amends`, which a person accepts as any other. Boom SHALL refuse a version whose line of bases reaches a version that stood, SHALL say that the claim left force and to propose it with no `--amends`, and SHALL append nothing. Boom SHALL refuse the content of a version that left force, proposed again.

#### Scenario: A first version of a name that left force

- **WHEN** `no-refund-over-the-total@<n1>` was superseded by `refund-within-payment@<r1>`, an agent proposes `no-refund-over-the-total` with a new statement and no `--amends`, and a person accepts it
- **THEN** boom exits 0 for each, the new version is `accepted` with no `base`, `<n1>` stays `superseded`, and `boom query` gives both claims

#### Scenario: An amendment of a claim that left force

- **WHEN** an agent proposes `no-refund-over-the-total` with `--amends <n1>` after `<n1>` left force
- **THEN** boom exits 2, says that the claim left force and names `refund-within-payment@<r1>`, and says to propose it with no `--amends`, and boom appends nothing

#### Scenario: A draft that waited when its claim left force

- **WHEN** `<n2>` amends `<n1>` and waits, `<n1>` leaves force, and an agent proposes `<n3>` with `--amends <n2>`
- **THEN** boom exits 2 and says that the claim left force, and boom appends nothing

#### Scenario: A draft of the first version that comes back

- **WHEN** `<m1>` is a first version of `no-refund-over-the-total` proposed after it left force, and an agent proposes `<m2>` with `--amends <m1>`, and a person accepts `<m2>`
- **THEN** boom exits 0 for each, and `<m2>` is `accepted`

#### Scenario: The same content again

- **WHEN** `<n1>` was a first version, it left force, and an agent proposes its kind, name, statement and body again with no `--amends`
- **THEN** boom exits 2 and says that `<n1>` left force and that the claim comes back in a version of other content, and boom appends nothing
