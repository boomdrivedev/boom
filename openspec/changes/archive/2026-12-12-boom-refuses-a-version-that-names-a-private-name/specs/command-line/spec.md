# Spec Delta

## ADDED Requirements

### Requirement: The commands of the drive's private list

Besides the commands that the command line lists, Boom SHALL offer `private-names add <name>`, which adds a name to the drive's private list, and `private-names remove <name>`, which removes one. Each SHALL take `--key` and `--json`, and each SHALL be a thin command line over the library's engine.

#### Scenario: A name added answered as JSON

- **WHEN** an owner runs `boom private-names add "Example Client" --store <path> --json` on a store that speaks versions 1 and 2
- **THEN** standard output is one JSON object whose `format` is `boom-private-names/1`, with `act` `added`, the entry's number and `held`, the number of names that the list holds, and boom exits 0

#### Scenario: A name removed answered as JSON

- **WHEN** an owner runs `boom private-names remove "Example Client" --store <path> --json` on a store whose list holds that name
- **THEN** standard output is one JSON object whose `format` is `boom-private-names/1`, with `act` `removed`, the entry's number and `held`, and boom exits 0
