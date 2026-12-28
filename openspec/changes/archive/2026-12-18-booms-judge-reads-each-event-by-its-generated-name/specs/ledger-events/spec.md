## ADDED Requirements

### Requirement: Boom names each event by the Rust that weir writes

Boom's judge and boom's store SHALL take the name of each event from the Rust that weir writes from `schema/`, and their code SHALL spell no name of an event. The judge SHALL class each event of that Rust as one that it reads or one that carries nothing for it. A test SHALL hold the two classes, together, to the Rust's list of names, each name once, so that an event that a new version adds fails the test until the judge classes it.

#### Scenario: The judge's classes held to the Rust's names

- **WHEN** boom's judge's tests run
- **THEN** the events that the judge reads and the events that carry nothing for it are, together, the Rust's list of names, each once: the seventeen events of versions 1 and 2, each of them one that the judge reads

#### Scenario: The store's events held to the Rust's names

- **WHEN** boom's tests read the events that boom's store materializes, and the names of the events that boom commits through `boom host`
- **THEN** each of the two is the Rust's list of names, and boom gives no event to commit for the name `v1.Example`, which is none of the schema's

### Requirement: The judge holds each event to the Rust's files of its version

Boom's judge SHALL hold each event to the file of its version that the Rust that weir writes holds, with that version's shared definitions, and SHALL keep no list of the schema's files or versions of its own. A test SHALL hold the versions whose files the judge reads to the Rust's list of versions.

#### Scenario: The judge's versions held to the Rust's versions

- **WHEN** boom's judge's tests run
- **THEN** the versions whose files the judge holds each event to are the Rust's list of versions, 1 and 2
