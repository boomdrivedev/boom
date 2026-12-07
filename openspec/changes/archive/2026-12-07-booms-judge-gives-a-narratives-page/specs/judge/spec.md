# Spec Delta

## MODIFIED Requirements

### Requirement: The crate builds for the machine and as WebAssembly from one source

`boom-judge` SHALL build for the machine and for `wasm32-unknown-unknown` from the same source, with the Rust that the tree pins. The WebAssembly build SHALL be a module for a JavaScript host. It SHALL export the store's tables, the materializer, the read of a table's rows, the batches that wait on a person, the batches that each accept or reject closed and a narrative's page, each running the code that the native build runs, and each reading the tables through a function that the host gives.

#### Scenario: Both builds type-check

- **WHEN** `judge:typecheck` runs
- **THEN** it checks `boom-judge` for the machine and for `wasm32-unknown-unknown`, and both checks pass

#### Scenario: The module's exports

- **WHEN** `judge:test` builds the WebAssembly module and a JavaScript host loads it
- **THEN** the module gives each table of the store with its columns, its primary key and the statements that create it, and it exports the materializer, the read of a table's rows, the batches that wait, the batches that each accept or reject closed and a narrative's page

## ADDED Requirements

### Requirement: The judge gives a narrative's page

`boom-judge` SHALL give a version of a narrative as its page, from the store's tables alone: each paragraph of its body, by Boom's rule of paragraphs, with its `number`, `kind`, `fingerprint` and `html`, and after each paragraph, in the order of the version's includes, each included claim whose name that paragraph is the first to hold. The included claims that no paragraph names SHALL follow as `unnamed`. Where the tables hold no such version of a narrative, the judge SHALL give no page.

#### Scenario: The paragraphs of a page

- **WHEN** boom's test proposes a narrative whose body is a heading, a paragraph of text and a list of two items, and reads the judge's page of its version
- **THEN** the page gives four paragraphs, numbered 1 to 4, of the kinds `heading`, `text`, `item` and `item`, each with the fingerprint that `boom show <name>@<version> --json` gives it

#### Scenario: A claim at its paragraph

- **WHEN** boom's test proposes a narrative that includes `status-read-from-events`, whose paragraph 2 alone holds the words `status-read-from-events`, and reads the judge's page
- **THEN** the claim follows paragraph 2, no other paragraph, and is not among `unnamed`

#### Scenario: A claim that two paragraphs name

- **WHEN** boom's test proposes a narrative that includes `status-read-from-events`, whose paragraphs 2 and 4 hold the words `status-read-from-events`, and reads the judge's page
- **THEN** the claim follows paragraph 2 alone

#### Scenario: A claim that no paragraph names

- **WHEN** boom's test proposes a narrative that includes a claim whose name no paragraph holds, and reads the judge's page
- **THEN** the claim follows no paragraph, and `unnamed` gives it

#### Scenario: A version that is no narrative

- **WHEN** boom's test asks the judge for the page of an invariant's version, and for the page of a version that a narrative does not have
- **THEN** the judge gives no page for either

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

Each included claim on a narrative's page SHALL give `claim`, its name; `version`, the version that the narrative includes; and that version's `kind`, `statement` and `status`. A page SHALL give the narrative's `claim` and `version`, then `paragraphs` and `unnamed`. The WebAssembly module SHALL give the page as JSON text of that form, and `null` where the judge gives no page.

#### Scenario: An included claim as JSON

- **WHEN** a narrative includes the accepted invariant `status-read-from-events` at its version `<v>`, and boom's test reads the judge's page as JSON
- **THEN** the claim gives `claim` `status-read-from-events`, `version` `<v>`, `kind` `invariant`, its statement as `statement` and `status` `accepted`

#### Scenario: An included version that a later version superseded

- **WHEN** a narrative includes `status-read-from-events` at its accepted version `<v1>`, a person then accepts the version `<v2>` that amends it, and boom's test reads the judge's page
- **THEN** the claim gives `version` `<v1>` and `status` `superseded`

#### Scenario: No page as JSON

- **WHEN** the WebAssembly test asks the module for the page of a version of an invariant in the example `narratives`
- **THEN** the module gives `null`

### Requirement: The judge writes a paragraph's HTML

The judge SHALL write each paragraph's `html` from its Markdown, CommonMark with tables: each raw HTML of the body as text; each fenced code block whose language is `mermaid` as `<pre class="mermaid">` with its source as text; each image whose address is `blob:sha256-<hex>`, with `<hex>` among the version's images, as `<img>` whose source is the host's image address and `<hex>`, with the image's words as `alt`; and each other image as `[image: <words>]`.

#### Scenario: A script in a paragraph

- **WHEN** the judge writes a paragraph that holds `<script>alert(1)</script>`
- **THEN** its HTML holds the text `&lt;script&gt;alert(1)&lt;/script&gt;` and no `<script>` element

#### Scenario: A diagram in a paragraph

- **WHEN** the judge writes a fenced `mermaid` code block that holds `a --> b`
- **THEN** its HTML is `<pre class="mermaid">` with the text `a --&gt; b`

#### Scenario: An image at the host's address

- **WHEN** a version names the image `<hex>`, the judge writes its paragraph `![The parts](blob:sha256-<hex>)`, and the host's image address is `/drives/d1/files/`
- **THEN** its HTML holds `<img src="/drives/d1/files/<hex>" alt="The parts">`

#### Scenario: An image that the version does not name

- **WHEN** a version's images are empty, and the judge writes its paragraph `![The parts](blob:sha256-<hex>)`
- **THEN** its HTML holds the text `[image: The parts]` and no `<img>` element

#### Scenario: An image of another host

- **WHEN** the judge writes a paragraph that holds `![The parts](https://example.com/parts.svg)`
- **THEN** its HTML holds the text `[image: The parts]` and no URL of `example.com`
