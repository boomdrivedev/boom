# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A version names the accepted version that it supersedes`
- TO: `### Requirement: A version names each accepted claim that it supersedes`

- FROM: `### Requirement: The accept of a supersession takes the claim it names out of force`
- TO: `### Requirement: The accept of a supersession takes each claim it names out of force`

## ADDED Requirements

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

## MODIFIED Requirements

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

- **WHEN** a log holds a `v1.Proposed` of rule set 10 whose `supersedes` is one object with no reason, and a person accepts that version with this boom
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
