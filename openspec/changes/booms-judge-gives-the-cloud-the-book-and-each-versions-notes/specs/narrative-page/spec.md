## MODIFIED Requirements

### Requirement: boom page draws a narrative's paragraphs from the judge's page

`boom page` SHALL write each paragraph of a narrative's version, and SHALL place each included claim after its paragraph or after the body, as the page that Boom's judge gives for that version, with the image address `<base>/images/sha256-`. On the page of a narrative's or a claim's version, it SHALL give each note after its paragraph, and each note of another version after the body, as the judge's page gives them.

#### Scenario: The paragraphs of the judge's page

- **WHEN** a narrative's body holds a heading, a paragraph that names an included claim, an image that the version names and a fenced `mermaid` block, the narrative includes a claim that no paragraph names, and its page is asked for
- **THEN** each paragraph `#p<n>` of the page holds the `html` that the judge's page gives for paragraph `<n>` with the image address `/<token>/images/sha256-`, each included claim follows the paragraph after which the judge's page gives it, and the claim of `unnamed` follows the body

#### Scenario: The notes of the judge's page

- **WHEN** ada's note on paragraph 2 of a narrative's `<v1>` is answered by `<v2>`, chuck writes a note on paragraph 3 of `<v2>`, and the page of `<v2>` is asked for
- **THEN** chuck's note follows paragraph 3, as paragraph 3 of the judge's page gives it, and ada's note follows the body with the `paragraph_words` and the answer that the judge's `others` gives

#### Scenario: The notes of a claim's page

- **WHEN** chuck writes a note on paragraph 0 of `status-read-from-events@<version>`, and the page `<base>/claims/status-read-from-events@<version>` is asked for
- **THEN** the note follows the statement, as paragraph 0 of the judge's page gives it

### Requirement: The view "Waiting on you" gives the acts that end a round

Where Boom's settings name a key that the store registers to a person, each batch SHALL have a form that sends `POST` to `<base>/waiting/act`, with `batch`, its `<shape>-<name>`, a field `reason` and three buttons of the field `act`: `accept`, given only where the judge takes the batch; `send-back`, with the count of the notes that the judge's batch gives as `notes`; and `drop`. The view SHALL hold no `<script>` element.

#### Scenario: Three acts under a narrative batch

- **WHEN** the settings name chuck's key, a narrative batch with two open notes waits, and `<base>/waiting` is asked for
- **THEN** the batch has a form with Accept, "Send back, 2 open notes" and Drop, and the view holds no `<script>` element

#### Scenario: A batch that the judge refuses

- **WHEN** the settings name chuck's key, a narrative batch that includes a rejected version waits, and `<base>/waiting` is asked for
- **THEN** its form gives Send back and Drop, and no Accept

#### Scenario: A batch whose notes an accepted version answers

- **WHEN** the settings name chuck's key, a note on a narrative's `<v1>` is answered by its accepted `<v2>`, `<v3>` waits, and `<base>/waiting` is asked for
- **THEN** the batch of `<v3>` gives "Send back, 0 open notes"
