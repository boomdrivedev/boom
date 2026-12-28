## MODIFIED Requirements

### Requirement: A person's act is signed with the person present

Except a withdrawal, a send, and a note of rule set 0, 1, or 11 or later, an entry whose actor is a person SHALL carry an SSH signature, namespace `boom`, over the entry's signed part. The key SHALL be a key that the person holds at the entry's place, with the security key's user-presence flag set. boom SHALL verify it before it writes the entry and whenever it reads it.

#### Scenario: Signed without presence

- **WHEN** an accept is signed by the person's registered key with the user-presence flag unset
- **THEN** it exits 2 saying the signature does not show its person present, and nothing is appended

#### Scenario: Signed by a key not registered

- **WHEN** `boom accept` is run with a key the store does not register
- **THEN** it exits 2 saying the key is not registered, and nothing is appended

#### Scenario: A note signed

- **WHEN** the log holds a `noted` entry of ada of rule set 10 that ada's key signed
- **THEN** boom verifies the signature, and the entry counts

#### Scenario: A note with no signature

- **WHEN** ada, registered, writes a note with `boom note`, and Boom's settings name no key
- **THEN** the `noted` entry names ada and carries no signature, and it counts

#### Scenario: A withdrawal with no signature

- **WHEN** ada, registered, withdraws a version that ada proposed, with `boom withdraw --person ada` and no `--key`
- **THEN** the `withdrawn` entry names ada and carries no signature, and it counts

#### Scenario: A send with no signature

- **WHEN** ada, registered, sends a note with `boom send`, and Boom's settings name no key
- **THEN** the `sent` entry names ada and carries no signature, and it counts

### Requirement: An act that cannot be written asks for no touch

Before a person's key signs an act, on the command line or on the page, boom SHALL look whether the rules allow its entry as the store stands, and whether the store, as the cloud speaks it, takes its event. Where either does not, boom SHALL refuse at once with the words of the commit's refusal, ask no key and append nothing. For an event, it SHALL also say what to do. What changes after the look SHALL be judged at the commit.

#### Scenario: An event that the store does not take

- **WHEN** the store does not offer the events of a key's add, a key's removal, a registration, an accept, a reject or an intent's accept, and ada runs that act with ada's key
- **THEN** boom exits 2, names the event and says what to do, ada's key is asked for no touch, and nothing is appended

#### Scenario: An event that the store takes

- **WHEN** the store offers the event of the act, and ada runs it with ada's key
- **THEN** ada's key is asked for one touch, and the act's entry counts

#### Scenario: An act that the rules refuse

- **WHEN** bo, who is no owner, adds a key to bo with bo's key
- **THEN** boom exits 2, bo's key is asked for no touch, and nothing is appended

#### Scenario: An act of the page

- **WHEN** the store does not offer `v1.Accepted`, and ada accepts a batch on `boom page`
- **THEN** the page answers 400, naming the event and what to do, ada's key is asked for no touch, and nothing is appended

#### Scenario: The first owner of a store

- **WHEN** the store would not take `v1.Registered`, and ada runs `boom init --person ada --key <ada's key>`
- **THEN** boom exits 2, ada's key is asked for no touch, and no store is made

### Requirement: An agent proposes

Except a withdrawal, a send and a note of a person, an entry with no signature SHALL be an agent's. It SHALL name its session or run as provenance from `--provenance`, and SHALL only propose or withdraw. An unsigned proposal or withdrawal of an agent with no provenance SHALL be refused. A person MAY propose by signing the proposal with `--key`.

#### Scenario: An agent's proposal

- **WHEN** `boom propose ... --provenance flume:place-7` runs with no `--key`
- **THEN** the `proposed` entry names an agent with the provenance `flume:place-7` and carries no signature

#### Scenario: No provenance

- **WHEN** `boom propose` runs with neither `--key` nor `--provenance`
- **THEN** it exits 2 saying an agent's proposal names its provenance, and nothing is appended

#### Scenario: An agent's withdrawal

- **WHEN** `boom withdraw <name>@<version> --reason "a duplicate" --provenance flume:place-7` runs for a version that an agent proposed
- **THEN** the `withdrawn` entry names an agent with the provenance `flume:place-7` and carries no signature

#### Scenario: A withdrawal with no author

- **WHEN** `boom withdraw <name>@<version> --reason "a duplicate"` runs with neither `--provenance` nor `--person`
- **THEN** it exits 2 saying a withdrawal names its author, and nothing is appended

### Requirement: A person's act signs with the key of the settings

`boom accept`, `boom reject`, `boom approve`, `boom register`, `boom key add`, `boom key remove`, `boom repo add`, `boom repo set`, `boom intent accept`, `boom intent reject`, `boom intent split`, `boom intent done`, `boom intent reopen` and `boom intent cancel` SHALL sign with the key of Boom's settings where no `--key` is given. `boom propose`, `boom intent propose` and `boom accept --waiting` SHALL take only `--key`.

#### Scenario: An accept with no --key

- **WHEN** the settings name ada's key, and ada runs `boom accept <narrative>@<version>` with no `--key`
- **THEN** it exits 0, ada's key signs one time, and one `accepted` entry names the narrative and each proposed version that it includes

#### Scenario: The batches listed with a key in the settings

- **WHEN** the settings name ada's key, and `boom accept --waiting` runs with no `--key`
- **THEN** it exits 0, gives each batch with its command and no `--key`, and the log does not change

#### Scenario: A key added with no --key

- **WHEN** the settings name ada's key, and ada runs `boom key add bo <bo's passkey's public key>` with no `--key`
- **THEN** it exits 0, ada's key signs one time, and the `key_added` entry names ada

#### Scenario: An accept of an intent with no --key

- **WHEN** the settings name ada's key, an agent's version of an intent waits, and ada runs `boom intent accept <name>@<version>` with no `--key`
- **THEN** it exits 0, ada's key signs one time, and the `intent_answered` entry names ada

#### Scenario: An intent proposed with no --key

- **WHEN** the settings name ada's key, and `boom intent propose <name> "<subject>"` runs with neither `--key` nor `--provenance`
- **THEN** it exits 2, says that an agent's proposal names its provenance, and no key signs

#### Scenario: A note with the key of the settings

- **WHEN** the store registers ada only, the settings name ada's key, and ada runs `boom note <name>@<version> --paragraph 0 "<words>"`
- **THEN** it exits 0, the `noted` entry names ada, and ada's key signs nothing

### Requirement: A person acts on what they had read

Boom SHALL write no signed accept, reject or act on an intent whose version was proposed after the entry that the act names as `read_up_to`. In a drive of the cloud, the command SHALL first wait for its own push, 5 seconds at most, and SHALL then exit 2 with `This proposal is not in the cloud yet.`, asking no key and appending nothing. An act on a version that stood in the log at that entry SHALL be written with the cloud out of reach.

#### Scenario: A proposal that the cloud does not hold

- **WHEN** the host cannot reach the cloud, a claim's version and an intent's version wait that it has not pushed, and ada runs `boom accept`, `boom reject`, `boom intent accept` and `boom intent reject` on them
- **THEN** each exits 2 and says `This proposal is not in the cloud yet.`, no key is asked to sign, and the log is as it was

### Requirement: A person sends versions back with their open notes

`boom reject <targets> --send-back` SHALL write one `rejected` entry that says `round` `send_back` and names each note of each claim that it rejects that no version answers once the reject counts, in the order written. Before the key signs, it SHALL write on standard error each note that it names. Boom SHALL refuse a send back that names no note and gives no reason. Its answer SHALL give `round` `send_back` and each note under `notes`.

#### Scenario: A narrative with two open notes

- **WHEN** ada wrote notes on paragraphs 2 and 3 of `boom-end-to-end@<v>`, and runs `boom reject boom-end-to-end@<v> --send-back --key <ada's key> --json`
- **THEN** it exits 0, ada's key signs one time, the one `rejected` entry says `send_back` and names the two notes, `boom-end-to-end@<v>` is `rejected`, and `notes` gives each note with its paragraph and its words

#### Scenario: A note whose answer is sent back

- **WHEN** a note on `boom-end-to-end@<v1>` is answered by `boom-end-to-end@<v2>`, and ada sends `<v2>` back
- **THEN** the send back names the note on `<v1>`, and `boom show boom-end-to-end` gives it as open

#### Scenario: The notes before the key

- **WHEN** ada sends back `boom-end-to-end@<v>`, which has two open notes
- **THEN** standard error says that the send back takes 1 version and 2 notes, then gives each note with its paragraph and its words, each on its line, before the key signs

#### Scenario: No note and no reason

- **WHEN** ada runs `boom reject money-has-currency@<v> --send-back`, and the claim has no open note
- **THEN** it exits 2 and says that a send back names an open note or gives its reason, the key signs nothing, and nothing is appended

#### Scenario: No note and a reason

- **WHEN** ada runs `boom reject money-has-currency@<v> --send-back --reason "Name the currency's code."`
- **THEN** it exits 0, and the entry says `send_back`, names no note and holds the reason

#### Scenario: Notes with no signature

- **WHEN** ada wrote a note on `boom-end-to-end@<v1>` that no version answers, and a note on `<v2>`, which waits, neither with a signature, and runs `boom reject boom-end-to-end@<v2> --send-back`
- **THEN** it exits 0, ada's key signs one time, over a signed part that names both notes, and the entry counts
