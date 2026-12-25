# Spec Delta

## ADDED Requirements

### Requirement: boom page says that the tables are stale

Where the store's tables stopped before an event that boom does not read, each page of `boom page` SHALL say at its top that it is stale, naming the entry and its event. An act or a note sent from a page SHALL be refused with those words, and the form SHALL keep what the person typed.

#### Scenario: A page of a stopped store

- **WHEN** the store stopped at entry 3, and a browser asks `boom page` for a narrative
- **THEN** the page shows the narrative as it stood at entry 2, and says at its top that it is stale, naming entry 3 and its event

#### Scenario: A note sent from a page of a stopped store

- **WHEN** a person sends a note from that page
- **THEN** no key is asked for, the page names entry 3 and its event, the form holds the note's words, and the log holds the same events as before
