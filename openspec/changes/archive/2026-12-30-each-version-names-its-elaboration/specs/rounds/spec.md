# Spec Delta

## ADDED Requirements

### Requirement: boom wait waits on each version of a correlation id

`boom wait --correlation <id>` SHALL wait on each version that carries the id, and SHALL judge the round as it judges an origin's: it starts when one of the versions is proposed while none waits, and ends when none waits. A newer draft of the same id SHALL keep the round, and one of another id or of none SHALL close the version that it amends. Its JSON SHALL give `correlation`, null where it waits on something else.

#### Scenario: Two batches of one elaboration

- **WHEN** a narrative and a ruling carry one id, ada accepts the ruling, and `boom wait --correlation <id> --timeout 1s` runs
- **THEN** boom exits 5, since the narrative waits

#### Scenario: The round ends on its last version

- **WHEN** ada then sends the narrative back with a note, and `boom wait --correlation <id> --json` runs
- **THEN** boom exits 3, and gives the accept and the send back, with the note, and `correlation` gives the id

#### Scenario: The next round of an open elaboration

- **WHEN** another place of the same elaboration proposes the narrative's next version, which answers the note, ada accepts it, and `boom wait --correlation <id> --json` runs
- **THEN** boom exits 0, and gives one act, the accept of that version

#### Scenario: An id that no version carries yet

- **WHEN** `boom wait --correlation run-z --timeout 1s` runs, and no version carries `run-z`
- **THEN** boom exits 5

### Requirement: boom acts gives the acts on a correlation id's versions

`boom acts --correlation <id> --after <entry>` SHALL give the acts on the versions that carry the id, the versions that wait and `head`, as `boom acts --origin` gives them for an origin. An act that answers versions of two ids SHALL give each reader its own versions and the notes on their claims alone. Its JSON SHALL give `correlation`, and `origin` null.

#### Scenario: One version of three sent back

- **WHEN** three versions of one id wait, ada sends one back, and `boom acts --correlation <id> --json` runs
- **THEN** boom exits 0, `acts` gives the send back, `waits` names the two other versions, and `correlation` gives the id

#### Scenario: One act over two elaborations

- **WHEN** ada sends back a version of each of two ids in one entry, with a note on each, and `boom acts --correlation` runs on each id with `--json`
- **THEN** each answer gives that entry's act, with its own version and note, and nothing of the other

#### Scenario: A draft that another elaboration amends

- **WHEN** a version of the id `run-a` waits, an agent amends it with the id `run-b`, and `boom acts --correlation run-a --json` runs
- **THEN** `acts` gives one act, `superseded`, and `waits` is empty

### Requirement: A wait or a read of acts names one target

`boom wait` SHALL take a version, `--origin` or `--correlation`, and `boom acts` `--origin` or `--correlation`: one, and no other. Boom SHALL refuse none or two, naming what it takes, and an id that is not 1 to 128 characters.

#### Scenario: Two targets

- **WHEN** `boom acts --origin elaboration:boom/the-talk --correlation run-a` runs, and `boom wait <name>@<version> --correlation run-a`
- **THEN** each exits 2 and names what the command takes

#### Scenario: No target

- **WHEN** `boom acts` runs with neither
- **THEN** boom exits 2 and names `--origin` and `--correlation`
