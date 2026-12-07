# Spec Delta

## MODIFIED Requirements

### Requirement: Boom publishes its examples beside its schema

Boom SHALL publish its examples in `examples/` of its repository, one file `<name>.json` for each example, its name in kebab case. Each file SHALL hold one JSON object with `description`, the example in one sentence; `accepter`, the person whose accept its batches are judged as; and `events`, `tables`, `waiting`, `closed` and `pages`.

#### Scenario: The examples' folder

- **WHEN** boom's tests read `examples/`
- **THEN** it holds one example at least, each entry is a file `<name>.json` whose name is kebab case, and each file holds `description`, `accepter`, `events`, `tables`, `waiting`, `closed` and `pages`

## ADDED Requirements

### Requirement: An example's pages are the pages of its narratives

An example's `pages` SHALL give the page of each version of a narrative that its tables hold, the version that the log proposed first before the others, each in the form in which boom's judge gives a narrative's page, with the image address `blob:sha256-`, so that each image's address on a page is the one that its body names. An example with no narrative SHALL give no page.

#### Scenario: The pages of an example replayed

- **WHEN** boom's test replays an example
- **THEN** the judge's page of each version of a narrative that the store holds, with the image address `blob:sha256-`, is the example's `pages`, in its order

### Requirement: The examples hold a page of each part

Together, the pages of Boom's examples SHALL hold a paragraph of each kind, `heading`, `text`, `image`, `code`, `quote`, `table`, `html` and `item`, a diagram, an image, a claim after its paragraph and a claim that no paragraph names.

#### Scenario: What the examples' pages hold

- **WHEN** boom's tests read every example
- **THEN** their pages hold a paragraph of each of the eight kinds, a diagram, an image, a claim after its paragraph and a claim that no paragraph names

#### Scenario: A kind of paragraph that no page holds

- **WHEN** the check of what the examples hold reads every example with each paragraph of the kind `table` taken out of its pages
- **THEN** it fails, naming a paragraph of the kind `table`
