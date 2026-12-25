# Spec Delta

## ADDED Requirements

### Requirement: A tool's result says that the tables are stale

Where a tool's command answers from a store whose tables stopped, the result SHALL hold, after the JSON object of the command, a second text item with the words that the command says on its standard error: that the tables are stale, the number and the name of the event that stopped them, and that a newer boom reads it. The result SHALL hold them too where the command refuses for what the tables lack. On a store that is not stopped, the result SHALL hold the JSON object alone.

#### Scenario: A read of a stopped store through its tool

- **WHEN** a store stopped at entry 5, a `v6.IntentAnswered`, and an agent calls any tool that `tools/list` marks read-only
- **THEN** the result is not an error. Its first text item is the JSON object that the command gives with `--json`, whose `stopped` gives that entry, and its second names entry 5 and `v6.IntentAnswered`

#### Scenario: A claim proposed after the stop

- **WHEN** the log holds an agent's proposal of `after-the-stop` after the event that stopped the tables, and an agent calls `show` with `target` `after-the-stop`
- **THEN** the result is marked an error. Its first text item says that no claim has the name, and its second names the event that stopped the tables

#### Scenario: A read of a store that is not stopped

- **WHEN** an agent calls `rules` with `repository` `shop` on a store whose every event boom reads
- **THEN** the result holds one text item, the JSON object
