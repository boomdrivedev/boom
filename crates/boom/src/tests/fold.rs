//! What a fold of a store's log hands boom's judge: each event's
//! materializer, `ledger::materialize`, reads the tables in memory through
//! a `Db` that keeps each read, its SQL, its binds and its rows, and each
//! event's statements run before the next, as `ledger::replay` runs them.
//! A test holds the judge to the reads and the bytes of each event, each
//! row counted as its JSON, as the WebAssembly host hands it
//! (booms-judge-reads-a-claim-that-an-event-only-cites-without-its-proposals).

use std::cell::RefCell;

use boom::claim::{
    Answer, History, HistoryStatus, Kind, Origin, Proposal, Supersedes, Supersession,
};
use boom::db::{Db, Row, SqlStatement, SqlValue};
use boom::entry::{Act, Actor, Attach, Blob, Entry, Event, Named, Round};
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
pub(super) struct Read {
    pub(super) sql: String,
    pub(super) binds: Vec<SqlValue>,
    pub(super) rows: Vec<Row>,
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
pub(super) struct Folded {
    pub(super) number: u64,
    pub(super) reads: Vec<Read>,
    pub(super) writes: Vec<SqlStatement>,
}

impl Folded {
    /// Its statements but those of the log's tree, which grow with the
    /// log.
    pub(super) fn beside_the_tree(&self) -> Vec<&SqlStatement> {
        self.writes
            .iter()
            .filter(|statement| !statement.sql.contains(" tree"))
            .collect()
    }
}

/// The store's tables in memory, read through a `Db` that keeps each read
/// of the event being folded.
pub(super) struct Fold {
    pub(super) tables: boom::db::Sqlite,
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
    pub(super) fn new() -> Fold {
        Fold {
            tables: ledger::in_memory().unwrap(),
            reads: RefCell::new(Vec::new()),
        }
    }

    /// Folds `events` onto the tables: each event's materializer, then
    /// its statements, before the next. Gives each event's reads and
    /// statements.
    pub(super) fn fold(&self, events: &[Logged]) -> Vec<Folded> {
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
    pub(super) fn rows(&self, table: &str) -> Vec<serde_json::Value> {
        ledger::rows_of(&self.tables, table).unwrap()
    }

    /// The judgment of the entry numbered `number`: whether it counts,
    /// and why not.
    pub(super) fn judgment(&self, number: u64) -> (bool, Option<String>) {
        let row = self
            .rows("judgments")
            .into_iter()
            .find(|row| row[0] == number)
            .unwrap();
        (row[1] == 1, row[2].as_str().map(str::to_owned))
    }
}

/// The store's log.
pub(super) fn log(place: &Place) -> Vec<Logged> {
    place.opened().events().unwrap()
}

/// The event of `entry`, an agent's, after the last of `events`.
pub(super) fn next(events: &[Logged], entry: &Entry) -> Logged {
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
pub(super) fn proposed(provenance: &str, mut proposal: Proposal) -> Entry {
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
            correlation: None,
        },
    }
}

/// The version that `entry` proposes.
pub(super) fn version_of(entry: &Entry) -> String {
    match &entry.act {
        Act::Proposed { claim, .. } => claim.version.clone(),
        _ => unreachable!("a proposal"),
    }
}

/// Commits `entries`, agents' entries, to the store's log in one commit.
pub(super) fn committed(place: &Place, entries: &[Entry]) {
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

/// The reads of `folded` that name one of `claims`, and how many others it
/// made, each by its SQL.
fn naming<'a>(folded: &'a Folded, claims: &[&str]) -> (Vec<&'a Read>, Vec<&'a str>) {
    let (naming, others): (Vec<&Read>, Vec<&Read>) = folded.reads.iter().partition(|read| {
        claims
            .iter()
            .any(|name| read.binds.contains(&SqlValue::Text((*name).to_owned())))
    });
    let others = others.iter().map(|read| read.sql.as_str()).collect();
    (naming, others)
}

#[test]
fn the_claims_that_a_version_cites_cost_one_read() {
    let place = Place::new();
    place.made();
    let newest = cited(&place, 3);
    let other = place.proposed("money-has-currency", "Every amount names its currency.");
    let events = log(&place);
    // The same proposal, with one claim cited, with two and with none, each
    // folded onto the tables of the same log.
    let folded = |source: &[String]| {
        let fold = Fold::new();
        fold.fold(&events);
        let event = next(&events, &citing(0, source));
        let folded = fold.fold(&[event]).remove(0);
        assert_eq!(fold.judgment(folded.number), (true, None));
        folded
    };
    let one = vec![format!("{CITED}@{newest}")];
    let two = vec![one[0].clone(), format!("money-has-currency@{other}")];
    let claims = [CITED, "money-has-currency"];
    let none = folded(&[]);
    let (named, alone) = naming(&none, &claims);
    assert!(named.is_empty(), "{named:?}");
    for (source, versions) in [(one, 1), (two, 2)] {
        let cites = folded(&source);
        let (named, others) = naming(&cites, &claims);
        assert_eq!(others, alone, "the reads of the proposal that cites none");
        assert_eq!(named.len(), 1, "{named:#?}");
        // Each cited version, and no other version of its claim.
        assert_eq!(named[0].rows.len(), versions, "{named:#?}");
    }
}

/// The reads of an agent's proposal are of the claims that it names: it
/// reads no person, no key, no repository and no approval.
#[test]
fn an_agents_proposal_reads_what_it_names() {
    let Citing { events, first, .. } = fifty_citing(3);
    let fold = Fold::new();
    let folded = fold.fold(&events);
    for event in folded.iter().filter(|event| event.number >= first) {
        for read in &event.reads {
            for table in ["persons", "keys", "repositories", "approvals", "book"] {
                assert!(
                    !read.sql.contains(&format!("FROM {table}")),
                    "entry {} reads {table}: {}",
                    event.number,
                    read.sql
                );
            }
        }
    }
}

#[test]
fn a_fold_costs_no_more_for_a_cited_claims_other_versions() {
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
    // The twentieth version names its base and has a longer number.
    let said = format!(
        "onto a cited claim of 1 version, {} reads and {} bytes; of 20 versions, {} reads and {} bytes",
        one.0, one.1, twenty.0, twenty.1
    );
    assert_eq!(one.0, twenty.0, "{said}");
    assert!(twenty.1 - one.1 < 100 * 50, "{said}");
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
    // The narrative's own proposal is read, and the row of the book is
    // written with no read of another narrative.
    for read in &note.reads {
        assert!(!read.holds("another-narrative-"), "{}", read.sql);
        assert!(!read.holds("the-design-book"), "{}", read.sql);
    }
    // The book that the note wrote is the one of every narrative, context
    // and outline read whole.
    let whole = boom::store::view_state(&fold.tables).unwrap();
    let book = fold.rows("book");
    assert_eq!(book, super::support::book_rows(&whole));
    assert_eq!(book.len(), 22, "the outline and the 21 narratives");
    let noted_row = book
        .iter()
        .find(|row| row[0] == "the-noted-narrative")
        .unwrap();
    assert_eq!(noted_row[9], 1, "its open note: {noted_row}");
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
                .contains("LEFT JOIN versions ON versions.name = claims.name")
        })
        .collect();
    let whole = |read: &Read| read.sql.contains("versions.proposal AS proposal");
    assert!(reads.iter().any(|read| whole(read)));
    assert!(reads.iter().any(|read| !whole(read)));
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
        // A whole read takes the versions in the order proposed from the
        // index, and a short one finds each by its key.
        let index = if whole(read) {
            "SEARCH versions USING INDEX versions_claim"
        } else {
            "SEARCH versions USING"
        };
        assert!(
            details.iter().any(|detail| detail.starts_with(index)),
            "{}: {details:?}",
            read.sql
        );
        assert!(
            !details.iter().any(|detail| {
                detail.starts_with("SCAN versions") || detail.starts_with("SCAN claims")
            }),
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
pub(super) fn version(answer: &serde_json::Value) -> String {
    answer["version"].as_str().unwrap().to_owned()
}

/// The proposal of the narrative `name` that includes each of `includes`,
/// giving its `<name>@<version>`.
pub(super) fn narrating(place: &Place, name: &str, includes: &[&str]) -> String {
    let mut extra = Vec::new();
    for include in includes {
        extra.extend(["--includes", include]);
    }
    let answer = place.narrative(name, "The shop, end to end", support::NARRATIVE, &extra);
    format!("{name}@{}", version(&answer))
}

/// The proposal of the invariant `name`, with `extra` arguments, giving
/// its `<name>@<version>`.
pub(super) fn invariant(place: &Place, name: &str, statement: &str, extra: &[&str]) -> String {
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
pub(super) fn folded(place: &Place) -> Fold {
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
        null,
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

impl Fold {
    /// The rows of `waiting_batches`, each its shape, its head, its counts
    /// and why it is refused, in the order that a page reads them.
    fn waiting(&self) -> Vec<(String, String, String, Option<String>)> {
        let (waiting, _) = support::batches_by_sql(&self.tables);
        waiting
            .iter()
            .map(|batch| {
                let text = |field: &str| batch[field].as_str().unwrap().to_owned();
                (
                    text("shape"),
                    format!("{}@{}", text("claim"), text("version")),
                    text("counts"),
                    batch["refused"].as_str().map(str::to_owned),
                )
            })
            .collect()
    }

    /// The tables of the batches that wait that name the batch `batch`.
    fn naming(&self, batch: &str) -> Vec<&'static str> {
        WAITING
            .into_iter()
            .filter(|table| self.rows(table).iter().any(|row| row[0] == batch))
            .collect()
    }
}

/// The tables of the batches that wait.
const WAITING: [&str; 3] = [
    "waiting_batches",
    "waiting_batch_versions",
    "waiting_batch_notes",
];

#[test]
fn the_rows_of_the_batches_that_wait() {
    // A narrative with its claims.
    let place = Place::new();
    place.made();
    let refunds = invariant(
        &place,
        "refunds-name-an-order",
        "A refund names its order.",
        &[],
    );
    let amounts = invariant(&place, "amounts-in-cents", "An amount is in cents.", &[]);
    let story = narrating(&place, "the-shop", &[&amounts, &refunds]);
    let fold = folded(&place);
    assert_eq!(
        fold.waiting(),
        [(
            "narrative".to_owned(),
            story.clone(),
            "1 narrative · 2 claims it includes are proposed".to_owned(),
            None
        )]
    );
    let mut versions: Vec<(u64, String)> = fold
        .rows("waiting_batch_versions")
        .iter()
        .map(|row| {
            (
                row[4].as_u64().unwrap(),
                format!("{}@{}", row[2].as_str().unwrap(), row[3].as_str().unwrap()),
            )
        })
        .collect();
    versions.sort();
    assert_eq!(
        versions,
        [
            (0, story.clone()),
            (1, amounts.clone()),
            (2, refunds.clone())
        ]
    );

    // The narrative withdrawn: each claim is a ruling.
    place.json(&[
        "withdraw",
        &story,
        "--reason",
        "Said elsewhere.",
        "--provenance",
        "run-1",
    ]);
    let fold = folded(&place);
    let ruling = |target: &str| {
        (
            "ruling".to_owned(),
            target.to_owned(),
            "1 invariant".to_owned(),
            None,
        )
    };
    assert_eq!(fold.waiting(), [ruling(&refunds), ruling(&amounts)]);
    assert!(fold.naming(&story).is_empty());

    // A cause, and the last version of its revision decided.
    let place = Place::new();
    let ada = place.made();
    let cause = invariant(&place, "names-are-short", "A name is short.", &[]);
    place.json(&["accept", &cause, "--key", &ada]);
    let first = invariant(
        &place,
        "carts-expire",
        "A cart expires.",
        &["--cause", &cause],
    );
    let second = invariant(
        &place,
        "carts-hold-ten",
        "A cart holds ten.",
        &["--cause", &cause],
    );
    place.json(&["accept", &first, "--key", &ada]);
    let fold = folded(&place);
    assert_eq!(
        fold.waiting(),
        [(
            "revision".to_owned(),
            cause.clone(),
            "1 new version names its cause · 1 already accepted".to_owned(),
            None
        )]
    );
    place.json(&["accept", &second, "--key", &ada]);
    let fold = folded(&place);
    assert!(fold.naming(&cause).is_empty());
    // Nothing waits.
    for table in WAITING {
        assert!(fold.rows(table).is_empty(), "{table}");
    }

    // A proposal and a person's accept of it.
    let place = Place::new();
    let ada = place.made();
    let one = invariant(&place, "carts-expire", "A cart expires.", &[]);
    place.json(&["accept", &one, "--key", &ada]);
    let fold = folded(&place);
    assert!(fold.rows("waiting_batches").is_empty());
    assert_eq!(fold.rows("closed_batches").len(), 1);

    // A claim of several repositories.
    let both = invariant(
        &place,
        "amounts-in-cents",
        "An amount is in cents.",
        &["--repository", "shop", "--repository", "billing"],
    );
    let (waiting, _) = support::batches_by_sql(&folded(&place).tables);
    assert_eq!(waiting.len(), 1);
    let name = both.split_once('@').unwrap().0;
    assert_eq!(waiting[0]["claim"], name);
    let judged = boom::batch::waiting(&place.sqlite(), None).unwrap().batches;
    assert_eq!(
        waiting[0]["repositories"],
        serde_json::json!(judged[0].repositories)
    );
    assert_eq!(judged[0].repositories.len(), 2);
}

#[test]
fn the_rows_judge_a_batch_for_no_person() {
    // The person's own proposal.
    let place = Place::new();
    let ada = place.made();
    let own = invariant(&place, "carts-expire", "A cart expires.", &["--key", &ada]);
    let fold = folded(&place);
    assert_eq!(
        fold.waiting(),
        [(
            "ruling".to_owned(),
            own.clone(),
            "1 invariant".to_owned(),
            None
        )]
    );
    let judged = boom::batch::waiting(&fold.tables, Some("ada")).unwrap();
    let why = judged.batches[0].refusal.clone().unwrap();
    assert!(why.contains("no one accepts their own proposal"), "{why}");

    // A batch that no one may accept.
    let amounts = invariant(&place, "amounts-in-cents", "An amount is in cents.", &[]);
    let story = narrating(&place, "the-shop", &[&amounts]);
    place.json(&["reject", &amounts, "--reason", "Too narrow.", "--key", &ada]);
    let fold = folded(&place);
    let (_, _, _, refused) = fold
        .waiting()
        .into_iter()
        .find(|(_, head, _, _)| *head == story)
        .unwrap();
    let refused = refused.unwrap();
    assert!(
        refused.contains(&format!("{amounts} is rejected")),
        "{refused}"
    );

    // A version whose superseded claim moved on.
    let old = place.proposed("refunds-name-an-order", "A refund names its order.");
    place.accepted("refunds-name-an-order", &old, &ada);
    let superseding = version(&place.json(&[
        "supersede",
        "refunds-name-an-order",
        "refunds-name-a-sale",
        "A refund names its sale.",
        "--reason",
        "An order can hold two sales.",
        "--provenance",
        "run-1",
    ]));
    let superseding = format!("refunds-name-a-sale@{superseding}");
    let refused = |fold: &Fold| {
        fold.waiting()
            .into_iter()
            .find(|(_, head, _, _)| *head == superseding)
            .unwrap()
            .3
    };
    assert_eq!(refused(&folded(&place)), None);
    let newer = place.amended(
        "refunds-name-an-order",
        "Each refund names its order.",
        &old,
    );
    place.accepted("refunds-name-an-order", &newer, &ada);
    let fold = folded(&place);
    let why = refused(&fold).unwrap();
    assert!(
        why.contains(&format!(
            "{superseding} supersedes refunds-name-an-order@{old}, which is no longer accepted"
        )),
        "{why}"
    );
    let row = fold
        .rows("waiting_batch_versions")
        .into_iter()
        .find(|row| row[2] == "refunds-name-a-sale")
        .unwrap();
    assert_eq!(row[8], why.as_str(), "the version's own row");
}

#[test]
fn the_rows_give_a_batchs_open_notes() {
    let place = Place::new();
    place.made();
    let first = place.proposed("carts-expire", "A cart expires.");
    // The notes of the rows are those of the judge's batch, `count` of
    // them.
    let held = |count: usize| {
        let fold = folded(&place);
        let (waiting, _) = support::batches_by_sql(&fold.tables);
        let judged = boom::batch::waiting(&fold.tables, None).unwrap().batches;
        assert_eq!(waiting.len(), 1);
        assert_eq!(waiting[0]["notes"], judged[0].json()["notes"]);
        assert_eq!(fold.rows("waiting_batch_notes").len(), count);
        waiting[0]["notes"].clone()
    };
    held(0);
    let note = place.noted(&format!("carts-expire@{first}"), 0, "Say from when.");
    let note = note["note"].as_str().unwrap().to_owned();
    assert_eq!(held(1)[0]["status"], "open");
    // The version that answers it holds it too: its reject would leave the
    // note open.
    let second = version(&place.json(&[
        "propose",
        "invariant",
        "carts-expire",
        "A cart expires a day after its last change.",
        "--amends",
        &first,
        "--answers",
        &format!("{note}=From its last change."),
        "--provenance",
        "run-1",
    ]));
    let answered = held(1);
    assert_eq!(answered[0]["status"], "answered");
    assert_eq!(answered[0]["answer"]["version"], second.as_str());
    // Withdrawn, the answer counts no longer, and nothing waits.
    place.json(&[
        "withdraw",
        &format!("carts-expire@{second}"),
        "--reason",
        "Said twice.",
        "--provenance",
        "run-1",
    ]);
    let fold = folded(&place);
    assert!(boom::batch::waiting(&fold.tables, None)
        .unwrap()
        .batches
        .is_empty());
    for table in WAITING {
        assert!(fold.rows(table).is_empty(), "{table}");
    }
    // A next version waits with the note that the withdrawal left open,
    // which it answers.
    place.json(&[
        "propose",
        "invariant",
        "carts-expire",
        "A cart expires in a day.",
        "--answers",
        &format!("{note}=In a day."),
        "--provenance",
        "run-1",
    ]);
    assert_eq!(held(1)[0]["answer"]["words"], "In a day.");
}

#[test]
fn the_rows_are_the_judges_batches_after_each_event() {
    let place = Place::new();
    let ada = place.made();
    let withdraw = |target: &str| {
        place.json(&[
            "withdraw",
            target,
            "--reason",
            "Said elsewhere.",
            "--provenance",
            "run-1",
        ]);
    };
    // A narrative whose claims also wait in a revision of a cause that
    // waits, and in a second narrative.
    let cause = invariant(&place, "names-are-short", "A name is short.", &[]);
    let refunds = invariant(
        &place,
        "refunds-name-an-order",
        "A refund names its order.",
        &["--cause", &cause],
    );
    let amounts = invariant(
        &place,
        "amounts-in-cents",
        "An amount is in cents.",
        &["--repository", "shop", "--repository", "billing"],
    );
    let story = narrating(&place, "the-shop", &[&refunds, &amounts, &cause]);
    let other = narrating(&place, "the-till", &[&amounts]);
    let note = place.noted(&amounts, 0, "Say of which currency.");
    // A newer draft of a waiting claim, which answers the note.
    let (name, base) = amounts.split_once('@').unwrap();
    let newer = invariant(
        &place,
        name,
        "An amount is in cents of its currency.",
        &[
            "--amends",
            base,
            "--repository",
            "shop",
            "--repository",
            "billing",
            "--answers",
            &format!("{}=Its own.", note["note"].as_str().unwrap()),
        ],
    );
    // The narratives end, one withdrawn and one accepted by its newer
    // draft.
    withdraw(&other);
    let story = narrating_again(&place, &story, &[&refunds, &newer]);
    place.json(&["accept", &story, "--key", &ada]);
    // Two versions of a revision, one accepted, one rejected.
    let carts = invariant(
        &place,
        "carts-expire",
        "A cart expires.",
        &["--cause", &cause],
    );
    let tens = invariant(
        &place,
        "carts-hold-ten",
        "A cart holds ten.",
        &["--cause", &cause],
    );
    place.json(&["accept", &cause, "--key", &ada]);
    place.json(&["accept", &carts, "--key", &ada]);
    place.json(&["reject", &tens, "--reason", "Too few.", "--key", &ada]);
    // The revision waits again, and is decided.
    let again = invariant(
        &place,
        "carts-hold-many",
        "A cart holds many.",
        &["--cause", &cause],
    );
    // Two versions that supersede one claim, in one narrative, which no
    // accept takes together, and the claim taken out of force.
    let mut superseding = Vec::new();
    for new in ["refunds-name-a-sale", "refunds-name-a-till"] {
        let answer = place.json(&[
            "supersede",
            "refunds-name-an-order",
            new,
            &format!("A refund of the kind {new}."),
            "--reason",
            "An order can hold two sales.",
            "--provenance",
            "run-1",
        ]);
        superseding.push(format!("{new}@{}", version(&answer)));
    }
    let both = narrating(&place, "the-refunds", &[&superseding[0], &superseding[1]]);
    let fold = folded(&place);
    let refused = fold
        .waiting()
        .into_iter()
        .find(|(_, head, _, _)| *head == both)
        .unwrap()
        .3
        .unwrap();
    assert!(refused.contains("each supersede"), "{refused}");
    // A draft of the superseded claim waits too.
    let (name, base) = refunds.split_once('@').unwrap();
    let draft = invariant(
        &place,
        name,
        "Each refund names its order.",
        &["--amends", base],
    );
    let third = narrating(&place, "the-returns", &[&superseding[0], &draft]);
    place.json(&["accept", &superseding[0], "--key", &ada]);
    // A send back with a note, a drop, and a withdrawal.
    place.noted(&superseding[1], 0, "Say which till.");
    place.json(&["reject", &superseding[1], "--send-back", "--key", &ada]);
    place.json(&["reject", &third, "--drop", "--key", &ada]);
    withdraw(&again);
    withdraw(&draft);

    let events = log(&place);
    let fold = Fold::new();
    for event in &events {
        fold.fold(std::slice::from_ref(event));
        assert_eq!(fold.judgment(event.number), (true, None));
        support::held_to_the_judges_batches(
            &fold.tables,
            &format!("entry {}, {}", event.number, event.name),
        );
    }
    let (_, closed) = support::batches_by_sql(&fold.tables);
    // The accept of the narrative also closes the revision of its claims'
    // cause, and each other act one batch.
    assert_eq!(closed.len(), 8, "{closed:#?}");
}

/// A new version of the narrative `story`, `<name>@<version>`, that
/// includes each of `includes`, giving its `<name>@<version>`.
pub(super) fn narrating_again(place: &Place, story: &str, includes: &[&str]) -> String {
    let (name, base) = story.split_once('@').unwrap();
    let mut extra = vec!["--amends", base];
    for include in includes {
        extra.extend(["--includes", include]);
    }
    let answer = place.narrative(
        name,
        "The shop, from end to end",
        support::NARRATIVE,
        &extra,
    );
    format!("{name}@{}", version(&answer))
}

/// The entry of another tool's type, by an agent, which names no claim.
pub(super) fn of_another_tool() -> Entry {
    Entry {
        at: 1_763_424_600,
        rules: boom::judge::RULES,
        read: None,
        actor: Actor::Agent {
            provenance: "run-3".to_owned(),
        },
        act: Act::Other {
            act: "sluice.submitted".to_owned(),
            links: Vec::new(),
            content: "{}".to_owned(),
        },
    }
}

/// The rows follow each claim of a version that supersedes several: one that
/// moves on refuses the batch, and a narrative is refused where the version
/// beside it takes an included claim out of force, both as the judge says it.
#[test]
fn the_rows_follow_each_superseded_claim() {
    let place = Place::new();
    let ada = place.made();
    let three = place.three_of_shop(&ada);
    let retiring = place.retiring(&three);
    let refused = |head: &str| {
        let fold = folded(&place);
        support::held_to_the_judges_batches(&fold.tables, head);
        fold.waiting()
            .into_iter()
            .find(|(_, at, _, _)| at == head)
            .unwrap_or_else(|| panic!("no batch of {head}"))
            .3
    };
    assert_eq!(refused(&retiring), None);
    // The narrative includes the last claim of the list and its successor.
    let story = narrating(&place, "the-refunds", &[&three[2], &retiring]);
    let why = refused(&story).expect("an include leaves force");
    assert!(why.contains(&three[2]), "{why}");
    place.json(&[
        "withdraw",
        &story,
        "--reason",
        "Said elsewhere.",
        "--provenance",
        "run-1",
    ]);
    assert_eq!(refused(&retiring), None);
    // The second claim of the list moves on.
    let (name, version) = three[1].split_once('@').unwrap();
    let next = place.amended(name, "Each refund names one payment.", version);
    place.accepted(name, &next, &ada);
    let why = refused(&retiring).expect("a superseded claim moved on");
    assert!(why.contains(&three[1]), "{why}");
}

#[test]
fn a_record_writes_the_batches_of_its_claims_alone() {
    let place = Place::new();
    let ada = place.made();
    // A narrative of two claims, and nineteen rulings.
    let refunds = invariant(
        &place,
        "refunds-name-an-order",
        "A refund names its order.",
        &[],
    );
    let amounts = invariant(&place, "amounts-in-cents", "An amount is in cents.", &[]);
    let story = narrating(&place, "the-shop", &[&refunds, &amounts]);
    let rulings: Vec<Entry> = (0..19).map(|at| citing(at, &[])).collect();
    committed(&place, &rulings);
    // Then a reject of one of the narrative's claims, and of the narrative.
    place.json(&["reject", &refunds, "--reason", "Too narrow.", "--key", &ada]);
    place.json(&["reject", &story, "--drop", "--key", &ada]);
    // Then a repository registered and another tool's entry.
    place.repo_added(&ada, "shop", "git@github.com:acorn/shop.git");
    committed(&place, &[of_another_tool()]);
    let events = log(&place);
    let (before, after) = events.split_at(events.len() - 4);
    let fold = Fold::new();
    fold.fold(before);
    assert_eq!(fold.waiting().len(), 20);
    let on_the_batches = |folded: &Folded| -> Vec<SqlStatement> {
        folded
            .writes
            .iter()
            .filter(|statement| statement.sql.contains("waiting_batch"))
            .cloned()
            .collect()
    };
    let folded = fold.fold(after);
    for event in &folded {
        assert_eq!(fold.judgment(event.number), (true, None));
    }
    let names = |statement: &SqlStatement, batch: &str| {
        statement.binds.contains(&SqlValue::Text(batch.to_owned()))
    };
    // The reject of a claim writes the narrative's batch alone.
    let rejected = on_the_batches(&folded[0]);
    assert!(!rejected.is_empty());
    for statement in &rejected {
        assert!(names(statement, &story), "{statement:?}");
    }
    // The drop of the narrative writes its batch and the ruling of the
    // claim that it set free.
    let dropped = on_the_batches(&folded[1]);
    assert!(dropped.iter().any(|statement| names(statement, &amounts)));
    for statement in &dropped {
        assert!(
            names(statement, &story) || names(statement, &amounts),
            "{statement:?}"
        );
    }
    assert_eq!(fold.waiting().len(), 20);
    // An event that names no claim writes no batch.
    for event in &folded[2..] {
        for statement in &event.writes {
            assert!(!statement.sql.contains("batch"), "{statement:?}");
        }
    }
}

#[test]
fn a_version_costs_the_same_in_a_large_batch() {
    // The reads, the rows handed and the statements of one more version
    // that names a cause, those of the log's tree aside, where `accepted`
    // accepted versions and one that waits name it.
    let counted = |accepted: usize| {
        let place = Place::new();
        let ada = place.made();
        let cause = invariant(&place, "names-are-short", "A name is short.", &[]);
        let naming = |at: usize| {
            let mut proposal = Proposal::new(
                Kind::Invariant,
                &format!("of-the-cause-{at}"),
                &format!("The name of the part {at} is short."),
                Vec::new(),
                None,
                None,
                None,
            );
            proposal.cause = Some(cause.clone());
            proposed("run-2", proposal)
        };
        let versions: Vec<Entry> = (0..accepted).map(naming).collect();
        committed(&place, &versions);
        place.json(&["accept", "--cause", &cause, "--key", &ada]);
        committed(&place, &[naming(accepted)]);
        let events = log(&place);
        let fold = Fold::new();
        fold.fold(&events);
        let folded = fold.fold(&[next(&events, &naming(accepted + 1))]).remove(0);
        assert_eq!(fold.judgment(folded.number), (true, None));
        assert_eq!(
            fold.waiting(),
            [(
                "revision".to_owned(),
                cause.clone(),
                format!("2 new versions name their cause · {accepted} already accepted"),
                None
            )]
        );
        let reads: Vec<&Read> = folded
            .reads
            .iter()
            .filter(|read| !read.sql.contains(" tree"))
            .collect();
        (
            reads.len(),
            reads.iter().map(|read| read.rows.len()).sum::<usize>(),
            folded.beside_the_tree().len(),
        )
    };
    assert_eq!(counted(20), counted(200));
}

/// The entries that a seed makes, each on what the log holds then:
/// proposals of invariants, of terms of one word in two repositories and
/// in the whole system, and of narratives, by agents and by two persons,
/// with bases, causes, supersessions, answers and histories; accepts and
/// rejects of a version, of two and of a whole batch; withdrawals and
/// notes; some under rule set 0, and some that the judge refuses.
struct Making<'a> {
    place: &'a Place,
    keys: [(&'static str, String); 2],
    numbers: support::Numbers,
    fold: Fold,
    events: Vec<Logged>,
}

/// The seeds that the generated entries come from.
const SEEDS: u64 = 20;

/// Words of each reason that no person's accept of a batch would count.
const REFUSALS: [&str; 6] = [
    "each supersede",
    "and not both",
    "names two versions",
    "no longer accepted",
    "builds on",
    "its author proposes a new version",
];

/// A version that the tables hold.
#[derive(Debug, Clone)]
struct Holds {
    name: String,
    term: String,
    version: String,
    kind: String,
    status: String,
    proposer: String,
}

impl Holds {
    fn target(&self) -> String {
        format!("{}@{}", self.name, self.version)
    }

    fn named(&self) -> Named {
        Named {
            name: self.name.clone(),
            version: self.version.clone(),
        }
    }
}

impl Making<'_> {
    fn below(&mut self, bound: usize) -> usize {
        self.numbers.below(bound)
    }

    fn versions(&self) -> Vec<Holds> {
        self.fold
            .tables
            .rows(
                "SELECT versions.name, versions.term, version, kind, status, proposer \
                 FROM versions JOIN claims ON claims.name = versions.name \
                 AND claims.term = versions.term ORDER BY proposed_in",
                &[],
            )
            .unwrap()
            .iter()
            .map(|row| Holds {
                name: row.get(0).unwrap(),
                term: row.get(1).unwrap(),
                version: row.get(2).unwrap(),
                kind: row.get(3).unwrap(),
                status: row.get(4).unwrap(),
                proposer: row.get(5).unwrap(),
            })
            .collect()
    }

    /// One of `held`, more often one that waits.
    fn one(&mut self, held: &[Holds]) -> Option<Holds> {
        let waits: Vec<&Holds> = held.iter().filter(|one| one.status == "proposed").collect();
        if !waits.is_empty() && self.below(5) > 0 {
            return Some(waits[self.below(waits.len())].clone());
        }
        (!held.is_empty()).then(|| held[self.numbers.below(held.len())].clone())
    }

    fn proposal(&mut self, at: usize) -> (Proposal, Option<Attach>) {
        let held = self.versions();
        let (kind, name, repository) = match self.below(10) {
            0..=4 => (
                Kind::Invariant,
                ["ax", "bx", "cx", "dx"][self.below(4)],
                None,
            ),
            5..=7 => (
                Kind::Term,
                "tx",
                [None, Some("shop"), Some("billing")][self.below(3)],
            ),
            _ => (Kind::Narrative, ["nx", "mx"][self.below(2)], None),
        };
        let own: Vec<&Holds> = held
            .iter()
            .filter(|one| one.name == name && one.term == repository.unwrap_or_default())
            .collect();
        let others: Vec<Holds> = held
            .iter()
            .filter(|one| one.name != name)
            .cloned()
            .collect();
        let standing = own.iter().find(|one| one.status == "accepted");
        let base = match self.below(4) {
            0 => standing.map(|one| one.version.clone()),
            1 => None,
            _ => own.last().map(|one| one.version.clone()),
        };
        let base = base.or_else(|| standing.map(|one| one.version.clone()));
        let body =
            (kind == Kind::Narrative).then(|| boom::sha256_hex(support::NARRATIVE.as_bytes()));
        let mut proposal = Proposal::new(
            kind,
            name,
            &format!("It holds, as entry {at} says."),
            Vec::new(),
            body,
            base,
            None,
        );
        if kind == Kind::Invariant && self.below(10) == 0 {
            proposal.base = None;
            proposal.history = Some(History {
                status: [
                    HistoryStatus::Superseded,
                    HistoryStatus::Deprecated,
                    HistoryStatus::Rejected,
                ][self.below(3)],
                by: None,
            });
        }
        if self.below(2) == 0 {
            proposal.cause = self.one(&others).map(|one| one.target());
        }
        if kind == Kind::Narrative {
            let included: Vec<Holds> = others
                .iter()
                .filter(|one| one.kind != "narrative")
                .cloned()
                .collect();
            for _ in 0..=self.below(5) {
                if let Some(one) = self.one(&included) {
                    if !proposal.includes.contains(&one.target()) {
                        proposal.includes.push(one.target());
                    }
                }
            }
        }
        if kind == Kind::Invariant && proposal.history.is_none() {
            let stands: Vec<&Holds> = others
                .iter()
                .filter(|one| one.kind == "invariant" && one.status == "accepted")
                .collect();
            if !stands.is_empty() && self.below(2) == 0 {
                let first = self.below(stands.len());
                let claims = 1 + self.below(stands.len().min(3));
                proposal.supersedes = Some(Supersedes::List(
                    (0..claims)
                        .map(|more| Supersession {
                            claim: stands[(first + more) % stands.len()].target(),
                            reason: Some("It follows.".to_owned()),
                        })
                        .collect(),
                ));
            }
        }
        if self.below(3) > 0 {
            let notes = self
                .fold
                .tables
                .rows(
                    "SELECT name FROM notes WHERE claim = ?",
                    &[SqlValue::Text(name.to_owned())],
                )
                .unwrap();
            for note in notes {
                proposal.answers.push(Answer {
                    note: note.get(0).unwrap(),
                    words: "As it says.".to_owned(),
                });
            }
        }
        let binding = repository.map(|name| boom::claim::Binding::Repository(name.to_owned()));
        proposal.version = proposal.fingerprint(binding.as_ref());
        let attach = repository.map(|repository| Attach {
            repositories: vec![repository.to_owned()],
            contexts: Vec::new(),
        });
        (proposal, attach)
    }

    /// The versions that one act names: one, two, or a whole batch's.
    fn acted_on(&mut self) -> Option<Vec<Named>> {
        let held = self.versions();
        Some(match self.below(4) {
            0 => {
                let batches = boom::batch::waiting(&self.fold.tables, None)
                    .unwrap()
                    .batches;
                if batches.is_empty() {
                    return None;
                }
                batches[self.below(batches.len())].proposed()
            }
            1 => vec![self.one(&held)?.named(), self.one(&held)?.named()],
            _ => vec![self.one(&held)?.named()],
        })
    }

    /// The next entry, and whose key signs it.
    fn entry(&mut self, at: usize) -> Option<(Entry, Option<usize>)> {
        let person = self.below(2);
        let old = self.below(5) == 0;
        let mut signer = Some(person);
        let mut rules = if old { 0 } else { boom::judge::RULES };
        let act = match self.below(12) {
            0..=4 => {
                if self.below(4) > 0 {
                    signer = None;
                }
                let (claim, attach) = self.proposal(at);
                Act::Proposed {
                    claim: Box::new(claim),
                    imported: None,
                    attach,
                    correlation: None,
                }
            }
            5..=7 => Act::Accepted {
                versions: self.acted_on()?,
            },
            8 | 9 => {
                let versions = self.acted_on()?;
                let round = match self.below(3) {
                    0 => None,
                    1 => Some(Round::Drop),
                    _ => Some(Round::SendBack { notes: Vec::new() }),
                };
                if round.is_some() {
                    rules = boom::judge::RULES;
                }
                Act::Rejected {
                    versions,
                    reason: "No.".to_owned(),
                    round,
                }
            }
            10 => {
                let held = self.versions();
                let one = self.one(&held)?;
                rules = boom::judge::RULES;
                let who = self
                    .keys
                    .iter()
                    .position(|(name, _)| one.proposer.contains(name));
                let entry = Entry {
                    at: 1_763_424_600 + at as u64,
                    rules,
                    read: None,
                    actor: who.map_or(
                        Actor::Agent {
                            provenance: "run-9".to_owned(),
                        },
                        |who| Actor::Person(self.keys[who].0.to_owned()),
                    ),
                    act: Act::Withdrawn {
                        versions: vec![one.named()],
                        reason: "Not so.".to_owned(),
                    },
                };
                return Some((entry, None));
            }
            _ => {
                let held = self.versions();
                let one = self.one(&held)?;
                rules = boom::judge::RULES;
                // No key signs a person's note, and one that a key signs
                // counts for nothing.
                signer = (self.below(4) == 0).then_some(person);
                let row = self
                    .fold
                    .tables
                    .rows(
                        "SELECT statement FROM versions WHERE name = ? AND version = ?",
                        &[
                            SqlValue::Text(one.name.clone()),
                            SqlValue::Text(one.version.clone()),
                        ],
                    )
                    .unwrap();
                let statement: String = row[0].get(0).unwrap();
                Act::Noted {
                    name: one.name,
                    version: one.version,
                    paragraph: 0,
                    fingerprint: boom::narrative::statement_fingerprint(&statement),
                    words: format!("Say more, {at}."),
                    selected: None,
                }
            }
        };
        let actor = match signer {
            None if matches!(act, Act::Noted { .. }) => {
                Actor::Person(self.keys[person].0.to_owned())
            }
            Some(who) => Actor::Person(self.keys[who].0.to_owned()),
            None => Actor::Agent {
                provenance: "run-9".to_owned(),
            },
        };
        let entry = Entry {
            at: 1_763_424_600 + at as u64,
            rules,
            read: None,
            actor,
            act,
        };
        Some((entry, signer))
    }

    /// What the log has come to that a test asks for: each reason
    /// that a batch is refused, terms of one word in one batch, and a
    /// history that a person accepted.
    fn met(&self) -> Vec<String> {
        let mut met = Vec::new();
        for batch in support::batches_by_sql(&self.fold.tables).0 {
            let refused = batch["refused"].as_str().unwrap_or_default();
            met.extend(
                REFUSALS
                    .iter()
                    .filter(|why| refused.contains(**why))
                    .map(|why| (*why).to_owned()),
            );
        }
        for (what, sql) in [
            (
                "terms of one word in one batch",
                "SELECT 1 FROM waiting_batch_versions AS held JOIN versions \
                 ON versions.name = held.claim AND versions.version = held.version \
                 WHERE held.status = 'proposed' GROUP BY held.batch, held.shape, held.claim \
                 HAVING COUNT(DISTINCT versions.term) > 1",
            ),
            (
                "an accepted history",
                "SELECT 1 FROM versions WHERE decided_in IS NOT NULL AND status = 'deprecated'",
            ),
        ] {
            if !self.fold.tables.rows(sql, &[]).unwrap().is_empty() {
                met.push(what.to_owned());
            }
        }
        met
    }

    /// Folds the entry `at`, and gives whether it counts.
    fn step(&mut self, at: usize) -> Option<bool> {
        let (mut entry, signer) = self.entry(at)?;
        let last = self.events.last().unwrap().clone();
        // Now and then the other person's key signs, and the act counts
        // for nothing.
        let key = signer.map(|who| if self.below(12) == 0 { 1 - who } else { who });
        if let (Some(who), true) = (signer, entry.rules >= boom::judge::READS) {
            entry.read = Some(boom::entry::Read {
                read_up_to: boom::entry::ReadUpTo {
                    number: last.number,
                    head: boom::store::head_at(&self.fold.tables, last.number)
                        .unwrap()
                        .unwrap(),
                },
                signers_last_act: boom::store::last_signed(&self.fold.tables, self.keys[who].0)
                    .unwrap(),
            });
        }
        let signed = entry.signed_part();
        let signature = key.map(|who| {
            self.place.keys.sign_with(
                std::path::Path::new(&self.keys[who].1),
                "boom",
                signed.as_bytes(),
            )
        });
        let blobs = match &entry.act {
            Act::Proposed { claim, .. } if claim.body.is_some() => {
                vec![Blob::of(support::NARRATIVE.as_bytes())]
            }
            _ => Vec::new(),
        };
        let event = Event::of(&signed, signature.as_deref(), &blobs);
        let event = Logged {
            number: last.number + 1,
            parent: last.number,
            name: event.name.clone(),
            args: event.args(),
            client: last.client,
            session: last.session,
        };
        self.events.push(event.clone());
        let folded = self.fold.fold(&[event]).remove(0);
        let (counted, why) = self.fold.judgment(folded.number);
        if !counted {
            for statement in &folded.writes {
                assert!(!statement.sql.contains("batch"), "{why:?}: {statement:?}");
            }
        }
        Some(counted)
    }
}

#[test]
fn the_rows_are_the_judges_batches_whatever_an_entry_does() {
    let place = Place::new();
    let ada = place.made();
    let bea = place.registered(&ada, "bea", 2);
    let start = log(&place);
    let mut met = std::collections::BTreeSet::new();
    for seed in 1..=SEEDS {
        let fold = Fold::new();
        fold.fold(&start);
        let mut making = Making {
            place: &place,
            keys: [("ada", ada.clone()), ("bea", bea.clone())],
            numbers: support::Numbers(seed * 7919),
            fold,
            events: start.clone(),
        };
        for at in 0..60 {
            let Some(counts) = making.step(at) else {
                continue;
            };
            let last = making.events.last().unwrap();
            support::held_to_the_judges_batches(
                &making.fold.tables,
                &format!("entry {} of the seed {seed}, {}", last.number, last.name),
            );
            support::held_to_the_book(&making.fold.tables, last);
            met.insert(format!("{} {counts}", last.name));
            met.extend(making.met());
        }
        support::held_to_every_page(&making.fold.tables, &format!("the log of the seed {seed}"));
        super::ledger::held_to_the_judges_replay(super::ledger::Held::of(
            &making.fold.tables,
            making.events,
        ));
    }
    // The logs come to each act, counted and not, and to each reason that
    // no person's accept of a batch would count.
    for act in ["Proposed", "Accepted", "Rejected", "Withdrawn", "Noted"] {
        for counts in [true, false] {
            assert!(
                met.contains(&format!("v1.{act} {counts}")),
                "{act} {counts}: {met:?}"
            );
        }
    }
    for why in REFUSALS {
        assert!(met.contains(why), "{why}: {met:?}");
    }
    for what in ["terms of one word in one batch", "an accepted history"] {
        assert!(met.contains(what), "{what}: {met:?}");
    }
}

/// A relationship of `catalog` and `checkout` folded onto a store of twenty
/// relationships of other contexts, each statement with the marker: no
/// read hands the judge one of them, and the one other relationship of the
/// pair is handed to it.
#[test]
fn a_relationship_among_many() {
    let place = Place::new();
    place.made();
    let context = |name: &str| {
        let glob = format!("shop:src/{name}/**");
        place.json(&[
            "propose",
            "context",
            name,
            "It owns its part.",
            "--path",
            &glob,
            "--provenance",
            "run-1",
        ]);
    };
    let relating = |name: &str, statement: &str, [upstream, downstream]: [&str; 2]| {
        place.json(&[
            "propose",
            "relationship",
            name,
            statement,
            "--pattern",
            "conformist",
            "--upstream",
            upstream,
            "--downstream",
            downstream,
            "--provenance",
            "run-1",
        ]);
    };
    context("catalog");
    context("checkout");
    for at in 0..20 {
        let other = format!("part-{at}");
        context(&other);
        // Each names one of the two contexts, and none names both.
        let one = if at % 2 == 0 { "catalog" } else { "checkout" };
        relating(
            &format!("{other}-conforms"),
            &format!("{MARKER} {at}"),
            [one, &other],
        );
    }
    const PAIR: &str = "the-other-of-the-pair";
    relating("checkout-conforms", PAIR, ["catalog", "checkout"]);
    relating("catalog-conforms", "The last.", ["checkout", "catalog"]);
    let events = log(&place);
    let fold = Fold::new();
    let last = fold.fold(&events).pop().unwrap();
    assert_eq!(fold.judgment(last.number), (true, None));
    let marked = fold
        .rows("versions")
        .iter()
        .filter(|row| row.to_string().contains(MARKER))
        .count();
    assert_eq!(marked, 20);
    for read in &last.reads {
        assert!(!read.holds(MARKER), "{}", read.sql);
    }
    assert!(last.reads.iter().any(|read| read.holds(PAIR)));
}
