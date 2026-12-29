# context-relationships Specification

## Purpose
How two contexts relate, as a claim that a person accepts: its pattern of
domain-driven design, its two equals or its upstream and downstream
sides with their roles, why they relate so, the claims that hold it and
the terms that cross it
(`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).

## Requirements

### Requirement: A relationship names one pattern

A claim of the kind `relationship` SHALL name one pattern: `partnership`, `shared_kernel`, `customer_supplier`, `conformist`, `anticorruption_layer`, `open_host_service` or `published_language`. Its statement SHALL say why its two contexts relate so. `--pattern` SHALL take each pattern in that spelling. Boom SHALL refuse a relationship with no pattern, and each flag of a relationship on a claim of another kind.

#### Scenario: A relationship with no pattern

- **WHEN** an agent proposes a relationship with `--upstream catalog --downstream checkout` and no `--pattern`
- **THEN** boom exits 2, names the seven patterns, and appends nothing

#### Scenario: Separate ways

- **WHEN** an agent proposes a relationship with `--pattern separate_ways`
- **THEN** boom exits 2, names the seven patterns, and appends nothing

#### Scenario: A pattern on an invariant

- **WHEN** an agent proposes an invariant with `--pattern conformist`
- **THEN** boom exits 2, says that only a relationship names a pattern, and appends nothing

### Requirement: A partnership and a shared kernel join two equals

A `partnership` and a `shared_kernel` SHALL name two contexts, each with `--between`, and no side and no role. The version SHALL hold the two sorted by name, so the order given changes nothing. Boom SHALL refuse one context or three, and `--upstream`, `--downstream` or a role with either pattern.

#### Scenario: A shared kernel proposed

- **WHEN** `core-utils@<u>` and `checkout@<c>` are accepted, and `boom propose relationship checkout-and-core-utils-share-money "Both count money in one way." --pattern shared_kernel --between core-utils --between checkout --provenance run-1` runs
- **THEN** boom exits 0, and the entry's claim holds `relationship` with the pattern `shared_kernel` and `contexts` `["checkout@<c>", "core-utils@<u>"]`

#### Scenario: Two equals in the other order

- **WHEN** the same proposal runs again with `--between checkout --between core-utils`
- **THEN** boom answers with the same version, and appends nothing

#### Scenario: Equals with a side

- **WHEN** an agent proposes a relationship with `--pattern partnership --upstream catalog --downstream checkout`
- **THEN** boom exits 2, says that a partnership joins two equals, each named with `--between`, and appends nothing

### Requirement: Each other pattern names an upstream and a downstream side

Each pattern but `partnership` and `shared_kernel` SHALL name one upstream context, `--upstream`, whose changes reach the other, and one downstream context, `--downstream`. Boom SHALL refuse such a relationship with a side missing, and `--between` with it.

#### Scenario: An upstream and a downstream context

- **WHEN** `catalog@<a>` and `checkout@<c>` are accepted, and an agent proposes the relationship `checkout-conforms-to-catalog` with `--pattern conformist --upstream catalog --downstream checkout`
- **THEN** boom exits 0, and the entry's claim holds `relationship` with `upstream` of the context `catalog@<a>` and `downstream` of the context `checkout@<c>`

#### Scenario: No downstream context

- **WHEN** an agent proposes a relationship with `--pattern conformist --upstream catalog`
- **THEN** boom exits 2, says that the relationship names no downstream context, and appends nothing

### Requirement: Each side has its roles

`--upstream-role` SHALL take `supplier`, `open_host_service` and `published_language`, and `--downstream-role` SHALL take `customer`, `conformist` and `anticorruption_layer`, each any number of times. Boom SHALL add the role of the pattern to its side, and `supplier` and `customer` for `customer_supplier`. The version SHALL hold each role one time, in the order above. Boom SHALL refuse a downstream side with no role. An upstream side MAY have none.

#### Scenario: The role of the pattern

- **WHEN** an agent proposes a relationship with `--pattern open_host_service --upstream catalog --upstream-role published_language --downstream checkout --downstream-role conformist`
- **THEN** boom exits 0, and the version holds the upstream roles `open_host_service` and `published_language` and the downstream role `conformist`

#### Scenario: A customer and a supplier

- **WHEN** an agent proposes a relationship with `--pattern customer_supplier --upstream checkout --downstream shipping`
- **THEN** boom exits 0, and the version holds the upstream role `supplier` and the downstream role `customer`

#### Scenario: A downstream side with no role

- **WHEN** an agent proposes a relationship with `--pattern published_language --upstream catalog --downstream checkout`
- **THEN** boom exits 2, names the three roles of a downstream side, and appends nothing

#### Scenario: Equal content in another order of roles

- **WHEN** one relationship is proposed two times, with its two upstream roles in one order and then in the other
- **THEN** both runs give the same version

### Requirement: A relationship joins two contexts of the store

Each context SHALL be named as `<name>` or `<name>@<version>`, and `<name>` SHALL store its accepted version, or its newest where none is accepted. Boom SHALL refuse a relationship where a name is no context of the store, where the context has no such version, where the version is rejected or withdrawn, or where both name one context. A context that waits on a person MAY be named.

#### Scenario: A context that the store does not hold

- **WHEN** an agent proposes a relationship with `--upstream catalogue`, and no claim has that name
- **THEN** boom exits 2 and names `catalogue`, and boom appends nothing

#### Scenario: A name of another kind

- **WHEN** an agent proposes a relationship with `--upstream money-has-currency`, and `money-has-currency` is an invariant
- **THEN** boom exits 2 and says that `money-has-currency` is not a context, and boom appends nothing

#### Scenario: A rejected context

- **WHEN** a person rejected the only version of `catalog`, and an agent proposes a relationship with `--upstream catalog`
- **THEN** boom exits 2 and says that `catalog@<version>` is rejected, and boom appends nothing

#### Scenario: One context two times

- **WHEN** an agent proposes a relationship with `--upstream checkout --downstream checkout`
- **THEN** boom exits 2 and says that a relationship joins two contexts, and boom appends nothing

#### Scenario: Two contexts that wait

- **WHEN** an agent proposes the contexts `catalog` and `checkout`, and then a relationship between them, before a person accepts any of the three
- **THEN** boom exits 0, and the relationship's version is `proposed`

### Requirement: A relationship stands only between two accepted contexts

Boom SHALL refuse a person's accept of a relationship unless each of its two contexts has an accepted version, or the same accept names a version of it. The refusal SHALL name each context that has none, and nothing SHALL change. The accepted version MAY be another than the one that the relationship meant.

#### Scenario: A context not accepted

- **WHEN** `checkout` is accepted, `catalog` waits, and a person accepts the relationship between them alone
- **THEN** boom exits 2, says that the context `catalog` has no accepted version, and appends nothing

#### Scenario: Contexts and their relationship in one accept

- **WHEN** `catalog`, `checkout` and the relationship between them wait, and a person accepts the three in one act
- **THEN** the three are `accepted`

#### Scenario: Another version of a context accepted

- **WHEN** a relationship names `catalog@<a1>`, a person accepts `catalog@<a2>`, and then accepts the relationship
- **THEN** the relationship is `accepted`

### Requirement: A term crosses in one relationship of two contexts

Between two contexts, a term SHALL cross in one relationship alone. Boom SHALL refuse a version of a relationship that names a term which an accepted or a proposed version of another relationship of the same two contexts names, at any version of the term. The refusal SHALL name that relationship and the term. The direction and the pattern of either SHALL NOT count. Boom SHALL hold an amendment to this too, and never against another version of its own relationship.

#### Scenario: Each upstream of the other

- **WHEN** `catalog` is upstream of `checkout` in an accepted relationship that `price` crosses, and an agent proposes one with `checkout` upstream of `catalog` and `--term order-placed=checkout`
- **THEN** boom exits 0, and once a person accepts it both relationships are `accepted`

#### Scenario: A shared kernel beside an upstream and a downstream side

- **WHEN** `catalog` is upstream of `checkout` in an accepted relationship that `price` crosses, and an agent proposes a shared kernel of the two with `--term money=catalog`
- **THEN** boom exits 0

#### Scenario: A term that crosses already

- **WHEN** a relationship of `catalog` and `checkout` that `price` crosses waits, and an agent proposes another of the two, in the other direction, with `--term price=catalog`
- **THEN** boom exits 2, names the first relationship's version and `price`, and appends nothing

#### Scenario: Another version of the term

- **WHEN** an accepted relationship of `catalog` and `checkout` names `price@<p1>`, a person accepts `price@<p2>`, and an agent proposes another relationship of the two with `--term price@<p2>=catalog`
- **THEN** boom exits 2, names the first relationship and `price`, and appends nothing

#### Scenario: The term between other contexts

- **WHEN** `price` crosses the accepted relationship of `catalog` and `checkout`, and an agent proposes a relationship of `catalog` and `shipping` with `--term price=catalog`
- **THEN** boom exits 0

#### Scenario: An amendment that turns the sides

- **WHEN** a relationship of `catalog` and `checkout` that `price` crosses is accepted, and an agent proposes a version of it with `--amends`, the same term and its sides turned
- **THEN** boom exits 0, and the accepted version stays accepted until a person accepts the new one

#### Scenario: An amendment that takes the other's term

- **WHEN** `catalog` and `checkout` have two accepted relationships, one that `price` crosses and one that `money` crosses, and an agent amends the second to name `price`
- **THEN** boom exits 2, names the first relationship and `price`, and appends nothing

#### Scenario: After a rejection

- **WHEN** a person rejects the only version of a relationship of `catalog` and `checkout` that `price` crosses, and an agent proposes another of the two with `--term price=catalog`
- **THEN** boom exits 0

### Requirement: Each of several relationships of two contexts names its terms

Boom SHALL refuse a person's accept that would leave two contexts with more than one accepted relationship, where one of them names no term. The refusal SHALL name each version that names none, and nothing SHALL change. Boom SHALL judge the accept whole: an accept that also takes an amendment naming the terms of the first relationship SHALL count. A proposal SHALL NOT be refused for this.

#### Scenario: A second relationship with no term

- **WHEN** a relationship of `catalog` and `checkout` that `price` crosses is accepted, an agent proposes another of the two with no `--term`, and a person accepts it
- **THEN** the proposal exits 0, and the accept exits 2, names the new relationship's version as one that names no term, and appends nothing

#### Scenario: A first relationship with no term

- **WHEN** an accepted relationship of `catalog` and `checkout` names no term, and a person accepts another of the two that `price` crosses
- **THEN** boom exits 2, names the accepted relationship's version as one that names no term, and appends nothing

#### Scenario: An amendment and a second relationship in one accept

- **WHEN** an accepted relationship of `catalog` and `checkout` names no term, and a person accepts in one act its amendment, which `money` crosses, and another relationship of the two, which `price` crosses
- **THEN** both are `accepted`

#### Scenario: An amendment that drops its terms

- **WHEN** `catalog` and `checkout` have two accepted relationships, each with a term, an agent amends one to name none, and a person accepts the amendment
- **THEN** boom exits 2, names the amendment's version as one that names no term, and appends nothing

#### Scenario: The only relationship with no term

- **WHEN** `catalog` and `checkout` have no relationship, an agent proposes one with no `--term`, and a person accepts it
- **THEN** it is `accepted`

### Requirement: A relationship binds the repositories of its contexts

A relationship SHALL bind the repositories of its two contexts, at the versions that it names, sorted, each one time. Boom SHALL refuse `--repository`, `--system` and `--context` on a relationship. An amendment SHALL bind the repositories of the contexts that it names.

#### Scenario: Contexts of two repositories

- **WHEN** `catalog` has a glob in `shop`, `ledger` has a glob in `books`, and an agent proposes a relationship between them
- **THEN** the entry holds `attach` with `repositories` `["books", "shop"]` and no `contexts`

#### Scenario: A relationship with a repository named

- **WHEN** an agent proposes a relationship with `--repository shop`
- **THEN** boom exits 2, says that a relationship binds the repositories of its two contexts, and appends nothing

### Requirement: A relationship names the terms that cross it

`--term <term>=<context>` SHALL name a term that crosses the relationship and the one of its two contexts that defines it, any number of times. `<term>` SHALL be `<name>`, the term of that context, else of a repository of it, else of the whole system, or `<name>@<version>`. The version SHALL hold each term one time, in the order given, at its accepted version, or its newest where none is accepted. Boom SHALL refuse a name that is no term, and a context that is neither of the two.

#### Scenario: A term that crosses

- **WHEN** the term `price@<p>` of `shop` is accepted, and an agent proposes a relationship of `catalog@<a>` and `checkout` with `--term price=catalog`
- **THEN** boom exits 0, and the version holds the term `price@<p>` with the context `catalog@<a>`

#### Scenario: A term defined by a third context

- **WHEN** an agent proposes a relationship of `catalog` and `checkout` with `--term price=shipping`
- **THEN** boom exits 2, says that `shipping` is neither of the relationship's contexts, and appends nothing

#### Scenario: A word that is no term

- **WHEN** an agent proposes a relationship with `--term money-has-currency=catalog`, and `money-has-currency` is an invariant
- **THEN** boom exits 2 and says that `money-has-currency` is not a term, and boom appends nothing

#### Scenario: One term two times

- **WHEN** an agent proposes a relationship with `--term price=catalog --term price=checkout`
- **THEN** boom exits 2 and says that the relationship names `price` two times, and boom appends nothing

#### Scenario: A word of two repositories

- **WHEN** `shop` and `books` each have a term `price`, `catalog` is of `shop` alone, and an agent proposes a relationship with `--term price=catalog`
- **THEN** the version holds the term `price` of `shop`

#### Scenario: A term of the context that defines it

- **WHEN** the term `price` is accepted for `shop` and for `catalog`, and an agent proposes a relationship with `--term price=catalog`
- **THEN** the version holds the term `price` of `catalog`

### Requirement: How two contexts relate is part of a version's content

The fingerprint of a relationship's version SHALL cover its pattern, its contexts at the versions that they meant, its roles and its terms. The fingerprint of a version of each other kind SHALL stay as it was.

#### Scenario: One more role

- **WHEN** an agent proposes one relationship two times with the same words, the second with one more `--upstream-role`
- **THEN** boom gives two versions, with two fingerprints

#### Scenario: A version from before relationships

- **WHEN** a store holds versions that boom proposed before the kind `relationship` came, and this boom builds its views again
- **THEN** each version has the fingerprint that its entry names

### Requirement: Boom holds a relationship to its rules wherever it reads one

Each rule of this capability that Boom holds a proposal to, it SHALL hold a `proposed` entry of another program to. An entry that breaks one SHALL count for nothing, and `boom log` SHALL say why. So SHALL a claim of the kind `relationship` with no `relationship`, a claim of another kind with one, equals out of order, a role named two times, a pattern whose role its side lacks, and an `attach` that is not the repositories of the two contexts.

#### Scenario: Two relationships from two machines

- **WHEN** two machines that do not reach the cloud each propose a relationship of `catalog` and `checkout` that `price` crosses, and then both sync
- **THEN** the one that the log orders first is `proposed`, the other counts for nothing, and `boom log --json` names the first and `price`

#### Scenario: Each refusal of an entry by hand

- **WHEN** boom's table of cases commits, one at a time, an entry that breaks each of these rules
- **THEN** each entry counts for nothing, and the reason that `boom log --json` gives is the case's snapshot

### Requirement: A relationship in one line

Boom SHALL write a relationship as one line: `<upstream> -> <downstream>: ` or `<context> -- <context>: `, then the words of its pattern, each role that its pattern does not name, with the name of its context, and each term that crosses with the context that defines it, parted by `; `. Each view that writes a relationship as a line SHALL write the same words.

#### Scenario: A line with two sides

- **WHEN** `boom show` gives the relationship of the pattern `open_host_service` with `catalog` upstream, which also has the role `published_language`, `checkout` downstream with the role `conformist`, and the term `price`, which `catalog` defines
- **THEN** a line is `catalog -> checkout: open host service; catalog offers a published language; checkout conforms; price crosses, catalog defines it`

#### Scenario: A line of two equals

- **WHEN** `boom show` gives a shared kernel of `checkout` and `core-utils` with no term
- **THEN** a line is `checkout -- core-utils: shared kernel`

### Requirement: boom show gives a relationship

`boom show <name>@<version>` SHALL give a relationship's line after its statement, with its body, its sources and what it binds as for any claim. It SHALL mark each context and each term of it out of date where another version of that claim is accepted now. With `--json`, it SHALL give `relationship` as the entry holds it, `line`, and `out_of_date`, the versions so marked.

#### Scenario: A relationship shown

- **WHEN** `boom show checkout-conforms-to-catalog@<version> --json` runs
- **THEN** it gives the kind `relationship`, `relationship` with the pattern, `upstream`, `downstream` and `terms` of the entry, `line`, and `out_of_date` `[]`

#### Scenario: A context of it out of date

- **WHEN** the relationship names `catalog@<a1>`, a person accepts `catalog@<a2>`, and `boom show checkout-conforms-to-catalog@<version>` runs
- **THEN** boom marks `catalog@<a1>` out of date, with `<a2>` as the accepted version

### Requirement: boom show gives the relationships of a context

`boom show <context>` SHALL give each relationship whose accepted version names the context, under `relationships:`, by name, each with its version and its line, two of the same two contexts among them. With `--json`, it SHALL give them in `relationships`. It SHALL NOT give a relationship that waits.

#### Scenario: The relationships of a context

- **WHEN** a relationship of `catalog` and `checkout` is accepted, one of `checkout` and `shipping` waits, and `boom show checkout --json` runs
- **THEN** `relationships` gives the first, with its version and its line, and not the second

#### Scenario: Two relationships of the same two contexts

- **WHEN** two relationships of `catalog` and `checkout` are accepted, each with a term, and `boom show checkout` runs
- **THEN** `relationships:` gives one line for each, by name

### Requirement: boom query and boom search give a relationship

`boom query` and `boom search` SHALL give a relationship whose accepted version binds the repository, as they give any claim, each with its line after the line of its statement and, with `--json`, `relationship` and `line`. `boom search` SHALL also find it by the names of its two contexts and of the terms that cross it.

#### Scenario: The relationships of a repository

- **WHEN** an accepted relationship joins `catalog` of `shop` and `ledger` of `books`, and `boom query --repository shop --json` and `boom query --repository books --json` run
- **THEN** both give the relationship, with `relationship` and `line`

#### Scenario: The relationships for a file

- **WHEN** `boom query --path shop:src/catalog/price.rs` runs in that store
- **THEN** the answer gives the relationship, and its line under its statement

#### Scenario: Found by a context's name

- **WHEN** an accepted relationship of `catalog` and `checkout` holds the word `catalog` in neither its name, its statement nor its body, and `boom search catalog --repository shop --json` runs
- **THEN** it gives the relationship

#### Scenario: A relationship that waits

- **WHEN** a relationship waits, and `boom search --proposed --all --json` runs
- **THEN** it gives the relationship, with `relationship` and `line`

### Requirement: A relationship is no rule

`boom rules` SHALL give no relationship, and its bytes SHALL NOT change where a relationship is accepted. No level that the judge gives SHALL hold a relationship.

#### Scenario: The rules after a relationship

- **WHEN** `boom rules --repository shop` runs, a person accepts a relationship of two contexts of `shop`, and it runs again
- **THEN** both runs print the same bytes

#### Scenario: The levels after a relationship

- **WHEN** a store holds an accepted relationship, and boom's test reads the judge's levels
- **THEN** no level gives it among its claims

### Requirement: A waiting relationship is judged again as its contexts are accepted

The rows of the batches that wait SHALL give in `refused` what the judge says of the accept of each batch that holds a relationship, after each entry: after the accept of a context that it names, of a version of another relationship of its two contexts, and for a batch that holds its contexts too. The rows SHALL be those that the judge computes from the store's tables.

#### Scenario: A context accepted before its relationship

- **WHEN** `catalog`, `checkout` and a relationship between them wait, each a ruling, and a person accepts first `catalog` and then `checkout`
- **THEN** the relationship's row of `waiting_batches` names both contexts in `refused`, then `checkout` alone, and then gives null

#### Scenario: A narrative that includes a relationship and its contexts

- **WHEN** a narrative that includes two proposed contexts and a proposed relationship between them waits
- **THEN** its row of `waiting_batches` gives `refused` null, and its accept takes the four versions

#### Scenario: Another relationship accepted

- **WHEN** two relationships of `catalog` and `checkout` wait, one that names no term, and a person accepts the other
- **THEN** the row of the one that names no term gives in `refused` that it names none

### Requirement: The judge reads the other relationships of a pair alone

To judge a relationship, the judge SHALL read each other relationship of its two contexts, and no other relationship of the store.

#### Scenario: A relationship among many

- **WHEN** boom's test folds a relationship of two contexts onto a store of twenty relationships of other contexts, each statement with a marker, and keeps what the judge is handed
- **THEN** no row that the read hands the judge holds the marker

### Requirement: The judge's page of a relationship gives its line

The judge's page of a version of a relationship SHALL give `relationship`, as the entry holds it, and `line`, beside its paragraphs. The page of a claim of another kind SHALL give neither.

#### Scenario: The page of a relationship

- **WHEN** boom's test reads the judge's page of a relationship's version, and of an invariant's
- **THEN** the first gives `relationship` and `line`, and the second gives neither

### Requirement: boom page gives a relationship

On `boom page`, the page of a relationship SHALL give its line under its statement, with each of its contexts and terms as a link to its page. The page of a context SHALL give each accepted relationship that names it, one line each. The view of the claims SHALL give accepted relationships after contexts, and its filter SHALL take the kind `relationship`.

#### Scenario: A relationship read before its accept

- **WHEN** a relationship waits, and a person opens it from "Waiting on you"
- **THEN** its page gives its line, with links to its two contexts

#### Scenario: The relationships on a context's page

- **WHEN** a relationship of `catalog` and `checkout` is accepted, and the page of `catalog` is asked for
- **THEN** it gives the relationship's line, with a link to its page

#### Scenario: Two relationships on a context's page

- **WHEN** two relationships of `catalog` and `checkout` are accepted, each with a term, and the page of `catalog` is asked for
- **THEN** it gives one line for each, each with a link to its page

#### Scenario: The claims filtered to relationships

- **WHEN** `<base>/claims/?kind=relationship` is asked for
- **THEN** the view gives each accepted relationship, and no claim of another kind

### Requirement: A relationship comes from a file, a commit or an intent

A relationship's `--origin` SHALL name a file or a commit, and its `--intent` an intent, as for any claim. Boom SHALL refuse `--origin elaboration:<repository>/<name>` on a relationship, because version 8 of its store holds no such origin.

#### Scenario: An elaboration as the origin

- **WHEN** an agent proposes a relationship with `--origin elaboration:shop/checkout`
- **THEN** boom exits 2, says that a relationship names no elaboration as its origin, and appends nothing

#### Scenario: A relationship that names its intent

- **WHEN** an agent proposes a relationship with `--intent orders-ship-in-a-day`
- **THEN** boom exits 0, and the store holds one new event, named `v8.Proposed`, whose claim names the intent's version
