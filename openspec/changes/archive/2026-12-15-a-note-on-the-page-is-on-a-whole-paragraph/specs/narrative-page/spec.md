## ADDED Requirements

### Requirement: A note form is on a whole paragraph

Each note form SHALL hold one text box, the note, with the visible label "Your note on ¶<n>", and no field `selected` and no quote. A note sent from the page SHALL be on its whole paragraph: boom SHALL take no selected words from the form. The page SHALL select, anchor and highlight no words of a paragraph's text. The box of a note that holds selected words, which `boom note --selected` writes, SHALL give them marked, with the words before and after them.

#### Scenario: The note form has one box

- **WHEN** the store registers chuck only, Boom's settings name chuck's key, and the page of a narrative's version is asked for
- **THEN** the form of paragraph 2 holds one `textarea`, `words`, labelled "Your note on ¶2", the hidden `paragraph`, and no field `selected` and no quote

#### Scenario: A note sent from the page is on its whole paragraph

- **WHEN** the store registers chuck only, Boom's settings name chuck's key, and the form of paragraph 2 sends the words "Say who could change it." with `selected` `never changed`, words that paragraph 2 holds
- **THEN** the log gets one `noted` entry of chuck for paragraph 2 that holds no selected words, boom answers 303 to the page at `#p2`, and the note's box marks no words

#### Scenario: Words selected before the form opens

- **WHEN** in a browser the person selects words of paragraph 1, opens its note form, and sends a note from it
- **THEN** the form shows its one box and no quote, and the note's box after paragraph 1 marks no words

#### Scenario: The note form with the script off

- **WHEN** a browser with its scripts off opens a narrative's page and the note form of paragraph 3
- **THEN** the form shows one text box, labelled "Your note on ¶3", and no field `selected` and no quote

#### Scenario: The note form at a phone's width

- **WHEN** in a browser 390 pixels wide the person opens the note form of the statement, and sends a note whose key waits for a touch
- **THEN** the form shows its one box, and the box, its button and the words that ask for the touch lie inside the window's width, with no scroll across the page

#### Scenario: Selected words in a note's box

- **WHEN** chuck wrote a note on paragraph 2 with `boom note --selected "never changed"`, and the page of the version is asked for
- **THEN** the note's box gives `<mark>never changed</mark>` between the words before and after it

## MODIFIED Requirements

### Requirement: A note written on a claim's page

The page of a version of a claim, `<base>/claims/<name>@<version>`, SHALL give its statement and each paragraph of its body with the anchor `#p<n>`, each with the notes of the version on it and the note form that a narrative's page gives. A `POST` of the form SHALL write the note as a narrative's page writes it, and Boom SHALL then send the browser to the claim's page at `#p<n>`.

#### Scenario: A note sent on an invariant's statement

- **WHEN** the store registers chuck only, Boom's settings name chuck's key, and the form of the statement on the page of `status-read-from-events@<version>` sends the words "Say which record."
- **THEN** the log gets one `noted` entry of chuck for paragraph 0 of that version, and boom answers 303 to `<base>/claims/status-read-from-events@<version>#p0`

#### Scenario: A note sent on a decision's paragraph

- **WHEN** the form of paragraph 2 on the page of a decision's version sends the words "Name it."
- **THEN** the log gets one `noted` entry for paragraph 2 that holds no selected words, and boom answers 303 to the claim's page at `#p2`, which gives the note after paragraph 2

#### Scenario: A claim's page with no key

- **WHEN** Boom's settings name no key, and the page of an invariant's version is asked for
- **THEN** the page gives no form, and says that Boom's settings name the key that signs a note

### Requirement: The page script holds the page while a key waits

On a narrative's page, when a note form or an act form is sent, the page script SHALL show at it the box that asks for the touch, and disable each other note form and act form of the page until the answer comes. It SHALL send with the form the words of each other note form that is open, as `keep` and `keep-words`, and the page that the answer sends the browser to SHALL give each such form open with them.

#### Scenario: The touch asked at the form

- **WHEN** in a browser the person sends a note on paragraph 3, and the key waits for a touch
- **THEN** paragraph 3 says "Touch your security key to sign the note.", the form of paragraph 2 is disabled, and after 3 seconds the page has not reloaded

#### Scenario: An open form survives a waiting key

- **WHEN** in a browser the person opened the form of paragraph 2 and typed words in it, and then sent a note on paragraph 3 whose key waits and then signs
- **THEN** the page shows the note after paragraph 3, and the form of paragraph 2 is open, with its words

#### Scenario: A form kept by the page of the answer

- **WHEN** the form of paragraph 3 sends a note with `keep` `p2` and `keep-words` "Name it.", and its key signs
- **THEN** the page at `#p3` gives the form of paragraph 2 open, with "Name it." in its box, and the page asked for after it gives that form closed and empty

## REMOVED Requirements

### Requirement: A note form takes the selected words

**Reason**: A note on the page is on its whole paragraph, and the page selects no words (`a-note-on-the-page-is-on-a-whole-paragraph`). "A note form is on a whole paragraph" takes its place.

**Migration**: A person who means a few words quotes them in the note. `boom note --selected` still writes a note on selected words, and the page gives them in the note's box.

### Requirement: The page script takes the selected words

**Reason**: A note on the page is on its whole paragraph, and the page selects no words (`a-note-on-the-page-is-on-a-whole-paragraph`).

**Migration**: A person who means a few words quotes them in the note. `boom note --selected` still writes a note on selected words.
