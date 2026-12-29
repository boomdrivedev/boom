# Spec Delta

## ADDED Requirements

### Requirement: boom page gives a context's responsibility and language

On `boom page`, the page of a context SHALL give its statement as what it is responsible for, its body as what it offers its neighbours and leaves to them, and, under "Its language", each accepted term that binds it, by name, with its meaning and a link to its page. It SHALL give no old word there. Where the version has no body, or no accepted term binds the context, the page SHALL say so. Each paragraph SHALL keep its number and its note form.

#### Scenario: A context with a language

- **WHEN** `checkout` is accepted with a body, the terms `cart` and `order-placed` are accepted for it, and its page is asked for
- **THEN** the page gives the statement under "What it is responsible for", the body under "What it offers and leaves", and under "Its language" `cart` and then `order-placed`, each with its meaning and a link

#### Scenario: A term given one time

- **WHEN** an invariant and a term bind `checkout`, and its page is asked for
- **THEN** the term is under "Its language" alone, and the invariant is under the accepted claims that bind the context

#### Scenario: A context with no body and no term

- **WHEN** a context is accepted with no body, no accepted term binds it, and its page is asked for
- **THEN** the page says that the context does not say what it offers and leaves, and that no accepted term binds it

#### Scenario: A term that waits

- **WHEN** the only term that binds `checkout` waits, and the page of `checkout` is asked for
- **THEN** the page says that no accepted term binds it

#### Scenario: A note on a context's paragraph

- **WHEN** the page of a context whose body has two paragraphs is asked for
- **THEN** the statement is paragraph 0, the paragraphs of the body are 1 and 2, and each has its note form

#### Scenario: The terms view by context

- **WHEN** the term `cart` is accepted for `checkout`, and the terms view is asked for
- **THEN** the view gives `cart` with its meaning under `checkout`

## MODIFIED Requirements

### Requirement: A claim binds a context

`--context <name>` SHALL bind a version to the context of that name. The entry SHALL store `<name>@<version>` in the `contexts` of its attachment: the accepted version of the context, or its newest version when none is accepted. `--context <name>@<version>` SHALL store that version. Boom SHALL refuse a name that is not a context of the store, and a version that the context does not have.

#### Scenario: Bound to a context

- **WHEN** `sluice-overview@<v1>` is accepted, and `boom propose invariant the-overview-names-each-branch "<statement>" --context sluice-overview --provenance run-1` runs
- **THEN** boom exits 0, and the entry holds `attach` with `contexts` `["sluice-overview@<v1>"]` and no `repositories`

#### Scenario: Bound to a context and a repository

- **WHEN** an agent proposes a claim with `--context sluice-overview --repository flume`
- **THEN** the entry holds `attach` with `repositories` `["flume"]` and `contexts` `["sluice-overview@<v1>"]`

#### Scenario: A name that is not a context

- **WHEN** an agent proposes a claim with `--context money-has-currency`, and `money-has-currency` is an invariant
- **THEN** boom exits 2 and says that `money-has-currency` is not a context, and boom appends nothing

#### Scenario: A term bound to a context

- **WHEN** an agent proposes a term with `--context sluice-overview`
- **THEN** boom exits 0, and the entry holds `attach` with `contexts` `["sluice-overview@<v1>"]` and no `repositories`

### Requirement: The claims for a path

`boom query --path <repository>:<path>` SHALL give each claim whose accepted version binds one of these: the whole system, the repository of the path, or a context with a match. A context has a match when a glob of its accepted version matches the path. Boom SHALL match the text of the path and SHALL NOT read a repository. A binding to a context with no accepted version SHALL match no path. Without `--path`, `claims` SHALL NOT hold a claim that binds only contexts.

#### Scenario: A file in a context

- **WHEN** `sluice-overview` is accepted with the glob `sluice:crates/sluice/src/overview*.rs`, the invariant `the-overview-names-each-branch` is accepted bound to `sluice-overview`, and `boom query --path sluice:crates/sluice/src/overview.rs --json` runs
- **THEN** the answer gives `the-overview-names-each-branch`, the claims of `sluice`, the claims of the whole system, and `sluice-overview`

#### Scenario: A file in no context

- **WHEN** `boom query --path sluice:crates/sluice/src/submit.rs --json` runs in that store
- **THEN** the answer gives the claims of `sluice` and of the whole system, and not `the-overview-names-each-branch`

#### Scenario: A glob does not cross a folder

- **WHEN** `boom query --path sluice:crates/sluice/src/overview/watch.rs --json` runs in that store
- **THEN** the answer does not give `the-overview-names-each-branch`

#### Scenario: A file that does not exist

- **WHEN** `boom query --path sluice:crates/sluice/src/overview_new.rs --json` runs, and no such file exists
- **THEN** the answer gives `the-overview-names-each-branch`

#### Scenario: A repository with no context

- **WHEN** no context names `flume`, and `boom query --path flume:src/status.rs --json` runs
- **THEN** the answer gives the same claims as `boom query --repository flume --json`

#### Scenario: Only the repository

- **WHEN** `boom query --repository sluice --json` runs in the first store
- **THEN** the answer gives `sluice-overview`, and does not give `the-overview-names-each-branch`

#### Scenario: A context that waits

- **WHEN** a claim is accepted bound to `sluice-overview@<v1>`, no version of `sluice-overview` is accepted, and `boom query --path sluice:crates/sluice/src/overview.rs --json` runs
- **THEN** the answer does not give the claim
