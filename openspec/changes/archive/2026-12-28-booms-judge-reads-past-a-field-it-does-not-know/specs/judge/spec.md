## ADDED Requirements

### Requirement: The judge gives the authors of an act past a field that it does not know

The judge SHALL give the authors of a person's accept or reject whose signed part holds a field that the judge does not know as it gives those of the same act without that field, in the native build and in the WebAssembly module alike.

#### Scenario: The authors of an accept with a field that the module does not know

- **WHEN** the WebAssembly test replays the example `claims` into SQLite in memory, and gives the module's `authors` the `signed` of its first act with a field `seen_on` added
- **THEN** it gives the JSON text that it gives for that `signed` as the example holds it
