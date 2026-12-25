//! What a fold of a store's log hands boom's judge: each event's
//! materializer, `ledger::materialize`, reads the tables in memory through
//! a `Db` that keeps each read, its SQL, its binds and its rows, and each
//! event's statements run before the next, as `ledger::replay` runs them.
//! A test holds the judge to the reads and the bytes of each event, each
//! row counted as its JSON, as the WebAssembly host hands it
//! (booms-judge-reads-a-claim-that-an-event-only-cites-without-its-proposals).

use std::cell::RefCell;

use boom::claim::{Kind, Origin, Proposal};
use boom::db::{Db, Row, SqlStatement, SqlValue};
use boom::entry::{Act, Actor, Entry, Event};
use boom::ledger::{self, Logged};
use boom::Failure;

use super::support::{self, Place};

/// The words that only the proposers and the proposals of the cited
/// claim's versions hold, and no other column of `versions`.
const MARKER: &str = "only-a-whole-proposal-holds-this";

/// The cited claim.
const CITED: &str = "amounts-name-their-currency";

/// One read that the judge made: its SQL, its binds and the rows it was
/// handed.
#[derive(Debug, Clone)]
struct Read {
    sql: String,
    binds: Vec<SqlValue>,
    rows: Vec<Row>,
}

impl Read {
    /// Each of its rows as JSON, as the WebAssembly host hands it.
    fn texts(&self) -> impl Iterator<Item = String> + '_ {
        self.rows
            .iter()
            .map(|row| serde_json::to_string(&row.0).unwrap())
    }

    /// The bytes of its rows, each counted as its JSON.
    fn bytes(&self) -> usize {
        self.texts().map(|text| text.len()).sum()
    }

    /// Whether a row it was handed holds `words`.
    fn holds(&self, words: &str) -> bool {
        self.texts().any(|text| text.contains(words))
    }
}

/// An event folded: its number, each read that its materializer made and
/// each statement that it gave, in order.
#[derive(Debug)]
struct Folded {
    number: u64,
    reads: Vec<Read>,
    writes: Vec<SqlStatement>,
}

impl Folded {
    /// Its statements but those of the log's tree, which grow with the
    /// log.
    fn beside_the_tree(&self) -> Vec<&SqlStatement> {
        self.writes
            .iter()
            .filter(|statement| !statement.sql.contains(" tree"))
            .collect()
    }
}

/// The store's tables in memory, read through a `Db` that keeps each read
/// of the event being folded.
struct Fold {
    tables: boom::db::Sqlite,
    reads: RefCell<Vec<Read>>,
}

impl Db for Fold {
    fn rows(&self, sql: &str, binds: &[SqlValue]) -> Result<Vec<Row>, Failure> {
        let rows = self.tables.rows(sql, binds)?;
        self.reads.borrow_mut().push(Read {
            sql: sql.to_owned(),
            binds: binds.to_vec(),
            rows: rows.clone(),
        });
        Ok(rows)
    }
}

impl Fold {
    /// Empty tables.
    fn new() -> Fold {
        Fold {
            tables: ledger::in_memory().unwrap(),
            reads: RefCell::new(Vec::new()),
        }
    }

    /// Folds `events` onto the tables: each event's materializer, then
    /// its statements, before the next. Gives each event's reads and
    /// statements.
    fn fold(&self, events: &[Logged]) -> Vec<Folded> {
        events
            .iter()
            .map(|event| {
                self.reads.borrow_mut().clear();
                let writes = ledger::materialize(event, self).unwrap();
                boom::db::run(&self.tables, &writes).unwrap();
                Folded {
                    number: event.number,
                    reads: self.reads.take(),
                    writes,
                }
            })
            .collect()
    }

    /// The rows of `table`, as JSON.
    fn rows(&self, table: &str) -> Vec<serde_json::Value> {
        ledger::rows_of(&self.tables, table).unwrap()
    }

    /// The judgment of the entry numbered `number`: whether it counts,
    /// and why not.
    fn judgment(&self, number: u64) -> (bool, Option<String>) {
        let row = self
            .rows("judgments")
            .into_iter()
            .find(|row| row[0] == number)
            .unwrap();
        (row[1] == 1, row[2].as_str().map(str::to_owned))
    }
}

/// The store's log.
fn log(place: &Place) -> Vec<Logged> {
    place.opened().events().unwrap()
}

/// The event of `entry`, an agent's, after the last of `events`.
fn next(events: &[Logged], entry: &Entry) -> Logged {
    let last = events.last().unwrap();
    let event = Event::of(&entry.signed_part(), None, &[]);
    Logged {
        number: last.number + 1,
        parent: last.number,
        name: event.name.clone(),
        args: event.args(),
        client: last.client.clone(),
        session: last.session.clone(),
    }
}

/// An agent's proposal of `proposal`, binding the whole system.
fn proposed(provenance: &str, mut proposal: Proposal) -> Entry {
    proposal.version = proposal.fingerprint(None);
    Entry {
        at: 1_763_424_600,
        rules: boom::judge::RULES,
        read: None,
        actor: Actor::Agent {
            provenance: provenance.to_owned(),
        },
        act: Act::Proposed {
            claim: Box::new(proposal),
            imported: None,
            attach: None,
        },
    }
}

/// The version that `entry` proposes.
fn version_of(entry: &Entry) -> String {
    match &entry.act {
        Act::Proposed { claim, .. } => claim.version.clone(),
        _ => unreachable!("a proposal"),
    }
}

/// Commits `entries`, agents' entries, to the store's log in one commit.
fn committed(place: &Place, entries: &[Entry]) {
    let events: Vec<Event> = entries
        .iter()
        .map(|entry| Event::of(&entry.signed_part(), None, &[]))
        .collect();
    place.commit_by_hand(&events);
}

/// The cited claim, with `versions` versions, each a draft that amends
/// the one before, proposed by an agent whose provenance and origin hold
/// the marker, so that each version's proposer and proposal together pass
/// 1,000 bytes. Gives its newest version.
fn cited(place: &Place, versions: usize) -> String {
    let provenance = format!("{MARKER} {}", "a run of the agent ".repeat(30));
    let mut base: Option<String> = None;
    let mut entries = Vec::with_capacity(versions);
    for at in 0..versions {
        let mut proposal = Proposal::new(
            Kind::Invariant,
            CITED,
            &format!("Every amount names its currency, as draft {at} says."),
            Vec::new(),
            None,
            base.clone(),
            None,
        );
        proposal.origin = vec![Origin::Git {
            repository: "shop".to_owned(),
            commit: "a".repeat(40),
            path: format!("design/{MARKER}/{}.md", "notes-of-the-agent-".repeat(20)),
        }];
        let entry = proposed(&provenance, proposal);
        base = Some(version_of(&entry));
        entries.push(entry);
    }
    committed(place, &entries);
    base.unwrap()
}

/// The proposal of the claim `citing-<at>`, which cites `source`, each
/// `<name>@<version>`.
fn citing(at: usize, source: &[String]) -> Entry {
    let mut proposal = Proposal::new(
        Kind::Invariant,
        &format!("citing-{at}"),
        "Every refund names its order.",
        Vec::new(),
        None,
        None,
        None,
    );
    proposal.source = source.to_vec();
    proposed("run-2", proposal)
}

/// A store with ada, the cited claim, and fifty proposals that each cite
/// its newest version.
struct Citing {
    place: Place,
    /// Ada's key.
    ada: String,
    /// The cited claim's newest version.
    newest: String,
    /// The store's log.
    events: Vec<Logged>,
    /// The number of the first of the fifty.
    first: u64,
}

/// The store of [`Citing`], with a cited claim of `versions` versions.
fn fifty_citing(versions: usize) -> Citing {
    let place = Place::new();
    let ada = place.made();
    let newest = cited(&place, versions);
    let first = log(&place).len() as u64 + 1;
    let source = vec![format!("{CITED}@{newest}")];
    let entries: Vec<Entry> = (0..50).map(|at| citing(at, &source)).collect();
    committed(&place, &entries);
    let events = log(&place);
    assert_eq!(events.len() as u64, first + 49);
    Citing {
        place,
        ada,
        newest,
        events,
        first,
    }
}

#[test]
fn a_proposal_hands_the_judge_no_proposal_of_a_claim_it_cites() {
    let Citing { events, first, .. } = fifty_citing(20);
    let fold = Fold::new();
    let folded = fold.fold(&events);
    // The marker is in the cited claim's rows, and each of the fifty
    // counts, so no read that misses it misses it for want of it.
    let versions = fold.rows("versions");
    let marked = versions
        .iter()
        .filter(|row| row[0] == CITED && row.to_string().contains(MARKER))
        .count();
    assert_eq!(marked, 20);
    for event in folded.iter().filter(|event| event.number >= first) {
        assert_eq!(fold.judgment(event.number), (true, None));
        for read in &event.reads {
            assert!(
                !read.holds(MARKER),
                "entry {} was handed a proposal of {CITED} by {}",
                event.number,
                read.sql
            );
        }
    }
}

#[test]
fn a_cited_claim_costs_two_reads() {
    let place = Place::new();
    place.made();
    let newest = cited(&place, 3);
    let events = log(&place);
    let source = vec![format!("{CITED}@{newest}")];
    // The same proposal, with --source and with none, each folded onto
    // the tables of the same log.
    let folded = |source: &[String]| {
        let fold = Fold::new();
        fold.fold(&events);
        let event = next(&events, &citing(0, source));
        let folded = fold.fold(&[event]).remove(0);
        assert_eq!(fold.judgment(folded.number), (true, None));
        folded
    };
    let cites = folded(&source);
    let none = folded(&[]);
    let names_the_cited = |read: &Read| read.binds.contains(&SqlValue::Text(CITED.to_owned()));
    let shown = |reads: &[&Read]| -> Vec<(String, Vec<SqlValue>)> {
        reads
            .iter()
            .map(|read| (read.sql.clone(), read.binds.clone()))
            .collect()
    };
    let others: Vec<&Read> = cites
        .reads
        .iter()
        .filter(|read| !names_the_cited(read))
        .collect();
    assert_eq!(
        shown(&others),
        shown(&none.reads.iter().collect::<Vec<_>>()),
        "the reads of the proposal that cites none"
    );
    let more: Vec<&Read> = cites
        .reads
        .iter()
        .filter(|read| names_the_cited(read))
        .collect();
    assert_eq!(
        cites.reads.len(),
        none.reads.len() + 2,
        "{:#?}",
        shown(&more)
    );
    assert_eq!(more.len(), 2, "{:#?}", shown(&more));
    // The cited claim's row, then its versions.
    assert!(more[0].sql.contains("FROM claims"), "{}", more[0].sql);
    assert_eq!(more[0].rows.len(), 1);
    assert!(more[1].sql.contains("FROM versions"), "{}", more[1].sql);
    assert_eq!(more[1].rows.len(), 3);
}

#[test]
fn the_bytes_of_a_fold_grow_little_with_a_cited_claims_versions() {
    // The reads and the bytes of the fifty proposals, folded onto a cited
    // claim of `versions` versions.
    let counted = |versions: usize| {
        let Citing { events, first, .. } = fifty_citing(versions);
        let fold = Fold::new();
        let folded = fold.fold(&events);
        // Each cited version's proposer and proposal together pass 1,000
        // bytes.
        for row in fold.rows("versions").iter().filter(|row| row[0] == CITED) {
            let whole = row[7].as_str().unwrap().len() + row[16].as_str().unwrap().len();
            assert!(whole > 1000, "{whole} bytes: {row}");
        }
        let reads: Vec<&Read> = folded
            .iter()
            .filter(|event| event.number >= first)
            .flat_map(|event| &event.reads)
            .collect();
        (
            reads.len(),
            reads.iter().map(|read| read.bytes()).sum::<usize>(),
        )
    };
    let one = counted(1);
    let twenty = counted(20);
    let said = format!(
        "onto a cited claim of 1 version, {} reads and {} bytes; of 20 versions, {} reads and {} bytes",
        one.0, one.1, twenty.0, twenty.1
    );
    assert_eq!(one.0, twenty.0, "{said}");
    assert!(twenty.1 > one.1, "{said}");
    assert!(twenty.1 - one.1 < 300 * 50 * 19, "{said}");
}

#[test]
fn an_authors_accept_of_a_cited_claims_version_counts_for_nothing() {
    let Citing {
        place, ada, newest, ..
    } = fifty_citing(20);
    let proposal = place.json(&[
        "propose",
        "invariant",
        CITED,
        "Every amount names one currency.",
        "--amends",
        &newest,
        "--key",
        &ada,
    ]);
    let version = proposal["version"].as_str().unwrap().to_owned();
    place.append_by_hand(
        &super::support::accept_entry("ada", CITED, &version),
        Some(std::path::Path::new(&ada)),
    );
    let events = log(&place);
    let fold = Fold::new();
    fold.fold(&events);
    let (counted, reason) = fold.judgment(events.last().unwrap().number);
    assert!(!counted);
    let reason = reason.unwrap();
    assert!(
        reason.contains("no one accepts their own proposal"),
        "{reason}"
    );
    // The claim's rows: the twenty versions and the proposal, each with
    // its proposer and its proposal, as the store's own tables hold them.
    let of_cited = |rows: Vec<serde_json::Value>| -> Vec<serde_json::Value> {
        rows.into_iter().filter(|row| row[0] == CITED).collect()
    };
    let rows = of_cited(fold.rows("versions"));
    assert_eq!(rows.len(), 21);
    for row in &rows {
        let proposer: Actor = serde_json::from_str(row[7].as_str().unwrap()).unwrap();
        let proposal: Proposal = serde_json::from_str(row[16].as_str().unwrap()).unwrap();
        assert_eq!(proposal.version, row[2].as_str().unwrap());
        if row[2] == version.as_str() {
            assert_eq!(proposer, Actor::Person("ada".to_owned()));
            assert_eq!(row[9], "proposed");
        } else {
            assert!(row[7].as_str().unwrap().contains(MARKER), "{row}");
            assert_eq!(proposal.origin.len(), 1, "{row}");
        }
    }
    assert_eq!(
        rows,
        of_cited(ledger::rows_of(&place.sqlite(), "versions").unwrap())
    );
}

#[test]
fn a_note_hands_the_judge_no_proposal_of_another_narrative() {
    let place = Place::new();
    place.made();
    // Twenty narratives that no note is on, half of them of the
    // repository shop, whose proposers and proposals hold the marker.
    let provenance = format!("{MARKER} {}", "a run of the agent ".repeat(30));
    let origin = format!("git:shop@{}:design/{MARKER}.md", "a".repeat(40));
    let mut others = Vec::new();
    for at in 0..20 {
        let name = format!("another-narrative-{at}");
        let mut extra = vec!["--provenance", &provenance, "--origin", &origin];
        if at % 2 == 0 {
            extra.extend(["--repository", "shop"]);
        }
        let answer = place.narrative(
            &name,
            "Another narrative",
            super::support::NARRATIVE,
            &extra,
        );
        others.push(format!("{name}@{}", answer["version"].as_str().unwrap()));
    }
    // The narrative that the note is on, and an outline that holds it and
    // three of the others.
    let noted = place.narrative(
        "the-noted-narrative",
        "The noted narrative",
        super::support::NARRATIVE,
        &[],
    );
    let noted = format!("the-noted-narrative@{}", noted["version"].as_str().unwrap());
    let mut outline = vec![
        "propose",
        "outline",
        "the-design-book",
        "The design book",
        "--view",
        "book",
        "--narrative",
        &noted,
        "--provenance",
        "run-1",
    ];
    for other in &others[..3] {
        outline.extend(["--narrative", other]);
    }
    place.json(&outline);
    place.noted(&noted, 2, "Say what a claim is.");
    let events = log(&place);
    let fold = Fold::new();
    let folded = fold.fold(&events);
    let note = folded.last().unwrap();
    assert_eq!(events.last().unwrap().name, "v1.Noted");
    assert_eq!(fold.judgment(note.number), (true, None));
    let marked = fold
        .rows("versions")
        .iter()
        .filter(|row| row.to_string().contains(MARKER))
        .count();
    assert_eq!(marked, 20);
    for read in &note.reads {
        assert!(
            !read.holds(MARKER),
            "the note was handed a proposal of another narrative by {}",
            read.sql
        );
    }
    // The book that the note wrote is the one of every narrative, context
    // and outline read whole.
    let whole = boom::store::view_state(&fold.tables).unwrap();
    let book = fold.rows("book");
    assert_eq!(book, super::support::book_rows(&whole));
    assert_eq!(book.len(), 22, "the outline and the 21 narratives");
    let noted_row = book
        .iter()
        .find(|row| row[4] == "the-noted-narrative")
        .unwrap();
    assert_eq!(noted_row[8], 1, "its open note: {noted_row}");
}

#[test]
fn the_read_of_a_claims_versions_sorts_nothing() {
    // The cited claim's drafts read it whole, and the proposals that cite
    // it read it short.
    let Citing { events, .. } = fifty_citing(3);
    let fold = Fold::new();
    let folded = fold.fold(&events);
    let reads: Vec<&Read> = folded
        .iter()
        .flat_map(|event| &event.reads)
        .filter(|read| {
            read.sql
                .contains("FROM versions WHERE name = ? AND term = ?")
        })
        .collect();
    assert!(reads
        .iter()
        .any(|read| read.sql.starts_with("SELECT proposer")));
    assert!(reads
        .iter()
        .any(|read| read.sql.starts_with("SELECT version, base")));
    for read in reads {
        let mut plan = fold
            .tables
            .prepare(&format!("EXPLAIN QUERY PLAN {}", read.sql))
            .unwrap();
        let details: Vec<String> = plan
            .query_map(
                rusqlite::params_from_iter(read.binds.iter().map(boom::db::to_sql)),
                |row| row.get::<_, String>(3),
            )
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert!(
            details
                .iter()
                .any(|detail| detail.starts_with("SEARCH versions USING INDEX versions_claim")),
            "{}: {details:?}",
            read.sql
        );
        assert!(
            !details.iter().any(|detail| detail.contains("TEMP B-TREE")),
            "{}: {details:?}",
            read.sql
        );
    }
}

#[test]
fn one_more_version_of_a_claim_writes_that_version_alone() {
    // The statements of a new version that amends the accepted version of
    // a claim of `versions` versions and cites another claim.
    let folded = |versions: usize| {
        let place = Place::new();
        let ada = place.made();
        let source = place.proposed("money-has-currency", "Every amount names its currency.");
        let accepted = cited(&place, versions);
        place.accepted(CITED, &accepted, &ada);
        let events = log(&place);
        let mut proposal = Proposal::new(
            Kind::Invariant,
            CITED,
            "Every amount names one currency.",
            Vec::new(),
            None,
            Some(accepted),
            None,
        );
        proposal.source = vec![format!("money-has-currency@{source}")];
        let entry = proposed("run-2", proposal);
        let version = version_of(&entry);
        let fold = Fold::new();
        fold.fold(&events);
        let folded = fold.fold(&[next(&events, &entry)]).remove(0);
        assert_eq!(fold.judgment(folded.number), (true, None));
        let of_claim = |row: &&serde_json::Value| row[0] == CITED;
        assert_eq!(
            fold.rows("versions").iter().filter(of_claim).count(),
            versions + 1
        );
        // Each statement on a table of versions writes the new one.
        for statement in folded.beside_the_tree() {
            for table in ["versions", "edges", "paths", "bindings", "claim_intents"] {
                if statement.sql.starts_with(&format!("INSERT INTO {table} "))
                    || statement.sql.starts_with(&format!("UPDATE {table} "))
                    || statement.sql.starts_with(&format!("DELETE FROM {table} "))
                {
                    assert!(
                        statement.binds.contains(&SqlValue::Text(version.clone())),
                        "{statement:?}"
                    );
                }
            }
        }
        folded
            .beside_the_tree()
            .iter()
            .map(|statement| statement.sql.clone())
            .collect::<Vec<_>>()
    };
    let two = folded(2);
    assert!(two.iter().any(|sql| sql.starts_with("INSERT INTO edges")));
    assert_eq!(folded(20), two);
}

/// The version that `answer`, a proposal's, gives.
fn version(answer: &serde_json::Value) -> String {
    answer["version"].as_str().unwrap().to_owned()
}

/// The proposal of the narrative `name` that includes each of `includes`,
/// giving its `<name>@<version>`.
fn narrating(place: &Place, name: &str, includes: &[&str]) -> String {
    let mut extra = Vec::new();
    for include in includes {
        extra.extend(["--includes", include]);
    }
    let answer = place.narrative(name, "The shop, end to end", support::NARRATIVE, &extra);
    format!("{name}@{}", version(&answer))
}

/// The proposal of the invariant `name`, with `extra` arguments, giving
/// its `<name>@<version>`.
fn invariant(place: &Place, name: &str, statement: &str, extra: &[&str]) -> String {
    let mut args = vec!["propose", "invariant", name, statement];
    args.extend(extra);
    if !extra.contains(&"--provenance") && !extra.contains(&"--key") {
        args.extend(["--provenance", "run-1"]);
    }
    if !extra.contains(&"--repository") && !extra.contains(&"--amends") {
        args.push("--system");
    }
    format!("{name}@{}", version(&place.json(&args)))
}

/// Empty tables with the whole log of `place` folded onto them.
fn folded(place: &Place) -> Fold {
    let fold = Fold::new();
    fold.fold(&log(place));
    fold
}

#[test]
fn an_act_writes_the_batches_that_it_closed() {
    let place = Place::new();
    let ada = place.made();
    let refunds = invariant(
        &place,
        "refunds-name-an-order",
        "A refund names its order.",
        &[],
    );
    let amounts = invariant(&place, "amounts-in-cents", "An amount is in cents.", &[]);
    let story = narrating(&place, "the-shop", &[&refunds, &amounts]);
    let accept = place.json(&["accept", &story, "--key", &ada]);
    assert_eq!(accept["accepted"].as_array().unwrap().len(), 3);
    let accepted = log(&place);
    let (at, story_version) = (
        Entry::parse(&Event::signed_of(&accepted.last().unwrap().args))
            .unwrap()
            .at,
        story.split_once('@').unwrap().1,
    );
    // A narrative accepted with its claims.
    let fold = folded(&place);
    let number = accepted.len() as u64;
    let first = serde_json::json!([
        number,
        0,
        "narrative",
        "the-shop",
        story_version,
        "narrative",
        "The shop, end to end",
        "accepted",
        "ada",
        at,
        null
    ]);
    assert_eq!(fold.rows("closed_batches"), std::slice::from_ref(&first));

    // A round sent back and a round dropped.
    let sent = invariant(&place, "carts-expire", "A cart expires in a day.", &[]);
    let dropped = invariant(&place, "carts-hold-ten", "A cart holds ten things.", &[]);
    place.noted(&sent, 0, "Say from when.");
    place.json(&["reject", &sent, "--send-back", "--key", &ada]);
    place.json(&["reject", &dropped, "--drop", "--key", &ada]);
    let number = log(&place).len() as u64;
    let rows = folded(&place).rows("closed_batches");
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0], first);
    for (row, (at, claim)) in rows[1..]
        .iter()
        .zip([(number - 1, "carts-expire"), (number, "carts-hold-ten")])
    {
        assert_eq!(row[0], at, "{row}");
        assert_eq!((&row[1], &row[2]), (&0.into(), &"ruling".into()), "{row}");
        assert_eq!((&row[3], &row[7]), (&claim.into(), &"rejected".into()));
    }

    // A later act changes no closed row: the version that it accepts
    // supersedes one that the first accept closed.
    let before = rows;
    let superseding = place.json(&[
        "supersede",
        "refunds-name-an-order",
        "refunds-name-a-sale",
        "A refund names its sale.",
        "--reason",
        "An order can hold two sales.",
        "--provenance",
        "run-1",
    ]);
    place.accepted("refunds-name-a-sale", &version(&superseding), &ada);
    let rows = folded(&place).rows("closed_batches");
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[..3], before[..]);

    // A withdrawal and a newer draft close no batch.
    let withdrawn = invariant(&place, "carts-are-private", "A cart is private.", &[]);
    place.json(&[
        "withdraw",
        &withdrawn,
        "--reason",
        "Said twice.",
        "--provenance",
        "run-1",
    ]);
    let draft = place.proposed("orders-are-final", "An order is final.");
    place.amended("orders-are-final", "A paid order is final.", &draft);
    assert_eq!(folded(&place).rows("closed_batches"), rows);
}
