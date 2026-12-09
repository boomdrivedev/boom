## ADDED Requirements

### Requirement: The judge writes the signed part of a person's act on a batch

`boom-judge` SHALL write, from the store's tables alone, the signed part of a person's accept, send back or drop of the batch that waits headed by a given version, at a given time, under the newest rule set. An accept SHALL name each proposed version that the batch takes. A send back SHALL reject them naming each note that the batch gives, and a drop SHALL reject them with the reason given.

#### Scenario: The accept of a ruling

- **WHEN** boom's test asks the judge for chuck's accept of the ruling `money-has-currency@<v>` at the time `1763424000`
- **THEN** the signed part names the act `accepted`, the time `1763424000`, the newest rule set, the actor chuck and `money-has-currency@<v>` by `name` and `version`

#### Scenario: The accept of a narrative

- **WHEN** a narrative includes the proposed `status-read-from-events@<s>`, and boom's test asks the judge for chuck's accept of the narrative's batch
- **THEN** the signed part names in `versions` the narrative's version, then `status-read-from-events@<s>`

#### Scenario: The send back of a narrative

- **WHEN** chuck wrote notes on paragraphs 2 and 3 of a narrative that waits, and boom's test asks the judge for chuck's send back of its batch
- **THEN** the signed part names the act `rejected`, `round` `send_back`, each proposed version of the batch and the two notes, the note on paragraph 2 first

#### Scenario: The drop of a revision

- **WHEN** boom's test asks the judge for chuck's drop of a revision that waits, with the reason `Not now.`
- **THEN** the signed part names the act `rejected`, `round` `drop`, the reason `Not now.`, each proposed version of the revision and no note

### Requirement: The signed part names what its signer had read

The signed part that the judge writes for a person's act SHALL name `read_up_to`, the number of the newest event that the host's store had fixed, which its caller gives, with the tree's head there, and `signers_last_act`, the act hash of the person's last signed act that the tables hold, or null where they hold none.

#### Scenario: An accept read up to the log's last entry

- **WHEN** chuck's registration is the store's entry 1, the store holds 4 entries, and boom's test asks the judge for chuck's accept of a ruling, read up to entry 4
- **THEN** the signed part names `read_up_to` with the number 4 and the tree's head at entry 4, and `signers_last_act` the act hash of entry 1

#### Scenario: An accept read up to an earlier entry

- **WHEN** the same test asks the judge for the same accept, read up to entry 3
- **THEN** the signed part names `read_up_to` with the number 3 and the tree's head at entry 3

### Requirement: The judge's signed part counts once its person signs it

The judge SHALL judge the signed part that it writes as the act of a key that the person holds. An entry that holds that signed part as written, signed by a key that the person holds with the person present, SHALL count, and SHALL close the batch.

#### Scenario: A security key signs the judge's accept

- **WHEN** boom's test asks the judge for chuck's accept of a ruling, read up to the log's last entry, and commits an entry that holds the signed part as written, signed by chuck's security key
- **THEN** the entry counts, the ruling's version is `accepted`, and the batch waits no more

#### Scenario: A passkey signs the judge's send back

- **WHEN** bo is registered with a passkey's key, and boom's test asks the judge for bo's send back of a narrative's batch, and commits an entry that holds the signed part as written, signed by bo's passkey
- **THEN** the entry counts, and the narrative's version is `rejected`

#### Scenario: A key that an owner added signs the judge's accept

- **WHEN** bo is registered with a security key, chuck added bo's passkey's key to bo and removed bo's security key, and boom's test asks the judge for bo's accept of a ruling and commits an entry that holds the signed part as written, signed by bo's passkey
- **THEN** the entry counts, and the ruling's version is `accepted`

### Requirement: The judge refuses an act that would count for nothing

The judge SHALL refuse, saying why, an act on a batch where no batch that waits is headed by the version given, the accept of a batch whose accept Boom refuses, an act of a person that the store does not register, and an act read up to an entry at which the store's tree holds no head.

#### Scenario: A batch that waits no more

- **WHEN** chuck accepted the ruling `money-has-currency@<v>`, and boom's test asks the judge for chuck's drop of its batch
- **THEN** the judge refuses it, saying that the batch of `money-has-currency@<v>` waits no more

#### Scenario: The accept of a refused batch

- **WHEN** a narrative that includes a rejected version waits, and boom's test asks the judge for chuck's accept of its batch
- **THEN** the judge refuses it with the words of the batch's `refused`

#### Scenario: A person that the store does not register

- **WHEN** boom's test asks the judge for bo's accept of a ruling, and the store registers no person bo
- **THEN** the judge refuses it, saying that no person bo is registered

#### Scenario: An entry at which the tree holds no head

- **WHEN** the store holds 4 entries, and boom's test asks the judge for chuck's accept of a ruling, read up to entry 9
- **THEN** the judge refuses it, saying that the store's tree holds no head at entry 9

### Requirement: The judge gives the bytes that a signature signs over the signed part

Beside each signed part that it writes, the judge SHALL give the bytes that OpenSSH's signature format signs over it in the namespace `boom` with SHA-512: the bytes of `SSHSIG`, the namespace, the reserved field, the hash's name and the signed part's hash. They SHALL be the challenge of a passkey's signature of the act.

#### Scenario: A passkey signs the judge's bytes

- **WHEN** bo is registered with a passkey's key, boom's test asks the judge for bo's accept of a ruling, and bo's passkey signs it as a browser does, with the judge's bytes as the challenge of its client data
- **THEN** the signature verifies over the judge's signed part by bo's key, and an entry that holds them counts

### Requirement: The module gives a person's act as JSON text

The WebAssembly module SHALL export `act`, which takes the act asked as JSON text, `act` (`accept`, `send_back` or `drop`), `claim` and `version` of the batch's head, `person`, `at`, `fixed` and an optional `reason`, and the host's read function. It SHALL give JSON text of `signed`, the signed part, and `signed_data`, the base64url of the judge's bytes with no padding.

#### Scenario: The bytes of an act from the module

- **WHEN** the WebAssembly test replays the example `claims` into SQLite in memory and asks the module for the accept of its first batch that waits
- **THEN** `signed_data` decodes from base64url to bytes that begin with `SSHSIG` and end with the SHA-512 of `signed`

### Requirement: The module refuses an act that it does not read

The module's `act` SHALL throw an `Error` that says why where its text is not JSON, is not an object, lacks a field, holds a field of another form, names another act, gives a time or an entry that is not a whole number from 0 to 2^53 − 1, or gives a reason with an accept, and with the judge's words where the judge refuses the act.

#### Scenario: Each refusal of an act

- **WHEN** the WebAssembly test gives the module's `act`, after the example `narratives`, each case of its table, one case for each kind of refusal: text that is not JSON, not an object, the lack of each field, a field of another form, another act, a time and an entry that are not whole numbers, a reason with an accept, a batch that waits no more, the accept of a refused batch, an unregistered person and an entry with no head
- **THEN** each call throws, and its message is the case's snapshot, which says why

### Requirement: Each build gives each example's acts

Each build of `boom-judge` SHALL give, for each act of an example's `acts`, asked as its `asked` gives it, the example's `signed` and `signed_data`.

#### Scenario: An example's acts by the native judge

- **WHEN** boom's test brings each example's events into a new store and asks the judge for each act of the example's `acts`
- **THEN** the judge gives each act's `signed` and `signed_data`, in the order of `acts`

#### Scenario: An example's acts by the WebAssembly judge

- **WHEN** the WebAssembly test replays each example into SQLite in memory and asks the module for each act of the example's `acts`
- **THEN** the module gives each act's `signed` and `signed_data`, in the order of `acts`

#### Scenario: An act that the WebAssembly judge does not make

- **WHEN** the WebAssembly test compares a replay with an example whose first act gives a `signed` that the judge does not give
- **THEN** the comparison fails, naming the example, `acts` and the act
