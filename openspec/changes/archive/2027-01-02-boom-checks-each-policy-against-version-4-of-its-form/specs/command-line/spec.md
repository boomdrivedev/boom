# Spec Delta

## ADDED Requirements

### Requirement: The command of a policy file

Besides the commands that the command line lists, Boom SHALL offer `policy check`, which checks policy files. It SHALL take `--json`, and SHALL be a thin command line over the library's engine. With `--json`, a refusal SHALL hold `refused.faults` beside `refused.reason`, one object for each fault, with `file`, `line` and `place`, each null where the fault has none, and `words`. A fault of two tiers SHALL also hold `tier`, `below`, `gate` and `missing`.

#### Scenario: Policies that hold, answered as JSON

- **WHEN** `boom policy check preset.toml --json` runs on a policy that holds
- **THEN** standard output is one JSON object whose `format` is `boom-policy-check/1`, with `policies` naming `preset.toml` and its format 4, and boom exits 0

#### Scenario: A tier that asks less, answered as JSON

- **WHEN** `boom policy check plugin.toml --json` runs on a policy in which `critical` lacks `#check-accessibility` at `main`, which `standard` requires there
- **THEN** standard output is one JSON object whose `format` is `boom-refused/1`, its one fault has `file` `plugin.toml`, `tier` `critical`, `below` `standard`, `gate` `main` and `missing` `#check-accessibility`, and boom exits 2

#### Scenario: No file named

- **WHEN** `boom policy check` runs with no file
- **THEN** boom exits 2 and says that it takes a file
