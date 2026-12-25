# Spec Delta

## MODIFIED Requirements

### Requirement: boom sends gives the sends after a reader's position

`boom sends --after <entry>` SHALL give each counted send after that entry, the oldest first, each with its entry's number, its person, its time and each note that it names as `boom send` gives it, and `head`, the number of the last entry that the tables hold, which the reader saves as its position. `--after` SHALL default to 0. It SHALL append nothing.

#### Scenario: The sends after a position

- **WHEN** chuck's first send is entry 12, the second is entry 15, the log ends at entry 16, and `boom sends --after 12 --json` runs
- **THEN** boom exits 0, `sends` gives the send of entry 15 with its notes, `head` is 16, and the log is as it was

#### Scenario: A reader at the head

- **WHEN** `boom sends --after 16 --json` runs, and the log ends at entry 16
- **THEN** boom exits 0, `sends` is empty and `head` is 16

#### Scenario: A send that counts for nothing

- **WHEN** a `sent` entry after the position counts for nothing, and `boom sends --after <position> --json` runs
- **THEN** `sends` does not give it

### Requirement: boom sends refuses a position it cannot read

Boom SHALL refuse `boom sends`, and append nothing, where `--after` is not a whole number, or is after the last entry that the tables hold.

#### Scenario: A position that is not a number

- **WHEN** `boom sends --after twelve` runs
- **THEN** boom exits 2 and says that `--after` is the number of an entry

#### Scenario: A position after the log

- **WHEN** `boom sends --after 40 --json` runs, and the log ends at entry 16
- **THEN** boom exits 2 and says that the log ends at entry 16

#### Scenario: A position after the tables of a stopped store

- **WHEN** a log of four events stopped at entry 3, and `boom sends --after 3` runs
- **THEN** boom exits 2, and says that the tables end at entry 2, and not that the log ends there
