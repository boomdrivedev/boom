# Spec Delta

## ADDED Requirements

### Requirement: The tables of the book's pages are for a reader that runs no judge

The store SHALL hold the tables of the book's pages, `levels`, `level_claims`, `page_paragraphs`, `page_claims` and `page_notes`, as it holds its other tables: made from its events alone, and built again from the whole log. No command of boom and no page of `boom page` SHALL read them. Each SHALL compute the levels and a version's page as it did.

#### Scenario: A paragraph's row edited by hand

- **WHEN** another program changes the `html` of a row of `page_paragraphs`, and `boom page` serves that version
- **THEN** the page gives the paragraph as its author wrote it

#### Scenario: boom verify builds the pages again

- **WHEN** `boom verify --json` then runs
- **THEN** it exits 0, names `page_paragraphs` as built again, and the row gives the paragraph as its author wrote it

#### Scenario: Tables of a boom that wrote no page

- **WHEN** a store's tables were made by a boom that had none of the five tables, and a command of this boom reads the store
- **THEN** the tables are built again from the whole log, and the rows of the five are those that a full replay gives
