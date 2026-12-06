## MODIFIED Requirements

### Requirement: Long text stored once by its fingerprint

boom SHALL store the body of a version as a blob named by the SHA-256 of its bytes, carried once in the store, by the event of the first entry that names it; the version SHALL name the blob's fingerprint, and a blob whose bytes do not hash to its name SHALL be reported as unreadable, never shown. A body SHALL be 262 144 bytes (256 KiB) or less: boom SHALL refuse a larger body, name its size and the limit, and append nothing.

#### Scenario: One body, two versions

- **WHEN** two versions of a claim are proposed with the same body file
- **THEN** the store holds one blob for that body, and both versions name its fingerprint

#### Scenario: A body read back

- **WHEN** `boom show <name>@<version>` runs for a version proposed with a body
- **THEN** the body's text is given, exactly the bytes proposed

#### Scenario: A blob altered

- **WHEN** a blob's bytes are changed in the store's table of blobs and `boom show <name>@<version>` asks for the version that names it
- **THEN** it exits 3 naming the fingerprint whose bytes no longer match, and shows no body

#### Scenario: A body larger than 256 KiB

- **WHEN** an agent proposes an invariant whose body file is 262 145 bytes of text
- **THEN** boom exits 2, says that the body is 262 145 bytes and that a body is 256 KiB or less, and boom appends nothing
