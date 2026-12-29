# rounds Specification

## Purpose
When a person's round on a proposed version, or on each version of one
origin, ends, and what ended it: an accept, a send back with the open
notes, or a drop. `boom wait` gives that end to the tool that runs the
work, and Boom alone judges its log
(`a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop`,
`boom-wait-returns-when-the-persons-round-ends`).

## Requirements

### Requirement: boom wait waits on one version

`boom wait <name>@<version>` SHALL read the store until the person's round on that version ends, and SHALL then answer and exit. Where a newer draft supersedes the version, it SHALL wait on the newest draft of its line. Where the round has ended before it runs, it SHALL answer at once. Boom SHALL refuse a version that the store does not hold.

#### Scenario: A version accepted already

- **WHEN** ada accepted `money-has-currency@<v>`, and `boom wait money-has-currency@<v> --json` runs
- **THEN** boom exits 0 at once, and its answer gives one act, `accepted`, by ada, that names `money-has-currency@<v>`

#### Scenario: The person accepts while boom wait waits

- **WHEN** `boom wait money-has-currency@<v>` runs while the version is proposed, and ada then accepts it
- **THEN** boom wait exits 0 and gives ada's accept

#### Scenario: A newer draft

- **WHEN** `money-has-currency@<v2>` amends the draft `money-has-currency@<v1>`, ada rejects `<v2>` with `--drop`, and `boom wait money-has-currency@<v1>` runs
- **THEN** boom exits 4, and gives the drop of `money-has-currency@<v2>`

#### Scenario: A version that the store does not hold

- **WHEN** `boom wait money-has-currency@000000000000` runs, and the store holds no such version
- **THEN** boom exits 2 and says that the claim has no version `000000000000`

### Requirement: boom wait waits on each version of an origin

`boom wait --origin <origin>` SHALL wait on each version whose origin is `<origin>`, `elaboration:<repository>/<name>` or `git:<repository>@<commit>:<path>`. A round of an origin SHALL start when one of its versions is proposed while none waits, and SHALL end when none waits. Boom SHALL give the last round that ended, and SHALL wait while one waits or while no version names the origin. Boom SHALL refuse an origin of another form.

#### Scenario: Two batches of one origin

- **WHEN** a narrative and a ruling name `--origin elaboration:boom/the-round`, ada accepts the ruling, and `boom wait --origin elaboration:boom/the-round --timeout 1s` runs
- **THEN** boom exits 5, since the narrative waits

#### Scenario: The round ends on its last version

- **WHEN** ada then sends the narrative back, and `boom wait --origin elaboration:boom/the-round --json` runs
- **THEN** boom exits 3, and gives two acts in the order of the log: the accept of the ruling and the send back of the narrative

#### Scenario: The next round

- **WHEN** the narrative's next version names the same origin and answers each note, ada accepts it, and `boom wait --origin elaboration:boom/the-round --json` runs
- **THEN** boom exits 0, and gives one act, the accept of the next version

#### Scenario: One act on two batches of one origin

- **WHEN** a narrative and a ruling name one origin, ada accepts both in one entry, and `boom wait --origin` runs on it with `--json`
- **THEN** boom exits 0, and gives one act, which names both versions in the order proposed

#### Scenario: One act on two batches of two origins

- **WHEN** a narrative and a ruling name two origins, each with a note on it, ada sends both back in one entry, and `boom wait --origin` runs on each origin with `--json`
- **THEN** each exits 3, and gives the one act, with the version of its own origin alone in `versions` and each note that the act names in `notes`, each with its claim

#### Scenario: An origin of another form

- **WHEN** `boom wait --origin the-round` runs
- **THEN** boom exits 2 and names the forms of an origin that it waits on

### Requirement: What ends a round

A round's end SHALL be `sent_back` where an act of the round sends back, else `accepted` where one accepts, else `dropped`. An act SHALL be `accepted`, `sent_back`, `dropped`, `rejected` (a reject that says neither), `withdrawn`, or `superseded` (a newer draft of another origin). boom wait SHALL exit 0 on `accepted`, 3 on `sent_back` and 4 on `dropped`.

#### Scenario: A send back

- **WHEN** ada sends back `boom-end-to-end@<v>`, and `boom wait boom-end-to-end@<v>` runs
- **THEN** boom exits 3

#### Scenario: A drop

- **WHEN** ada drops `boom-end-to-end@<v>`, and `boom wait boom-end-to-end@<v>` runs
- **THEN** boom exits 4

#### Scenario: A withdrawal

- **WHEN** the agent that proposed `boom-end-to-end@<v>` withdraws it, and `boom wait boom-end-to-end@<v> --json` runs
- **THEN** boom exits 4, and gives one act, `withdrawn`, with its reason

#### Scenario: A reject that says neither

- **WHEN** ada rejects `boom-end-to-end@<v>` with `--reason "stray"` alone, and `boom wait boom-end-to-end@<v> --json` runs
- **THEN** boom exits 4, gives `ended` `dropped`, and gives one act, `rejected`, with the reason `stray`

#### Scenario: An accept and a drop of one origin

- **WHEN** ada accepts one version of an origin and drops the other, and `boom wait --origin` runs on it
- **THEN** boom exits 0, and gives `ended` `accepted` with the two acts

### Requirement: boom wait gives each act and each note

boom wait SHALL print each act of the round with its entry, its person, its time, its reason and the versions it closed, and after a send back each note that it names, with its version, its paragraph and its words. `--json` SHALL give one object, `boom-wait/1`, with `version` or `origin`, `ended`, and `acts`, each with `act`, `entry`, `person`, `at`, `reason`, `versions` and `notes`.

#### Scenario: A send back with two notes

- **WHEN** chuck wrote notes on paragraphs 2 and 3 of `boom-end-to-end@<v>`, sends it back, and `boom wait boom-end-to-end@<v> --json` runs
- **THEN** boom exits 3. The answer's `format` is `boom-wait/1`, `ended` is `sent_back`, and its one act is `sent_back` by chuck, with `versions` `["boom-end-to-end@<v>"]` and `notes` the two notes, each with its name, its claim, its version, its paragraph and its words

#### Scenario: The words of a send back

- **WHEN** the same `boom wait` runs with no `--json`
- **THEN** standard output names the send back, chuck and its entry, then each note with its paragraph and its words

### Requirement: boom wait ends at its timeout

With `--timeout <time>`, a number of seconds, minutes or hours, as `30s`, `9m` or `1h`, boom wait SHALL exit 5 when the time ends while the round goes on, and SHALL give each version that waits. With no `--timeout`, it SHALL wait until the round ends. Boom SHALL refuse a time of another form.

#### Scenario: The time ends

- **WHEN** `boom-end-to-end@<v>` is proposed, and `boom wait boom-end-to-end@<v> --timeout 1s --json` runs
- **THEN** boom exits 5 after one second, and gives `ended` null, `acts` empty and `waiting` `["boom-end-to-end@<v>"]`

#### Scenario: A time of another form

- **WHEN** `boom wait boom-end-to-end@<v> --timeout soon` runs
- **THEN** boom exits 2 and says that a timeout is a number with `s`, `m` or `h`

### Requirement: boom wait writes nothing and holds the store only to read

boom wait SHALL append nothing and start no `boom host`. It SHALL hold the drive's store only while it reads, so that another command writes while it waits. A read that cannot run, after its first, SHALL be tried again at the next read. A reader SHALL tell a send back from a run that cannot run by the answer's format, `boom-wait/1` or `boom-not-run/1`.

#### Scenario: An accept while boom wait waits with no boom host

- **WHEN** no `boom host` runs, `boom wait money-has-currency@<v>` waits, and ada runs `boom accept money-has-currency@<v>`
- **THEN** the accept exits 0, boom wait then exits 0, and the log holds the accept and no entry of boom wait

#### Scenario: No store

- **WHEN** `boom wait money-has-currency@<v> --json` runs where the drive's store holds no event
- **THEN** boom exits 3, and its answer's `format` is `boom-not-run/1`

### Requirement: boom wait gives each note's claim and selected words

Each note that `boom wait` gives SHALL name its claim, of any kind, and SHALL give its selected words: with `--json`, `selected`, with `words`, `before` and `after`, or null; in words, a line under the note that gives the selected words between the words before and after them.

#### Scenario: A send back of an invariant with a note on selected words

- **WHEN** chuck wrote a note on paragraph 0 of `status-read-from-events@<v>` with `--selected "status"`, sends the version back, and `boom wait status-read-from-events@<v> --json` runs
- **THEN** boom exits 3, and the act's one note gives `claim` `status-read-from-events`, `paragraph` 0 and `selected` with `words` `status`

#### Scenario: A note with no selected words

- **WHEN** chuck wrote a note on paragraph 3 of a narrative's version with no `--selected`, sends the version back, and `boom wait <name>@<version> --json` runs
- **THEN** the act's one note gives `selected` null

### Requirement: boom wait does not wait past a stop

Where the store's tables stopped before an event that boom does not read, and the round has not ended in the tables, `boom wait` SHALL exit 3 and name that event, since the act that ends the round may come after it. Where the round ended before the stop, `boom wait` SHALL give its act as it does on any store.

#### Scenario: The store stops while boom wait waits

- **WHEN** `boom wait` waits on a version, and the sync brings a `v6.IntentAnswered` event
- **THEN** it exits 3, naming the entry and `v6.IntentAnswered`

#### Scenario: A round that ended before the stop

- **WHEN** a person accepted a version, a `v6.IntentAnswered` event came after it, and `boom wait` runs on that version
- **THEN** it exits 0 and gives the accept
