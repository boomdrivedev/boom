## ADDED Requirements

### Requirement: A signed part counts by the fields that boom knows

Boom SHALL judge an entry whose signed part holds a field that boom does not know, at any depth, as it judges the same entry without that field. It SHALL verify the signature over the signed part as written, that field among it, and `boom log --json` SHALL give the signed part whole. Boom SHALL keep the `content` of another tool's entry as written.

#### Scenario: A person's accept with a field that boom does not know

- **WHEN** the sync brings bo's accept of a ruling as a `v2.Accepted` event, whose signed part holds a field `seen_on` that bo's passkey signed with the rest
- **THEN** the entry counts, the ruling's version is `accepted`, and `boom log --json` gives the signed part with `seen_on`, byte for byte

#### Scenario: An answer to an intent with a field that boom does not know

- **WHEN** the sync brings ada's accept of an intent's version that waits as a `v7.IntentAnswered` event, whose signed part holds a field `seen_on` that ada's key signed with the rest
- **THEN** the entry counts, and the intent is in progress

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

## MODIFIED Requirements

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

### Requirement: A signed part that boom refuses for its form fails its definition

Where boom counts an entry for nothing because its signed part breaks its form, a field that it lacks, a field of another type, a `format` that is not `boom-entry/1` or an act that is not its event's, the signed part SHALL fail the definition of its event's entry too. The definition SHALL stay closed: a signed part with a field that the definition does not name SHALL fail it, though boom judges the entry past that field.

#### Scenario: A field that the entry does not name

- **WHEN** the store's log holds a `v1.Withdrawn` event whose signed part holds a field `colour`
- **THEN** the entry counts, and its signed part fails `withdrawn_entry` at its root by the keyword `additionalProperties`

#### Scenario: Each refusal of a signed part's form

- **WHEN** boom's table of cases runs, one case for each kind of signed part that boom refuses for its form
- **THEN** boom counts each case's entry for nothing, and each case's signed part fails its entry's definition, the place and the keyword compared as a snapshot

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

### Requirement: An intent's act is an event of version 6, and its answer of version 7

Each entry of an intent SHALL be its act's event: `intent_proposed` a `v6.IntentProposed`, `intent_answered` a `v7.IntentAnswered`, `intent_marked_done` a `v6.IntentMarkedDone`, `intent_reopened` a `v6.IntentReopened`, and `intent_canceled` a `v6.IntentCanceled`. Its signed part SHALL hold to the definition of its event's entry in the `shared.schema.json` of its event's version.

#### Scenario: Every intent entry that boom writes

- **WHEN** boom's property test writes entries of each act on an intent, with each field that may be left out both written and left out
- **THEN** each entry's signed part holds to the definition of its event's entry

#### Scenario: A mark done with a field that it does not hold

- **WHEN** the sync brings ada's mark done of an intent in progress as a `v6.IntentMarkedDone` event, whose signed part holds a field `reason` that ada's key signed with the rest
- **THEN** the entry counts, the intent is done, and the signed part fails `intent_marked_done_entry` by the keyword `additionalProperties`
