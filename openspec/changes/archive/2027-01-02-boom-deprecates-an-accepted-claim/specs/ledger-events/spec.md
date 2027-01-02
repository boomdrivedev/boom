# Spec Delta

## MODIFIED Requirements

### Requirement: Each event is read, skipped or stops the tables

Boom's judge SHALL give each event's name one of three readings: read, where the judge reads the event; skip, where it does not and the pinned set marks the event skippable; and stop, for each other name, one that the pinned set lacks among them. A test SHALL name each event of the pinned set that stops, so that an event that a later set adds fails the test until someone decides its reading.

#### Scenario: The events that stop boom's tables

- **WHEN** boom's judge's tests give each name of the generated Rust its reading
- **THEN** `v3.Recorded`, `v6.IntentAnswered`, `v7.RepositorySet` and `v8.RepositorySet` stop, none is skipped, and each other name is read

#### Scenario: An event that a set marks skippable

- **WHEN** the judge gives a reading to a name that it does not read, with that name among those that the set marks skippable
- **THEN** the reading is skip

#### Scenario: An event that the pinned set lacks

- **WHEN** the judge gives `v99.Example` its reading
- **THEN** the reading is stop
