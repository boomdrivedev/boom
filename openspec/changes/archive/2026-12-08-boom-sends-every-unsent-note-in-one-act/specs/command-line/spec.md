## ADDED Requirements

### Requirement: The commands of a send

Besides the commands that the command line lists, Boom SHALL offer `send`, which sends the person's notes not yet sent, and `sends`, which reads the sends after a position. Each SHALL take `--json`, and each SHALL be a thin command line over the library's engine.

#### Scenario: A send answered as JSON

- **WHEN** `boom send --store <path> --json` runs on a store that registers one person, who has a note on an accepted version not yet sent
- **THEN** standard output is one JSON object whose `format` is `boom-send/1`, with the entry's number under `sent` and the note under `notes`, and boom exits 0

#### Scenario: The sends answered as JSON

- **WHEN** `boom sends --after 0 --store <path> --json` runs
- **THEN** standard output is one JSON object whose `format` is `boom-sends/1`, with `sends` and `head`, and boom exits 0
