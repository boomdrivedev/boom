# Spec Delta

## MODIFIED Requirements

### Requirement: Only a person accepts or rejects

`boom accept <name>@<version> --key <key>` and `boom reject <name>@<version> --reason <text> --key <key>` SHALL each append a person's signed entry. With no `--key` and no key in Boom's settings, Boom SHALL refuse an accept or a reject, and say that only a person accepts or rejects. An unsigned one in the log SHALL count for nothing. A reject SHALL carry its reason, but a send back that names a note and a drop MAY carry none.

#### Scenario: An agent's accept

- **WHEN** `boom accept refund-within-payment@<version>` runs with no `--key`, and Boom's settings name no key
- **THEN** it exits 2 saying only a person accepts, and the version stays proposed

#### Scenario: A person accepts an agent's proposal

- **WHEN** ada accepts, with ada's key, a version an agent proposed
- **THEN** the version stands, and its `accepted` entry names ada

#### Scenario: A reject with no reason

- **WHEN** `boom reject <name>@<version> --key <ada's key>` runs with no `--reason`
- **THEN** it exits 2 saying a reject gives its reason, and nothing is appended

### Requirement: Several versions rejected together

`boom reject` SHALL take several `<name>@<version>` targets with one `--reason` and one `--key`. It SHALL write one `rejected` entry that names each version, in the order given, with the reason. Boom SHALL judge that entry whole before the key signs it, and the key SHALL sign it one time. A refusal of any version SHALL name it, and nothing is signed or appended. Its answer SHALL be `boom-reject/4` and list each version under `rejected`.

#### Scenario: Three rejected together

- **WHEN** ada runs `boom reject <a>@<version> <b>@<version> <c>@<version> --reason "stray drafts" --key <ada's key> --json` for three versions an agent proposed
- **THEN** it exits 0 and lists the three under `rejected`, and each is `rejected` with the reason. The key of ada signs one time, and the log gets one `rejected` entry that names the three

#### Scenario: One of them refused

- **WHEN** one of the three is accepted
- **THEN** it exits 2 naming that version, ada's key signs nothing, and the log is as it was

#### Scenario: Rejected again

- **WHEN** ada runs that reject again
- **THEN** it exits 0 and lists the three under `rejected`, the key signs nothing, and the log does not change

#### Scenario: Two versions of one claim

- **WHEN** two versions of one claim wait, neither amends the other, and ada rejects both together
- **THEN** it exits 0, and both are `rejected`

#### Scenario: One version keeps its form

- **WHEN** ada rejects one version
- **THEN** its `rejected` entry names it by `name` and `version`, as a reject did before this change

#### Scenario: A reject that says neither

- **WHEN** ada runs `boom reject <a>@<version> --reason "stray" --key <ada's key> --json`
- **THEN** its answer's `format` is `boom-reject/4`, with `round` null and `notes` empty, and its entry holds no `round`

## ADDED Requirements

### Requirement: A person sends versions back with their open notes

`boom reject <targets> --send-back` SHALL write one `rejected` entry that says `round` `send_back` and names each note of each claim that it rejects that no version answers once the reject counts, in the order written. Before the key signs, it SHALL write on standard error each note that it names. Boom SHALL refuse a send back that names no note and gives no reason. Its answer SHALL give `round` `send_back` and each note under `notes`.

#### Scenario: A narrative with two open notes

- **WHEN** chuck wrote notes on paragraphs 2 and 3 of `boom-end-to-end@<v>`, and runs `boom reject boom-end-to-end@<v> --send-back --key <chuck's key> --json`
- **THEN** it exits 0, chuck's key signs one time, the one `rejected` entry says `send_back` and names the two notes, `boom-end-to-end@<v>` is `rejected`, and `notes` gives each note with its paragraph and its words

#### Scenario: A note whose answer is sent back

- **WHEN** a note on `boom-end-to-end@<v1>` is answered by `boom-end-to-end@<v2>`, and chuck sends `<v2>` back
- **THEN** the send back names the note on `<v1>`, and `boom show boom-end-to-end` gives it as open

#### Scenario: The notes before the key

- **WHEN** chuck sends back `boom-end-to-end@<v>`, which has two open notes
- **THEN** standard error says that the send back takes 1 version and 2 notes, then gives each note with its paragraph and its words, each on its line, before the key signs

#### Scenario: No note and no reason

- **WHEN** chuck runs `boom reject money-has-currency@<v> --send-back`, and the claim has no open note
- **THEN** it exits 2 and says that a send back names an open note or gives its reason, the key signs nothing, and nothing is appended

#### Scenario: No note and a reason

- **WHEN** chuck runs `boom reject money-has-currency@<v> --send-back --reason "Name the currency's code."`
- **THEN** it exits 0, and the entry says `send_back`, names no note and holds the reason

### Requirement: A person drops versions

`boom reject <targets> --drop` SHALL write one `rejected` entry that says `round` `drop` and names no note, with the reason where one is given. Boom SHALL refuse `--drop` with `--send-back`. Its answer SHALL give `round` `drop` and `notes` empty.

#### Scenario: A drop with no reason

- **WHEN** chuck runs `boom reject boom-end-to-end@<v> --drop --json`, and Boom's settings name chuck's key
- **THEN** it exits 0, the one `rejected` entry says `drop` and names no note, and `boom-end-to-end@<v>` is `rejected`

#### Scenario: A drop and a send back

- **WHEN** chuck runs `boom reject boom-end-to-end@<v> --drop --send-back`
- **THEN** it exits 2 and says that a reject drops or sends back, not both, and nothing is appended

### Requirement: The judge holds a send back to the open notes of what it rejects

From rule set 4, a `rejected` entry MAY say `round`, `send_back` or `drop`, and a send back MAY name `notes`. The entry SHALL count for nothing where it says `round` under an earlier rule set, names notes without `send_back`, names one note twice, says `send_back` with no note and an empty reason, or names a note that the log lacks, of a claim it does not reject, or that a version answers which it does not reject.

#### Scenario: A note of another narrative

- **WHEN** another program commits a send back of `boom-end-to-end@<v>`, signed by chuck, that names a note of `change-records`
- **THEN** the entry counts for nothing, and `boom-end-to-end@<v>` stays proposed

#### Scenario: A round under rule set 3

- **WHEN** another program commits a `rejected` entry of rule set 3, signed by chuck, that says `round` `drop`
- **THEN** the entry counts for nothing, and the version stays proposed

#### Scenario: A note answered by a version that stands

- **WHEN** a note on `boom-end-to-end@<v1>` is answered by `<v2>`, which chuck accepted, and another program commits a send back of a third version that names that note
- **THEN** the entry counts for nothing, and the third version stays proposed
