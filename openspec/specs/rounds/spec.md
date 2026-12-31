# rounds Specification

## Purpose
When a person's round on a proposed version, or on each version of one
origin, ends, and what ended it: an accept, a send back with the open
notes, or a drop. `boom wait` gives that end to the tool that runs the
work, `boom acts` gives it each act on an origin's versions after its
position, and Boom alone judges its log
(`a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop`,
`boom-wait-returns-when-the-persons-round-ends@c621cf291eae`,
`boom-acts-gives-each-act-on-an-origins-versions-after-a-readers-position`).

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

### Requirement: A round of an elaboration ends once each version is answered

Where a person answers the versions of one correlation id one at a time, each answer SHALL count at once, and `boom wait --correlation <id>` SHALL wait until none of them waits. The round SHALL then read as sent back where one act sends back, and SHALL give the notes that the send backs name and no other.

#### Scenario: Four accepted and one sent back

- **WHEN** ada accepts four of five versions of one id, writes a note on the fifth and sends it back, and `boom wait --correlation <id> --json` runs before and after the send back
- **THEN** boom exits 5 before it and 3 after it, and the acts give the one note alone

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
- **THEN** each exits 3, and gives the one act, with the version of its own origin alone in `versions` and the note on its own claim alone in `notes`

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

boom wait SHALL print each act of the round with its entry, its person, its time, its reason and the versions it closed, and after a send back each note that it names on a claim of those versions, with its version, its paragraph and its words. `--json` SHALL give one object, `boom-wait/1`, with `version` or `origin`, `ended`, and `acts`, each with `act`, `entry`, `person`, `at`, `reason`, `versions` and `notes`.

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

### Requirement: boom acts gives each act on an origin's versions after a reader's position

`boom acts --origin <origin> --after <entry>` SHALL give each act after that entry that closed a version of the origin, the oldest first, each version of the origin that waits, and `head`, the number of the last settled entry that the tables hold. It SHALL give no act after `head`. `--after` SHALL default to 0. It SHALL append nothing and wait for nothing.

#### Scenario: One version of three sent back

- **WHEN** three versions of an origin wait, ada sends one back, and `boom acts --origin <origin> --json` runs
- **THEN** boom exits 0, `acts` gives the send back, and `waits` names the two other versions

#### Scenario: A reader at a position

- **WHEN** three acts closed versions of an origin, in entries 6, 9 and 12, and `boom acts --origin <origin> --after 6 --json` runs
- **THEN** `acts` gives the acts of entries 9 and 12, in that order

#### Scenario: An origin that no version names

- **WHEN** `boom acts --origin elaboration:boom/the-talk --json` runs, and no version names that origin
- **THEN** boom exits 0, and `acts` and `waits` are empty

### Requirement: What boom acts counts as an act

An act that `boom acts` gives SHALL be an accept, a send back, a drop, a reject, a withdrawal, or a newer draft of another origin that takes a version's place. A newer draft of the same origin SHALL close nothing.

#### Scenario: A newer draft of the same origin

- **WHEN** an agent proposes a draft of an origin and then a newer draft of it from the same origin, and `boom acts --origin <origin> --json` runs
- **THEN** `acts` is empty, and `waits` names the newer draft alone

#### Scenario: A withdrawal by the author

- **WHEN** the agent that proposed a version of an origin withdraws it, and `boom acts --origin <origin> --json` runs
- **THEN** `acts` gives one act, `withdrawn`, with its reason and with `person` null

### Requirement: boom acts gives the form of each act

With `--json`, `boom acts` SHALL give one object, `boom-acts/1`, with `origin`, `after`, `head`, `stopped`, `acts` and `waits`. Each act SHALL have the form that `boom wait` gives it. It SHALL name the origin's versions alone, and give the notes on their claims alone, a note on an older draft among them. `waits` SHALL give each version that waits as `<name>@<version>`, in the order proposed.

#### Scenario: One act over two origins

- **WHEN** ada sends back a version of each of two origins in one entry, with a note on each, and `boom acts --origin` runs on each origin with `--json`
- **THEN** each answer gives that entry's act, with its own origin's version and the note on it, and nothing of the other origin

#### Scenario: A note on an older draft

- **WHEN** an agent proposes a draft of an origin, a newer draft of the same origin amends it, ada writes a note on the first draft, and ada sends the newer draft back
- **THEN** the act names the newer draft, and gives the note on the older draft

### Requirement: boom acts refuses an input it cannot read

Boom SHALL refuse `boom acts`, and append nothing, where `--after` is not a whole number, or is after `head`, and where the origin has another form than `elaboration:<repository>/<name>` or `git:<repository>@<commit>:<path>`.

#### Scenario: A position after the log

- **WHEN** `boom acts --origin <origin> --after 24` runs, and the log ends at entry 1
- **THEN** boom exits 2 and says that the log ends at entry 1

#### Scenario: A position after the last settled entry

- **WHEN** entry 8 waits for the cloud, and `boom acts --origin <origin> --after 8` runs
- **THEN** boom exits 2 and says that the last settled entry is 7

#### Scenario: An origin of another form

- **WHEN** `boom acts --origin the-talk` runs
- **THEN** boom exits 2, and names the two forms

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
