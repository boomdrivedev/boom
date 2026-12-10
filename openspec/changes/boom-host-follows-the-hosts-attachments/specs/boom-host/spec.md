## ADDED Requirements

### Requirement: boom host follows the host's attachments

At each look, once a second, `boom host` SHALL read, for each store it holds, the first `host.toml` of the accounts that reads and names the store's drive, and the backend that the file gives. Where the file or the backend is not the one the store opened with, it SHALL shut the store, open it again with the files' own, and say so in its log. A store that does not open again SHALL be opened at each look until it does. Where a `host.toml` does not read, every store SHALL stay as it is.

#### Scenario: A host attached again to another cloud

- **WHEN** `boom host` holds the store of the drive `d-1`, which syncs with the cloud at origin A and holds an event that waits to push, and `host.toml` is written again to name the cloud at origin B
- **THEN** within a few seconds the store's sync opens its socket at B's `/sync`, opens none more at A's, and the log says that the attachment changed and that the store syncs with B
