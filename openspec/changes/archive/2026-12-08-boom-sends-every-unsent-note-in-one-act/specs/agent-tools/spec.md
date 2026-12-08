## RENAMED Requirements

- FROM: `### Requirement: No tool writes a note`
- TO: `### Requirement: No tool writes or sends a note`

## MODIFIED Requirements

### Requirement: No tool writes or sends a note

No tool SHALL write a note, send a person's notes or serve a page. Boom SHALL name `note`, `send` and `page` as absent. The instructions of `boom mcp` SHALL say that only a person writes a note, on the page or with `boom note`, and that only a person sends their notes, with Send on the page or with `boom send`.

#### Scenario: A note asked of the server

- **WHEN** an agent calls `note` with a version of a narrative, a paragraph and words
- **THEN** boom answers with the JSON-RPC error `-32602` naming `note`, and the log is as it was

#### Scenario: A send asked of the server

- **WHEN** chuck has a note not yet sent, and an agent calls `send`
- **THEN** boom answers with the JSON-RPC error `-32602` naming `send`, and the log is as it was

#### Scenario: The instructions name the note

- **WHEN** a client sends `initialize`
- **THEN** the `instructions` of the result say that only a person writes a note, and name `boom page` and `boom note`

#### Scenario: The instructions name the send

- **WHEN** a client sends `initialize`
- **THEN** the `instructions` of the result say that only a person sends their notes, and name `boom send`
