## MODIFIED Requirements

### Requirement: A leaf is the hash of its event's place, name, writer and arguments

A leaf SHALL be the SHA-256 of the byte 0 and the JSON object, in the canonical form of RFC 8785, of `args`, the SHA-256 of the event's arguments in that form, `client` and `session`, the client id and the session id that LiveStore records with the event, `name`, `number` and `parent`, the number before it. Each hash SHALL be 64 lowercase hexadecimal characters.

#### Scenario: A leaf computed

- **WHEN** `boom log --json` gives an entry
- **THEN** its `leaf` is the SHA-256 of the byte 0 and that object, computed by a test from the entry's event, with no boom code

#### Scenario: An argument changed

- **WHEN** the arguments of an event change and nothing else of it
- **THEN** its leaf changes

#### Scenario: The claim's example

- **WHEN** boom computes the leaf of the event `v1.Example` at number 1, parent 0, client `c1` and session `s1`, with the arguments `{"b":2,"a":"x"}`
- **THEN** the leaf is `16e7186af3ca46dd7f44e1ec50a2a48ba961cbdb00dc88f66b98359d05e2b138`
