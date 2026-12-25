# Spec Delta

## ADDED Requirements

### Requirement: The materializer gives nothing from a stop on

For an event whose reading is stop, and for each event after it, the judge's materializer SHALL give no statement, in the native build and in the WebAssembly module alike. It SHALL tell this from the tables alone.

#### Scenario: The statements from a stop on

- **WHEN** the WebAssembly test gives the module's materializer the events of the example `stopped` in order, running each event's statements before the next
- **THEN** the event that stops the tables and each later event give an empty JSON array, and each earlier event gives statements

### Requirement: The module names an event's reading

The WebAssembly module SHALL export `reading`, which takes the name of an event and gives `read`, `skip` or `stop`, as the native judge gives it, so that a host can mark its tables stale.

#### Scenario: The readings that the module gives

- **WHEN** the WebAssembly test asks the module for the reading of `v1.Proposed`, of `v6.IntentAnswered` and of `v99.Example`
- **THEN** the module gives `read`, `stop` and `stop`
