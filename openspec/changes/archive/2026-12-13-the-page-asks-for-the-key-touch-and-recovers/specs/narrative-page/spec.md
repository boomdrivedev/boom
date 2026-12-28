## ADDED Requirements

### Requirement: The page asks for the key's touch where the act was made

Each act of the page that the person's key signs SHALL sign on a thread of its own, one at a time, and boom SHALL answer its form once it has ended or its key waits. While the key waits, the paragraph or the batch where the act was made SHALL say "Touch your security key to sign the <act>.", name the key of Boom's settings, and ask the page again every 2 seconds. Another such act meanwhile SHALL be answered 409, and append nothing.

#### Scenario: A key that waits for a touch

- **WHEN** the settings name chuck's key, the form of paragraph 3 sends a note, and the key waits for a touch
- **THEN** boom answers 303 to the page at `#p3`, the page at paragraph 3 says "Touch your security key to sign the note." and names the key, the page holds `<meta http-equiv="refresh" content="2; url=<base>/n/<target>#p3">`, and the log gets no `noted` entry

#### Scenario: A key that answers while the page asks

- **WHEN** the note's key waits for a touch, and then signs within the bound
- **THEN** the log gets one `noted` entry, signed by the key once, and the page shows the note and no box

#### Scenario: Another act while the key waits

- **WHEN** a note's key waits for a touch, and the form of paragraph 2 sends a note
- **THEN** boom answers 409, and appends nothing

### Requirement: The page lets a signature go at its bound

Once the key of an act of the page has waited 120 seconds, boom SHALL let its signature go and append nothing, and the place where the act was made SHALL say "The signature timed out." once, with the act's form again and Try again. A signature that the key makes after the bound SHALL append nothing. The page SHALL then take another act.

#### Scenario: A key that never answers

- **WHEN** a note's key waits past the bound
- **THEN** paragraph 3 says "The signature timed out." and that no note was written, gives the note's words in a form that sends them again with Try again, holds no refresh, and the log gets no `noted` entry

#### Scenario: Another note after the timeout

- **WHEN** the signature of a note timed out, its key still waits, and the form of paragraph 2 sends a note whose key signs
- **THEN** the log gets that `noted` entry

#### Scenario: A touch after the bound

- **WHEN** the key of a note that timed out signs after the bound
- **THEN** the log gets no `noted` entry for it

#### Scenario: An accept whose key never answers

- **WHEN** the form of a ruling on the view "Waiting on you" sends `act=accept`, and its key waits past the bound
- **THEN** the ruling's batch first says "Touch your security key to sign the accept.", then that no accept was written, with Try again and the form's `batch`, `act` and `back`, and the log gets no entry

## MODIFIED Requirements

### Requirement: An act sent from the page

A `POST` of `<base>/waiting/act` SHALL append, for the batch that it names, the entry that the batch's accept command appends, or a reject of each proposed version of the batch that `--send-back` or `--drop` appends, with the reason given. The key of Boom's settings SHALL sign it. Boom SHALL then answer 303 to `<base><back>#<batch>`, `back` the page that the form names, else `/waiting`. Boom SHALL answer 400 for a refusal or a batch that waits no more, and 403 for another `Origin`.

#### Scenario: Send back from the page

- **WHEN** the settings name chuck's key, and the form of a narrative batch with two open notes sends `act=send-back`
- **THEN** the log gets one `rejected` entry of chuck that says `send_back`, names each version of the batch and the two notes, and boom answers 303 to `<base>/waiting#narrative-<name>`, whose view gives the batch no more

#### Scenario: Accept from the page

- **WHEN** the settings name chuck's key, and the form of a ruling sends `act=accept`
- **THEN** the log gets one `accepted` entry of chuck that names the ruling's version, and boom answers 303 to `<base>/waiting#ruling-<name>`

#### Scenario: Drop from the page

- **WHEN** the settings name chuck's key, and the form of a revision sends `act=drop` with `reason=Not now.`
- **THEN** the log gets one `rejected` entry of chuck that says `drop`, with the reason `Not now.`, for each proposed version of the revision

#### Scenario: A batch that waits no more

- **WHEN** the form of a ruling sends `act=accept` after the ruling was accepted in a terminal
- **THEN** boom answers 400 and says that the batch waits no more, and appends nothing

#### Scenario: An act from another site

- **WHEN** a `POST` of `<base>/waiting/act` gives the header `Origin: https://example.com`
- **THEN** boom answers 403, and appends nothing
