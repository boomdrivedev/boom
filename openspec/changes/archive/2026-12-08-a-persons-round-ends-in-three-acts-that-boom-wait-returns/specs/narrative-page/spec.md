# Spec Delta

## MODIFIED Requirements

### Requirement: What the page gives

The page of a version SHALL give these:

- The title, `<name>@<version>`, the status, the proposer, the base and what the version binds.
- Each version of the narrative with its status, as a link.
- Each paragraph with its number and the anchor `#p<n>`.
- The command line `boom accept <name>@<version> --key <key>` while the version is proposed.

#### Scenario: The accept of a proposed version

- **WHEN** Boom's settings name no key, and the page of a proposed version is asked for
- **THEN** the page gives `boom accept <name>@<version> --key <key>`, and no form that accepts

#### Scenario: The accept of a proposed version with the key in the settings

- **WHEN** Boom's settings name chuck's key, and the page of a proposed version that heads a waiting batch is asked for
- **THEN** the page gives `boom accept <name>@<version>` and the form of the batch's acts, with Accept

## ADDED Requirements

### Requirement: The view "Waiting on you" gives the acts that end a round

Where Boom's settings name a key that the store registers to a person, each batch SHALL have a form that sends `POST` to `<base>/waiting/act`, with `batch`, its `<shape>-<name>`, a field `reason` and three buttons of the field `act`: `accept`, given only where the judge takes the batch; `send-back`, with the count of the open notes of its claims; and `drop`. The view SHALL hold no `<script>` element.

#### Scenario: Three acts under a narrative batch

- **WHEN** the settings name chuck's key, a narrative batch with two open notes waits, and `<base>/waiting` is asked for
- **THEN** the batch has a form with Accept, "Send back, 2 open notes" and Drop, and the view holds no `<script>` element

#### Scenario: A batch that the judge refuses

- **WHEN** the settings name chuck's key, a narrative batch that includes a rejected version waits, and `<base>/waiting` is asked for
- **THEN** its form gives Send back and Drop, and no Accept

### Requirement: An act sent from the page

A `POST` of `<base>/waiting/act` SHALL append, for the batch that it names, the entry that the batch's accept command appends, or a reject of each proposed version of the batch that `--send-back` or `--drop` appends, with the reason given. The key of Boom's settings SHALL sign it. Boom SHALL then answer 303 to `<base>/waiting`. Boom SHALL answer 400 with its words for a refusal or a batch that waits no more, and 403 for an `Origin` that is not the page's own.

#### Scenario: Send back from the page

- **WHEN** the settings name chuck's key, and the form of a narrative batch with two open notes sends `act=send-back`
- **THEN** the log gets one `rejected` entry of chuck that says `send_back`, names each version of the batch and the two notes, and boom answers 303 to `<base>/waiting`, which gives the batch no more

#### Scenario: Accept from the page

- **WHEN** the settings name chuck's key, and the form of a ruling sends `act=accept`
- **THEN** the log gets one `accepted` entry of chuck that names the ruling's version, and boom answers 303 to `<base>/waiting`

#### Scenario: Drop from the page

- **WHEN** the settings name chuck's key, and the form of a revision sends `act=drop` with `reason=Not now.`
- **THEN** the log gets one `rejected` entry of chuck that says `drop`, with the reason `Not now.`, for each proposed version of the revision

#### Scenario: A batch that waits no more

- **WHEN** the form of a ruling sends `act=accept` after the ruling was accepted in a terminal
- **THEN** boom answers 400 and says that the batch waits no more, and appends nothing

#### Scenario: An act from another site

- **WHEN** a `POST` of `<base>/waiting/act` gives the header `Origin: https://example.com`
- **THEN** boom answers 403, and appends nothing

### Requirement: The view gives the commands of a round where the page cannot sign

Where Boom's settings name no key that the store registers, each batch SHALL give no form of its acts. It SHALL give, after its accept command, `boom reject <versions> --send-back --key <key>` and `boom reject <versions> --drop --key <key>`, each naming each proposed version of the batch.

#### Scenario: No key in the settings

- **WHEN** the settings name no key, a ruling `money-has-currency@<v>` waits, and `<base>/waiting` is asked for
- **THEN** its batch gives no form, and gives `boom reject money-has-currency@<v> --send-back --key <key>` and `boom reject money-has-currency@<v> --drop --key <key>`

### Requirement: A narrative's page gives the acts of its batch

The page of a proposed version of a narrative that heads a waiting batch SHALL give, under "To accept", the form of that batch's acts as the view "Waiting on you" gives it, or its commands where the page cannot sign.

#### Scenario: The acts on a narrative's page

- **WHEN** the settings name chuck's key, chuck wrote one note on `boom-end-to-end@<v>`, which waits, and its page is asked for
- **THEN** under "To accept" the page gives the form that sends `POST` to `<base>/waiting/act` with `batch` `narrative-boom-end-to-end`, with Accept, "Send back, 1 open note" and Drop
