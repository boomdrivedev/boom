## MODIFIED Requirements

### Requirement: A claim shown by its name

`boom show <name>` SHALL give the kind, the accepted version or none, and the newest version with its statement, what it binds and its body. It SHALL then give the other versions as a tree by base, each with its statement, status, base, proposer and decider. `boom show <name>@<version>` SHALL give its statement, scenarios, body and `replaces`. `boom show <number>` SHALL give the version that its entry names. It SHALL refuse an unknown name, version or entry. The JSON SHALL be `boom-show/3`.

#### Scenario: A version shown

- **WHEN** `boom show money-has-currency@<version> --json` runs for a version proposed with a body
- **THEN** it gives `boom-show/3` with the statement, the scenarios, the status and the body of the version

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

## ADDED Requirements

### Requirement: boom supersede answers the notes of the claim that it versions

`boom supersede` SHALL take `--answers <note>=<words>`, as `boom propose` does, and the version that it proposes SHALL answer those notes. Where `<new-name>` is an accepted claim, Boom SHALL refuse a supersession that leaves a note of `<new-name>` open, SHALL name each open note, and SHALL append nothing.

#### Scenario: A supersession that answers a note

- **WHEN** `tests-as-units-too@<d1>` and `tests-as-units@<k1>` are accepted invariants, a note on paragraph 0 of `<k1>` is open, and an agent runs `boom supersede tests-as-units-too tests-as-units --answers <note>="It says units now." --reason "a duplicate" --provenance run-2`
- **THEN** boom exits 0, and `boom show tests-as-units` gives the note as answered by the new version, with its words

#### Scenario: A supersession that leaves a note open

- **WHEN** the same two invariants are accepted, a note on paragraph 0 of `<k1>` is open, and an agent runs `boom supersede tests-as-units-too tests-as-units --reason "a duplicate" --provenance run-2`
- **THEN** boom exits 2 and names the open note with its paragraph and its words, and boom appends nothing
