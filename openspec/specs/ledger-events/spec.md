# ledger-events Specification

## Purpose
The events of boom's store for a drive: one event for each act, what an
event holds so that a signature still verifies, the blobs it carries,
the schema that names each event's permission, and the Rust that weir
writes from that schema.

## Requirements

### Requirement: An event holds the signed part as written

An event's arguments SHALL hold `signed`, the entry's signed part as one string, exactly as boom wrote it, and `signature`, the entry's signature or null. Boom SHALL verify a signature over the bytes of `signed` as the event holds them.

#### Scenario: The signed part read back byte for byte

- **WHEN** a person accepts a version, and `boom log --json` runs
- **THEN** the entry's `signed` is the string that the person's key signed, byte for byte, and its signature verifies over it

### Requirement: An event names no place in the log

No argument SHALL hold the entry's own number, or name the event before it as the one before it, as a chain would. An entry SHALL name another event only by what is fixed when the entry is written: a link and `signers_last_act` by the act hash of the entry that they name, and `read_up_to` by the number of an event that the store had fixed and the tree head there, as persons-acts gives them.

#### Scenario: No place in the log

- **WHEN** boom commits a proposal, and then a person accepts it
- **THEN** no argument of either event holds the entry's own number or the act hash of the entry before it, and the accept names another event only by its `read_up_to`, the act hash it accepts and its `signers_last_act`

### Requirement: An event carries each blob that its entry names first

An event's argument `blobs` SHALL hold each blob that its entry names and that no event before it carries: the blob's fingerprint, the SHA-256 of its bytes, and its bytes in base64. Each blob SHALL be carried once in the store. An entry that names a blob that neither its event nor an event before it carries, or whose blob's bytes do not hash to its fingerprint, SHALL count for nothing.

#### Scenario: One body, two versions

- **WHEN** two versions of a claim are proposed with the same body file
- **THEN** the event of the first proposal carries the body's blob, and the event of the second carries no blob

#### Scenario: A blob that does not hash

- **WHEN** the store's log holds a `v1.Proposed` event whose blob's bytes do not hash to the fingerprint it gives
- **THEN** the entry counts for nothing, and `boom log --json` names the fingerprint

### Requirement: Each event is checked against its schema

Boom SHALL check each event against its file of boom's store schema, as JSON Schema gives it, before it commits the event, alone or through `boom host`, and SHALL refuse one that does not hold to it. Before it judges an event that it reads, boom SHALL check the event without each property that the file does not name, at any depth, and an event that does not hold then SHALL count for nothing. Boom SHALL name where the event fails and the keyword that refused it.

#### Scenario: An argument the schema does not hold

- **WHEN** the store's log holds a `v1.Withdrawn` event with an argument that its schema does not name
- **THEN** the entry counts, the version that it names is `withdrawn`, and `boom verify` exits 0

#### Scenario: A property of a blob that the schema does not hold

- **WHEN** the store's log holds a `v1.Proposed` event whose one blob holds, beside its fingerprint and its bytes, a property that its schema does not name
- **THEN** the entry counts, and `boom show` gives the body

#### Scenario: An argument the schema does not hold at a commit

- **WHEN** boom is to commit a `v1.Withdrawn` event with an argument that its schema does not name
- **THEN** it refuses, naming `v1.Withdrawn`, and the store does not change

#### Scenario: An event refused at a commit

- **WHEN** boom is to commit an event whose `signed` is empty, alone or through `boom host`
- **THEN** it refuses, naming `/signed` and the keyword `minLength`, and the store does not change

#### Scenario: A pattern that an event breaks

- **WHEN** another program commits to the store a `v1.Withdrawn` event whose blob's fingerprint is not 64 lowercase hexadecimal characters
- **THEN** the entry counts for nothing, and `boom log --json` names the place of the fingerprint and the keyword `pattern`

### Requirement: The schema names each event and its permission

The schema of boom's store SHALL be `stores/boom/` of the pinned set: closed JSON Schema, draft 2020-12, one folder for each version. Each folder SHALL hold a file `<Name>.schema.json` for each of its events, whose root names its permission in `x-permission`, and one `shared.schema.json` of their shared definitions.

#### Scenario: The schema read by weir

- **WHEN** weir's reader of a store's schema reads the pinned set's `stores/boom/`
- **THEN** it takes the schema with no finding, and gives `v2.Accepted` and `v2.Rejected` the permission `boomdrive.record.accept`, and each other event the permission `boomdrive.host.report`

#### Scenario: The events of each version

- **WHEN** boom's tests read each version's folder of the pinned set
- **THEN** each event's file is a name of the generated Rust, each name of the Rust has its file, and each example of each event reads through its Rust and writes back as it was

### Requirement: The Rust is what weir writes from the schema

The Rust of boom's events SHALL be what `weir schema gen` writes from `stores/boom/` of the pinned set, each version of it, at the revision of weir that boom's workspace names. A test SHALL fail where the Rust in the tree differs from what weir writes.

#### Scenario: The Rust held to the schema

- **WHEN** boom's tests run
- **THEN** the test of the generated Rust passes, and it fails where the pinned set changes and the Rust does not

### Requirement: An event fits one push of the sync

Boom SHALL refuse to commit an event, alone or through `boom host`, whose arguments, written as JSON, are more than 883 616 bytes: the 900 000 bytes that LiveStore's sync to Boomdrive Cloud takes in one push, less 16 KiB for the envelope of the push. Boom SHALL name the event's size and the limit, and the store SHALL NOT change.

#### Scenario: Three images that do not fit one event

- **WHEN** an agent proposes a narrative whose body names three PNG images of 400 000 bytes each
- **THEN** boom exits 2, names the size of the event and the limit of 883 616 bytes, and boom appends nothing

#### Scenario: An image of less than 1 MiB that does not fit

- **WHEN** an agent proposes a narrative whose body names one PNG of 700 000 bytes, which is more than 883 616 bytes in base64
- **THEN** boom exits 2, names the size of the event and the limit, and boom appends nothing

#### Scenario: An image that fits

- **WHEN** an agent proposes a narrative whose body names one PNG of 600 000 bytes
- **THEN** boom exits 0, and the event of the proposal carries the image

#### Scenario: An event too large through boom host

- **WHEN** boom is to commit through `boom host` an event whose arguments, written as JSON, are 883 617 bytes
- **THEN** `boom host` refuses it, names its size and the limit, and the store does not change

### Requirement: The schema describes each entry's signed part

The pinned set's schema of boom's store SHALL define the signed part of each event's entry in the `shared.schema.json` of the event's version, named for its event in snake case with `_entry`: `proposed_entry` for `v1.Proposed`, `key_added_entry` for `v2.KeyAdded`. Each event's file SHALL name its entry's definition in its description, and its `signed` SHALL stay one string.

#### Scenario: The definition of a proposal's entry

- **WHEN** weir's reader of a store's schema reads the pinned set's `stores/boom/`
- **THEN** it takes the schema with no finding, `v1/shared.schema.json` defines `proposed_entry`, and the description of `v1/Proposed.schema.json` names `proposed_entry`

#### Scenario: A definition for each event

- **WHEN** boom's tests read the file of each event that boom reads
- **THEN** each names in its description the definition named for its event, and the `shared.schema.json` of its version defines it

### Requirement: An entry's definition takes each form that boom wrote

Each entry's definition SHALL take each signed part that boom writes or has written for its event, under each rule set from 0 to the newest, with each field that it may hold, and SHALL require each field that boom's read of the signed part requires. Where the keywords that weir reads cannot give a field's form, such as one of two fields, the field's description SHALL give it.

#### Scenario: Every entry that boom writes

- **WHEN** boom's property test writes entries of each act, with each field that may be left out both written and left out
- **THEN** each entry's signed part holds to the definition of its event's entry

#### Scenario: An accept of rule set 0

- **WHEN** the signed part of an accept written under rule set 0, with no `rules` and its version named by `name` and `version`, is held to `accepted_entry`
- **THEN** it holds to it

#### Scenario: Each event's example

- **WHEN** boom's tests read the example of each event's file
- **THEN** the example's `signed` holds to the definition of its event's entry

#### Scenario: A send back of rule set 4

- **WHEN** the signed part of a reject of rule set 4 that says `round` `send_back` and names two notes under `notes` is held to `rejected_entry`
- **THEN** it holds to it

#### Scenario: A round that is not one

- **WHEN** the signed part of a reject of rule set 4 that says `round` `later` is held to `rejected_entry`
- **THEN** it fails at `round` by the keyword `enum`

#### Scenario: A note of rule set 5 on a statement with selected words

- **WHEN** the signed part of a note of rule set 5 on paragraph 0 that holds `selected` with `words`, `before` and `after` is held to `noted_entry`
- **THEN** it holds to it

#### Scenario: Selected words with no words

- **WHEN** the signed part of a note of rule set 5 whose `selected` gives `words` empty is held to `noted_entry`
- **THEN** it fails at `selected/words` by the keyword `minLength`

#### Scenario: Words before of more than 32 characters

- **WHEN** the signed part of a note of rule set 5 whose `selected` gives `before` of 33 characters is held to `noted_entry`
- **THEN** it fails at `selected/before` by the keyword `maxLength`

#### Scenario: A send of rule set 6

- **WHEN** the signed part of a send of rule set 6 of chuck that names two notes under `notes` is held to `sent_entry`
- **THEN** it holds to it

#### Scenario: A send that names a note of another form

- **WHEN** the signed part of a send of rule set 6 whose `notes` gives `note-1` is held to `sent_entry`
- **THEN** it fails at `notes/0` by the keyword `pattern`

### Requirement: A signed part that boom refuses for its form fails its definition

Where boom counts an entry for nothing because its signed part breaks its form, a field that it lacks, a field of another type, a `format` that is not `boom-entry/1` or an act that is not its event's, the signed part SHALL fail the definition of its event's entry too. The definition SHALL stay closed: a signed part with a field that the definition does not name SHALL fail it, though boom judges the entry past that field.

#### Scenario: A field that the entry does not name

- **WHEN** the store's log holds a `v1.Withdrawn` event whose signed part holds a field `colour`
- **THEN** the entry counts, and its signed part fails `withdrawn_entry` at its root by the keyword `additionalProperties`

#### Scenario: Each refusal of a signed part's form

- **WHEN** boom's table of cases runs, one case for each kind of signed part that boom refuses for its form
- **THEN** boom counts each case's entry for nothing, and each case's signed part fails its entry's definition, the place and the keyword compared as a snapshot

### Requirement: Each whole number of the schema gives a maximum

Each `integer` of each file of the pinned set's `stores/boom/` SHALL give the `maximum` 9007199254740991, 2^53 − 1, the largest integer that JavaScript holds exactly. An event that gives a whole number past its maximum SHALL count for nothing where boom reads it, and boom SHALL name the place and the keyword `maximum`.

#### Scenario: Each whole number's maximum

- **WHEN** boom's tests read each file of each version of the pinned set's `stores/boom/`
- **THEN** each `integer` gives the `maximum` 9007199254740991

#### Scenario: A file's size past the maximum

- **WHEN** another program commits to the store a `v1.Withdrawn` event that lists a file of 9007199254740992 bytes
- **THEN** the entry counts for nothing, and `boom log --json` names `/files/0/size` and the keyword `maximum`

### Requirement: A key's entry names the person and the key

The signed part of a `key_added` or a `key_removed` entry SHALL hold, beside the fields of each signed act, `person`, the name of the person whose key it adds or removes, and `key`, the key as an OpenSSH public key line with no comment. Its actor SHALL be a person, and it SHALL carry that person's signature.

#### Scenario: A key's add read back

- **WHEN** ada adds bo's passkey's key to bo, and `boom log --json` runs
- **THEN** the `key_added` entry's signed part names `"actor":{"person":"ada"}`, `"person":"bo"` and the passkey's key as an OpenSSH line with no comment, and its signature verifies by ada's key

#### Scenario: A key's removal with a field that it does not hold

- **WHEN** the sync brings ada's removal of one of bo's two keys as a `v2.KeyRemoved` event, whose signed part holds a field `reason` that ada's key signed with the rest
- **THEN** the entry counts, `boom key show` gives bo's other key alone, and the signed part fails `key_removed_entry` by the keyword `additionalProperties`

### Requirement: A member's act in version 2 is the act of version 1

`v2.Accepted` and `v2.Rejected` SHALL hold the signed parts that version 2's `accepted_entry` and `rejected_entry` describe, the fields of version 1's. Boom SHALL judge and materialize each as it does `v1.Accepted` and `v1.Rejected`, by the same rules.

#### Scenario: A member's accept as the cloud writes it

- **WHEN** the store speaks versions 1 and 2, and another program commits bo's accept of a ruling, signed by bo's passkey, as a `v2.Accepted` event
- **THEN** `boom log --json` gives it as an `accepted` entry that counts, and the ruling's version is `accepted`

#### Scenario: A member's send back as the cloud writes it

- **WHEN** the store speaks versions 1 and 2, bo wrote a note on a narrative that waits, and another program commits bo's send back of its batch, signed by bo's passkey, as a `v2.Rejected` event
- **THEN** the entry counts, the narrative's version is `rejected`, and the note is sent

#### Scenario: A member's accept of their own proposal

- **WHEN** the store speaks versions 1 and 2, ada proposed a ruling with her key, and another program commits ada's accept of it as a `v2.Accepted` event
- **THEN** the entry counts for nothing, `boom log --json` says that the version waits on another person, and the ruling stays `proposed`

#### Scenario: A version 2 reject with a field that it does not hold

- **WHEN** the sync brings bo's reject of a ruling as a `v2.Rejected` event, whose signed part holds a field `by` that bo's passkey signed with the rest
- **THEN** the entry counts, the ruling's version is `rejected`, and the signed part fails `rejected_entry` by the keyword `additionalProperties`

### Requirement: Boom writes a person's act as version 1

Boom SHALL write each person's accept and reject as `v1.Accepted` and `v1.Rejected`, which their host reports under `boomdrive.host.report`, whatever versions the store speaks. Boom SHALL never write `v2.Accepted` or `v2.Rejected`: the cloud writes them, under the member's `boomdrive.record.accept`.

#### Scenario: An accept on a machine where the store speaks version 2

- **WHEN** the store speaks versions 1 and 2, and chuck accepts a ruling with `boom accept --key <chuck's key>`
- **THEN** the store holds one new event, named `v1.Accepted`, and the ruling's version is `accepted`

#### Scenario: A send back on a machine where the store speaks version 2

- **WHEN** the store speaks versions 1 and 2, chuck wrote a note on a narrative that waits, and chuck runs `boom reject --send-back` on its batch with chuck's key
- **THEN** the store holds one new event, named `v1.Rejected`, whose signed part says `send_back`

### Requirement: An intent's act is an event of version 6, and its answer of version 7

Each entry of an intent SHALL be its act's event: `intent_proposed` a `v6.IntentProposed`, `intent_answered` a `v7.IntentAnswered`, `intent_marked_done` a `v6.IntentMarkedDone`, `intent_reopened` a `v6.IntentReopened`, and `intent_canceled` a `v6.IntentCanceled`. Its signed part SHALL hold to the definition of its event's entry in the `shared.schema.json` of its event's version.

#### Scenario: Every intent entry that boom writes

- **WHEN** boom's property test writes entries of each act on an intent, with each field that may be left out both written and left out
- **THEN** each entry's signed part holds to the definition of its event's entry

#### Scenario: A mark done with a field that it does not hold

- **WHEN** the sync brings ada's mark done of an intent in progress as a `v6.IntentMarkedDone` event, whose signed part holds a field `reason` that ada's key signed with the rest
- **THEN** the entry counts, the intent is done, and the signed part fails `intent_marked_done_entry` by the keyword `additionalProperties`

### Requirement: A version that names its intents is a v5.Proposed

Boom SHALL write a `proposed` entry of a relationship, of a context that gives a tier, or of a version that supersedes, as a `v8.Proposed`, any other that names a correlation id as a `v7.Proposed`, any other whose claim names its intents as a `v5.Proposed`, and any other as a `v1.Proposed`. Boom SHALL judge a `v5.Proposed` as it judges a `v1.Proposed`, by the same rules. A `v5.Proposed` of the kind `relationship` SHALL count for nothing, and boom SHALL say that a relationship is a `v8.Proposed`.

#### Scenario: A version of version 5 that names no intent

- **WHEN** another program commits a `v5.Proposed` event of an invariant that names no intent, of rule set 10
- **THEN** the entry counts, and the invariant's version is `proposed`

#### Scenario: A relationship

- **WHEN** another program commits a `v5.Proposed` event of the kind `relationship`
- **THEN** the entry counts for nothing, and `boom log --json` says that a relationship is a `v8.Proposed`

#### Scenario: A version that names its intents and a correlation id

- **WHEN** an agent proposes an invariant with `--intent` and with `BOOM_CORRELATION` set
- **THEN** the event is a `v7.Proposed` that holds both, and the invariant's version is `proposed`

### Requirement: Each drive keeps its files in its own files.sqlite

Boom SHALL keep each file of a drive's store in that store's own `files.sqlite`, `stores/boom_<drive>/files.sqlite`, for every drive, a drive that no account holds among them, and SHALL read a drive's files from that database alone. For a drive that no account holds, it SHALL be the only home of the drive's files: `boom page` SHALL serve each image, and `boom show --artifact` SHALL write each kept file, from it.

#### Scenario: Two drives that no account holds

- **WHEN** a host with no account keeps the drives `d-1` and `d-2`, and an agent proposes a claim with `--origin mockup.svg` in `d-1` and a claim with `--origin plan.svg` in `d-2`
- **THEN** `stores/boom_d-1/files.sqlite` keeps the bytes of `mockup.svg` and not those of `plan.svg`, and `stores/boom_d-2/files.sqlite` keeps the bytes of `plan.svg` and not those of `mockup.svg`

#### Scenario: A kept file of a drive that no account holds

- **WHEN** a host with no account keeps the drives `d-1` and `d-2`, an agent proposes a claim with `--origin mockup.svg` in `d-1`, and then `boom show --artifact <fingerprint>` runs for that file in each drive
- **THEN** in `d-1` boom writes the bytes of `mockup.svg`, and in `d-2` it exits 2 and says that no artifact has the fingerprint

#### Scenario: An image of a drive that no account holds

- **WHEN** a host with no account keeps the drive `d-2`, an agent proposes a narrative with an image in `d-2`, and `boom page --drive d-2` serves the narrative
- **THEN** the image's address under the page's token answers the image's bytes

### Requirement: Boom names each event by the Rust that weir writes

Boom's judge and boom's store SHALL take the name of each event from the Rust that weir writes from the pinned set, and their code SHALL spell no name of an event. A test SHALL hold the events that the judge reads, those that it skips and those that stop its tables, together, to the Rust's list of names, each name once.

#### Scenario: The judge's classes held to the Rust's names

- **WHEN** boom's judge's tests run
- **THEN** the events that the judge reads, skips and stops at are, together, the Rust's list of names, each once

#### Scenario: The store's events held to the Rust's names

- **WHEN** boom's tests read the names of the events that boom gives to a commit
- **THEN** they are the names of the Rust that the judge reads, and boom gives no event to commit for the name `v1.Example`, which is none of the schema's

### Requirement: The judge holds each event to the Rust's files of its version

Boom's judge SHALL hold each event to the file of its version that the Rust that weir writes holds, with that version's shared definitions, and SHALL keep no list of the schema's files or versions of its own. A test SHALL hold the versions whose files the judge reads to the Rust's list of versions.

#### Scenario: The judge's versions held to the Rust's versions

- **WHEN** boom's judge's tests run
- **THEN** the versions whose files the judge holds each event to are the Rust's list of versions, 1, 2, 3, 5, 6, 7 and 8

### Requirement: Each act is one event

Each entry SHALL be one event of the drive's store, named `v<N>.<Name>` for its act: version 2's `KeyAdded` and `KeyRemoved`; `Accepted` or `Rejected` of version 1 or 2; version 6's event of each act on an intent, `v7.IntentAnswered` for its answer; `v8.Proposed` for a relationship, a tier or a supersession; `v5.Proposed` for another that names intents; and version 1's for each other act, `Appended` for another tool's. An event that boom reads whose name is not its act's SHALL count for nothing.

#### Scenario: A proposal's event

- **WHEN** an agent proposes `money-has-currency`, and boom commits the entry
- **THEN** the store holds one new event, named `v1.Proposed`, and `boom log --json` gives it as a `proposed` entry that counts

#### Scenario: An event that names another act

- **WHEN** the store's log holds an event named `v1.Accepted` whose signed part names the act `proposed`
- **THEN** the entry counts for nothing, and `boom log --json` says that its event's name is not its act's

#### Scenario: A version 2 accept that names another act

- **WHEN** the store speaks versions 1 and 2, and another program commits an event named `v2.Accepted` whose signed part names the act `rejected`
- **THEN** the entry counts for nothing, and `boom log --json` says that its event's name is not its act's

#### Scenario: A send's event

- **WHEN** chuck sends a note with `boom send`, and boom commits the entry
- **THEN** the store holds one new event, named `v1.Sent`, and `boom log --json` gives it as a `sent` entry that counts

#### Scenario: A key's events

- **WHEN** the store speaks versions 1 and 2, and ada adds bo's passkey's key to bo with `boom key add`, and then removes bo's security key with `boom key remove`
- **THEN** the store holds two new events, named `v2.KeyAdded` and `v2.KeyRemoved`, and `boom log --json` gives them as a `key_added` and a `key_removed` entry that count

#### Scenario: An intent's events

- **WHEN** an agent proposes an intent, and ada accepts it, marks it done, reopens it and cancels it
- **THEN** the store holds five new events, named `v6.IntentProposed`, `v7.IntentAnswered`, `v6.IntentMarkedDone`, `v6.IntentReopened` and `v6.IntentCanceled`, and `boom log --json` gives them as `intent_proposed`, `intent_answered`, `intent_marked_done`, `intent_reopened` and `intent_canceled` entries that count

#### Scenario: A version that names its intents

- **WHEN** an agent proposes an invariant with `--intent orders-ship-in-a-day@<version>`
- **THEN** the store holds one new event, named `v5.Proposed`, and `boom log --json` gives it as a `proposed` entry that counts

#### Scenario: A version that names its intents in version 1

- **WHEN** another program commits a `v1.Proposed` event whose claim names `intents`
- **THEN** the entry counts for nothing, and `boom log --json` says that a version that names its intents is a `v5.Proposed`

#### Scenario: A relationship's event

- **WHEN** an agent proposes a relationship between two accepted contexts
- **THEN** the store holds one new event, named `v8.Proposed`, and `boom log --json` gives it as a `proposed` entry that counts

### Requirement: Boom offers each event of its pinned set

Boom SHALL open each store offering each event that the pinned set holds for boom's store, by the list that weir generates, and SHALL keep no list of its own of the versions or the events that it offers. Boom SHALL refuse to commit an event that the store does not offer, naming the event, and the store SHALL NOT change.

#### Scenario: The events that a store offers

- **WHEN** boom's tests read the events that a command and `boom host` open a store offering
- **THEN** each is the generated Rust's list of names, those of version 2 among them

#### Scenario: A key's add as every build of boom opens a store

- **WHEN** ada runs `boom key add bo <bo's passkey's public key> --key <ada's key>` on a store as every build of boom opens it
- **THEN** the store holds one new event, named `v2.KeyAdded`, and its entry counts

#### Scenario: An event that no version of the set holds

- **WHEN** boom is asked to commit an event named `v1.Example`
- **THEN** it refuses, naming `v1.Example`, and the store does not change

#### Scenario: An intent's act where the store offers version 1 alone

- **WHEN** a store offers the events of version 1 alone, and an agent runs `boom intent propose` on it
- **THEN** boom refuses, naming `v6.IntentProposed`, and appends nothing

### Requirement: Boom commits only an event that a host reports and boom reads

Boom SHALL refuse to commit, alone or through `boom host`, an event whose file names a permission other than `boomdrive.host.report`, naming the event and the permission, and an event that boom does not read, naming the event. The store SHALL NOT change. Boom SHALL take the permission from the pinned set's file.

#### Scenario: A member's accept given to boom host

- **WHEN** another program asks `boom host` to commit bo's accept of a ruling as a `v2.Accepted` event
- **THEN** `boom host` refuses, naming `v2.Accepted` and `boomdrive.record.accept`, and the store holds the same events as before

#### Scenario: An event that boom does not read

- **WHEN** a command holds the store alone, and is to commit a `v6.IntentAnswered` event
- **THEN** boom refuses, naming `v6.IntentAnswered`, and the store holds the same events as before

### Requirement: Each event is read, skipped or stops the tables

Boom's judge SHALL give each event's name one of three readings: read, where the judge reads the event; skip, where it does not and the pinned set marks the event skippable; and stop, for each other name, one that the pinned set lacks among them. A test SHALL name each event of the pinned set that stops, so that an event that a later set adds fails the test until someone decides its reading.

#### Scenario: The events that stop boom's tables

- **WHEN** boom's judge's tests give each name of the generated Rust its reading
- **THEN** `v3.Recorded`, `v6.IntentAnswered`, `v7.RepositorySet`, `v8.Deprecated` and `v8.RepositorySet` stop, none is skipped, and each other name is read

#### Scenario: An event that a set marks skippable

- **WHEN** the judge gives a reading to a name that it does not read, with that name among those that the set marks skippable
- **THEN** the reading is skip

#### Scenario: An event that the pinned set lacks

- **WHEN** the judge gives `v99.Example` its reading
- **THEN** the reading is stop

### Requirement: Words that somebody wrote keep their paths

Boom SHALL commit the words that a person or an agent wrote, a claim's statement, its body, a note, a reason and each other field of an entry's signed part, with each path that they hold, word for word. It SHALL refuse no act for a path, and SHALL clean no words. The one exception is an act on a key, whose signed part SHALL hold no path.

#### Scenario: A path in each kind of words

- **WHEN** an agent proposes a claim whose statement, body and provenance each name `/Users/ada/work/shop`, and ada notes on it and rejects it with a reason that names `~/notes`
- **THEN** each act is committed, and `boom log --json` gives each signed part byte for byte

#### Scenario: An event with a path that a store holds

- **WHEN** a store holds a proposal whose statement names a path, and it is read, verified and accepted
- **THEN** each command exits 0, and the claim stands

### Requirement: A secret's form in an entry is refused before a key signs

Boom SHALL refuse to commit, alone or through `boom host`, an entry whose signed part holds the form of a secret, a known issuer's token or a long run of mixed characters. Boom SHALL refuse a person's act before it asks for their key. The refusal SHALL name the event and the field of the entry, and SHALL NOT give any part of the value. The store SHALL NOT change.

#### Scenario: A proposal whose statement holds a token

- **WHEN** an agent runs `boom propose` with a statement that holds an issuer's token
- **THEN** boom exits 2, names `v1.Proposed` and the field `statement`, gives no part of the token, and the log is as before

#### Scenario: A person's reason that holds a token

- **WHEN** ada runs `boom reject` with a reason that holds a run of 40 mixed letters and digits
- **THEN** boom exits 2 naming the field `reason`, starts no signing of ada's key, and the log is as before

#### Scenario: A note from the page

- **WHEN** a person sends a note from `boom page` whose words hold an issuer's token
- **THEN** the page gives the refusal, which names the field, and the form with the person's words again, and no key is asked

#### Scenario: A program that asks boom host

- **WHEN** another program asks `boom host` to commit a `v1.Proposed` event whose signed part holds an issuer's token
- **THEN** `boom host` refuses, naming `v1.Proposed` and `/signed`, and gives no part of the token

### Requirement: An act on a key holds its key

Boom SHALL take the long run of mixed characters that a key, its fingerprint or its signature holds, in the signed part of a `v1.Registered`, `v2.KeyAdded` and `v2.KeyRemoved` event and in the signature of each event. An issuer's token and a path SHALL be refused in the signed part of the three events too.

#### Scenario: Keys on a fresh store

- **WHEN** an owner is registered on a fresh store, adds a second key to a person and removes one
- **THEN** each act is committed, and `boom key show` gives the keys that are held

#### Scenario: A token in an act on a key

- **WHEN** a `v2.KeyAdded` event whose signed part holds an issuer's token beside the key is to be committed
- **THEN** boom refuses it, naming `v2.KeyAdded` and the field, and gives no part of the token

#### Scenario: Each event of the set has a reading for its fields

- **WHEN** boom's tests hold boom's lists of fields to the names of the generated Rust
- **THEN** each event has its `signed` in one list, as written words or as an identifier, and its signature and the bytes of its blobs as identifiers, and no list names an event that the Rust lacks

### Requirement: A new body holds no secret's form

Boom SHALL refuse to commit, alone or through `boom host`, an event that carries a body whose text holds the form of a secret, a known issuer's token or a long run of mixed characters. Boom SHALL refuse it before a key signs. The refusal SHALL name the claim or the intent and the first line up to which the text holds the form, SHALL say to shorten the example, or to take the secret out and replace it where it is in use, and SHALL give no part of the text.

#### Scenario: A body with a token on its third line

- **WHEN** an agent proposes `money-has-currency` with a body of four lines whose third holds an issuer's token
- **THEN** boom exits 2, names `money-has-currency` and line 3, says what to do, gives no part of the token, and the log is as before

#### Scenario: A body with a run of 40 mixed characters

- **WHEN** an agent proposes a claim whose body holds a run of 40 mixed letters and digits after no known opening
- **THEN** boom exits 2 naming the claim and the line, and takes the same body with the run cut and an ellipsis in its place

#### Scenario: A body that shows a signature

- **WHEN** an agent proposes a claim whose body shows the base64 of a signature as an example
- **THEN** boom exits 2 naming the claim and the line, and takes the same body with the example shortened

#### Scenario: A body with a labeled fingerprint

- **WHEN** an agent proposes a claim whose body names `sha256:` with 64 hexadecimal characters
- **THEN** boom commits it

#### Scenario: A body given to boom host

- **WHEN** another program asks `boom host` to commit a `v1.Proposed` event that carries a body with an issuer's token
- **THEN** `boom host` refuses, naming the claim and the line, and the store holds the same events as before

### Requirement: A body that a store holds stays as it is

Boom SHALL hold only a body that an event is the first to carry to the check of a secret's form. It SHALL read, verify, sync and accept a version whose body a store holds already as it does each other version, whatever the text of the body. A new version with a changed body SHALL be held to the check.

#### Scenario: An accept of a version with such a body

- **WHEN** a store holds a proposed version whose body holds a run of 40 mixed characters, and ada accepts it
- **THEN** the accept is committed, and `boom show` gives the body as it was

#### Scenario: A new version of such a claim

- **WHEN** an agent amends that claim with another body that holds the same run
- **THEN** boom exits 2 naming the claim and the line

### Requirement: Boom keeps no list of private names

No command, file, event or table of Boom SHALL hold a list of private names, and Boom SHALL check no text for one. The form of a secret SHALL be the one thing in a text's words for which Boom refuses it as private (`no-tool-of-the-family-holds-a-list-of-private-names`).

#### Scenario: A body that names a company

- **WHEN** an agent proposes a claim whose body names a company and holds no secret's form
- **THEN** boom takes the version, and says nothing of the name

### Requirement: Boom judges a v8.Proposed by the rules of its kind

Boom SHALL judge a `v8.Proposed` of each kind that it holds as it judges a `v1.Proposed`, by the same rules. A `v8.Proposed` of the kind `example` SHALL count for nothing, and boom SHALL say that it holds no example.

#### Scenario: A decision of version 8

- **WHEN** another program commits a `v8.Proposed` event of a decision with a body, of rule set 10
- **THEN** the entry counts, and the decision's version is `proposed`

#### Scenario: An example of version 8

- **WHEN** another program commits a `v8.Proposed` event of the kind `example`
- **THEN** the entry counts for nothing, and `boom log --json` says that this boom holds no example

#### Scenario: A correlation id

- **WHEN** another program commits a `v8.Proposed` event of an invariant that names a `correlation`, of rule set 14
- **THEN** the entry counts, and `boom show` gives the version with that correlation id

#### Scenario: A context's testing tier and planning tier

- **WHEN** another program commits a `v8.Proposed` event of a context of rule set 16 that names a testing tier, and one of a context that names a planning tier
- **THEN** each entry counts, and `boom show` gives each version with the tier that it names, and null for the other

#### Scenario: A list of superseded claims

- **WHEN** another program commits a `v8.Proposed` event of an invariant of rule set 16 whose `supersedes` names two accepted claims, each with a reason
- **THEN** the entry counts, and `boom show` gives the version with both under `supersedes`

### Requirement: A signed part counts by the fields that boom knows

Boom SHALL judge an entry whose signed part holds a field that boom does not know, at any depth, as it judges the same entry without that field. It SHALL verify the signature over the signed part as written, that field among it, and `boom log --json` SHALL give the signed part whole. Boom SHALL keep the `content` of another tool's entry as written.

#### Scenario: A person's accept with a field that boom does not know

- **WHEN** the sync brings bo's accept of a ruling as a `v2.Accepted` event, whose signed part holds a field `seen_on` that bo's passkey signed with the rest
- **THEN** the entry counts, the ruling's version is `accepted`, and `boom log --json` gives the signed part with `seen_on`, byte for byte

#### Scenario: An answer to an intent with a field that boom does not know

- **WHEN** the sync brings ada's accept of an intent's version that waits as a `v7.IntentAnswered` event, whose signed part holds a field `seen_on` that ada's key signed with the rest
- **THEN** the entry counts, and the intent is in progress

#### Scenario: A relationship with a field that boom does not know

- **WHEN** the sync brings an agent's `v8.Proposed` event of a relationship, whose `relationship`, whose upstream side and whose term that crosses each hold a field `colour`
- **THEN** the entry counts, the relationship is `proposed`, and `boom log --json` gives the signed part with each `colour`

#### Scenario: A term of a context with a field that boom does not know

- **WHEN** the sync brings an agent's `v1.Proposed` event of a term that binds a context, whose claim and whose `attach` each hold a field `colour`
- **THEN** the entry counts, and the term binds that context

#### Scenario: A field at each depth of each act

- **WHEN** boom's property test writes entries of each act, and adds a field that boom does not know to each object of each signed part but those within another tool's `content`
- **THEN** boom reads each one as the entry without the added fields

#### Scenario: A field added after the signature

- **WHEN** the sync brings bo's accept of a ruling, to whose signed part a field `seen_on` was added after bo's passkey signed it
- **THEN** the entry counts for nothing, `boom log --json` says that its signature does not verify, and the ruling stays `proposed`

#### Scenario: Another tool's entry brought twice

- **WHEN** the sync brings two `v1.Appended` events with one signed part, which holds a field `seen_on` beside its `content`
- **THEN** the first counts, and the second counts for nothing as a repeat of the first

### Requirement: A field that boom does not know excuses no other fault

An entry whose signed part holds a field that boom does not know SHALL count for nothing wherever the same entry without that field would. A version of a claim, of an intent or of a change record whose fingerprint covers such a field SHALL count for nothing, and boom SHALL say that the version is not the fingerprint of its content.

#### Scenario: A withdrawal that lacks its reason

- **WHEN** the sync brings a `v1.Withdrawn` event whose signed part holds a field `colour` and no `reason`
- **THEN** the entry counts for nothing, and `boom log --json` names `reason` as missing

#### Scenario: A version whose fingerprint covers the field

- **WHEN** the sync brings a `v1.Proposed` event whose claim holds a field `colour`, and whose version is a fingerprint that is not that of the claim's other fields
- **THEN** the entry counts for nothing, and `boom log --json` says that the version is not the fingerprint of its content

### Requirement: Boom commits no field that it does not know

Boom SHALL refuse to commit, alone or through `boom host`, an event whose signed part holds a field that the definition of its event's entry does not name, at any depth. Boom SHALL refuse it in the look before a key signs too. The refusal SHALL name the event and the place of each such field, and SHALL give no part of a value. The store SHALL NOT change.

#### Scenario: A program that gives boom host such a field

- **WHEN** another program asks `boom host` to look at, and then to commit, a `v1.Withdrawn` event whose signed part holds a field `colour`
- **THEN** `boom host` refuses each ask, naming `v1.Withdrawn` and `/colour`, gives no part of the field's value, and the store holds the same events as before

#### Scenario: Such a field with the store held alone

- **WHEN** a command holds the store alone, and is to commit a `v1.Withdrawn` event one of whose `versions` holds a field `colour`
- **THEN** boom refuses, naming `v1.Withdrawn` and `/versions/0/colour`, and the store holds the same events as before

#### Scenario: Such a field in an old ledger

- **WHEN** entry 2 of a ledger file is a proposal whose signed part holds a field `colour`, and `boom import ledger <file>` runs
- **THEN** boom exits 2, names entry 2, `proposed` and `/colour`, and makes no store

### Requirement: Boom judges a v7.Proposed as a v1.Proposed

Boom SHALL judge a `v7.Proposed` as it judges a `v1.Proposed`, by the same rules, with a `correlation` or without one. A `v7.Proposed` of the kind `relationship` SHALL count for nothing, and boom SHALL say that a relationship is a `v8.Proposed`.

#### Scenario: A decision of version 7

- **WHEN** another program commits a `v7.Proposed` event of a decision with a body and a `correlation`, of rule set 14
- **THEN** the entry counts, and the decision's version is `proposed`, with that correlation id

#### Scenario: A version of version 7 with no correlation id

- **WHEN** another program commits a `v7.Proposed` event of an invariant that names no `correlation`
- **THEN** the entry counts, and the version has no correlation id

#### Scenario: A relationship of version 7

- **WHEN** another program commits a `v7.Proposed` event of the kind `relationship`
- **THEN** the entry counts for nothing, and `boom log --json` says that a relationship is a `v8.Proposed`

### Requirement: Only versions 7 and 8 hold a correlation id

A `v1.Proposed` or a `v5.Proposed` that names a `correlation` SHALL count for nothing, and boom SHALL say that a version with a correlation id is a `v7.Proposed` or a `v8.Proposed`. An entry whose `correlation` is not 1 to 128 characters SHALL count for nothing.

#### Scenario: A correlation id in version 1 and in version 5

- **WHEN** another program commits a `v1.Proposed` and a `v5.Proposed`, each of an invariant that names a `correlation`
- **THEN** each entry counts for nothing, and `boom log --json` names the events that hold one

#### Scenario: An id out of its length

- **WHEN** the sync brings a `v7.Proposed` whose `correlation` is empty, and one whose `correlation` has 129 characters
- **THEN** each entry counts for nothing, and `boom log --json` says that a correlation id has 1 to 128 characters

#### Scenario: A relationship with a correlation id

- **WHEN** an agent proposes a relationship with `BOOM_CORRELATION` set
- **THEN** the event is a `v8.Proposed` that holds the id, and the relationship's version is `proposed`

### Requirement: A context that gives a tier is a v8.Proposed

Boom SHALL write each `proposed` entry whose claim gives a testing tier or a planning tier as a `v8.Proposed`, whether it names its intents or a correlation id or neither. A tier in a `proposed` entry of another version SHALL count for nothing.

#### Scenario: A context with a tier

- **WHEN** an agent proposes a context with `--planning-tier auto`
- **THEN** the store holds one new event, named `v8.Proposed`, whose signed part holds to version 8's `proposed_entry`

#### Scenario: A context with a tier and its intents

- **WHEN** an agent proposes a context with `--testing-tier low` and `--intent orders-ship-in-a-day`
- **THEN** the store holds one new event, named `v8.Proposed`, whose claim holds both `testing_tier` and `intents`

#### Scenario: A context with no tier

- **WHEN** an agent proposes a context with no tier and no intent
- **THEN** the store holds one new event, named `v1.Proposed`

#### Scenario: Every context that boom writes

- **WHEN** boom's property test writes entries of contexts with each tier, one tier, both and neither
- **THEN** each entry's signed part holds to the definition of its event's entry

#### Scenario: A tier in version 1

- **WHEN** another program commits a `v1.Proposed` event of a context whose claim holds `testing_tier`
- **THEN** the entry counts for nothing, and `boom log --json` says that a version that gives a tier is a `v8.Proposed`

#### Scenario: A context with a tier and a correlation id

- **WHEN** an agent proposes a context with `--testing-tier low` and with `BOOM_CORRELATION` set
- **THEN** the event is a `v8.Proposed` that holds both, and the context's version is `proposed`

#### Scenario: A tier where the store does not speak version 8

- **WHEN** a store speaks version 1 alone, and an agent proposes a context with `--testing-tier low` on it
- **THEN** boom refuses, naming `v8.Proposed`, and appends nothing

#### Scenario: A tier that is null

- **WHEN** the sync brings a `v8.Proposed` event of a context whose claim holds `testing_tier` as null, or as a word that is no testing tier
- **THEN** the entry counts for nothing

### Requirement: A version that supersedes is a v8.Proposed

Boom SHALL write each `proposed` entry whose claim supersedes as a `v8.Proposed`, whether `boom propose` or `boom supersede` makes it, and whether it names its intents or a correlation id or neither. Its `supersedes` SHALL be a list, of one item for one claim. A list in a `proposed` entry of another version, and one superseded claim outside a list in a `v8.Proposed`, SHALL each count for nothing.

#### Scenario: One claim superseded

- **WHEN** an agent runs `boom supersede` of an accepted invariant with a reason
- **THEN** the store holds one new event, named `v8.Proposed`, whose signed part holds `supersedes` as a list of one, with its `claim` and its `reason`

#### Scenario: A supersession that names its intents

- **WHEN** an agent proposes an invariant with `--supersedes` two times and `--intent orders-ship-in-a-day`
- **THEN** the store holds one new event, named `v8.Proposed`, whose claim holds both `supersedes` and `intents`

#### Scenario: Every supersession that boom writes

- **WHEN** boom's property test writes entries of versions that supersede one to six claims, with each field that may be left out both written and left out
- **THEN** each entry's signed part holds to version 8's `proposed_entry`

#### Scenario: A supersession with a correlation id

- **WHEN** an agent runs `boom propose` with `--supersedes` and with `BOOM_CORRELATION` set
- **THEN** the event is a `v8.Proposed` that holds both, and the new version is `proposed`

#### Scenario: A supersession where the store does not speak version 8

- **WHEN** the store offers the events of version 1 alone, and an agent runs `boom supersede` of an accepted claim
- **THEN** boom refuses, naming `v8.Proposed`, and appends nothing
