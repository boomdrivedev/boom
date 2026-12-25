# Spec Delta

## MODIFIED Requirements

### Requirement: boom intent acts gives the acts after a reader's position

`boom intent acts --after <entry>` SHALL give each counted entry of an intent after that entry, the oldest first, each with its number, its act, its person or its agent's provenance, its time, the intent version that it names, and its answer and the versions a split makes, and `head`, the number of the last entry that the tables hold, which the reader saves as its position. `--after` SHALL default to 0. With `--json`, the format SHALL be `boom-intent-acts/1`. It SHALL append nothing.

#### Scenario: The acts after a position

- **WHEN** an agent's proposal is entry 4, ada's accept is entry 6, ada's mark done is entry 9, the log ends at entry 10, and `boom intent acts --after 6 --json` runs
- **THEN** boom exits 0, `acts` gives the mark done of entry 9 alone, `head` is 10, and the log is as it was

#### Scenario: A reader at the head

- **WHEN** `boom intent acts --after 10 --json` runs, and the log ends at entry 10
- **THEN** boom exits 0, `acts` is empty, and `head` is 10

#### Scenario: An act that counts for nothing

- **WHEN** an intent's entry after the position counts for nothing, and `boom intent acts --after <position> --json` runs
- **THEN** `acts` does not give it

### Requirement: boom intent acts refuses a position it cannot read

Boom SHALL refuse `boom intent acts`, and append nothing, where `--after` is not a whole number, or is after the last entry that the tables hold.

#### Scenario: A position that is not a number

- **WHEN** `boom intent acts --after six` runs
- **THEN** boom exits 2, and says that `--after` is the number of an entry

#### Scenario: A position after the log

- **WHEN** `boom intent acts --after 40 --json` runs, and the log ends at entry 10
- **THEN** boom exits 2, and says that the log ends at entry 10
