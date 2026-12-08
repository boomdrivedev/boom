## ADDED Requirements

### Requirement: The bar counts the person's notes not yet sent

Where the page knows its person and that person has notes not yet sent, the bar of each page that boom page serves SHALL give their count and a form that sends `POST` to `<base>/send`, with the button Send and a field `back`, the page's path under the base. The form needs no key of Boom's settings. Where the person has no note not yet sent, or the page knows no person, the bar SHALL give no count and no form.

#### Scenario: The book with two notes not yet sent

- **WHEN** the store registers chuck only, chuck wrote notes on two accepted versions, and the book, `<base>/`, is asked for
- **THEN** the bar gives "2 notes not yet sent" and a form with Send whose `back` is `/`

#### Scenario: A claim's page with a note not yet sent

- **WHEN** chuck wrote one note on an accepted version, and the page of `status-read-from-events@<v1>` is asked for
- **THEN** the bar gives "1 note not yet sent" and Send

#### Scenario: No note to send

- **WHEN** chuck's notes are all sent or on versions that wait, and the book is asked for
- **THEN** the bar gives no count of notes and no Send

#### Scenario: No key in the settings

- **WHEN** the store registers chuck only, Boom's settings name no key, chuck wrote a note on an accepted version with `boom note --key`, and the book is asked for
- **THEN** the bar gives "1 note not yet sent" and Send

#### Scenario: Two persons and no --person

- **WHEN** the store registers ada and bo, each wrote a note on an accepted version, and `boom page` runs with no `--person`
- **THEN** the bar gives no count of notes and no Send

### Requirement: A send from the page

A `POST` of `<base>/send` SHALL append the entry that `boom send` appends for the person of the page, with no signature, and answer 303 to `<base><back>`, or to `<base>/` where `back` is not a path that starts with one `/`. Where no note waits to be sent, it SHALL append nothing and answer the same. Boom SHALL answer 400 with its words where the page knows no person, and 403 for an `Origin` that is not the page's own.

#### Scenario: A send from the book

- **WHEN** chuck wrote notes on two accepted versions, and the bar's form of the book sends Send
- **THEN** the log gets one `sent` entry of chuck with no signature that names the two notes, boom answers 303 to `<base>/`, and the book's bar gives no count of notes

#### Scenario: A send from a claim's page

- **WHEN** the bar's form of the page of `status-read-from-events@<v1>` sends Send
- **THEN** boom answers 303 to `<base>/claims/status-read-from-events@<v1>`

#### Scenario: A send with nothing to send

- **WHEN** a `POST` of `<base>/send` comes after chuck's notes were sent
- **THEN** boom appends nothing, and answers 303 to the page

#### Scenario: A back that leaves the page

- **WHEN** a `POST` of `<base>/send` gives `back` `//example.com/`
- **THEN** boom answers 303 to `<base>/`

#### Scenario: A send where the page knows no person

- **WHEN** the store registers ada and bo, `boom page` runs with no `--person`, and a `POST` of `<base>/send` comes
- **THEN** boom answers 400, says that `boom page --person <name>` names the person who sends, and appends nothing

#### Scenario: A send from another site

- **WHEN** a `POST` of `<base>/send` gives the header `Origin: https://example.com`
- **THEN** boom answers 403, and appends nothing
