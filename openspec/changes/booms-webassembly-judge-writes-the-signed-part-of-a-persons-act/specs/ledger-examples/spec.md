## MODIFIED Requirements

### Requirement: Boom publishes its examples beside its schema

Boom SHALL publish its examples in `examples/` of its repository, one file `<name>.json` for each example, its name in kebab case. Each file SHALL hold one JSON object with `description`, the example in one sentence; `accepter`, the person whose accept its batches are judged as; and `events`, `tables`, `waiting`, `closed`, `pages`, `unsent`, `sends`, `book` and `acts`.

#### Scenario: The examples' folder

- **WHEN** boom's tests read `examples/`
- **THEN** it holds one example at least, each entry is a file `<name>.json` whose name is kebab case, and each file holds `description`, `accepter`, `events`, `tables`, `waiting`, `closed`, `pages`, `unsent`, `sends`, `book` and `acts`

## ADDED Requirements

### Requirement: An example's acts end the round on each batch that waits

An example's `acts` SHALL give, for each batch of its `waiting` in order, the accept of its `accepter` where the batch's `refused` is null, then the send back, with the reason `Not now.` where the batch gives no note, then the drop with the reason `Not now.`, each read up to the example's last event at the time of its last entry: `asked`, the act as the module's `act` takes it, with `signed` and `signed_data` as the judge gives them.

#### Scenario: The acts of an example replayed

- **WHEN** boom's test replays an example and asks the judge for the acts that end the round on each of its batches that wait
- **THEN** each act's `asked`, `signed` and `signed_data` are the example's `acts`, in its order

#### Scenario: The acts of a refused batch

- **WHEN** boom's tests read the example `narratives`, whose batch of `pricing` gives a `refused` that is not null
- **THEN** its `acts` gives the send back and the drop of that batch, and no accept of it

#### Scenario: An example with no batch that waits

- **WHEN** boom's tests read the example `lineage`, whose `waiting` is empty
- **THEN** its `acts` is empty
