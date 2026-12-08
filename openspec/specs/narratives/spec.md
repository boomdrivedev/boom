# narratives Specification

## Purpose
What boom keeps of a narrative: an explanation in its author's words,
with a title, a body of Markdown text, and the claims that it includes,
each at the version that it meant. A person reads it, accepts it or
rejects it, and no one checks it
(`views-computed-from-the-ledger`, `a-link-remembers-the-version-it-meant`,
`claims-cite-claims-by-name`).

## Requirements

### Requirement: A narrative has a title and a body

`boom propose narrative <name> "<title>" --body <file>` SHALL propose a version of a narrative. The statement SHALL be the title. Boom SHALL refuse a narrative with no `--body`. Boom SHALL refuse a body that is not UTF-8 text. Boom SHALL keep the body as a blob, by its fingerprint. A narrative SHALL bind one level.

#### Scenario: A narrative proposed

- **WHEN** `boom propose narrative boom-end-to-end "Boom, end to end" --body narrative.md --repository boom --provenance run-1` runs
- **THEN** boom exits 0, and `boom show boom-end-to-end --json` gives a narrative with one proposed version, the title as its statement, and the bytes of `narrative.md` as its body

#### Scenario: A narrative with no body

- **WHEN** an agent proposes a narrative with no `--body`
- **THEN** boom exits 2 and says that a narrative needs a body, and boom appends nothing

#### Scenario: A body that is not text

- **WHEN** an agent proposes a narrative whose body file holds bytes that are not UTF-8
- **THEN** boom exits 2 and says that the body of a narrative is UTF-8 text, and boom appends nothing

### Requirement: A narrative includes claims at the version it meant

`--includes <name>` and `--includes <name>@<version>` SHALL name a claim that the narrative includes. Boom SHALL resolve each as it resolves `--source`. Boom SHALL refuse `--includes` on a claim that is not a narrative. Boom SHALL refuse an include that names a narrative.

#### Scenario: A name stores its accepted version

- **WHEN** `status-read-from-events@<v1>` is accepted, and an agent proposes a narrative with `--includes status-read-from-events`
- **THEN** the entry of the proposal stores the edge `includes` to `status-read-from-events@<v1>`

#### Scenario: A claim that the store does not hold

- **WHEN** an agent proposes a narrative with `--includes record-0005`, and no claim has that name
- **THEN** boom exits 2 and names `record-0005`, and boom appends nothing

#### Scenario: Includes on a decision

- **WHEN** an agent proposes a decision with `--includes status-read-from-events`
- **THEN** boom exits 2 and says that only a narrative includes claims, and boom appends nothing

#### Scenario: A narrative included

- **WHEN** an agent proposes a narrative with `--includes boom-end-to-end`, and `boom-end-to-end` is a narrative
- **THEN** boom exits 2 and says that a narrative includes claims of other kinds, and boom appends nothing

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

### Requirement: A narrative is judged by a person and never checked

A person SHALL accept or reject a version of a narrative with `boom accept` or `boom reject` and a key, as for each claim. One `boom accept` SHALL take a narrative with the claims that it includes. No hook SHALL give a narrative. Session start SHALL give no line for a narrative.

#### Scenario: A design accepted with one touch

- **WHEN** an agent proposes two invariants and a narrative that includes them, and ada runs `boom accept` with the three versions and ada's key
- **THEN** boom exits 0, the key signs one time, and the three versions are accepted

#### Scenario: Session start gives no narrative

- **WHEN** a narrative with two open notes and an invariant are accepted for `shop`, and a session starts in a worktree of `shop`
- **THEN** the text gives the statement of the invariant as a rule, and no line names the narrative or its notes

### Requirement: boom show gives a narrative

For a narrative, `boom show <name>` and `boom show <name>@<version>` SHALL give the title, the body and each included claim as `<name>@<version>`. They SHALL give each note on the version with its name, person, paragraph, words, and `open` or its answer. Boom SHALL mark an included version out of date when its claim has another accepted version.

#### Scenario: An include out of date

- **WHEN** a narrative includes `status-read-from-events@<v1>`, and a person then accepts `status-read-from-events@<v2>`
- **THEN** `boom show <narrative>` marks the include out of date, and names `<v2>`

#### Scenario: An open note shown

- **WHEN** chuck writes a note on paragraph 3 of a narrative's version
- **THEN** `boom show <name>@<version> --json` gives the note with its name, `chuck`, paragraph 3, its words and `open`

### Requirement: A narrative binds one level

A narrative SHALL bind one of these: the whole system, one repository, or one context. Boom SHALL refuse a narrative whose attachment names two repositories, two contexts, or a repository and a context, and SHALL say that a narrative binds one level. A narrative SHALL name no view: an outline holds it by name.

#### Scenario: A narrative of one repository

- **WHEN** an agent proposes a narrative with `--repository boom`
- **THEN** boom exits 0

#### Scenario: A narrative of two repositories

- **WHEN** an agent proposes a narrative with `--repository boom --repository sluice`
- **THEN** boom exits 2 and says that a narrative binds one level, and boom appends nothing

#### Scenario: A narrative of a repository and a context

- **WHEN** `sluice-host-process` is a context of the store, and an agent proposes a narrative with `--repository sluice --context sluice-host-process`
- **THEN** boom exits 2 and says that a narrative binds one level, and boom appends nothing

#### Scenario: An amendment keeps one level

- **WHEN** `boom-end-to-end@<v1>` binds `boom`, and an agent proposes a narrative with `--amends <v1>` and no `--repository`
- **THEN** boom exits 0, and the new version binds `boom`

### Requirement: A diagram in a body is its source

A body SHALL give a diagram as a fenced code block whose language is `mermaid`. Boom SHALL count the block as one paragraph of kind `code`, and SHALL keep its source as the bytes of the body. `boom show` SHALL give the source.

#### Scenario: A diagram is a paragraph

- **WHEN** a narrative's body is a heading and a fenced `mermaid` code block that holds `flowchart LR` and `a --> b`, and `boom show <name>@<version> --json` runs
- **THEN** `paragraphs` gives two paragraphs, of the kinds `heading` and `code`, and the fingerprint of paragraph 2 is that of the bytes of the block in the body

### Requirement: A narrative's image is read beside its body

For a narrative, `boom propose --body <file>` SHALL read each image that the body names by a relative path, in the folder of the file or a folder under it. Boom SHALL keep each image as a blob, by the SHA-256 of its bytes. In the body that it keeps, boom SHALL write the address of each image as `blob:sha256-<hex>`, and SHALL change no other byte. Boom SHALL NOT change the file on the disk.

#### Scenario: An image beside the body

- **WHEN** the folder of `narrative.md` holds `parts.svg`, the body holds `![The parts](parts.svg)`, and an agent proposes the narrative with `--body narrative.md`
- **THEN** boom exits 0, `boom show <name>@<version>` gives the body with `![The parts](blob:sha256-<hex>)`, where `<hex>` is the SHA-256 of the bytes of `parts.svg`, and `narrative.md` is as it was

#### Scenario: An image in a folder under the body's

- **WHEN** the body of `narrative.md` holds `![The flow](images/flow.png)`, and `images/flow.png` is a PNG beside `narrative.md`
- **THEN** boom exits 0, and the kept body holds `![The flow](blob:sha256-<hex>)` for the bytes of `images/flow.png`

#### Scenario: One image named two times

- **WHEN** the body names `parts.svg` in two paragraphs, and an agent proposes the narrative
- **THEN** the kept body names `blob:sha256-<hex>` in both paragraphs, and the version names the image one time

### Requirement: An image is SVG, PNG, JPEG or WebP of 1 MiB or less

Boom SHALL read the type of an image from its bytes, and never from its file's name. An image SHALL be SVG, PNG, JPEG or WebP, of 1 MiB or less. An SVG SHALL be UTF-8 text whose root element is `svg`. Boom SHALL refuse a narrative that names an image of another type, an image larger than 1 MiB, or a file that boom cannot read, SHALL name the image, and SHALL append nothing.

#### Scenario: An image of another type

- **WHEN** the body names `flow.gif`, a GIF beside the body, and an agent proposes the narrative
- **THEN** boom exits 2, names `flow.gif` and says that an image is SVG, PNG, JPEG or WebP, and boom appends nothing

#### Scenario: An image larger than 1 MiB

- **WHEN** the body names `shot.png`, a PNG of 1 048 577 bytes
- **THEN** boom exits 2, names `shot.png` and its size, and says that an image is 1 MiB or less, and boom appends nothing

#### Scenario: A PNG with the name of an SVG

- **WHEN** the body names `parts.svg`, whose bytes are a PNG of 2 000 bytes, and an agent proposes the narrative
- **THEN** boom exits 0, and the page serves the image as `image/png`

#### Scenario: A file that is not there

- **WHEN** the body names `parts.svg`, and the folder of the body holds no such file
- **THEN** boom exits 2 and names `parts.svg`, and boom appends nothing

### Requirement: A narrative's image is a path beside its body or a kept image

An image of a narrative SHALL name a relative path beside its body, or `blob:sha256-<hex>`. Boom SHALL refuse an absolute path, a path that leaves the folder of the body, and an address with a scheme of another host, and SHALL name the address. A `blob:sha256-<hex>` address SHALL name an image that the store holds, checked as a file is. Boom SHALL refuse one that the store does not hold.

#### Scenario: A path that leaves the folder of the body

- **WHEN** the body names `../parts.svg`, and an agent proposes the narrative
- **THEN** boom exits 2, names `../parts.svg` and says that an image is a file beside the body, and boom appends nothing

#### Scenario: An image of another host

- **WHEN** the body names `https://example.com/parts.svg`, and an agent proposes the narrative
- **THEN** boom exits 2, names the address and says that an image is a file beside the body, and boom appends nothing

#### Scenario: A kept image named again

- **WHEN** `<v1>` names the image `<hex>`, and an agent proposes `--amends <v1>` with a body that names `blob:sha256-<hex>` and no file beside it
- **THEN** boom exits 0, and the new version names `<hex>` in its images

#### Scenario: A kept image that the store does not hold

- **WHEN** the body names `blob:sha256-<hex>`, and the store holds no blob `<hex>`
- **THEN** boom exits 2 and names `blob:sha256-<hex>`, and boom appends nothing

### Requirement: A narrative's version names its images

A narrative's version SHALL name the fingerprint of each image of its body in `images`, in the order of the body, each one time. `boom show <name>@<version> --json` SHALL give `images`. The event of the entry SHALL carry each image that no event before it carries. A version of another kind SHALL name no image, and boom SHALL keep its body as written.

#### Scenario: The images of a version

- **WHEN** the body names `parts.svg` and then `flow.png`, and `boom show <name>@<version> --json` runs
- **THEN** `images` gives the fingerprint of `parts.svg` and then that of `flow.png`

#### Scenario: Each image carried by its event

- **WHEN** an agent proposes a narrative whose body names `parts.svg`, and the store holds no blob of its bytes
- **THEN** the event of the proposal carries the blob of `parts.svg`, with the blob of the body

#### Scenario: An image that two versions name

- **WHEN** `<v1>` names `parts.svg`, and an agent proposes `<v2>` with a new body that names the same `parts.svg`
- **THEN** the event of `<v2>` carries the blob of its body and no blob of `parts.svg`, and `<v2>` names the image in its images

#### Scenario: A decision's body with an image

- **WHEN** an agent proposes a decision whose body holds `![The parts](parts.svg)`
- **THEN** boom exits 0, keeps the body as written, and the version names no image

### Requirement: An image alone is a paragraph of the kind image

A paragraph of text whose content is one image, with white space alone around it, SHALL be one paragraph of the kind `image`. An image inside a paragraph of text SHALL be part of that paragraph.

#### Scenario: An image alone

- **WHEN** a narrative's body is a heading, `![The parts](blob:sha256-<hex>)` alone, and a paragraph of text, and `boom show <name>@<version> --json` runs
- **THEN** `paragraphs` gives three paragraphs, of the kinds `heading`, `image` and `text`

#### Scenario: An image in a sentence

- **WHEN** a paragraph of a body holds `See ![the parts](blob:sha256-<hex>) here.`
- **THEN** `paragraphs` gives the paragraph as one paragraph of the kind `text`
