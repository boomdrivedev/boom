## MODIFIED Requirements

### Requirement: A narrative's image is read beside its body

For a narrative, `boom propose --body <file>` SHALL read each image that the body names by a relative path, in the folder of the file or a folder under it. Boom SHALL keep each image as a file beside the store, by the SHA-256 of its bytes. In the body that it keeps, boom SHALL write the address of each image as `blob:sha256-<hex>`, and SHALL change no other byte. Boom SHALL NOT change the file on the disk.

#### Scenario: An image beside the body

- **WHEN** the folder of `narrative.md` holds `parts.svg`, the body holds `![The parts](parts.svg)`, and an agent proposes the narrative with `--body narrative.md`
- **THEN** boom exits 0, `boom show <name>@<version>` gives the body with `![The parts](blob:sha256-<hex>)`, where `<hex>` is the SHA-256 of the bytes of `parts.svg`, and `narrative.md` is as it was

#### Scenario: An image in a folder under the body's

- **WHEN** the body of `narrative.md` holds `![The flow](images/flow.png)`, and `images/flow.png` is a PNG beside `narrative.md`
- **THEN** boom exits 0, and the kept body holds `![The flow](blob:sha256-<hex>)` for the bytes of `images/flow.png`

#### Scenario: One image named two times

- **WHEN** the body names `parts.svg` in two paragraphs, and an agent proposes the narrative
- **THEN** the kept body names `blob:sha256-<hex>` in both paragraphs, and the version names the image one time

### Requirement: A narrative's image is a path beside its body or a kept image

An image of a narrative SHALL name a relative path beside its body, or `blob:sha256-<hex>`. Boom SHALL refuse an absolute path, a path that leaves the folder of the body, and an address with a scheme of another host, and SHALL name the address. A `blob:sha256-<hex>` address SHALL name an image that the machine keeps, checked as a file is. Boom SHALL refuse one that the machine does not keep.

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

- **WHEN** the body names `blob:sha256-<hex>`, and the machine keeps no file `<hex>`
- **THEN** boom exits 2 and names `blob:sha256-<hex>`, and boom appends nothing

## ADDED Requirements

### Requirement: A narrative's version names its images, which its event lists

A narrative's version SHALL name the fingerprint of each image of its body in `images`, in the order of the body, each one time. `boom show <name>@<version> --json` SHALL give `images`. The event of the entry SHALL list each image that no event before it names in its `files`, and SHALL carry none. A version of another kind SHALL name no image, and boom SHALL keep its body as written.

#### Scenario: The images of a version

- **WHEN** the body names `parts.svg` and then `flow.png`, and `boom show <name>@<version> --json` runs
- **THEN** `images` gives the fingerprint of `parts.svg` and then that of `flow.png`

#### Scenario: Each image listed by its event

- **WHEN** an agent proposes a narrative whose body names `parts.svg`, and no event names its bytes
- **THEN** the event of the proposal carries the blob of the body alone, and its `files` lists `parts.svg` by its fingerprint and size

#### Scenario: An image that two versions name

- **WHEN** `<v1>` names `parts.svg`, and an agent proposes `<v2>` with a new body that names the same `parts.svg`
- **THEN** the event of `<v2>` carries the blob of its body, its `files` is empty, and `<v2>` names the image in its images

#### Scenario: Three images of 1 MiB

- **WHEN** an agent proposes a narrative whose body names three PNG images of 1 048 576 bytes each
- **THEN** boom exits 0, the event of the proposal carries no image, and its arguments, written as JSON, are less than 16 384 bytes

#### Scenario: A decision's body with an image

- **WHEN** an agent proposes a decision whose body holds `![The parts](parts.svg)`
- **THEN** boom exits 0, keeps the body as written, and the version names no image

## REMOVED Requirements

### Requirement: A narrative's version names its images

**Reason**: No event carries an image: the event of the entry that names an image first lists it in its `files`, and the machine keeps it beside the store.

**Migration**: "A narrative's version names its images, which its event lists" holds the version's `images` as before, and each event that boom writes lists each image that it names first.
