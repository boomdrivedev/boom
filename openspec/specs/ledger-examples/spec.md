# ledger-examples Specification

## Purpose
The example ledgers that Boom publishes for each reader of its store: a ledger's events in order, the rows of each table that boom makes from them, and the batches that wait on a person, each replayed by boom's own tests.

## Requirements

### Requirement: Boom publishes its examples beside its schema

Boom SHALL publish its examples in `examples/` of its repository, one file `<name>.json` for each example, its name in kebab case. Each file SHALL hold one JSON object with `description`, the example in one sentence; `accepter`, the person whose accept its batches are judged as; and `events`, `tables`, `waiting`, `closed`, `pages`, `unsent`, `sends`, `book`, `levels` and `acts`.

#### Scenario: The examples' folder

- **WHEN** boom's tests read `examples/`
- **THEN** it holds one example at least, each entry is a file `<name>.json` whose name is kebab case, and each file holds `description`, `accepter`, `events`, `tables`, `waiting`, `closed`, `pages`, `unsent`, `sends`, `book`, `levels` and `acts`

### Requirement: An example's events are a log's, in order

An example's `events` SHALL list a ledger's events in the order of its log, each as the log holds it: its `number`, from 1, its `parent`, the number before it, its `name`, the `client` and `session` that wrote it, and its `args`. Each event SHALL hold to its file of boom's store schema, and its signed part to the definition of its event's entry.

#### Scenario: The events of each example

- **WHEN** boom's tests read each example's `events`
- **THEN** their numbers run from 1 with no gap, each `parent` is the number before it, each event holds to its schema, and each signed part holds to its entry's definition

### Requirement: An example's tables are what boom makes of its events

An example's `tables` SHALL name each table of boom's store and give its rows after the example's events, in the order of the table's primary key, each row an object of the table's columns with the value that the table holds, text, an integer or null. A table with no row SHALL be named with no row.

#### Scenario: An example replayed

- **WHEN** boom's test brings an example's events into a new store as the sync brings another copy's events, each at its number with its client and its session
- **THEN** the rows of each of the store's tables are the example's rows of that table

#### Scenario: A row that boom does not make

- **WHEN** an example gives, in the table `claims`, a row whose `standing` names a version that boom's materializers do not make stand
- **THEN** the test fails, naming the example, the table `claims` and the row

### Requirement: An example's batches are the batches that wait after its events

An example's `waiting` SHALL list the batches that wait on a person after its events, the oldest first, each judged as the accept of its `accepter` would be, and each as `boom accept --waiting --json` gives a batch, without the batch's command, which names a machine's key.

#### Scenario: The batches of an example replayed

- **WHEN** boom's test replays an example
- **THEN** the batches that wait on a person, each judged as the accept of the example's `accepter`, are the example's `waiting`, in its order

### Requirement: The examples hold each event, rule set, table and shape of batch

Together, Boom's examples SHALL hold each event that boom reads, an entry of each rule set from 0 to the newest, an entry that counts for nothing, a row of each table of the store, a batch of each shape, an elaboration, a narrative, a revision and a ruling, with a batch whose accept Boom refuses, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, a send back that names a note and a drop, and a send and a note not yet sent.

#### Scenario: What the examples hold

- **WHEN** boom's tests read every example
- **THEN** they find each event that boom reads, an entry of each rule set from 0 to 16, an entry that counts for nothing, a row of each table, a batch of each shape, with a refused batch, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, a send back that names a note and a drop, and a send and a note not yet sent

#### Scenario: A table that no example fills

- **WHEN** the check of what the examples hold reads every example with the rows of the table `notes` taken out
- **THEN** it fails, naming the table `notes`

#### Scenario: A shape that no example closes

- **WHEN** the check of what the examples hold reads every example with each closed batch of the shape `revision` taken out
- **THEN** it fails, naming a closed batch of the shape `revision`

#### Scenario: A round that no example sends back

- **WHEN** the check of what the examples hold reads every example with each reject that says `send_back` taken out
- **THEN** it fails, naming a send back that names a note

#### Scenario: A note not yet sent that no example holds

- **WHEN** the check of what the examples hold reads every example with each `unsent` emptied
- **THEN** it fails, naming a note not yet sent

#### Scenario: An event that no example holds

- **WHEN** the check of what the examples hold reads every example with each `v2.Rejected` event taken out
- **THEN** it fails, naming the event `v2.Rejected`

### Requirement: An example's closed batches are the batches that its accepts and rejects closed

An example's `closed` SHALL list each batch that a person's accept or reject among its events closed, the oldest first, each in the form in which boom's judge gives a closed batch.

#### Scenario: The closed batches of an example replayed

- **WHEN** boom's test replays an example
- **THEN** the batches that each accept or reject closed are the example's `closed`, in its order

### Requirement: An example's pages are the pages of its narratives

An example's `pages` SHALL give the page of each version of a narrative that its tables hold, and of each version of another claim that a note is on, the version that the log proposed first before the others, each in the form in which boom's judge gives a page, with the image address `blob:sha256-`, so that each image's address on a page is the one that its body names. An example with no narrative and no note SHALL give no page.

#### Scenario: The pages of an example replayed

- **WHEN** boom's test replays an example
- **THEN** the judge's page of each version of a narrative that the store holds, and of each version of another claim that a note is on, with the image address `blob:sha256-`, is the example's `pages`, in its order

#### Scenario: The page of an invariant that a note is on

- **WHEN** boom's tests read the example `sends`
- **THEN** its `pages` gives the page of the version of `status-read-from-events` that its note is on, with the note at paragraph 0

### Requirement: The examples hold a page of each part

Together, the pages of Boom's examples SHALL hold a paragraph of each kind, `heading`, `text`, `image`, `code`, `quote`, `table`, `html` and `item`, a diagram, an image, a claim after its paragraph and a claim that no paragraph names.

#### Scenario: What the examples' pages hold

- **WHEN** boom's tests read every example
- **THEN** their pages hold a paragraph of each of the eight kinds, a diagram, an image, a claim after its paragraph and a claim that no paragraph names

#### Scenario: A kind of paragraph that no page holds

- **WHEN** the check of what the examples hold reads every example with each paragraph of the kind `table` taken out of its pages
- **THEN** it fails, naming a paragraph of the kind `table`

### Requirement: The examples hold a note on any claim

Together, Boom's examples SHALL hold a note on a claim that is not a narrative, a note on a statement, a note that holds selected words, a version of a claim that is not a narrative that answers a note, a batch that waits with a note that its send back names, and a page that gives a note of another version.

#### Scenario: The notes that the examples hold

- **WHEN** boom's tests read every example
- **THEN** they find a note on an invariant's statement that holds selected words, the invariant's next version, which answers it, a batch that waits with a note in its `notes`, and a page with a note in its `others`

#### Scenario: A note on a claim that no example writes

- **WHEN** the check of what the examples hold reads every example with each note on a claim that is not a narrative taken out
- **THEN** it fails, naming a note on a claim that is not a narrative

#### Scenario: Selected words that no example holds

- **WHEN** the check of what the examples hold reads every example with each note that holds selected words taken out
- **THEN** it fails, naming a note that holds selected words

#### Scenario: A waiting batch's note that no example holds

- **WHEN** the check of what the examples hold reads every example with the `notes` of each batch that waits emptied
- **THEN** it fails, naming a batch that waits with a note

#### Scenario: A note of another version that no page holds

- **WHEN** the check of what the examples hold reads every example with the `others` of each page emptied
- **THEN** it fails, naming a page with a note of another version

### Requirement: An example's notes not yet sent and its sends

An example's `unsent` SHALL list the notes of its `accepter` that are not yet sent after its events, in the order written, and its `sends` each counted send among its events, the oldest first, each in the form in which boom's judge gives it.

#### Scenario: The notes not yet sent and the sends of an example replayed

- **WHEN** boom's test replays an example
- **THEN** the notes not yet sent of the example's `accepter` are the example's `unsent`, and the sends after entry 0 are the example's `sends`, each in its order

### Requirement: An example's book is the design book of its tables

An example's `book` SHALL give the design book that its tables hold after its events, in the form in which boom's judge gives a book. An example whose tables hold no outline SHALL give `outline` null.

#### Scenario: The book of an example replayed

- **WHEN** boom's test replays an example
- **THEN** the judge's design book, with no outline named, is the example's `book`

#### Scenario: An example with no outline

- **WHEN** boom's tests read the example `claims`, whose tables hold no outline
- **THEN** its `book` gives `outline` null

### Requirement: The examples hold a person's act signed by a passkey

Together, Boom's examples SHALL hold a person's act of rule set 7 or later, signed by a passkey, that counts.

#### Scenario: A passkey's act among the examples

- **WHEN** boom's tests read every example
- **THEN** they find an entry of rule set 7 or later whose signature is a passkey's, and the act that it signs counts

#### Scenario: A passkey's signature that no example holds

- **WHEN** the check of what the examples hold reads every example with each event whose signature is a passkey's taken out
- **THEN** it fails, naming a person's act signed by a passkey

### Requirement: The examples hold a person who holds several keys

Together, Boom's examples SHALL hold a person's act that counts, signed by a key that an owner added to that person, and a person's act signed by a key after an owner removed it, which counts for nothing.

#### Scenario: Several keys among the examples

- **WHEN** boom's tests read every example
- **THEN** they find a person's act that counts, signed by a key that a counted `key_added` entry before it added, and a person's act after a counted `key_removed` entry, signed by the key that it removed, that counts for nothing

#### Scenario: An added key's act that no example holds

- **WHEN** the check of what the examples hold reads every example with each event signed by a key that a `key_added` entry added taken out
- **THEN** it fails, naming a person's act signed by a key that an owner added

#### Scenario: A removed key's act that no example holds

- **WHEN** the check of what the examples hold reads every example with each event signed by a key after its `key_removed` entry taken out
- **THEN** it fails, naming a person's act signed by a removed key

### Requirement: An example's acts end the round on each batch that waits

An example's `acts` SHALL give, for each batch of its `waiting` in order, the accept of its `accepter` where the batch's `refused` is null, then the send back, with the reason `Not now.` where the batch gives no note, then the drop with the reason `Not now.`, each read up to the last entry that the example's tables hold, at the time of that entry: `asked`, the act as the module's `act` takes it, `signed` and `signed_data` as the judge gives them, and `authors`, the judge's authors of `signed`.

#### Scenario: The acts of an example replayed

- **WHEN** boom's test replays an example and asks the judge for the acts that end the round on each of its batches that wait, and for the authors of each
- **THEN** each act's `asked`, `signed`, `signed_data` and `authors` are the example's `acts`, in its order

#### Scenario: The acts of a refused batch

- **WHEN** boom's tests read the example `narratives`, whose batch of `pricing` gives a `refused` that is not null
- **THEN** its `acts` gives the send back and the drop of that batch, and no accept of it

#### Scenario: An example with no batch that waits

- **WHEN** boom's tests read the example `lineage`, whose `waiting` is empty
- **THEN** its `acts` is empty

### Requirement: The examples hold an act on several batches

Boom's example `several-batches` SHALL hold one accept that closed two batches of one origin and one send back that closed two batches of two origins and names a note on each. After the acts on each batch, its `acts` SHALL give the accept, the send back and the drop of all of its batches that wait, each one signed part whose `asked` names the batches in `batches`.

#### Scenario: An act on several batches among the examples

- **WHEN** boom's tests read the example `several-batches`
- **THEN** its `closed` gives two batches at the number of the accept and two at the number of the send back, and its last three `acts` each name the versions of both batches that wait

#### Scenario: The rounds of the example's origins

- **WHEN** boom's test asks for the round of each of the two origins of `several-batches`
- **THEN** each waits for the one batch that its origin has left

### Requirement: An example's acts move each intent that its state allows

After the acts on its batches, an example's `acts` SHALL give, for each intent of the example's tables in order, the acts of its `accepter` that the intent's state allows: the accept and the reject of a version that waits, and the split of a `proposed` intent into two; the mark done and the cancel of an intent `in_progress`; and the reopen of a `done` one. Each SHALL give `asked`, `signed` and `signed_data`, and no `authors`.

#### Scenario: The acts of an example's intents

- **WHEN** boom's test replays the example `intents` and asks the judge for the acts that each intent's state allows
- **THEN** they are the example's `acts` on an intent, in its order, one at least of each of accept, reject, split, done, reopen and cancel

### Requirement: The examples hold a member's acts as the cloud writes them

Boom's example `cloud-acts` SHALL hold a member's accept, send back that names a note and drop, as `v2.Accepted` and `v2.Rejected` events signed by the member's passkey, which count; an accept as `v2.Accepted` by the version's own author, which counts for nothing; and a batch that waits on its `accepter`'s own proposal, whose acts give `by_author` true.

#### Scenario: A member's acts among the examples

- **WHEN** boom's tests read the example `cloud-acts`
- **THEN** they find a `v2.Accepted` event and two `v2.Rejected` events, one that says `send_back` and names a note and one that says `drop`, each signed by a passkey and counted, and a `v2.Accepted` event of the version's author that counts for nothing

#### Scenario: The acts of an author's own batch

- **WHEN** boom's tests read the example `cloud-acts`, whose `accepter` proposed a ruling that waits
- **THEN** its `acts` gives the send back and the drop of that ruling's batch, and no accept of it, and each gives `authors` with `by_author` true

### Requirement: An example's levels are the levels of its tables

An example's `levels` SHALL give the levels of its tables after its events, each with the claims that bind it, in the form in which boom's judge gives the levels. An example whose tables hold no repository and no context SHALL give the whole system alone.

#### Scenario: The levels of an example replayed

- **WHEN** boom's test replays an example
- **THEN** the judge's levels are the example's `levels`

#### Scenario: Levels that boom does not make

- **WHEN** boom's test compares a replay with a copy of the example `claims-by-level` whose `levels` gives a claim at a level that the judge does not place it at
- **THEN** the comparison fails, naming the example and `levels`

#### Scenario: An example with no repository

- **WHEN** boom's tests read the example `passkeys`, whose tables hold no repository and no context
- **THEN** its `levels` gives one level, `system`

### Requirement: The examples hold each placing of a claim

Together, the levels of Boom's examples SHALL hold the whole system, a repository and a context, each with a claim; a context of two repositories; a claim of each kind that a level gives, invariant, decision, assumption and term; a claim at two levels; a proposed version; a claim that a narrative includes; and a claim with an open note.

#### Scenario: What the examples' levels hold

- **WHEN** boom's tests read every example
- **THEN** their levels hold the whole system, a repository and a context, each with a claim, a context of two repositories, an invariant, a decision, an assumption and a term, a claim at two levels, a proposed version, a claim that a narrative includes and a claim with an open note

#### Scenario: A context's level that no example holds

- **WHEN** the check of what the examples hold reads every example with each level of a context taken out of its `levels`
- **THEN** it fails, naming a context with a claim

#### Scenario: A claim at two levels that no example holds

- **WHEN** the check of what the examples hold reads every example with each claim kept at the first level that gives it alone
- **THEN** it fails, naming a claim at two levels

### Requirement: An example holds what a yes starts

Boom's example `starts` SHALL hold a person's accepts of two intents by one yes, each a `v7.IntentAnswered` event that counts and whose signed part holds the same `starts`, and an intent that waits, whose accept among the example's `acts` holds `starts`.

#### Scenario: What a yes starts among the examples

- **WHEN** boom's tests read the example `starts`
- **THEN** the `starts` of both accepts is the digest of one elaboration that covers both intents

### Requirement: The examples hold each state of an intent

Together, Boom's examples SHALL hold an intent in each state, `proposed`, `in_progress`, `done`, `canceled`, `rejected` and `split`, a person's own first version, an agent's version that a newer version supersedes, a reopen, a claim's version that names two intents, and an act on an intent that counts for nothing.

#### Scenario: Intents among the examples

- **WHEN** boom's tests read every example
- **THEN** they find a row of `intents` in each of the six states, a `v6.IntentReopened` event that counts, an `intent_versions` row with the status `superseded`, a `claim_intents` row at position 1, and an entry of an intent that counts for nothing

#### Scenario: A state that no example holds

- **WHEN** the check of what the examples hold reads every example with each row of `intents` in the state `split` taken out
- **THEN** it fails, naming the state `split`

#### Scenario: An intent's event that no example holds

- **WHEN** the check of what the examples hold reads every example with each `v6.IntentCanceled` event taken out
- **THEN** it fails, naming the event `v6.IntentCanceled`

### Requirement: An example's tables stop before an entry that boom cannot judge

Boom's examples SHALL hold an example `stopped`, whose events hold one that boom does not read with an entry before it and an entry after it. Its tables, its batches and each other part SHALL be those of the events before the stop. An example `stopped-by-rule-set` SHALL hold the same of an entry of a rule set that boom does not know, in an event that boom reads. No other example SHALL hold an event that stops the tables.

#### Scenario: The example that stops

- **WHEN** boom's test and the WebAssembly test each replay the example `stopped`
- **THEN** each gives the example's rows of each table, its `tree` ends at the entry before the event that boom does not read, and `judgments` has no row for that event or a later one

#### Scenario: The example that a rule set stops

- **WHEN** boom's test and the WebAssembly test each replay the example `stopped-by-rule-set`, whose entry 3 is of rule set 99
- **THEN** each gives the example's rows of each table, its `tree` ends at entry 2, and `judgments` has no row for entry 3 or a later one

#### Scenario: No other example stops

- **WHEN** boom's tests read each example but `stopped` and `stopped-by-rule-set`
- **THEN** boom reads each of its events and knows the rule set of each of its entries

### Requirement: The examples hold a relationship of each form

Together, Boom's examples SHALL hold an accepted relationship of two equals, an accepted one with an upstream and a downstream side, two upstream roles and a term that crosses, one that waits with a note on it, one whose context is out of date, two of the same two contexts with a term each, and one that counts for nothing since its term crosses already. Both builds of the judge SHALL make each example's tables and pages from its events.

#### Scenario: Relationships among the examples

- **WHEN** boom's tests read every example
- **THEN** they find each of these

#### Scenario: A form that no example holds

- **WHEN** the check of what the examples hold reads every example with each relationship of two equals taken out
- **THEN** it fails, naming a relationship of two equals

#### Scenario: The relationships by the WebAssembly judge

- **WHEN** the WebAssembly test replays the example `relationships`
- **THEN** the module makes the example's tables, and gives its `waiting` and its `pages`, with the `line` of the relationship that a note is on

### Requirement: The examples hold each part of the map

Together, the tables of Boom's examples SHALL hold a repository with a count of each kind, a context of the map with two repositories and one with a count of invariants, of decisions and of assumptions, a relationship with an upstream side and one of two equals, a claim behind a relationship that a narrative includes and one that none includes, a term that crosses, and a narrative that crosses a context and one that crosses a relationship.

#### Scenario: What the examples' maps hold

- **WHEN** boom's tests read every example
- **THEN** they find each of these

#### Scenario: A part of the map that no example holds

- **WHEN** the check of what the examples hold reads every example with each row of `map_relationships` whose `equals` is 1 taken out
- **THEN** it fails, naming a relationship of the map between two equals

#### Scenario: The map of an example replayed

- **WHEN** boom's test replays the example `context-map`
- **THEN** the rows of the six tables of the map are the example's

### Requirement: The examples hold a term of a context

Together, Boom's examples SHALL hold an accepted term that binds a context, one word with a term of a repository and a term of a context, an accepted move of a term from a repository to a context with the version that it took out of force, a move that waits, a term that binds two contexts, which counts for nothing, and a context of the map whose row counts a term.

#### Scenario: What the examples hold of terms of contexts

- **WHEN** boom's tests read every example
- **THEN** they find each of these

#### Scenario: A term of a context that no example holds

- **WHEN** the check of what the examples hold reads every example with each accepted term of a context taken out
- **THEN** it fails, naming a term that binds a context

#### Scenario: The module on a term of a context

- **WHEN** the WebAssembly module replays that example
- **THEN** its tables, its batches that wait, its pages and its levels are the example's

### Requirement: The examples hold notes of both forms

Together, Boom's examples SHALL hold a person's note that the person's key signed and that counts, a person's note with no signature that counts, a counted send back that names a note with no signature, and a signed note of rule set 12 that counts for nothing.

#### Scenario: The notes among the examples

- **WHEN** boom's tests read every example
- **THEN** they find a counted `noted` entry with a signature, a counted `noted` entry of rule set 11 with none, and a counted `rejected` entry that says `send_back` and names a note whose entry has none

#### Scenario: A signed note of rule set 12

- **WHEN** boom's tests read the example `relationships`
- **THEN** its signed note of rule set 12 counts for nothing, its note of rule set 13 with no signature counts, and the accept that names the signed note as its person's last signed act counts

### Requirement: Boom makes a made-up log of any length

Boom SHALL give, beside its examples, a command that writes a made-up log of a given number of entries, one event on each line in the form of an example's `events`. Each person's act SHALL be signed with a key made for the log. The log SHALL hold repositories, contexts, relationships, invariants, decisions, terms, narratives with bodies and includes, an outline, notes, answers, accepts, rejects and withdrawals, and SHALL name no real person, repository or drive.

#### Scenario: A log that counts

- **WHEN** boom's test makes a log of 500 entries and folds it
- **THEN** the log holds 500 events, every entry counts, the log holds each kind of claim and each act named above, and each table of the book's pages holds a row

#### Scenario: The same log twice

- **WHEN** boom's test makes a log of 200 entries twice
- **THEN** both are the same, byte for byte

### Requirement: The examples hold an outline with a layout

Boom's examples SHALL hold an example, `layouts`, with an accepted outline whose text names a template for the drive and one for a repository, a page under a heading, one under none, one whose heading its level lacks and one that the outline does not hold, an outline of rule set 13 whose body is any text, and an outline whose text names an unregistered repository, which counts for nothing.

#### Scenario: The rows of the example

- **WHEN** boom's tests read the example `layouts`
- **THEN** its tables hold rows of `book_headings`, and its `book` gives narratives with `heading` and one with `lacks`

### Requirement: The examples hold versions with a correlation id

Boom's examples SHALL hold an example, `correlation-ids`, with two versions of one correlation id that two agents proposed, one of them with an intent, a version of another id, a relationship with an id, a version with none, a version whose id counts for nothing, a note on a version of an id, an elaboration's batch that waits and one that an act closed.

#### Scenario: The versions of the example

- **WHEN** boom's tests read the example `correlation-ids`
- **THEN** they find a counted `v7.Proposed` with an intent and an id, a second version of the same id by another agent, a version of another id, a counted `v8.Proposed` of a relationship with an id, a version with none, an entry of rule set 13 with an id that counts for nothing, and a batch of the shape `elaboration` in `waiting` and in `closed`

#### Scenario: An id that no example holds

- **WHEN** the check of what the examples hold reads every example with each `correlation` of a counted entry taken out
- **THEN** it fails, naming a version with a correlation id

### Requirement: The examples hold a context's tiers

Together, Boom's examples SHALL hold an accepted context that gives both tiers, a context that gives one, a context that gives neither, a version of a context that waits and gives a path a lighter tier, with its page, and a proposal that gives a tier and counts for nothing.

#### Scenario: Tiers among the examples

- **WHEN** boom's tests read every example
- **THEN** they find an accepted context with both tiers, a context with one, a context with neither, a page whose `lighter` is not empty, and an uncounted `v8.Proposed` whose claim gives a tier

#### Scenario: A lighter tier that no example holds

- **WHEN** the check of what the examples hold reads every example with each page's `lighter` emptied
- **THEN** it fails, naming a page that gives a lighter tier

### Requirement: The examples hold an accept that retires several claims

Together, Boom's examples SHALL hold a version that supersedes claims of two kinds or more and waits, an accept that counts and takes several claims out of force, an accept that counts for nothing since one of the claims that its version supersedes moved on, and a version that supersedes one claim in the form of an older rule set.

#### Scenario: Supersessions among the examples

- **WHEN** boom's tests read every example
- **THEN** they find a batch that waits whose `leaves_force` names an invariant and a decision, a counted accept after which three claims of one version's list are `superseded`, an uncounted accept whose judgment names the claim that moved on, and a counted `v1.Proposed` whose `supersedes` is one object

#### Scenario: A list that no example holds

- **WHEN** the check of what the examples hold reads every example with each `leaves_force` emptied
- **THEN** it fails, naming a batch that takes claims out of force

### Requirement: The examples hold a deprecation

Together, Boom's examples SHALL hold a deprecation that counts and takes two claims out of force, one of which a narrative includes, and a deprecation that counts for nothing.

#### Scenario: Deprecations among the examples

- **WHEN** boom's tests read every example
- **THEN** they find a counted `v8.Deprecated` whose two versions are `deprecated` and keep their accept, and an uncounted one whose versions are not
