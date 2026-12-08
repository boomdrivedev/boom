## MODIFIED Requirements

### Requirement: The notes on the page

The page SHALL give each note of the version after its paragraph, and a note on paragraph 0 after the statement, with its name, person, time, selected words, words, and `open` or its answer. It SHALL give the notes of the earlier versions after the body, each with its paragraph's words and its answer.

#### Scenario: A note at its paragraph

- **WHEN** chuck wrote a note on paragraph 3, and the page of the version is asked for
- **THEN** the page gives the note after paragraph 3, with `chuck`, its words and `open`

#### Scenario: A note on the statement

- **WHEN** chuck wrote a note on paragraph 0 of a narrative's version, and the page of the version is asked for
- **THEN** the page gives the note after the narrative's title, with `chuck`, its words and `open`

#### Scenario: A note answered by the next version

- **WHEN** a note on `<v1>` is answered by `<v2>`, and the page of `<v2>` is asked for
- **THEN** the page gives the note after the body, with the words of its paragraph in `<v1>` and the answer of `<v2>`

### Requirement: A note written on the page

The statement and each paragraph SHALL have a form that sends a note on it. A `POST` of the form SHALL append the entry that `boom note` appends for the person of the page, signed by the key of Boom's settings. Boom SHALL then send the browser to `#p<n>`. The person of the page SHALL be `--person <name>`, or the one person that the store registers. Where boom knows no person or no key, the page SHALL give no form and say why. Boom SHALL refuse a `POST` whose `Origin` is not the page's own.

#### Scenario: A note sent

- **WHEN** the store registers chuck only, Boom's settings name chuck's key, and the form of paragraph 3 sends the words "Say what a drive is."
- **THEN** the log gets one `noted` entry of chuck for paragraph 3, signed by chuck's key, and boom answers 303 to the page at `#p3`

#### Scenario: A note sent on the statement

- **WHEN** the store registers chuck only, Boom's settings name chuck's key, and the form of the narrative's title sends the words "Say which drive."
- **THEN** the log gets one `noted` entry of chuck for paragraph 0, and boom answers 303 to the page at `#p0`

#### Scenario: A form from another site

- **WHEN** a `POST` with the token gives the header `Origin: https://example.com`
- **THEN** boom answers 403, and appends nothing

#### Scenario: Two persons and no --person

- **WHEN** the store registers ada and bo, and `boom page <name>` runs with no `--person`
- **THEN** the page gives no form, and names `boom page <name> --person <name>`

#### Scenario: No key in the settings

- **WHEN** the store registers chuck only, Boom's settings name no key, and `boom page <name>` runs
- **THEN** the page gives no form, and says that Boom's settings name the key that signs a note

## ADDED Requirements

### Requirement: A note form takes the selected words

Each note form of the page SHALL have a field `selected`. Where it is not empty, the `POST` SHALL write the note with those selected words, as `boom note --selected` writes it, and a refusal of the words SHALL answer 400 with Boom's words and append nothing. The box of a note that holds selected words SHALL give them marked, with the words before and after them.

#### Scenario: A note on selected words sent from the page

- **WHEN** the store registers chuck only, Boom's settings name chuck's key, and the form of paragraph 2 sends `selected` `never changed` and the words "Say who could change it."
- **THEN** the log gets one `noted` entry of chuck for paragraph 2 that holds the selected words `never changed`, and boom answers 303 to the page at `#p2`

#### Scenario: Selected words that the paragraph does not hold, sent from the page

- **WHEN** the form of paragraph 2 sends `selected` `always changed`, which paragraph 2 does not hold
- **THEN** boom answers 400, says that paragraph 2 does not hold `always changed`, and appends nothing

#### Scenario: Selected words in a note's box

- **WHEN** chuck wrote a note on paragraph 2 with the selected words `never changed`, and the page of the version is asked for
- **THEN** the note's box gives `<mark>never changed</mark>` between the words before and after it

### Requirement: A note written on a claim's page

The page of a version of a claim, `<base>/claims/<name>@<version>`, SHALL give its statement and each paragraph of its body with the anchor `#p<n>`, each with the notes of the version on it and the note form that a narrative's page gives. A `POST` of the form SHALL write the note as a narrative's page writes it, and Boom SHALL then send the browser to the claim's page at `#p<n>`.

#### Scenario: A note sent on an invariant's statement

- **WHEN** the store registers chuck only, Boom's settings name chuck's key, and the form of the statement on the page of `status-read-from-events@<version>` sends the words "Say which record."
- **THEN** the log gets one `noted` entry of chuck for paragraph 0 of that version, and boom answers 303 to `<base>/claims/status-read-from-events@<version>#p0`

#### Scenario: A note sent on a decision's paragraph

- **WHEN** the form of paragraph 2 on the page of a decision's version sends `selected` `the other option` and the words "Name it."
- **THEN** the log gets one `noted` entry for paragraph 2 that holds the selected words, and boom answers 303 to the claim's page at `#p2`, which gives the note after paragraph 2

#### Scenario: A claim's page with no key

- **WHEN** Boom's settings name no key, and the page of an invariant's version is asked for
- **THEN** the page gives no form, and says that Boom's settings name the key that signs a note
