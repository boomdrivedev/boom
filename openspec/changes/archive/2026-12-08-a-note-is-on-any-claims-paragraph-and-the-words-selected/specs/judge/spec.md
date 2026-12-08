## MODIFIED Requirements

### Requirement: The judge gives a narrative's page

`boom-judge` SHALL give a version of a narrative as its page, from the store's tables alone: its statement as paragraph 0, then each paragraph of its body, by Boom's rule of paragraphs, with its `number`, `kind`, `fingerprint` and `html`, and after each paragraph of the body, in the order of the version's includes, each included claim whose name that paragraph is the first to hold. The others SHALL follow as `unnamed`. Where the tables hold no such version, the judge SHALL give no page.

#### Scenario: The paragraphs of a page

- **WHEN** boom's test proposes a narrative whose body is a heading, a paragraph of text and a list of two items, and reads the judge's page of its version
- **THEN** the page gives the statement as paragraph 0, of the kind `statement`, and four paragraphs, numbered 1 to 4, of the kinds `heading`, `text`, `item` and `item`, each with the fingerprint that `boom show <name>@<version> --json` gives it

#### Scenario: A claim at its paragraph

- **WHEN** boom's test proposes a narrative that includes `status-read-from-events`, whose paragraph 2 alone holds the words `status-read-from-events`, and reads the judge's page
- **THEN** the claim follows paragraph 2, no other paragraph, and is not among `unnamed`

#### Scenario: A claim that two paragraphs name

- **WHEN** boom's test proposes a narrative that includes `status-read-from-events`, whose paragraphs 2 and 4 hold the words `status-read-from-events`, and reads the judge's page
- **THEN** the claim follows paragraph 2 alone

#### Scenario: A claim that no paragraph names

- **WHEN** boom's test proposes a narrative that includes a claim whose name no paragraph holds, and reads the judge's page
- **THEN** the claim follows no paragraph, and `unnamed` gives it

#### Scenario: A claim that the title names

- **WHEN** boom's test proposes a narrative that includes `status-read-from-events`, whose title alone holds the words `status-read-from-events`, and reads the judge's page
- **THEN** the claim follows no paragraph, and `unnamed` gives it

#### Scenario: A version that is no narrative

- **WHEN** boom's test asks the judge for the page of an invariant's version that the tables hold
- **THEN** the judge gives the invariant's page, with paragraph 0 alone and no included claim

#### Scenario: A version that the tables do not hold

- **WHEN** boom's test asks the judge for the page of a version that no claim of the store has
- **THEN** the judge gives no page

#### Scenario: An example's pages by the native judge

- **WHEN** boom's test brings each example's events into a new store and reads the judge's page of each version of a narrative that the store holds
- **THEN** the pages are the example's `pages`, in its order

#### Scenario: An example's pages by the WebAssembly judge

- **WHEN** the WebAssembly test replays each example into SQLite in memory and asks the module for the page of each version that the example's `pages` gives
- **THEN** the module gives each page of the example's `pages`, and the example's `pages` names each version of a narrative that its table `versions` holds

#### Scenario: A page that the WebAssembly judge does not make

- **WHEN** the WebAssembly test compares a replay with an example whose first page gives a paragraph's `html` that the judge does not give
- **THEN** the comparison fails, naming the example, `pages` and the page

### Requirement: A page's included claim gives its version, kind, statement and status

Each included claim on a narrative's page SHALL give `claim`, its name; `version`, the version that the narrative includes; and that version's `kind`, `statement` and `status`. A page SHALL give its claim's `claim`, `kind` and `version`, then `paragraphs` and `unnamed`. The WebAssembly module SHALL give the page as JSON text of that form, and `null` where the judge gives no page.

#### Scenario: An included claim as JSON

- **WHEN** a narrative includes the accepted invariant `status-read-from-events` at its version `<v>`, and boom's test reads the judge's page as JSON
- **THEN** the claim gives `claim` `status-read-from-events`, `version` `<v>`, `kind` `invariant`, its statement as `statement` and `status` `accepted`

#### Scenario: An included version that a later version superseded

- **WHEN** a narrative includes `status-read-from-events` at its accepted version `<v1>`, a person then accepts the version `<v2>` that amends it, and boom's test reads the judge's page
- **THEN** the claim gives `version` `<v1>` and `status` `superseded`

#### Scenario: No page as JSON

- **WHEN** the WebAssembly test asks the module for the page of a version that no claim of the example `narratives` has
- **THEN** the module gives `null`

## ADDED Requirements

### Requirement: The judge gives the page of a version of any claim

`boom-judge` SHALL give a version of any claim as its page, from the store's tables alone: its statement as paragraph 0, then each paragraph of its body, as it gives a narrative's page. The page of a claim that is not a narrative SHALL give no included claim after a paragraph, and `unnamed` empty. The WebAssembly module SHALL give it as it gives a narrative's page.

#### Scenario: The page of an invariant

- **WHEN** boom's test proposes an invariant with no body, and reads the judge's page of its version
- **THEN** the page gives `kind` `invariant` and one paragraph, number 0, of the kind `statement`, with the fingerprint and the words that `boom show <name>@<version> --json` gives it, and `unnamed` empty

#### Scenario: The page of a decision

- **WHEN** boom's test proposes a decision whose body is a heading and two paragraphs of text, and reads the judge's page of its version
- **THEN** the page gives paragraph 0, of the kind `statement`, and paragraphs 1 to 3, of the kinds `heading`, `text` and `text`

#### Scenario: An invariant's page by the WebAssembly judge

- **WHEN** the WebAssembly test replays the example `narratives` and asks the module for the page of an invariant's version that it holds
- **THEN** the module gives the page as JSON text, with `kind` `invariant` and paragraph 0 of the kind `statement`

### Requirement: Each paragraph of a page gives its words

Each paragraph of a page SHALL give `words`: its text and its code as a person reads them, each run of white space one space, in which the judge finds a note's selected words. Paragraph 0 SHALL give the statement's words as `words`, and the statement as text in one `<p>` as `html`.

#### Scenario: A paragraph's words

- **WHEN** paragraph 2 of a version's body is `Boom keeps *every*  claim in ` followed by a line break and `` `the log`. ``, and boom's test reads the judge's page
- **THEN** paragraph 2 gives `words` `Boom keeps every claim in the log.`

#### Scenario: The statement's paragraph

- **WHEN** a version's statement is `A record <b>never</b> holds its status.`, and boom's test reads the judge's page
- **THEN** paragraph 0 gives `words` `A record <b>never</b> holds its status.` and `html` `<p>A record &lt;b&gt;never&lt;/b&gt; holds its status.</p>`
