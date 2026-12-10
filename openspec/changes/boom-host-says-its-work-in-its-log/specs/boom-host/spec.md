## ADDED Requirements

### Requirement: boom host says its work in its log

`boom host` SHALL say its work on its standard error, one line at a time, each line its time in UTC to the second, then `boom host:`, then the words: its start with boom's version and the folder, each store it opens with its backend, each change of a store's sync with the cloud, each failed send or fetch of a drive's files, and its end with why. Of a sync it SHALL say its connection made or lost, each failure in its own words with its time, and the cloud's refusal of its token and of its push.

#### Scenario: A line of the log

- **WHEN** `boom host` says that it starts, at 00:53:31.25 on 2026-12-10 in the zone UTC−5
- **THEN** the line starts with `2026-12-10T05:53:31Z boom host: `

#### Scenario: A sync that loses its connection

- **WHEN** the sync of a store of the drive `d-1` with the cloud is connected, and the socket closes with 4401 while 2 events wait to push
- **THEN** the log says that the sync of the drive `d-1` lost its connection with 2 events waiting, and the failure in its words with its time, and says nothing more at the next look

#### Scenario: A refused push

- **WHEN** the cloud refuses the push of a store of the drive `d-1` at a `v1.Proposed`, and later takes the events
- **THEN** the log says the refusal with the event, its time and the cloud's words, and then that the cloud took the events

### Requirement: boom host says a failure in the same words once an hour

`boom host` SHALL say a failure of a store's sync, of a drive's sends or of its fetches again in the same words only once an hour has passed since it last said them. A failure in other words SHALL be said at once.

#### Scenario: A sync that fails each half minute

- **WHEN** the sync of the drive `d-1` fails in the same words each 30 seconds for two hours
- **THEN** the log says the failure twice, and a failure in other words after that at once

### Requirement: A command gives the boom host it starts its log

A command that starts `boom host` SHALL give it the log `host.log` in the folder of boom's stores, opened to append, as its standard output and its standard error. Where no `boom host` holds the folder's lock and the log holds anything, the command SHALL first keep it as `host.log.1`, in place of the one before. A log that a `boom host` holds, and an empty log, SHALL stay in place.

#### Scenario: A started boom host writes its log

- **WHEN** a write to a drive of the cloud starts `boom host`, and a command then asks it to end
- **THEN** `host.log` in the folder says its start, with boom's version and the folder, and its end, asked by a command

#### Scenario: The log of the boom host before

- **WHEN** a `boom host` that a command started has ended, and a command starts another
- **THEN** `host.log.1` holds the first one's log, and the second writes `host.log`

#### Scenario: A log that a boom host holds

- **WHEN** a `boom host` holds the folder's lock, its log holds lines, and a command starts another `boom host`
- **THEN** the log stays `host.log`, and the second appends to it
