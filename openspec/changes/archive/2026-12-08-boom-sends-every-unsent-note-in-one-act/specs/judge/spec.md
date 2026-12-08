## ADDED Requirements

### Requirement: The judge computes a person's notes not yet sent

`boom-judge` SHALL compute the notes of a person that are not yet sent from the store's tables alone, in the order written, each with its name, claim, version, paragraph, selected words, words and elaboration. The WebAssembly module SHALL give them as a JSON array in the form of an example's `unsent`.

#### Scenario: An example's notes not yet sent by the native judge

- **WHEN** boom's test brings each example's events into a new store and reads the notes not yet sent of the example's `accepter`
- **THEN** the notes are the example's `unsent`, in its order

#### Scenario: An example's notes not yet sent by the WebAssembly judge

- **WHEN** the WebAssembly test replays each example into SQLite in memory and asks the module for the notes not yet sent of the example's `accepter`
- **THEN** the module gives the example's `unsent`, in its order

### Requirement: The judge computes the sends after a position

`boom-judge` SHALL compute each counted send after a given entry from the store's tables alone, the oldest first, each with its entry's number, its person, its time and each note that it names, and the number of the last entry that the tables hold. The WebAssembly module SHALL give the sends after a position as a JSON array in the form of an example's `sends`.

#### Scenario: An example's sends by the native judge

- **WHEN** boom's test brings each example's events into a new store and reads the sends after entry 0
- **THEN** the sends are the example's `sends`, in its order

#### Scenario: An example's sends by the WebAssembly judge

- **WHEN** the WebAssembly test replays each example into SQLite in memory and asks the module for the sends after entry 0
- **THEN** the module gives the example's `sends`, in its order

#### Scenario: A send that the WebAssembly judge does not make

- **WHEN** the WebAssembly test compares a replay with an example whose first send names a note that the judge does not give
- **THEN** the comparison fails, naming the example, `sends` and the send
