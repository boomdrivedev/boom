# correlation-ids Specification

## Purpose
The correlation id of a version: the one value that says which elaboration, or
which place that no elaboration started, proposed it. It covers how a version
gets the id, its form, and where Boom gives it and reads by it.

## Requirements

### Requirement: A version carries the correlation id that its launcher hands over

Where `BOOM_CORRELATION` is set, `boom propose`, `boom supersede`, `boom import adr`, `boom import rules` and the tools of `boom mcp` SHALL write its value as the `correlation` of each version that they propose, beside `claim` in the entry's signed part. Where it is unset or empty, they SHALL write none. No argument SHALL give the id.

#### Scenario: A claim from an elaboration

- **WHEN** an agent proposes `money-has-currency` with `BOOM_CORRELATION` set to `5e0c3b1f9a2d47c8b6e1d0a4f7c92b35`
- **THEN** boom exits 0, and the signed part of the entry gives `correlation` `5e0c3b1f9a2d47c8b6e1d0a4f7c92b35` beside `claim`

#### Scenario: Two places of one elaboration

- **WHEN** two agents with other provenances, each with the same `BOOM_CORRELATION`, propose a claim each
- **THEN** both versions carry that one id

#### Scenario: No variable

- **WHEN** an agent proposes a claim with `BOOM_CORRELATION` unset, and another claim with it empty
- **THEN** neither entry holds a `correlation`

#### Scenario: A supersession

- **WHEN** an agent runs `boom supersede` on an accepted invariant with `BOOM_CORRELATION` set
- **THEN** the version that supersedes it carries the id, and its accept takes the invariant out of force

#### Scenario: An import of two records

- **WHEN** `boom import adr` proposes two records with `BOOM_CORRELATION` set
- **THEN** each of the two versions carries the id

#### Scenario: A tool of boom mcp

- **WHEN** `boom mcp` was started with `BOOM_CORRELATION` set, and an agent calls `propose`
- **THEN** the version carries the id, and `propose` takes no argument for it

### Requirement: Boom reads nothing from a correlation id

A correlation id SHALL be 1 to 128 characters, and Boom SHALL hold it to no other form of its own. Boom SHALL compare two ids by their characters alone. Boom SHALL refuse a proposal whose `BOOM_CORRELATION` is longer or is no Unicode text, naming the variable, and SHALL append nothing. The check of a secret's form SHALL hold for an id as for each other text of a signed part.

#### Scenario: An id of any form

- **WHEN** an agent proposes one claim with the id `Refunds, round 2` and one with an id of 128 characters
- **THEN** boom exits 0 for each, and gives each id as it was written

#### Scenario: Two ids that differ in case

- **WHEN** one version carries the id `run-a` and another `run-A`
- **THEN** `boom query --correlation run-a` gives the first alone

#### Scenario: An id that is too long

- **WHEN** an agent proposes a claim with an id of 129 characters
- **THEN** boom exits 2, names `BOOM_CORRELATION` and 128 characters, and the log is as before

#### Scenario: An id with a secret's form

- **WHEN** an agent proposes a claim with an id that is an issuer's token
- **THEN** boom exits 2, names `/correlation`, gives no part of the token, and the log is as before

### Requirement: A correlation id is no part of a version

A version's fingerprint SHALL NOT cover its correlation id. A version SHALL keep the id of the entry that proposed it. A proposal of a version that the store holds already SHALL append nothing, whatever id it is given. An amendment SHALL carry the id of its own proposal, or none, and never its base's.

#### Scenario: One claim with an id and with none

- **WHEN** an agent proposes the same words of a claim in two stores, in one with `BOOM_CORRELATION` set
- **THEN** both stores give the claim the same version

#### Scenario: The same version proposed again

- **WHEN** a version of the id `run-a` waits, and an agent proposes the same words with the id `run-b`
- **THEN** the log is as before, and the version keeps `run-a`

#### Scenario: An amendment by another elaboration

- **WHEN** an agent amends a version of the id `run-a` with the id `run-b`, and another amends that one with no variable set
- **THEN** the second version carries `run-b`, and the third carries none

### Requirement: A version with a correlation id names no elaboration as its origin

Where `BOOM_CORRELATION` is set, Boom SHALL refuse `--origin elaboration:<repository>/<name>`, SHALL say that the correlation id names the elaboration, and SHALL append nothing. It SHALL take an origin that names a file or a commit.

#### Scenario: Both given

- **WHEN** an agent proposes a claim with `BOOM_CORRELATION` set and `--origin elaboration:shop/checkout`
- **THEN** boom exits 2, says that the correlation id names the elaboration, and the log is as before

#### Scenario: A mockup beside the id

- **WHEN** an agent proposes a claim with `BOOM_CORRELATION` set and `--origin mockup.svg`
- **THEN** boom exits 0, and the version gives the file as its origin and the id as its correlation

#### Scenario: An elaboration as the origin with no variable

- **WHEN** an agent proposes a claim with `BOOM_CORRELATION` unset and `--origin elaboration:shop/checkout`
- **THEN** boom exits 0, and the version gives the elaboration as its origin

### Requirement: boom show gives the correlation id of a version

`boom show <name>` and `boom show <name>@<version>` SHALL give the correlation id of each version that they show. With `--json`, each version SHALL give `correlation`, the id or null.

#### Scenario: A version with an id and one with none

- **WHEN** a claim has a first version of the id `run-a` and an amendment with none, and `boom show <name> --json` runs
- **THEN** the first version gives `correlation` `run-a` and the amendment gives null, and the words name `run-a` under the first alone

### Requirement: The table versions holds the correlation id

The table `versions` SHALL hold the correlation id of each version in the column `correlation`, null where it has none, so a reader that runs no judge finds the versions of one id. Boom SHALL find them through an index, with no read of another version.

#### Scenario: The versions of one id by SQL

- **WHEN** a store holds three versions of the id `run-a`, one of `run-b` and one of none, and boom's test selects the rows of `versions` whose `correlation` is `run-a`
- **THEN** it finds the three, and the query's plan reads an index

#### Scenario: A store that an older boom made

- **WHEN** this boom opens a store whose tables an older boom made, with no such column
- **THEN** it builds the tables from the log, and each version is as it was, with `correlation` null

### Requirement: A query gives the versions of a correlation id

`boom query --correlation <id>` SHALL give `versions`: each version of the id that is not withdrawn, in the order proposed, with its name, version, kind, statement, status and the entry that proposed it. `--after <entry>` SHALL keep those that a later entry proposed. Boom SHALL refuse an `--after` past the log's last entry or with no `--correlation`, and `--correlation` with `--elaboration`, `--repository`, `--path` or `--if-declared`. It SHALL append nothing.

#### Scenario: The versions of an elaboration

- **WHEN** an elaboration proposed an accepted version, one that waits and one that its author withdrew, and `boom query --correlation <id> --json` runs
- **THEN** boom exits 0, and `versions` gives the accepted one and the one that waits, each with its status and its entry, `correlation` gives the id, and `claims` is empty

#### Scenario: The versions after an entry

- **WHEN** entries 4, 7 and 9 proposed versions of one id, and `boom query --correlation <id> --after 4 --json` runs
- **THEN** `versions` gives those of entries 7 and 9

#### Scenario: An id that no version carries

- **WHEN** `boom query --correlation run-z --json` runs, and no version carries `run-z`
- **THEN** boom exits 0, and `versions` and `notes` are empty

#### Scenario: Arguments that do not go together

- **WHEN** `boom query --correlation run-a --repository shop` runs, and `boom query --after 4`
- **THEN** each exits 2 and names the two arguments

### Requirement: A query gives the open notes on a correlation id's versions

`boom query --correlation <id>` SHALL give `notes`: each open note on a version of the id, in the order written, in the form that `boom query --elaboration` gives a note. `--after` SHALL leave out no note.

#### Scenario: One open note and one answered

- **WHEN** two versions of one id each have a note, a later version answers one of them, and `boom query --correlation <id> --json` runs
- **THEN** `notes` gives the open one alone, with its claim, version, paragraph, person and words

### Requirement: A note gives the correlation id of its version

Each note that Boom gives SHALL give `correlation`, the correlation id of the version that it is on, or null, read from the version and stored in no entry. The words of `boom show` SHALL name it under the note.

#### Scenario: A note on a version of an elaboration

- **WHEN** ada writes a note on a version of the id `run-a`, and `boom show <name> --json` and `boom sends --json` run after she sends it
- **THEN** each gives the note with `correlation` `run-a` and `elaboration` null

#### Scenario: Each note keeps the id of its version

- **WHEN** one note is on a version of the id `run-a`, and another on an amendment of the id `run-b`
- **THEN** `boom show <name> --json` gives the first note with `run-a` and the second with `run-b`

### Requirement: The page says what a version was made in

The page of a version with a correlation id SHALL say "Made in" with the version's provenance, and SHALL link to a page that lists every version of that id, in the order proposed, each with its status and a link to its own page. The page SHALL write the id as text and in the link's address, and never as HTML. The page of a version with none SHALL say nothing of it.

#### Scenario: From a rule to the elaboration's others

- **WHEN** an elaboration proposed two invariants and a narrative, and a person opens the page of one invariant and follows "Made in"
- **THEN** the page that opens lists the three versions, each with its status and its link

#### Scenario: An id that holds HTML

- **WHEN** a version carries the id `<b>/a?b`, and a person opens its page and follows "Made in"
- **THEN** the page shows the id as those characters, holds no element from it, and lists the version

#### Scenario: A version with no id

- **WHEN** a person opens the page of a version with no correlation id
- **THEN** the page holds no "Made in"
