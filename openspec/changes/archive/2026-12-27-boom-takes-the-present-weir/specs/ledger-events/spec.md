# Spec Delta

## ADDED Requirements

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
