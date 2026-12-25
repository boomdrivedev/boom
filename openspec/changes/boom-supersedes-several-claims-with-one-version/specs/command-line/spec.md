# Spec Delta

## MODIFIED Requirements

### Requirement: One JSON object with its format

With `--json`, a command SHALL print one JSON object on standard output, and each word for a person on standard error. Its `format` SHALL be `boom-<command>/<major>`. The major SHALL be 4 for `show` and `reject`; 3 for `accept` and `query`; 2 for `propose`, `note`, `search`, `log`, `verify`, `import adr` and `import rules`; and 1 for the other commands. A refusal SHALL be `boom-refused/1` with `refused.reason`. A command that cannot run SHALL give `boom-not-run/1` with `not_run.reason`.

#### Scenario: A proposal answered as JSON

- **WHEN** `boom propose ... --json` runs
- **THEN** standard output is one JSON object whose `format` is `boom-propose/2`, and it names the claim, its version and its status

#### Scenario: A refusal answered as JSON

- **WHEN** `boom accept <name>@<version> --json` runs with no `--key`
- **THEN** standard output is one JSON object whose `format` is `boom-refused/1`, with `refused.reason`, and boom exits 2

#### Scenario: Not run, answered as JSON

- **WHEN** `boom show <name> --json` runs where the drive's store holds no event
- **THEN** standard output is one JSON object whose `format` is `boom-not-run/1`, with `not_run.reason` that names the store, and boom exits 3

#### Scenario: A reject answered as JSON

- **WHEN** `boom reject <name>@<version> --drop --key <key> --json` runs for a proposed version
- **THEN** standard output is one JSON object whose `format` is `boom-reject/4`, with `round` `drop`

#### Scenario: A show answered as JSON

- **WHEN** `boom show <name>@<version> --json` runs
- **THEN** standard output is one JSON object whose `format` is `boom-show/4`
