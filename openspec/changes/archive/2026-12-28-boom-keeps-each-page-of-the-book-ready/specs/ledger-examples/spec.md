# Spec Delta

## ADDED Requirements

### Requirement: Boom makes a made-up log of any length

Boom SHALL give, beside its examples, a command that writes a made-up log of a given number of entries, one event on each line in the form of an example's `events`. Each person's act SHALL be signed with a key made for the log. The log SHALL hold repositories, contexts, invariants, decisions, terms, narratives with bodies and includes, an outline, notes, answers, accepts, rejects and withdrawals, and SHALL name no real person, repository or drive.

#### Scenario: A log that counts

- **WHEN** boom's test makes a log of 500 entries and folds it
- **THEN** the log holds 500 events, every entry counts, the log holds each kind of claim and each act named above, and each table of the book's pages holds a row

#### Scenario: The same log twice

- **WHEN** boom's test makes a log of 200 entries twice
- **THEN** both are the same, byte for byte
