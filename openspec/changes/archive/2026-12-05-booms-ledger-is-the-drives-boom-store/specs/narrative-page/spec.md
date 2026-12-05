## MODIFIED Requirements

### Requirement: A note written on the page

Each paragraph SHALL have a form that sends a note on it. A `POST` of the form SHALL append the entry that `boom note` appends for the person of the page, signed by the key of Boom's settings. Boom SHALL then send the browser to `#p<n>`. The person of the page SHALL be `--person <name>`, or the one person that the store registers. Where boom knows no person or no key, the page SHALL give no form and say why. Boom SHALL refuse a `POST` whose `Origin` is not the page's own.

#### Scenario: A note sent

- **WHEN** the store registers chuck only, Boom's settings name chuck's key, and the form of paragraph 3 sends the words "Say what a drive is."
- **THEN** the log gets one `noted` entry of chuck for paragraph 3, signed by chuck's key, and boom answers 303 to the page at `#p3`

#### Scenario: A form from another site

- **WHEN** a `POST` with the token gives the header `Origin: https://example.com`
- **THEN** boom answers 403, and appends nothing

#### Scenario: Two persons and no --person

- **WHEN** the store registers ada and bo, and `boom page <name>` runs with no `--person`
- **THEN** the page gives no form, and names `boom page <name> --person <name>`

#### Scenario: No key in the settings

- **WHEN** the store registers chuck only, Boom's settings name no key, and `boom page <name>` runs
- **THEN** the page gives no form, and says that Boom's settings name the key that signs a note
