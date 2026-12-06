## ADDED Requirements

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
