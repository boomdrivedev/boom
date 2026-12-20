# ledger-events Specification

## Purpose
The events of boom's store for a drive: one event for each act, what an
event holds so that a signature still verifies, the blobs it carries,
the schema that names each event's permission, and the Rust that weir
writes from that schema.

## Requirements

### Requirement: One event for each act

Each entry SHALL be one event of the drive's boom store, named `v<N>.<Name>` for its act: version 2's `KeyAdded`, `KeyRemoved`, `PrivateNameAdded` and `PrivateNameRemoved`; `Accepted` or `Rejected` of version 1 or 2; version 6's event of each act on an intent, and `v7.IntentAnswered` for its answer; `v5.Proposed` for a version that names its intents; and version 1's event of each other act, `Appended` for another tool's entry. An event whose name is not its act's SHALL count for nothing.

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

#### Scenario: A private name's events

- **WHEN** the store speaks versions 1 and 2, and ada, an owner, adds a name to the drive's private list with `boom private-names add`, and then removes it with `boom private-names remove`
- **THEN** the store holds two new events, named `v2.PrivateNameAdded` and `v2.PrivateNameRemoved`, and `boom log --json` gives them as a `private_name_added` and a `private_name_removed` entry that count

#### Scenario: An intent's events

- **WHEN** an agent proposes an intent, and ada accepts it, marks it done, reopens it and cancels it
- **THEN** the store holds five new events, named `v6.IntentProposed`, `v7.IntentAnswered`, `v6.IntentMarkedDone`, `v6.IntentReopened` and `v6.IntentCanceled`, and `boom log --json` gives them as `intent_proposed`, `intent_answered`, `intent_marked_done`, `intent_reopened` and `intent_canceled` entries that count

#### Scenario: A version that names its intents

- **WHEN** an agent proposes an invariant with `--intent orders-ship-in-a-day@<version>`
- **THEN** the store holds one new event, named `v5.Proposed`, and `boom log --json` gives it as a `proposed` entry that counts

#### Scenario: A version that names its intents in version 1

- **WHEN** another program commits a `v1.Proposed` event whose claim names `intents`
- **THEN** the entry counts for nothing, and `boom log --json` says that a version that names its intents is a `v5.Proposed`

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

Boom SHALL check each event against its file of boom's store schema, as JSON Schema gives it, before it commits the event, alone or through `boom host`, and before it judges an event that it reads. An event that does not hold to its schema SHALL be refused at a commit, and SHALL count for nothing where boom reads it. Boom SHALL name where the event fails and the keyword that refused it.

#### Scenario: An argument the schema does not hold

- **WHEN** the store's log holds a `v1.Withdrawn` event with an argument that its schema does not name
- **THEN** the entry counts for nothing, and `boom log --json` says that the event does not hold to its schema

#### Scenario: An event refused at a commit

- **WHEN** boom is to commit an event whose `signed` is empty, alone or through `boom host`
- **THEN** it refuses, naming `/signed` and the keyword `minLength`, and the store does not change

#### Scenario: A pattern that an event breaks

- **WHEN** another program commits to the store a `v1.Withdrawn` event whose blob's fingerprint is not 64 lowercase hexadecimal characters
- **THEN** the entry counts for nothing, and `boom log --json` names the place of the fingerprint and the keyword `pattern`

### Requirement: The schema names each event and its permission

Boom's store schema SHALL be closed JSON Schema, draft 2020-12, one folder for each version: `schema/v1/`, `schema/v2/`, `schema/v5/`, `schema/v6/` and `schema/v7/`. Each folder SHALL hold a file `<Name>.schema.json` for each of its events, whose root names its permission in `x-permission`, and one `shared.schema.json` of their shared definitions: eleven events in version 1, six in version 2, `Proposed` in version 5, five in version 6 and two in version 7.

#### Scenario: The schema read by weir

- **WHEN** weir's reader of a store's schema reads `schema/`
- **THEN** it takes the schema with no finding, and gives `v2.Accepted` and `v2.Rejected` the permission `boomdrive.record.accept`, and each other event the permission `boomdrive.host.report`

#### Scenario: The events of each version

- **WHEN** boom's tests read each version's folder
- **THEN** `schema/v1/` holds eleven events, `schema/v2/` holds `KeyAdded`, `KeyRemoved`, `PrivateNameAdded`, `PrivateNameRemoved`, `Accepted` and `Rejected`, `schema/v5/` holds `Proposed`, `schema/v6/` holds `IntentProposed`, `IntentAnswered`, `IntentMarkedDone`, `IntentReopened` and `IntentCanceled`, `schema/v7/` holds `IntentAnswered` and `RepositorySet`, and each example of each event reads through its Rust and writes back as it was

### Requirement: The Rust is what weir writes from the schema

The Rust of boom's events SHALL be what `weir schema gen` writes from `schema/`, each version of it, at the revision of weir that boom's workspace names. A test SHALL fail where the Rust in the tree differs from what weir writes.

#### Scenario: The Rust held to the schema

- **WHEN** boom's tests run
- **THEN** the test of the generated Rust passes, and it fails where a file of `schema/` changes and the Rust does not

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

Boom's store schema SHALL define the signed part of each event's entry in the `shared.schema.json` of the event's version, named for its event in snake case with `_entry`: `proposed_entry` for `v1.Proposed`, `key_added_entry` for `v2.KeyAdded`. Each event's file SHALL name its entry's definition in its description, and its `signed` SHALL stay one string.

#### Scenario: The definition of a proposal's entry

- **WHEN** weir's reader of a store's schema reads `schema/`
- **THEN** it takes the schema with no finding, `v1/shared.schema.json` defines `proposed_entry`, and the description of `v1/Proposed.schema.json` names `proposed_entry`

#### Scenario: A definition for each event

- **WHEN** boom's tests read `schema/v1/`, `schema/v2/`, `schema/v5/` and `schema/v6/`
- **THEN** each of the twenty-three events' files names in its description the definition named for its event, and the `shared.schema.json` of its version defines it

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

Where boom counts an entry for nothing because its signed part breaks its form, a field that the act does not name, a field that it lacks, a field of another type, a `format` that is not `boom-entry/1` or an act that is not its event's, the signed part SHALL fail the definition of its event's entry too.

#### Scenario: A field that the entry does not name

- **WHEN** the store's log holds a `v1.Withdrawn` event whose signed part holds a field `colour`
- **THEN** the entry counts for nothing, and its signed part fails `withdrawn_entry` at its root by the keyword `additionalProperties`

#### Scenario: Each refusal of a signed part's form

- **WHEN** boom's table of cases runs, one case for each kind of signed part that boom refuses for its form
- **THEN** boom counts each case's entry for nothing, and each case's signed part fails its entry's definition, the place and the keyword compared as a snapshot

### Requirement: Each whole number of the schema gives a maximum

Each `integer` of each file of each version's folder of `schema/` SHALL give the `maximum` 9007199254740991, 2^53 − 1, the largest integer that JavaScript holds exactly, in its own version, with no new version. An event that gives a whole number past its maximum SHALL count for nothing where boom reads it, and boom SHALL name the place and the keyword `maximum`.

#### Scenario: Each whole number's maximum

- **WHEN** boom's tests read each file of `schema/v1/`, `schema/v2/`, `schema/v5/` and `schema/v6/`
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

- **WHEN** another program commits a `v2.KeyRemoved` event whose signed part holds a field `reason`
- **THEN** the entry counts for nothing, and `boom log --json` says that the signed part does not hold to `key_removed_entry`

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

- **WHEN** another program commits a `v2.Rejected` event whose signed part holds a field `by`
- **THEN** the entry counts for nothing, and `boom log --json` says that the signed part does not hold to `rejected_entry`

### Requirement: Boom writes a person's act as version 1

Boom SHALL write each person's accept and reject as `v1.Accepted` and `v1.Rejected`, which their host reports under `boomdrive.host.report`, whatever versions the store speaks. Boom SHALL never write `v2.Accepted` or `v2.Rejected`: the cloud writes them, under the member's `boomdrive.record.accept`.

#### Scenario: An accept on a machine where the store speaks version 2

- **WHEN** the store speaks versions 1 and 2, and chuck accepts a ruling with `boom accept --key <chuck's key>`
- **THEN** the store holds one new event, named `v1.Accepted`, and the ruling's version is `accepted`

#### Scenario: A send back on a machine where the store speaks version 2

- **WHEN** the store speaks versions 1 and 2, chuck wrote a note on a narrative that waits, and chuck runs `boom reject --send-back` on its batch with chuck's key
- **THEN** the store holds one new event, named `v1.Rejected`, whose signed part says `send_back`

### Requirement: A private name's entry names the name

The signed part of a `private_name_added` or a `private_name_removed` entry SHALL hold, beside the fields of each signed act, `name`, the name as the owner gave it. Its actor SHALL be a person, and it SHALL carry that person's signature. Its definition SHALL give `name` a length of 1 to 200 characters.

#### Scenario: A private name's add read back

- **WHEN** the store speaks versions 1 and 2, ada adds `Example Client` to the drive's private list, and boom's test reads the store's event
- **THEN** the `private_name_added` entry's signed part names `"actor":{"person":"ada"}` and `"name":"Example Client"`, and its signature verifies by ada's key

#### Scenario: A private name's removal with a field that it does not hold

- **WHEN** another program commits a `v2.PrivateNameRemoved` event whose signed part holds a field `reason`
- **THEN** the entry counts for nothing, and `boom log --json` says that the signed part does not hold to `private_name_removed_entry`

### Requirement: Boom speaks the published versions that it holds whole

Boom SHALL open each store speaking only versions 1, 5, 6 and 7: the versions of boom's store that `boomdrivedev/schemas` publishes marked stable, which production speaks, and whose folder boom holds as published. Version 2 SHALL stay in the schema and its Rust, and unoffered, since boom's folder holds events that the published version 2 does not. Boom SHALL refuse to commit an event of a version that the store does not speak, naming the version, and the store SHALL NOT change.

#### Scenario: Boom offers versions 1, 5, 6 and 7

- **WHEN** boom's tests read the versions of the schema, and the versions that a command and `boom host` open a store speaking
- **THEN** the schema holds versions 1, 2, 5, 6 and 7, and a store opens speaking versions 1, 5, 6 and 7

#### Scenario: A key's act where the store does not speak version 2

- **WHEN** the store speaks versions 1, 5, 6 and 7, as every build of boom opens it, and ada runs `boom key add` or `boom key remove` for bo
- **THEN** boom refuses, naming version 2, and appends nothing, and bo holds the same keys as before

#### Scenario: A member's act where the store does not speak version 2

- **WHEN** the store speaks versions 1, 5, 6 and 7, and another program commits bo's accept of a ruling as a `v2.Accepted` event
- **THEN** the commit is refused, naming version 2, and the store holds the same events as before

#### Scenario: An intent's act where the store speaks version 1 alone

- **WHEN** a store speaks version 1 alone, and an agent runs `boom intent propose` on it
- **THEN** boom refuses, naming version 6, and appends nothing

### Requirement: Versions 5, 6 and 7 are the published folders whole

`schema/v5/`, `schema/v6/` and `schema/v7/` SHALL be the folders `stores/boom/v5/`, `stores/boom/v6/` and `stores/boom/v7/` of `boomdrivedev/schemas`, byte for byte, at the commit whose `marks.json` marks them stable. A test SHALL hold each of their files to the SHA-256 of its published bytes, and SHALL fail where a file differs, is missing or is added.

#### Scenario: The published folders held

- **WHEN** boom's tests run
- **THEN** the test of the published folders passes, and each file of `schema/v5/`, `schema/v6/` and `schema/v7/` has the SHA-256 of its published bytes

#### Scenario: A byte changed

- **WHEN** one byte of `schema/v6/shared.schema.json` changes
- **THEN** the test of the published folders fails, naming the file

### Requirement: An intent's act is an event of version 6, and its answer of version 7

Each entry of an intent SHALL be its act's event: `intent_proposed` a `v6.IntentProposed`, `intent_answered` a `v7.IntentAnswered`, `intent_marked_done` a `v6.IntentMarkedDone`, `intent_reopened` a `v6.IntentReopened`, and `intent_canceled` a `v6.IntentCanceled`. Its signed part SHALL hold to the definition of its event's entry in the `shared.schema.json` of its event's version.

#### Scenario: Every intent entry that boom writes

- **WHEN** boom's property test writes entries of each act on an intent, with each field that may be left out both written and left out
- **THEN** each entry's signed part holds to the definition of its event's entry

#### Scenario: A mark done with a field that it does not hold

- **WHEN** another program commits a `v6.IntentMarkedDone` event whose signed part holds a field `reason`
- **THEN** the entry counts for nothing, and `boom log --json` says that the signed part does not hold to `intent_marked_done_entry`

### Requirement: Boom reads no answer of version 6

Boom SHALL read no `v6.IntentAnswered`, whose answer is `yes`, `drop` or `split`, and no `v7.RepositorySet`, whose settings it writes and reads as a `v1.RepositorySet`. Each such event SHALL count for nothing, and boom SHALL say that it does not read it.

#### Scenario: An answer of version 6

- **WHEN** an agent's version of `checkout-in-under-a-minute` waits, and another program commits a `v6.IntentAnswered` event that answers it `yes`
- **THEN** the entry counts for nothing, `boom log --json` says that boom does not read `v6.IntentAnswered`, and the version and the intent stay `proposed`

### Requirement: A version that names its intents is a v5.Proposed

Boom SHALL write a `proposed` entry whose claim names its intents as a `v5.Proposed`, and one whose claim names none as a `v1.Proposed`. Boom SHALL judge a `v5.Proposed` as it judges a `v1.Proposed`, by the same rules. A `v5.Proposed` of the kind `relationship` SHALL count for nothing, and boom SHALL say that it holds no relationship.

#### Scenario: A version of version 5 that names no intent

- **WHEN** another program commits a `v5.Proposed` event of an invariant that names no intent, of rule set 10
- **THEN** the entry counts, and the invariant's version is `proposed`

#### Scenario: A relationship

- **WHEN** another program commits a `v5.Proposed` event of the kind `relationship`
- **THEN** the entry counts for nothing, and `boom log --json` says that this boom holds no relationship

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

Boom's judge and boom's store SHALL take the name of each event from the Rust that weir writes from `schema/`, and their code SHALL spell no name of an event. The judge SHALL class each event of that Rust as one that it reads or one that carries nothing for it. A test SHALL hold the two classes, together, to the Rust's list of names, each name once, so that an event that a new version adds fails the test until the judge classes it.

#### Scenario: The judge's classes held to the Rust's names

- **WHEN** boom's judge's tests run
- **THEN** the events that the judge reads and the events that carry nothing for it are, together, the Rust's list of names, each once: the twenty-three events that the judge reads, and `v6.IntentAnswered` and `v7.RepositorySet`, which carry nothing for it

#### Scenario: The store's events held to the Rust's names

- **WHEN** boom's tests read the events that boom's store materializes, and the names of the events that boom commits through `boom host`
- **THEN** each of the two is the Rust's list of names, and boom gives no event to commit for the name `v1.Example`, which is none of the schema's

### Requirement: The judge holds each event to the Rust's files of its version

Boom's judge SHALL hold each event to the file of its version that the Rust that weir writes holds, with that version's shared definitions, and SHALL keep no list of the schema's files or versions of its own. A test SHALL hold the versions whose files the judge reads to the Rust's list of versions.

#### Scenario: The judge's versions held to the Rust's versions

- **WHEN** boom's judge's tests run
- **THEN** the versions whose files the judge holds each event to are the Rust's list of versions, 1, 2, 5, 6 and 7
