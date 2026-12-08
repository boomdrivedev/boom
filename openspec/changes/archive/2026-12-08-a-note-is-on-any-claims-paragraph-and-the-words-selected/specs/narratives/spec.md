## MODIFIED Requirements

### Requirement: The paragraphs of a body

Boom SHALL read a body as CommonMark with tables. Boom SHALL number the paragraphs of a body from 1, in order, after the version's statement, which is its paragraph 0. A paragraph SHALL be one block at the top of the body, or one item of a list at the top of the body. A block is a heading, a paragraph of text, a code block, a block quote or a table. A thematic break SHALL NOT be a paragraph.

#### Scenario: A heading, text and a list

- **WHEN** a narrative's body is a heading, a paragraph of text, and a list of two items, and `boom show <name>@<version> --json` runs
- **THEN** `paragraphs` gives the statement as paragraph 0 and four paragraphs, numbered 1 to 4, of the kinds `heading`, `text`, `item` and `item`

#### Scenario: A nested list

- **WHEN** an item of a list at the top of a body holds a nested list of three items
- **THEN** `paragraphs` gives the item as one paragraph, and no paragraph for an item of the nested list

#### Scenario: A thematic break

- **WHEN** a body holds two paragraphs of text with a thematic break between them
- **THEN** `paragraphs` gives the statement and two paragraphs

### Requirement: boom show gives the paragraphs of a version

The fingerprint of a paragraph SHALL be the first 12 hexadecimal characters of the SHA-256 of its bytes in the body, and of the statement's bytes for paragraph 0. For a version of any claim, `boom show <name>@<version> --json` SHALL give `paragraphs`: the statement as paragraph 0, of the kind `statement`, then each paragraph of the body, each with its number, fingerprint, kind and words. `--paragraphs` SHALL give the same in words.

#### Scenario: A paragraph's fingerprint

- **WHEN** paragraph 2 of a narrative's body is the bytes `Boom keeps claims.`, and `boom show <name>@<version> --json` runs
- **THEN** the fingerprint of paragraph 2 is the first 12 hexadecimal characters of the SHA-256 of those bytes

#### Scenario: The statement as paragraph 0

- **WHEN** an invariant's version has the statement `A record never holds its status.` and no body, and `boom show <name>@<version> --json` runs
- **THEN** `paragraphs` gives one paragraph, number 0, of the kind `statement`, whose fingerprint is the first 12 hexadecimal characters of the SHA-256 of the statement's bytes and whose words are the statement

#### Scenario: The paragraphs of a decision in words

- **WHEN** a decision's body is the heading `## Context` and one paragraph of text, and `boom show <name>@<version> --paragraphs` runs
- **THEN** boom exits 0 and gives three lines: `¶0 statement: ` and the statement, `¶1 heading: Context`, and `¶2 text: ` and the words of the paragraph

#### Scenario: The paragraphs of a claim with no version named

- **WHEN** `boom show <name> --paragraphs` runs
- **THEN** boom exits 2 and says that `--paragraphs` gives the paragraphs of one version, `<name>@<version>`
