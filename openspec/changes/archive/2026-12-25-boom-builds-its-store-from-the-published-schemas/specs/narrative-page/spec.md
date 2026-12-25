# Spec Delta

## ADDED Requirements

### Requirement: boom page says that the tables are stale

Where the store's tables stopped before an event that boom does not read, each page of `boom page` SHALL say at its top that it is stale, naming the entry and its event. Where such a store has no claim, version, narrative or outline that a page is asked for, the 404 SHALL say the same before it says what is not there. An act or a note sent from a page SHALL be refused with those words, and the form SHALL keep what the person typed.

#### Scenario: A page of a stopped store

- **WHEN** the store stopped at entry 3, and a browser asks `boom page` for a narrative
- **THEN** the page shows the narrative as it stood at entry 2, and says at its top that it is stale, naming entry 3 and its event

#### Scenario: The page of a claim proposed after the stop

- **WHEN** the store stopped at entry 3, entry 4 of its log proposes `after-the-stop`, and a browser asks `boom page` for the claim, the narrative or the outline `after-the-stop`
- **THEN** boom answers 404, and the page says that it is stale, naming entry 3 and its event, and then that the store has no such claim

#### Scenario: A note sent from a page of a stopped store

- **WHEN** a person sends a note from that page
- **THEN** no key is asked for, the page names entry 3 and its event, the form holds the note's words, and the log holds the same events as before

## MODIFIED Requirements

### Requirement: The page is computed from the log for each request

Boom SHALL compute each response from the views at the last entry that they hold. Boom SHALL write no file of the page.

#### Scenario: A note from the terminal

- **WHEN** the page is served, `boom note` then writes a note on paragraph 2, and the browser asks for the page again
- **THEN** the page gives the note at paragraph 2

#### Scenario: No file written

- **WHEN** `boom page` serves 10 requests
- **THEN** the folder of the store and the working folder hold the same files as before
