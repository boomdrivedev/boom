# Spec Delta

## ADDED Requirements

### Requirement: boom wait does not wait past a stop

Where the store's tables stopped before an event that boom does not read, and the round has not ended in the tables, `boom wait` SHALL exit 3 and name that event, since the act that ends the round may come after it. Where the round ended before the stop, `boom wait` SHALL give its act as it does on any store.

#### Scenario: The store stops while boom wait waits

- **WHEN** `boom wait` waits on a version, and the sync brings a `v6.IntentAnswered` event
- **THEN** it exits 3, naming the entry and `v6.IntentAnswered`

#### Scenario: A round that ended before the stop

- **WHEN** a person accepted a version, a `v6.IntentAnswered` event came after it, and `boom wait` runs on that version
- **THEN** it exits 0 and gives the accept
