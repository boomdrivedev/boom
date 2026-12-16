# Verify

The change `booms-judge-reads-only-the-columns-each-event-needs` at `291213ac`, on `change/booms-judge-reads-only-the-columns-each-event-needs`, cut from `bolt/booms-judge-reads-only-what-it-needs`.

## The checks

`sluice exec bolt/booms-judge-reads-only-what-it-needs`, run once with no command, ran the checks that the head touches against the bolt. It exited 0, with 8 tasks passed:

| task | outcome |
|---|---|
| `boom:format` | passed |
| `boom:lint` | passed |
| `boom:typecheck` | passed |
| `judge:format` | passed |
| `judge:lint` | passed, with cargo-deny's warnings of no license field on `livestore-core`, `livestore-macros` and `livestore-schema`, which fail nothing |
| `judge:typecheck` | passed |
| `nix:typecheck` | passed |
| `root:format` | passed |

The bolt's gate runs no test. This stage ran no other suite. Each test that the tasks name is the apply stage's check, and its task is ticked.

## OpenSpec

- `openspec instructions apply --change booms-judge-reads-only-the-columns-each-event-needs --json`: state `all_done`, 10 of 10 tasks done.
- `openspec validate booms-judge-reads-only-the-columns-each-event-needs --strict`: "Change 'booms-judge-reads-only-the-columns-each-event-needs' is valid".

## The requirements and their scenarios

### The judge reads in full only the claims an event judges

`crates/judge/src/tables.rs`: `Scope::of` puts the claim that a proposal proposes, and the claims that an accept, a reject, a withdrawal or a note names, into `names`. It puts each claim that a proposal's `source`, `changes`, `includes`, `narratives`, `cause`, `supersedes` and contexts name, and each claim that an approval's or a change record's covers name, into `cited`. `load_state_for` reads in this order:

1. Each name whole, with the claims in its `supersedes` edges.
2. The notes.
3. Each note's claim whole.
4. The outlines whole.
5. Each cited claim and each imported claim short.

`load_claims` passes over a claim that it holds already, so a claim both named and cited is read whole. `read_short_versions` selects every column of `versions` except `proposer` and `proposal`. `Claim::whole` (`crates/judge/src/judge.rs`) records how a claim was read. `read_all_paragraphs` reads only the bodies of whole claims. `write_claim` fails, and writes no row, for a claim read short. `Store::append_at_base` loads the same scope, so a write's judge reads in the same way.

- A proposal that cites a claim: `tests::fold::a_proposal_hands_the_judge_no_proposal_of_a_claim_it_cites` folds fifty proposals that cite a claim of twenty versions. Each of the 20 versions holds the marker. The test holds that every one of the fifty events counts, and that no read of those events holds the marker.
- A cited claim costs two reads: `tests::fold::a_cited_claim_costs_two_reads` folds the same proposal with one `--source` and with none, onto the same tables. The reads that do not bind the cited claim's name are, in SQL and binds, the reads of the proposal that cites none. Two more reads bind the cited claim's name: its row in `claims`, then its 3 versions.
- The reads and the bytes of a fold: `tests::fold::the_bytes_of_a_fold_grow_little_with_a_cited_claims_versions` holds that each cited version's proposer and proposal together are over 1,000 bytes. It holds that both folds make the same number of reads, and that the second fold's bytes exceed the first's by less than 300 × 50 events × 19 further versions.
- An author's accept of a version of a cited claim: `tests::fold::an_authors_accept_of_a_cited_claims_version_counts_for_nothing` holds that the accept counts for nothing. The claim has 21 rows in `versions`, each with its proposer and its proposal: the 20 versions with the marker, and the person's proposal.
- A generated log folds to what the judge replays: `tests::ledger::a_generated_log_folds_to_what_the_judge_replays` generates logs from three seeds. The logs hold proposals that cite other claims, accepts and rejects by authors and by others, withdrawals, supersessions, narratives with notes, the answers to those notes, and the outline. The test holds each log to have a `v1.Proposed`, a `v1.Accepted`, a `v1.Rejected`, a `v1.Withdrawn` and a `v1.Noted`. It holds the store's state to `judge::replay_from`, and each table to `ledger::replay`, through `held_to_the_judges_replay`.

### The book's read takes in full only the claims it needs

`book_state` reads whole each outline, and each narrative and context that a note is on (`name IN (SELECT claim FROM notes)`). It reads each other narrative and context short, and reads every note. From the event's state it takes only the whole claims. `view_state` stays whole.

- A note on a narrative among others: `tests::fold::a_note_hands_the_judge_no_proposal_of_another_narrative` folds a note on one narrative of a log that has twenty other narratives with the marker. It holds that the note counts, and that no read of its event holds the marker. It holds that the table `book` equals `support::book_rows` of the book computed from `view_state`, which reads every claim whole: 22 rows, with one open note on the noted narrative.

### The table versions is indexed by claim in the order proposed

`crates/judge/src/ledger.rs`: `TABLES` gives `versions` the index `versions_claim` on `name`, `term` and `proposed_in`. The index adds a statement to the table's definition and changes no column.

- The plan of the read of a claim's versions: `tests::fold::the_read_of_a_claims_versions_sorts_nothing` collects each read of `versions` by name and term in a fold, both whole (`SELECT proposer …`) and short (`SELECT version, base …`). For each read, it holds that SQLite's `EXPLAIN QUERY PLAN`, run with the read's binds, gives `SEARCH versions USING INDEX versions_claim` and no `TEMP B-TREE`.
- The index among the module's tables: `host::tests::the_tables_index_versions_by_claim` reads `host::tables()`, the tables as the WebAssembly module gives them. It finds, among the create statements of `versions`, the one that creates `versions_claim` on `name`, `term` and `proposed_in`.

## The design's decision

The decision `booms-judge-reads-a-claim-that-an-event-only-cites-without-its-proposals@a5bade4c4bf4` is proposed in Boom, and no person has accepted it. Its text agrees with the work: the claims that the judge reads whole, the claims that it reads short, the book's read, and a write only of a claim read whole.

## Outcome

The checks pass, the tasks are done, the change validates, and the work meets each requirement and scenario of its spec. The change is ready to archive.
