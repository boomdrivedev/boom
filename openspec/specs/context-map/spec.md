# context-map Specification

## Purpose
The map of a store's accepted contexts and the accepted relationships between them, which Boom's judge writes as rows for a page that runs no judge: each repository, each context one time with its repositories and its counts, each relationship with its pattern and its direction, and the claims, the terms and the narratives of each.

## Requirements

### Requirement: The map gives each repository with its counts

`map_repositories` SHALL hold one row for each repository that an owner registered or that a counted version of a claim binds, the repositories to which the judge's levels give a level. The row SHALL give, in `invariants`, `decisions`, `assumptions` and `terms`, the number of claims of each kind whose accepted version binds the repository itself. A claim that binds only a context of the repository SHALL NOT count.

#### Scenario: A store with repositories and no context

- **WHEN** boom's test folds a log that registers `shop` and `till`, and accepts two invariants and a decision of `shop`, and no context
- **THEN** `map_repositories` holds `shop` with 2 invariants and 1 decision, and `till` with each count 0, and `map_contexts` holds no row

#### Scenario: A repository that only a version names

- **WHEN** no owner registered `books`, and an agent proposes an invariant that binds it
- **THEN** `map_repositories` holds `books` with each count 0, and once a person accepts the invariant it gives 1 invariant

#### Scenario: A claim that leaves a repository

- **WHEN** an accepted decision binds `shop` and `till`, and a person accepts its next version, which binds `till` alone
- **THEN** the row of `shop` counts one decision fewer, and the row of `till` as many as before

#### Scenario: A claim of a context

- **WHEN** a person accepts an invariant that binds the context `catalog` of `shop`
- **THEN** no row of `map_repositories` changes

### Requirement: The map gives each accepted context one time

After each event, `map_contexts` SHALL hold one row for each context that has an accepted version, and no other row. The row SHALL give the context's name, and the version, the statement and the repositories of its accepted version. The repositories SHALL be those that its globs name, sorted, each one time.

#### Scenario: A context of two repositories

- **WHEN** boom's test folds a log where a person accepts the context `catalog` with the globs `shop:src/catalog/**`, `shop:src/prices/**` and `till:src/catalog/**`
- **THEN** `map_contexts` holds one row for `catalog`, with its statement and the repositories `["shop","till"]`

#### Scenario: A context that waits

- **WHEN** an agent proposes the context `shipping`, and no person accepts it
- **THEN** `map_contexts` holds no row for `shipping`

#### Scenario: A next version of a context

- **WHEN** a person accepts a next version of `catalog` with another statement and with globs of `shop` alone
- **THEN** `map_contexts` still holds one row for `catalog`, with the next version, its statement and the repositories `["shop"]`

#### Scenario: A context with no relationship

- **WHEN** the context `core-utils` is accepted, and no relationship names it
- **THEN** `map_contexts` holds its row, and no row of `map_relationships` names it

### Requirement: A context's row counts the claims that bind it

A context's row SHALL give, in `invariants`, `decisions`, `assumptions` and `terms`, the number of claims of each kind whose accepted version binds the context, at any version of the context, each claim one time. A version that waits, and a claim that binds a repository of the context and not the context, SHALL NOT count. A term SHALL count for the one level that it binds, the context's row or the repository's.

#### Scenario: The counts of a context

- **WHEN** the accepted versions of two invariants and one decision bind `catalog`, a context of two repositories, a proposed invariant binds it too, and an accepted term binds one of its repositories
- **THEN** its row gives 2 invariants, 1 decision, 0 assumptions and 0 terms

#### Scenario: A claim that moves to another context

- **WHEN** an accepted invariant binds `catalog`, and a person accepts its next version, which binds `checkout`
- **THEN** the row of `catalog` counts one invariant fewer, and the row of `checkout` one more

#### Scenario: A claim that is superseded

- **WHEN** a person accepts a version that supersedes an accepted decision that binds `catalog`, and that version binds no context
- **THEN** the row of `catalog` counts one decision fewer

#### Scenario: A claim of the repository

- **WHEN** a person accepts an invariant that binds the repository `shop` alone
- **THEN** no row of `map_contexts` changes

#### Scenario: An accepted term of a context

- **WHEN** an agent proposes the term `price` that binds the context `catalog`, and a person then accepts it
- **THEN** the row of `catalog` gives 0 terms before the accept and 1 after it, and the accept changes no row of `map_repositories` and no other row of `map_contexts`

#### Scenario: A term that moves from a repository to a context

- **WHEN** an accepted term binds `shop`, an agent proposes its move to the context `catalog` of `shop`, and a person then accepts the move
- **THEN** the proposal changes no count, and after the accept the row of `shop` in `map_repositories` counts one term fewer, and the row of `catalog` one more

### Requirement: The map gives each accepted relationship with its pattern and its direction

After each event, `map_relationships` SHALL hold one row for each relationship that has an accepted version, and no other row. The row SHALL give its name, version and statement, its pattern as an entry writes it and in words, its line, its two contexts by name, `equals`, and the roles of each side. `equals` SHALL be 0 where the first context is upstream and the second relies on it, and 1 between two equals, whose roles are empty.

#### Scenario: An upstream and a downstream context

- **WHEN** a person accepts a relationship of the pattern `open_host_service`, with `catalog` upstream, which also has the role `published_language`, and `checkout` downstream with the role `conformist`
- **THEN** its row gives `open_host_service`, the words `open host service`, `catalog` first, `checkout` second, `equals` 0, the roles `["open_host_service","published_language"]` and `["conformist"]`, and the line that `boom show` gives

#### Scenario: Two equals

- **WHEN** a person accepts a shared kernel of `core-utils` and `checkout`
- **THEN** its row gives `checkout` first, `core-utils` second, `equals` 1, and no role for either

#### Scenario: Two relationships of the same two contexts

- **WHEN** a person accepts two relationships of `catalog` and `checkout`, each upstream of the other in one, each with a term
- **THEN** `map_relationships` holds a row for each, with the contexts in the two orders

#### Scenario: A relationship that waits

- **WHEN** an agent proposes a relationship, or a next version of an accepted one, and no person accepts it
- **THEN** `map_relationships` holds no row for the first, and the row of the accepted version for the second

#### Scenario: An amendment that turns the sides

- **WHEN** a person accepts a next version of a relationship, with its two sides turned
- **THEN** `map_relationships` holds one row for the relationship, with the next version and its two contexts in the other order

### Requirement: A context's neighbours are a query on the relationships

The rows of `map_relationships` that name a context, as the first or as the second, SHALL give each neighbour of the context one step out, and no other: each context that serves it, each that relies on it, and each equal, with the pattern in words. A reader SHALL need no other table for it.

#### Scenario: One step out

- **WHEN** `catalog` is upstream of `checkout`, `checkout` is upstream of `shipping`, and `checkout` and `core-utils` are equals, each accepted, and boom's test reads by SQL the rows that name `checkout`
- **THEN** they give `catalog` as the one that serves it, `shipping` as the one that relies on it and `core-utils` as its equal, each with its pattern in words, and the rows that name `catalog` do not give `shipping`

### Requirement: The map's order is the same for the same claims

No row of the map SHALL hold an entry's number, a time or a place that depends on the order in which claims came. Read by its key, each table of the map SHALL give the same rows in the same order for two stores with the same accepted claims and the same repositories.

#### Scenario: The same claims in another order

- **WHEN** boom's test folds two logs that accept the same contexts, relationships, narratives and other claims, each in another order
- **THEN** each table of the map gives the same rows, in the same order, in both

### Requirement: The map gives the claims behind each relationship

`map_claims` SHALL hold one row for each claim that the accepted version of a relationship names as a source, in the order named, and no other row. The row SHALL give the claim, the version that the relationship meant, its kind and that version's statement. `in_narrative` SHALL be 1 where the accepted version of a narrative includes the claim, at any version, and else 0.

#### Scenario: The claims that hold a relationship

- **WHEN** a person accepts a relationship with `--source prices-name-their-currency` and `--source orders-keep-their-price`, and an accepted narrative includes the first alone
- **THEN** `map_claims` holds the two in that order, each with its version, its kind and its statement, with `in_narrative` 1 and 0

#### Scenario: A narrative accepted later

- **WHEN** a person then accepts a narrative that includes `orders-keep-their-price`
- **THEN** its row gives `in_narrative` 1

#### Scenario: A claim that binds both contexts

- **WHEN** an accepted invariant binds both contexts of a relationship, and the relationship does not name it
- **THEN** `map_claims` holds no row for it

#### Scenario: An amendment with another source

- **WHEN** a person accepts a next version of the relationship that names one source alone
- **THEN** `map_claims` holds one row for the relationship

### Requirement: The map gives the terms that cross each relationship

`map_terms` SHALL hold one row for each term that crosses the accepted version of a relationship, in the order named, and no other row. The row SHALL give the term's name, the version that the relationship meant, that version's statement, and the name of the context that defines it.

#### Scenario: The terms of a relationship

- **WHEN** a person accepts a relationship of `catalog` and `checkout` with `--term price=catalog` and `--term order-placed=checkout`
- **THEN** `map_terms` holds `price`, defined by `catalog`, and then `order-placed`, defined by `checkout`, each with its version and its meaning

#### Scenario: An amendment with no term

- **WHEN** a person accepts a next version of the relationship that names no term
- **THEN** `map_terms` holds no row for the relationship

### Requirement: The map gives the narratives that cross each context

`map_narratives` SHALL hold a row for an accepted context and a narrative where the narrative's accepted version binds the context, or includes the context, a relationship whose accepted version names the context, or a claim whose accepted version binds it. The row SHALL give the narrative's name, its accepted version and its title, one time for each context.

#### Scenario: Each way that a narrative crosses a context

- **WHEN** a person accepts four narratives: one that binds `catalog`, one that includes the context `catalog`, one that includes a relationship of `catalog` and `checkout`, and one that includes an invariant that binds `catalog`
- **THEN** `map_narratives` gives the four for `catalog`, and the third alone for `checkout`

#### Scenario: A narrative that crosses a context two ways

- **WHEN** an accepted narrative binds `catalog` and includes two invariants that bind it
- **THEN** `map_narratives` holds one row for the narrative and `catalog`

#### Scenario: An included claim that moves to another context

- **WHEN** an accepted narrative includes an invariant that binds `catalog`, and a person accepts the invariant's next version, which binds `checkout`
- **THEN** `map_narratives` gives the narrative for `checkout`, and not for `catalog`

#### Scenario: A narrative that waits

- **WHEN** an agent proposes a narrative that includes `catalog`, and no person accepts it
- **THEN** `map_narratives` holds no row for it

### Requirement: The map gives the narratives that cross each relationship

`map_narratives` SHALL hold a row for an accepted relationship and a narrative where the narrative's accepted version includes the relationship, or a claim that the relationship's accepted version names as a source. The row SHALL give the same of the narrative as the row of a context, one time for each relationship. `kind` SHALL say whether a row is of a context or of a relationship.

#### Scenario: The narratives of a relationship

- **WHEN** a person accepts a narrative that includes a relationship, one that includes a source of it, and one that includes its two contexts alone
- **THEN** `map_narratives` gives the first two for the relationship, each of the kind `relationship`, and not the third

#### Scenario: A next version of a narrative

- **WHEN** a person accepts a next version of the first narrative, with another title and without the relationship
- **THEN** `map_narratives` holds no row for the relationship and that narrative

### Requirement: The map's rows are the map of the accepted claims after every event

After every event of any log, the rows of the six tables SHALL be the map that the judge computes anew from every claim of the store, with the counts of its levels. This SHALL hold in both builds of the judge.

#### Scenario: A log with each change of the map

- **WHEN** boom's test folds a log that accepts, amends and supersedes contexts' claims, contexts, relationships and narratives, one act at a time and several in one act
- **THEN** after each event the six tables hold the judge's own map of the same log

#### Scenario: Generated logs

- **WHEN** boom's test folds the logs that its generator makes, with claims that bind contexts, relationships with sources and terms, and narratives that include them
- **THEN** after each event the six tables hold the judge's own map

#### Scenario: The map by the WebAssembly judge

- **WHEN** the WebAssembly test replays the example `context-map` into SQLite in memory
- **THEN** the rows of the six tables are the example's

### Requirement: Only an event that changes the map writes it

An event SHALL give a statement that writes a table of the map only where it changes the accepted version of a context, a relationship or a narrative, or of an invariant, a decision, an assumption or a term that binds a repository or a context before or after it, or where it first names a repository.

#### Scenario: Events that change no part of the map

- **WHEN** boom's test folds, onto a store with a map, a proposal of a context, a proposal and an accept of an invariant of the whole system, a proposal of an invariant of a repository that the map holds, a note on a narrative, and a reject and a withdrawal of a relationship that waits
- **THEN** no statement of these events names a table of the map

#### Scenario: One context among others

- **WHEN** boom's test folds the accept of an invariant that binds one context of twenty, and of one that binds one context of two
- **THEN** both events write as many rows of the map's tables

### Requirement: The module's tables say that it writes the map

The tables that the WebAssembly module gives SHALL name `map_repositories`, `map_contexts`, `map_relationships`, `map_claims`, `map_terms` and `map_narratives`, each with its columns and its primary key. A host SHALL need no other sign that the map is written, and an empty `map_contexts` SHALL mean that no context is accepted.

#### Scenario: The map's tables among the module's

- **WHEN** the judge's test reads the store's tables as the WebAssembly module gives them
- **THEN** they name the six tables, each with its columns and its key

#### Scenario: A store with no context

- **WHEN** boom's test folds a log that accepts an invariant and a narrative of the whole system, and no context
- **THEN** the six tables hold no row
