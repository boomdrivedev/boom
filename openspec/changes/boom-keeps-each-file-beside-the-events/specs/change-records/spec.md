## MODIFIED Requirements

### Requirement: Boom keeps the change's files by their fingerprints

Boom SHALL read each file under `openspec/changes/<name>` of the working folder, or under `--folder <path>`, and keep each file once beside the store by the SHA-256 of its bytes. `files` SHALL hold each file's path in the folder and its SHA-256, sorted by path. Boom SHALL refuse an empty folder, a symbolic link in it, and a file of more than 1 MiB.

#### Scenario: Each file by its fingerprint

- **WHEN** the folder holds `proposal.md`, `design.md`, `tasks.md` and `specs/change-records/spec.md`, and an agent records it
- **THEN** `files` holds the four paths, sorted, each with its SHA-256, and `boom show --artifact <the SHA-256 of tasks.md>` gives the bytes of `tasks.md`

#### Scenario: Each file listed by the event

- **WHEN** an agent records a change whose folder holds `proposal.md`, `design.md`, `tasks.md` and `specs/change-records/spec.md`
- **THEN** the event of the record carries no blob, and its `files` lists the SHA-256 and size of each of the four files

#### Scenario: An empty folder

- **WHEN** an agent records a change whose folder holds no file
- **THEN** boom exits 2 and names the folder, and boom appends nothing
