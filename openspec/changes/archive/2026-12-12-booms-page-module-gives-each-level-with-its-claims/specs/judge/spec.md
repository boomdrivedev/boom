## ADDED Requirements

### Requirement: The judge gives each level with the claims that bind it

`boom-judge` SHALL give the levels of the store's tables alone: the whole system, then each repository that an owner registered or that a version or a context names, by name, each followed by each context of that repository, by name. Each level SHALL give the accepted and the proposed versions of each invariant, decision, assumption and term that bind it, and no claim of another kind.

#### Scenario: Three levels

- **WHEN** boom's test registers `shop`, and ada accepts the invariant `a-store-keeps-one-log` with no repository, the decision `money-is-an-integer` of `shop`, the context `billing` with the glob `shop:src/billing/**`, and the invariant `invoices-never-change` with `--context billing`, and the test reads the judge's levels
- **THEN** the levels are `system`, `shop` and `shop/billing`, in that order; `system` gives `a-store-keeps-one-log`, `shop` gives `money-is-an-integer`, and `shop/billing` gives `invoices-never-change`, and no other level gives it

#### Scenario: A registered repository with no claim

- **WHEN** an owner registers the repository `till`, no version and no context names it, and boom's test reads the judge's levels
- **THEN** the levels give `till`, with no accepted and no proposed version

#### Scenario: A proposed version apart

- **WHEN** ada accepts the invariant `amounts-in-cents` of `shop`, an agent proposes its next version, and boom's test reads the judge's levels
- **THEN** the level `shop` gives the accepted version in `accepted` and the next version in `proposed`

#### Scenario: No claim of another kind

- **WHEN** a store holds a narrative, an outline and a context, each accepted, and boom's test reads the judge's levels
- **THEN** no level gives the narrative, the outline or the context among its claims, and the context is a level of its own

#### Scenario: An example's levels by the native judge

- **WHEN** boom's test brings each example's events into a new store and reads the judge's levels
- **THEN** the levels are the example's `levels`

### Requirement: The judge places a version at each level that it binds

The judge SHALL place a version at each repository that it names, and at each context that it names, under each repository of that context. It SHALL place a version that names no repository and no context, or names only contexts of no repository, at the whole system. A context's repositories SHALL be those of its accepted version, or of its newest version where none is accepted.

#### Scenario: A claim that binds two repositories

- **WHEN** ada accepts the decision `prices-are-shown-with-tax` of `shop` and `till`, and boom's test reads the judge's levels
- **THEN** the levels `shop` and `till` each give the decision, and `system` does not

#### Scenario: A context of two repositories

- **WHEN** ada accepts the context `ledger` with the globs `shop:src/ledger/**` and `till:src/ledger/**`, and the invariant `entries-balance` with `--context ledger`, and boom's test reads the judge's levels
- **THEN** the levels `shop/ledger` and `till/ledger` each give `entries-balance`, and neither `shop` nor `till` gives it

#### Scenario: A version of a repository and a context

- **WHEN** ada accepts the invariant `refunds-name-their-payment` with `--repository shop` and `--context billing`, and boom's test reads the judge's levels
- **THEN** the levels `shop` and `shop/billing` each give it

### Requirement: A level as JSON

The judge SHALL give a level as JSON: `level`, which is `system`, `<repository>` or `<repository>/<context>`; `repository`, or null; `context`, with its `name`, its shown `version`, its `status`, its `statement` and the `globs` of its accepted version, or null; and `accepted` and `proposed`, each a list of claims in the order of the claims' names. Each claim SHALL give `claim`, `kind`, `version`, `statement`, `narratives` and `open_notes`.

#### Scenario: The whole system as JSON

- **WHEN** boom's test reads the judge's levels as JSON on a store that holds the invariant `a-store-keeps-one-log` of the whole system
- **THEN** the first level gives `level` `system`, `repository` null and `context` null, and its `accepted` gives `a-store-keeps-one-log` with its `kind` `invariant`, its version and its statement

#### Scenario: A context's level as JSON

- **WHEN** ada accepts the context `billing` of `shop`, whose statement is `Billing issues the invoices.` and whose glob is `shop:src/billing/**`, and boom's test reads the judge's levels as JSON
- **THEN** the level `shop/billing` gives `repository` `shop`, and `context` gives the name `billing`, its version, the status `accepted`, its statement and the globs `["shop:src/billing/**"]`

### Requirement: A level's claim gives the narratives that include it and its open notes

Each claim of a level SHALL give `narratives`: by name, each narrative of the design book whose version there includes a version of the claim. It SHALL give `open_notes`: the count of the notes on any version of the claim that no version answers.

#### Scenario: A claim that a narrative includes

- **WHEN** ada accepts the narrative `boom-end-to-end`, which includes `a-store-keeps-one-log`, and the invariant `persons-sign-their-acts`, which no narrative includes, and boom's test reads the judge's levels
- **THEN** `a-store-keeps-one-log` gives `narratives` `["boom-end-to-end"]`, and `persons-sign-their-acts` gives `narratives` `[]`

#### Scenario: A claim's open notes

- **WHEN** ada writes a note on the statement of the accepted decision `money-is-an-integer`, and no version answers it, and boom's test reads the judge's levels
- **THEN** the decision gives `open_notes` 1, and once ada accepts a next version that answers the note, it gives `open_notes` 0

### Requirement: The WebAssembly module gives the levels

The WebAssembly module SHALL export `levels`, which reads the tables through the host's function and gives the judge's levels as JSON text, in the form of an example's `levels`. It SHALL throw an `Error` that says why where the host's read throws.

#### Scenario: An example's levels by the WebAssembly judge

- **WHEN** the WebAssembly test replays each example into SQLite in memory and asks the module for its levels
- **THEN** the module gives the example's `levels`

#### Scenario: Levels that the WebAssembly judge does not make

- **WHEN** the WebAssembly test compares a replay with an example whose `levels` gives a claim an `open_notes` that the judge does not give
- **THEN** the comparison fails, naming the example and `levels`

#### Scenario: A read that fails

- **WHEN** boom's judge's test gives the host's levels a read that fails with the words `no such table: claims`
- **THEN** the judge does not run, and its words hold `no such table: claims`
