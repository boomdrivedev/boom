# Spec Delta

## ADDED Requirements

### Requirement: boom show gives the event that stopped the tables

With `--json`, each answer of `boom show`, of a claim, a version, a change record or an artifact, SHALL give `stopped`, `null` or the `number` and `event` of the entry that stopped the tables.

#### Scenario: A claim of a stopped store

- **WHEN** a store stopped at entry 3, a `v6.IntentAnswered`, and `boom show money-has-currency --json` runs
- **THEN** boom exits 0, and `stopped` gives `{"number": 3, "event": "v6.IntentAnswered"}`

#### Scenario: A claim of a store that is not stopped

- **WHEN** `boom show money-has-currency --json` runs on a store whose every event boom reads
- **THEN** `stopped` is `null`

## MODIFIED Requirements

### Requirement: Each version's status is read from the log

A version's status SHALL come from the log's entries before a stop of the tables:

- `proposed`, until another status.
- `accepted`, after an accept, until a later version of its claim is accepted.
- `superseded`, after a later version of its claim is accepted, or a new draft amends it while proposed.
- `rejected`, after a person rejects it.
- `withdrawn`, after its author withdraws it.
- For accepted history, the status of its file.

No act gives `deprecated` yet. The log SHALL keep each entry.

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
