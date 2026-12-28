## RENAMED Requirements

- FROM: `### Requirement: Only a withdrawal and a send count with no signature`
- TO: `### Requirement: A withdrawal, a send and a note count with no signature`

## REMOVED Requirements

### Requirement: A note names what it meant

**Reason**: No key signs a note, so `boom note` takes no `--key`, and takes its person from `--person` as `boom send` does.

**Migration**: "Boom refuses a note that it cannot place or whose writer it cannot tell" holds each refusal.

## MODIFIED Requirements

### Requirement: A person writes a note on a paragraph

`boom note <name>@<version> --paragraph <n> "<words>"` SHALL append one entry with the act `noted`. It SHALL hold the claim's name, the version, the paragraph number, its fingerprint and the words. Its actor SHALL be the person, by name, with no signature, and no key SHALL be asked. The person SHALL be the one that `--person <name>` names, else the one person that the store registers.

#### Scenario: A note written

- **WHEN** the store registers ada only, Boom's settings name ada's key, and `boom note boom-end-to-end@<version> --paragraph 3 "Say what a drive is."` runs
- **THEN** boom exits 0, and the log gets one `noted` entry whose actor is `ada`, with no signature, for paragraph 3 of that version, it counts, and no key is asked

#### Scenario: A note on an invariant's statement

- **WHEN** the store registers ada only, Boom's settings name ada's key, and `boom note status-read-from-events@<version> --paragraph 0 "Say which record."` runs
- **THEN** boom exits 0, and the log gets one `noted` entry of ada for paragraph 0 of that version, whose fingerprint is the first 12 hexadecimal characters of the SHA-256 of the invariant's statement

#### Scenario: A note on a paragraph of a decision's body

- **WHEN** a decision's version has a body of four paragraphs, and ada runs `boom note <decision>@<version> --paragraph 2 "Name the other option."`
- **THEN** boom exits 0, and the log gets one `noted` entry of ada for paragraph 2 of that version, with the fingerprint that `boom show <decision>@<version> --json` gives paragraph 2

#### Scenario: Two persons

- **WHEN** the store registers ada and bo, and `boom note` runs with `--person bo`
- **THEN** boom exits 0, no key is asked, and the log gets one `noted` entry whose actor is `bo`, with no signature

#### Scenario: A key that no person holds

- **WHEN** `boom note` runs with `--key` and a key that the store registers to no one
- **THEN** boom exits 2, names `--key` as an argument that `boom note` does not take, and appends nothing

#### Scenario: No key

- **WHEN** the store registers ada only, Boom's settings name no key, and `boom note` runs
- **THEN** boom exits 0, and the log gets one `noted` entry of ada with no signature, which counts

### Requirement: A withdrawal, a send and a note count with no signature

The judge SHALL count an entry of a person with no signature only if its act is `withdrawn`, `sent` of rule set 6 or later, or `noted` of rule set 0, 1, or 11 or later. A signed `noted` entry of rule set 11 or later SHALL count for nothing. The store SHALL register the person before that entry. An entry of an agent with the act `noted` SHALL count for nothing.

#### Scenario: An unsigned accept

- **WHEN** another program commits to the store an `accepted` entry of ada with no signature
- **THEN** the entry counts for nothing, and the version stays proposed

#### Scenario: A note from an agent

- **WHEN** another program commits to the store a `noted` entry whose actor is an agent
- **THEN** the entry counts for nothing, and `boom show` gives no note

#### Scenario: A signed withdrawal

- **WHEN** another program commits to the store a `withdrawn` entry of ada, signed by ada's key, that names a version ada proposed
- **THEN** the entry counts for nothing, and the version stays proposed

#### Scenario: An unsigned note of rule set 2

- **WHEN** another program commits to the store a `noted` entry of ada of rule set 2 with no signature
- **THEN** the entry counts for nothing, and `boom log --json` says that a note is signed

#### Scenario: An unsigned send of rule set 6

- **WHEN** another program commits to the store a `sent` entry of ada of rule set 6 with no signature that names ada's one note not yet sent
- **THEN** the entry counts, and `boom send` then says that no note waits to be sent

#### Scenario: An unsigned note of rule set 5

- **WHEN** the log holds a `noted` entry of ada of rule set 5 with no signature
- **THEN** the entry counts for nothing, and `boom log --json` says that a note is signed

#### Scenario: An unsigned note of rule set 10

- **WHEN** the log holds a `noted` entry of ada of rule set 10 with no signature, and one of rule set 10 that ada's key signed
- **THEN** the first counts for nothing, and `boom log --json` says that a note is signed, and the second counts

#### Scenario: An unsigned note of rule set 11

- **WHEN** another program commits to the store a `noted` entry of ada of rule set 11 with no signature, and ada is registered
- **THEN** the entry counts, and `boom show` gives the note as open

#### Scenario: A signed note of rule set 11

- **WHEN** another program commits to the store a `noted` entry of ada of rule set 11 that ada's key signed
- **THEN** the entry counts for nothing, and `boom log --json` says that a note carries the person's name and no signature

#### Scenario: A note of a person whom the store does not register

- **WHEN** another program commits to the store a `noted` entry of cy of rule set 11 with no signature, and the store does not register cy
- **THEN** the entry counts for nothing

## ADDED Requirements

### Requirement: Boom refuses a note that it cannot place or whose writer it cannot tell

Boom SHALL refuse a note, and append nothing, if one of these is true:

- `--person` names a person that the store does not register.
- The store registers several persons, and the command gives no `--person`.
- The store holds no such version.
- The version has no paragraph with that number.
- The words are empty.
- The command gives `--provenance`.
- The command gives `--key`, which a note does not take.

#### Scenario: A person not registered

- **WHEN** `boom note <name>@<version> --paragraph 1 "<words>" --person cy` runs, and the store does not register cy
- **THEN** boom exits 2 and says that cy is not registered, and appends nothing

#### Scenario: A version that the store does not hold

- **WHEN** `boom note status-read-from-events@000000000000 --paragraph 0 "<words>"` runs, and the store holds no such version
- **THEN** boom exits 2 and says that the store holds no version `status-read-from-events@000000000000`, and boom appends nothing

#### Scenario: A paragraph the version does not have

- **WHEN** `boom note <name>@<version> --paragraph 40 "<words>"` runs on a version with 12 paragraphs
- **THEN** boom exits 2 and says that the version has its statement, paragraph 0, and 12 paragraphs, and boom appends nothing

#### Scenario: A note on an invariant

- **WHEN** `boom note status-read-from-events@<version> --paragraph 1 "<words>"` runs, and the invariant's version has no body
- **THEN** boom exits 2 and says that the version has its statement, paragraph 0, alone, and boom appends nothing

#### Scenario: An agent's note

- **WHEN** `boom note <name>@<version> --paragraph 1 "<words>" --provenance run-1` runs
- **THEN** boom exits 2 and says that only a person writes a note, and boom appends nothing

#### Scenario: A key given

- **WHEN** `boom note <name>@<version> --paragraph 1 "<words>" --key <ada's key>` runs
- **THEN** boom exits 2, names `--key` as an argument that `boom note` does not take, no key signs, and boom appends nothing

#### Scenario: Two persons and no --person

- **WHEN** the store registers ada and bo, and `boom note` runs with no `--person`
- **THEN** boom exits 2 and says that `--person` names the person who writes, and appends nothing

### Requirement: A note is taken on any version that the store holds

Boom SHALL take a person's note on each version that the store holds, whatever its status: proposed, accepted, superseded, rejected or withdrawn. Where the cloud does not hold the version's proposal yet, Boom SHALL write the note at once and wait for no push. The entry SHALL name neither `read_up_to` nor `signers_last_act`.

#### Scenario: A version of each status

- **WHEN** the store holds a proposed, an accepted, a superseded, a rejected and a withdrawn version, and ada runs `boom note` on each
- **THEN** each exits 0, the log gets one `noted` entry for each with no signature, each counts, and no key is asked

#### Scenario: A newer draft while the person writes

- **WHEN** ada reads the draft `money-has-currency@<v1>`, an agent proposes `<v2>`, which amends it, and ada's note on paragraph 0 of `<v1>` is then written
- **THEN** the entry counts, `boom show money-has-currency` gives the note as open, on `<v1>`, and Boom refuses a next version of the claim that does not answer it

#### Scenario: A version that the cloud does not hold yet

- **WHEN** the host cannot reach the cloud, a claim's version waits that it has not pushed, and ada runs `boom note` on it
- **THEN** it exits 0, no key is asked, and the log gets ada's `noted` entry, which counts and names no `read_up_to`
