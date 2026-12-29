# Spec Delta

## MODIFIED Requirements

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
