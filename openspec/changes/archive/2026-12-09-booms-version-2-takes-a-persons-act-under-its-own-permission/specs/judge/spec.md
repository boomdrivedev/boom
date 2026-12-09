## ADDED Requirements

### Requirement: The judge gives the author of each version that a person's act names

`boom-judge` SHALL give, from the store's tables alone, for the signed part of a person's accept or reject as written: the person who acts, each version that it names, in its order, with its author, a person or an agent in the form of an entry's actor, and `by_author`, true where the person is the author of a version that it names, so a caller refuses an act by the version's author with no copy of the judge.

#### Scenario: The accept of an agent's ruling

- **WHEN** an agent proposed the ruling `money-has-currency@<v>` with the provenance `run-1`, and boom's test asks the judge for the authors of chuck's accept of it, as the judge wrote it
- **THEN** the judge gives the person chuck, `money-has-currency@<v>` with the author `{"agent":{"provenance":"run-1"}}`, and `by_author` false

#### Scenario: The send back of a narrative's batch

- **WHEN** an agent proposed a narrative that includes the proposed `status-read-from-events@<s>`, and boom's test asks the judge for the authors of chuck's send back of its batch
- **THEN** the judge gives the narrative's version, then `status-read-from-events@<s>`, each with the agent as its author, and `by_author` false

#### Scenario: The drop of a person's own proposal

- **WHEN** chuck proposed the ruling `money-has-currency@<v>` with chuck's key, and boom's test asks the judge for the authors of chuck's drop of its batch
- **THEN** the judge gives `money-has-currency@<v>` with the author `{"person":"chuck"}`, and `by_author` true

### Requirement: The judge refuses a signed part whose authors it does not give

The judge SHALL refuse, saying why, to give the authors of a signed part that is not an entry that boom reads, of an act that is neither `accepted` nor `rejected`, whose actor is no person, or that names a version that the store's tables do not hold.

#### Scenario: A version that the tables do not hold

- **WHEN** boom's test asks the judge for the authors of chuck's accept of `money-has-currency@000000000000`, and the tables hold no such version
- **THEN** the judge refuses, saying that the log holds no `money-has-currency@000000000000`

#### Scenario: A signed part of another act

- **WHEN** boom's test asks the judge for the authors of the signed part of chuck's note
- **THEN** the judge refuses, saying that only an accept or a reject names the versions that it answers

### Requirement: The module gives the authors of a person's act as JSON text

The WebAssembly module SHALL export `authors`, which takes the signed part of a person's accept or reject as written, and the host's read function, and gives JSON text of `person`, `versions`, each with its `claim`, `version` and `author`, and `by_author`. It SHALL throw an `Error` with the judge's words where the judge refuses.

#### Scenario: The authors of an act from the module

- **WHEN** the WebAssembly test replays the example `claims` into SQLite in memory, and gives the module's `authors` the `signed` of its first act
- **THEN** it gives JSON text of the person `ada`, the version of the batch's head with its agent as author, and `by_author` false

#### Scenario: Each refusal of the authors of an act

- **WHEN** the WebAssembly test gives the module's `authors`, after the example `claims`, each case of its table, one case for each kind of refusal: text that is not an entry, a note's signed part, a signed part whose actor is an agent and an accept of a version that the tables do not hold
- **THEN** each call throws, and its message is the case's snapshot, which says why

## MODIFIED Requirements

### Requirement: Each build gives each example's acts

Each build of `boom-judge` SHALL give, for each act of an example's `acts`, asked as its `asked` gives it, the example's `signed` and `signed_data`, and, for that `signed`, the example's `authors`.

#### Scenario: An example's acts by the native judge

- **WHEN** boom's test brings each example's events into a new store and asks the judge for each act of the example's `acts`, and for the authors of its `signed`
- **THEN** the judge gives each act's `signed`, `signed_data` and `authors`, in the order of `acts`

#### Scenario: An example's acts by the WebAssembly judge

- **WHEN** the WebAssembly test replays each example into SQLite in memory and asks the module for each act of the example's `acts`, and for the authors of its `signed`
- **THEN** the module gives each act's `signed`, `signed_data` and `authors`, in the order of `acts`

#### Scenario: An act that the WebAssembly judge does not make

- **WHEN** the WebAssembly test compares a replay with an example whose first act gives a `signed` that the judge does not give
- **THEN** the comparison fails, naming the example, `acts` and the act

#### Scenario: Authors that the WebAssembly judge does not give

- **WHEN** the WebAssembly test compares a replay with an example whose first act gives `authors` with `by_author` true where the judge gives false
- **THEN** the comparison fails, naming the example, `acts` and the act
