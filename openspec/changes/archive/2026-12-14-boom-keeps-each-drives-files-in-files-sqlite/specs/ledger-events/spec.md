## ADDED Requirements

### Requirement: Each drive keeps its files in its own files.sqlite

Boom SHALL keep each file of a drive's store in that store's own `files.sqlite`, `stores/boom_<drive>/files.sqlite`, for every drive, a drive that no account holds among them, and SHALL read a drive's files from that database alone. For a drive that no account holds, it SHALL be the only home of the drive's files: `boom page` SHALL serve each image, and `boom show --artifact` SHALL write each kept file, from it.

#### Scenario: Two drives that no account holds

- **WHEN** a host with no account keeps the drives `d-1` and `d-2`, and an agent proposes a claim with `--origin mockup.svg` in `d-1` and a claim with `--origin plan.svg` in `d-2`
- **THEN** `stores/boom_d-1/files.sqlite` keeps the bytes of `mockup.svg` and not those of `plan.svg`, and `stores/boom_d-2/files.sqlite` keeps the bytes of `plan.svg` and not those of `mockup.svg`

#### Scenario: A kept file of a drive that no account holds

- **WHEN** a host with no account keeps the drives `d-1` and `d-2`, an agent proposes a claim with `--origin mockup.svg` in `d-1`, and then `boom show --artifact <fingerprint>` runs for that file in each drive
- **THEN** in `d-1` boom writes the bytes of `mockup.svg`, and in `d-2` it exits 2 and says that no artifact has the fingerprint

#### Scenario: An image of a drive that no account holds

- **WHEN** a host with no account keeps the drive `d-2`, an agent proposes a narrative with an image in `d-2`, and `boom page --drive d-2` serves the narrative
- **THEN** the image's address under the page's token answers the image's bytes
