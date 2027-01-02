//! The store's tables and the materializer of each event
//! (booms-ledger-is-the-drives-boom-store).
//!
//! Each table is one of boom's views, made by LiveStore's materializers
//! from the store's events. Each materializer is one function of boom's
//! judge, [`materialize`]: it reads the event's entry from its signed
//! part, reads the rows it needs through its host's [`Db`], judges the
//! entry by the rules of its rule set, and gives the statements that
//! change the tables, so an entry that fails boom's checks counts for
//! nothing, its judgment kept with why. It adds each event's leaf to the
//! tree, whatever its entry holds, so the tree proves the whole log. It
//! writes the batches that wait on a person and the batches that an act
//! closed as rows too, and the context map: each repository, each accepted
//! context and each accepted relationship, with the claims, the terms and
//! the narratives of each; and the levels and the page of each version of
//! every claim, `levels`, `level_claims`, `page_paragraphs`, `page_claims`,
//! `page_notes`, `page_relationships` and `page_tiers`. Those rows are for a reader that
//! runs no judge: boom's commands and `boom page` compute the batches, the
//! levels and the pages, draw no map, and read none of those rows. A
//! paragraph's row has its HTML and not its words, and an event writes
//! only the rows of `book` that it changes.
//!
//! It takes its event's arguments as they are, whatever they hold, and
//! holds them to the schema itself: an event that does not hold to its
//! schema counts for nothing, where LiveStore would refuse to
//! materialize it, and the store would stop.

use std::sync::LazyLock;

use livestore_schema::{Column, SqlStatement, Table};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::db::{Db, Stopped, Writes};
use crate::entry::{class_of, later_rule_set, Class};
use crate::Failure;

fn text(name: &str) -> Column {
    Column::text(name)
}

fn int(name: &str) -> Column {
    Column::integer(name)
}

/// The store's tables: today's views, the blobs, the files, the design book, the
/// levels and the page of each version, the words of the claims that stand,
/// what waits on a person, the batches that wait and the batches that an act
/// closed, the context map, the intents, and the tree.
pub static TABLES: LazyLock<Vec<Table>> = LazyLock::new(|| {
    vec![
        Table::new("persons")
            .column(text("name").primary_key())
            .column(int("owner"))
            .column(int("registered_in")),
        // Each key that the store registered or added to a person, with
        // the entry that removed it, where one did.
        Table::new("keys")
            .column(text("key").primary_key())
            .column(text("person"))
            .column(int("added_in"))
            .column(int("removed_in").nullable()),
        Table::new("claims")
            .column(text("name").primary_key())
            .column(text("term").primary_key())
            .column(text("kind"))
            .column(text("standing").nullable())
            // The claims of one kind, such as each outline, with no walk
            // over the others.
            .index("claims_kind", &["kind"]),
        Table::new("versions")
            .column(text("name").primary_key())
            .column(text("term"))
            .column(text("version").primary_key())
            .column(text("base").nullable())
            .column(text("statement"))
            .column(text("scenarios"))
            .column(text("body").nullable())
            .column(text("proposer"))
            .column(int("proposed_in"))
            .column(text("status"))
            .column(text("decided_by").nullable())
            .column(int("decided_in").nullable())
            .column(text("reason").nullable())
            .column(text("repositories"))
            .column(text("contexts"))
            .column(text("imported").nullable())
            .column(text("proposal"))
            // The correlation id of the entry that proposed the version:
            // the run of work that made it.
            .column(text("correlation").nullable())
            // The judge reads a claim's versions in the order proposed,
            // and this index gives them so, with no sort.
            .index("versions_claim", &["name", "term", "proposed_in"])
            // The versions that an import brought, among which the judge
            // finds the record that an import names.
            .index("versions_imported", &["imported"])
            // The versions of one correlation id, and those of it that
            // wait, with no walk over the versions of another.
            .index("versions_correlation", &["correlation", "status"]),
        Table::new("repositories")
            .column(text("name").primary_key())
            .column(text("remote"))
            .column(int("session"))
            .column(text("set_by"))
            .column(int("set_in")),
        Table::new("judgments")
            .column(int("seq").primary_key())
            .column(int("counted"))
            .column(text("reason").nullable()),
        Table::new("edges")
            .column(text("name").primary_key())
            .column(text("term"))
            .column(text("version").primary_key())
            .column(text("edge").primary_key())
            .column(int("position").primary_key())
            .column(text("target_name").nullable())
            .column(text("target_version").nullable())
            .column(text("artifact").nullable())
            .column(text("origin").nullable())
            .index("edges_target", &["target_name"])
            .index("edges_artifact", &["artifact"])
            // The versions of one origin, which `boom wait` and `boom acts`
            // read, with no walk over the edges of every other version.
            .index("edges_origin", &["origin"]),
        Table::new("paths")
            .column(text("name").primary_key())
            .column(text("term"))
            .column(text("version").primary_key())
            .column(int("position").primary_key())
            .column(text("repository"))
            .column(text("pattern"))
            .index("paths_repository", &["repository"]),
        Table::new("bindings")
            .column(text("name").primary_key())
            .column(text("term"))
            .column(text("version").primary_key())
            .column(text("context").primary_key())
            .column(text("context_version"))
            .index("bindings_context", &["context"]),
        Table::new("notes")
            .column(text("name").primary_key())
            .column(text("claim"))
            .column(text("version"))
            .column(int("paragraph"))
            .column(text("fingerprint"))
            .column(text("words"))
            .column(text("person"))
            .column(int("at"))
            .column(int("noted_in"))
            .column(text("selected").nullable())
            .column(text("before").nullable())
            .column(text("after").nullable())
            // The entry of the first counted send or send back that named
            // the note; null while it is not yet sent.
            .column(int("sent_in").nullable())
            .index("notes_claim", &["claim"]),
        Table::new("acts")
            .column(int("seq").primary_key())
            .column(text("act_hash"))
            .column(text("act"))
            .column(int("counted"))
            .column(text("signer").nullable())
            .column(text("signed"))
            .column(text("signature").nullable())
            .index("acts_hash", &["act_hash"])
            .index("acts_signer", &["signer"]),
        Table::new("links")
            .column(int("seq").primary_key())
            .column(int("position").primary_key())
            .column(text("target"))
            .index("links_target", &["target"]),
        Table::new("approvals")
            .column(text("act_hash").primary_key())
            .column(int("seq"))
            .column(text("plan"))
            .column(text("covers"))
            .index("approvals_plan", &["plan"]),
        Table::new("changes")
            .column(text("act_hash").primary_key())
            .column(int("seq"))
            .column(text("repository"))
            .column(text("name"))
            .column(text("version"))
            .column(text("base").nullable())
            .index("changes_name", &["repository", "name"]),
        Table::new("change_files")
            .column(text("act_hash").primary_key())
            .column(text("path").primary_key())
            .column(text("sha256"))
            .index("change_files_sha256", &["sha256"]),
        Table::new("blobs")
            .column(text("fingerprint").primary_key())
            .column(text("bytes")),
        // Each file that an event lists, by its fingerprint, and its size:
        // its bytes lie beside the store.
        Table::new("files")
            .column(text("fingerprint").primary_key())
            .column(int("size")),
        // The design book: the row of its outline, and a row for each
        // narrative, by its name, with its part, its chapter, its section
        // and its place among the narratives that the outline holds, null
        // where the outline does not hold it, and the heading that the
        // outline lists it under. A row says nothing of
        // another, so an entry writes the rows of its own narratives
        // alone, and a reader puts them in the book's order
        // (`view::BOOK_ORDER`).
        Table::new("book")
            .column(text("name").primary_key())
            .column(text("part"))
            .column(text("chapter"))
            .column(text("section"))
            .column(int("place").nullable())
            .column(text("heading").nullable())
            .column(text("version"))
            .column(text("title"))
            .column(text("status"))
            .column(int("open_notes"))
            .column(text("body").nullable())
            .index("book_section", &["section"]),
        // The headings of the book, where its outline says a layout: those
        // of Part I and of each chapter that the outline names no template
        // for, whose `repository` is empty, and those of each repository
        // that it names one for. `sections` is a list, as JSON. An event
        // writes them only where they change.
        Table::new("book_headings")
            .column(text("repository").primary_key())
            .column(int("position").primary_key())
            .column(text("title"))
            .column(text("description"))
            .column(text("sections")),
        // Each level of the store, by its id: `system`, `<repository>` or
        // `<repository>/<context>`, with its repository, and the context
        // at its shown version, its accepted version or else its newest.
        // Read by repository and then context, the rows are in the
        // judge's order.
        Table::new("levels")
            .column(text("level").primary_key())
            .column(text("repository").nullable())
            .column(text("context").nullable())
            .column(text("context_version").nullable())
            .index("levels_context", &["context"]),
        // Each level that each version of an invariant, a decision, an
        // assumption or a term binds, whatever the version's status,
        // which `versions` holds.
        Table::new("level_claims")
            .column(text("level").primary_key())
            .column(text("claim").primary_key())
            .column(text("version").primary_key())
            .index("level_claims_claim", &["claim"]),
        // Each paragraph of each version of every claim: its statement as
        // paragraph 0, then each paragraph of its body, with its HTML,
        // in which each image of the version is `blob:sha256-<hex>`. It
        // holds no words, which the version's body in `blobs` gives. No
        // later event changes it.
        Table::new("page_paragraphs")
            .column(text("claim").primary_key())
            .column(text("version").primary_key())
            .column(int("number").primary_key())
            .column(text("kind"))
            .column(text("fingerprint"))
            .column(text("html")),
        // Each claim that a narrative's version includes, by its place
        // among the includes, with the number of the first paragraph of
        // the body that names it, null where none does. No later event
        // changes it.
        Table::new("page_claims")
            .column(text("claim").primary_key())
            .column(text("version").primary_key())
            .column(int("position").primary_key())
            .column(text("included"))
            .column(text("included_version"))
            .column(int("paragraph").nullable()),
        // Each note: the version and the paragraph that it is on, the
        // entry that holds it, whether no version answers it, and the
        // note in its one form, as JSON.
        Table::new("page_notes")
            .column(text("note").primary_key())
            .column(text("claim"))
            .column(text("version"))
            .column(int("paragraph"))
            .column(int("entry"))
            .column(int("open"))
            .column(text("shown"))
            .index("page_notes_claim", &["claim"]),
        // How the two contexts of each version of a relationship relate,
        // whatever the version's status: as its entry holds it, as JSON,
        // and as its one line. No later event changes it.
        Table::new("page_relationships")
            .column(text("claim").primary_key())
            .column(text("version").primary_key())
            .column(text("relationship"))
            .column(text("line")),
        // The tiers of each version of a context, whatever the version's
        // status, each null where the version gives none, and, as JSON,
        // each glob whose paths can get a lighter tier by the accept of a
        // version that waits. An entry that decides a version of the
        // context writes `lighter` again where it changes.
        Table::new("page_tiers")
            .column(text("claim").primary_key())
            .column(text("version").primary_key())
            .column(text("testing_tier").nullable())
            .column(text("planning_tier").nullable())
            .column(text("lighter")),
        // The words of each claim that stands, which a search puts in its
        // table in memory.
        Table::new("search")
            .column(text("name").primary_key())
            .column(text("term").primary_key())
            .column(text("version"))
            .column(text("legacy").nullable())
            .column(text("statement"))
            .column(text("section").nullable())
            .column(text("scenarios"))
            .column(text("body").nullable()),
        // Each version that waits on a person, its author and the entry
        // that proposed it.
        Table::new("waiting")
            .column(text("name").primary_key())
            .column(text("term"))
            .column(text("version").primary_key())
            .column(text("author"))
            .column(int("proposed_in"))
            .index("waiting_proposed_in", &["proposed_in"])
            .index("waiting_term", &["term"]),
        // Each batch that waits on a person, judged as the accept of no
        // person, for a reader that runs no judge: its head as
        // `<claim>@<version>`, or the correlation id of an elaboration's
        // batch, its shape, the entry of the oldest
        // proposed version it takes, its head's claim, version, kind,
        // statement, author and repositories, its counts in words, and
        // why no person's accept of it would count, where none would, and
        // the correlation id of its head's version. One
        // claim can head two batches, a narrative's and a revision's, so
        // its shape is in the key.
        Table::new("waiting_batches")
            .column(text("batch").primary_key())
            .column(text("shape").primary_key())
            .column(int("since"))
            .column(text("claim"))
            .column(text("version"))
            .column(text("kind"))
            .column(text("title"))
            .column(text("counts"))
            .column(text("proposer"))
            .column(text("repositories"))
            .column(text("refused").nullable())
            .column(text("correlation").nullable()),
        // Each version that a batch takes, with its status: its head at
        // the position 0, then a narrative's includes by their place and
        // a revision's versions by the entry that proposed them. An
        // elaboration's versions are in its order by their positions, and
        // its head, which its row of `waiting_batches` names, can be any
        // of them. While
        // the version waits, why no person's accept of it alone would
        // count, and the names of the claims that it supersedes, with one
        // space between two. A narrative that the
        // batch's accept leaves waiting gives there the closed versions that
        // it includes, while the batch's own `refused` is null.
        Table::new("waiting_batch_versions")
            .column(text("batch").primary_key())
            .column(text("shape").primary_key())
            .column(text("claim").primary_key())
            .column(text("version").primary_key())
            .column(int("position"))
            .column(text("kind"))
            .column(text("status"))
            .column(int("proposed_in"))
            .column(text("refused").nullable())
            .column(text("supersedes").nullable())
            .index("waiting_batch_versions_claim", &["claim"])
            .index("waiting_batch_versions_supersedes", &["supersedes"]),
        // Each note that a send back of a batch names: its claim, the
        // entry that holds it and the note in its one form, as JSON.
        Table::new("waiting_batch_notes")
            .column(text("batch").primary_key())
            .column(text("shape").primary_key())
            .column(text("note").primary_key())
            .column(text("claim"))
            .column(int("entry"))
            .column(text("shown")),
        // Each batch that a person's accept or reject closed, by the
        // act's number and the batch's place among those of the act: the
        // shape in which it waited, its head, the act, the person, the
        // act's time, the reason of a reject and the correlation id of its
        // head's version. No later event changes
        // it.
        Table::new("closed_batches")
            .column(int("number").primary_key())
            .column(int("position").primary_key())
            .column(text("shape"))
            .column(text("claim"))
            .column(text("version"))
            .column(text("kind"))
            .column(text("title"))
            .column(text("act"))
            .column(text("person").nullable())
            .column(int("at"))
            .column(text("reason").nullable())
            .column(text("correlation").nullable()),
        // The context map, for a reader that runs no judge: the accepted
        // contexts and the accepted relationships between them, which no
        // command of boom reads. First, each repository that an owner
        // registered or that a counted version binds, with the number of
        // claims of each kind whose accepted version binds the repository
        // itself. A claim that binds only a context of it does not count.
        Table::new("map_repositories")
            .column(text("repository").primary_key())
            .column(int("invariants"))
            .column(int("decisions"))
            .column(int("assumptions"))
            .column(int("terms")),
        // Each context with an accepted version, one time: that version,
        // its statement, the repositories that its globs name, as a JSON
        // list, and the number of claims of each kind whose accepted
        // version binds the context, at any version of it.
        Table::new("map_contexts")
            .column(text("context").primary_key())
            .column(text("version"))
            .column(text("statement"))
            .column(text("repositories"))
            .column(int("invariants"))
            .column(int("decisions"))
            .column(int("assumptions"))
            .column(int("terms")),
        // Each relationship with an accepted version: its pattern as an
        // entry writes it and in words, its one line, its two contexts by
        // name and the roles of each, as JSON lists. Where `equals` is 0
        // the first context is upstream and the second relies on it; where
        // it is 1 the two are equals, by name, and have no role.
        Table::new("map_relationships")
            .column(text("relationship").primary_key())
            .column(text("version"))
            .column(text("statement"))
            .column(text("pattern"))
            .column(text("words"))
            .column(text("line"))
            .column(text("first_context"))
            .column(text("second_context"))
            .column(int("equals"))
            .column(text("first_roles"))
            .column(text("second_roles"))
            .index("map_relationships_first", &["first_context"])
            .index("map_relationships_second", &["second_context"]),
        // Each claim that the accepted version of a relationship names as
        // a source, in the order named, at the version that it meant, and
        // whether the accepted version of a narrative includes the claim,
        // at any version.
        Table::new("map_claims")
            .column(text("relationship").primary_key())
            .column(int("position").primary_key())
            .column(text("claim"))
            .column(text("version"))
            .column(text("kind"))
            .column(text("statement"))
            .column(int("in_narrative"))
            .index("map_claims_claim", &["claim"]),
        // Each term that crosses the accepted version of a relationship,
        // in the order named, at the version that it meant, with its
        // meaning and the name of the context that defines it.
        Table::new("map_terms")
            .column(text("relationship").primary_key())
            .column(int("position").primary_key())
            .column(text("term"))
            .column(text("version"))
            .column(text("statement"))
            .column(text("context")),
        // Each accepted narrative that crosses a context or a relationship
        // of the map, `crossed`, with which of the two it is, `kind`. It
        // crosses a context that it binds or includes, or where it
        // includes a relationship of the context or a claim that binds it.
        // It crosses a relationship that it includes, or where it includes
        // a source of it.
        Table::new("map_narratives")
            .column(text("crossed").primary_key())
            .column(text("narrative").primary_key())
            .column(text("kind"))
            .column(text("version"))
            .column(text("title"))
            .index("map_narratives_narrative", &["narrative"]),
        // Each intent of the drive, apart from the claims, with its state,
        // its words, the entry of its first version and the entry of its
        // last change of state (an-intent-is-a-record-of-booms-own).
        Table::new("intents")
            .column(text("name").primary_key())
            .column(text("state"))
            .column(text("words").nullable())
            .column(int("first_in"))
            .column(int("changed_in")),
        // Each counted version of an intent: its base, its subject, its
        // body's fingerprint, the version it was split from, who proposed
        // it, its entry, its status and the answer that a person gave it.
        Table::new("intent_versions")
            .column(text("name").primary_key())
            .column(text("version").primary_key())
            .column(text("base").nullable())
            .column(text("subject"))
            .column(text("body").nullable())
            .column(text("split_from").nullable())
            .column(text("proposer"))
            .column(int("proposed_in"))
            .column(text("status"))
            .column(text("answer").nullable())
            .column(text("answered_by").nullable())
            .column(int("answered_in").nullable()),
        // Each intent version that a version of a claim names, in its
        // order (everything-done-for-an-intent-names-it-by-version).
        Table::new("claim_intents")
            .column(text("name").primary_key())
            .column(text("term"))
            .column(text("version").primary_key())
            .column(int("position").primary_key())
            .column(text("intent"))
            .column(text("intent_version"))
            .index("claim_intents_intent", &["intent"]),
        Table::new("tree")
            .column(int("number").primary_key())
            .column(text("leaf"))
            .column(text("head")),
        Table::new("tree_edge")
            .column(int("level").primary_key())
            .column(text("hash")),
    ]
});

/// The hash of the tables' shape, which names the file of the store's
/// tables, `state<hash>.db`: a change of shape names another file, and
/// the store builds its tables again from the log.
pub fn state_hash() -> String {
    livestore_schema::migration::state_hash(TABLES.iter())
}

/// The names of the store's tables, in the order of [`TABLES`].
pub fn table_names() -> Vec<&'static str> {
    TABLES.iter().map(|table| table.name.as_str()).collect()
}

/// An event as the log holds it: its place, its name, its writer, the
/// client id and the session id, and its arguments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Logged {
    /// Its number in the log, from 1.
    pub number: u64,
    /// The number of the event before it.
    pub parent: u64,
    /// Its name.
    pub name: String,
    /// The client id that LiveStore records with it.
    pub client: String,
    /// The session id that LiveStore records with it.
    pub session: String,
    /// Its arguments.
    pub args: Value,
}

impl Logged {
    fn placed(&self) -> crate::tree::Placed<'_> {
        crate::tree::Placed {
            number: self.number,
            parent: self.parent,
            name: &self.name,
            client: &self.client,
            session: &self.session,
            args: &self.args,
        }
    }
}

/// The statements that materialize `event`, read against `db`, the
/// tables before it: its leaf and the tree's head at it, then its entry
/// judged and, where it counts, the rows it changes. An event that the
/// judge skips gives its leaf alone. One that stops the tables, as
/// [`stop_at`] gives it, gives nothing, and neither does any event after
/// it: the tree then lacks the row of the event before, so every table
/// stays as it was before the stop, with no flag kept
/// (no-event-stops-a-stores-tables).
pub fn materialize(event: &Logged, db: &dyn Db) -> Result<Vec<SqlStatement>, Failure> {
    materialize_knowing(crate::judge::RULES, event, db, Pages::Written)
}

/// What [`materialize`] gives, without the levels and the pages, on tables
/// that lack their tables: what a store costs without them, for the measure of
/// what they add. No store is filled by it.
pub fn materialize_without_pages(
    event: &Logged,
    db: &dyn Db,
) -> Result<Vec<SqlStatement>, Failure> {
    materialize_knowing(crate::judge::RULES, event, db, Pages::Left)
}

/// Whether the materializer writes the levels and the pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pages {
    /// It writes them, as in each store.
    Written,
    /// It leaves them, as in the measure.
    Left,
}

/// The statements that materialize `event` by a judge whose newest rule
/// set is `known`.
fn materialize_knowing(
    known: u32,
    event: &Logged,
    db: &dyn Db,
    pages: Pages,
) -> Result<Vec<SqlStatement>, Failure> {
    let class = match stop_knowing(known, event.number, &event.name, &event.args) {
        Some(_) => Class::Stop,
        None => class_of(&event.name),
    };
    materialize_as(class, event, db, pages)
}

/// The stop that the event `number`, of the name `name` and the arguments
/// `args`, makes where the tables hold each event before it: one that the
/// judge neither reads nor skips, or whose entry is of a rule set later
/// than the judge's. None where the judge reads or skips it. The judge
/// never records such an entry as not counted, since a newer boom may
/// count it
/// (each-event-is-critical-unless-its-schema-marks-it-skippable).
pub fn stop_at(number: u64, name: &str, args: &Value) -> Option<Stopped> {
    stop_knowing(crate::judge::RULES, number, name, args)
}

fn stop_knowing(known: u32, number: u64, name: &str, args: &Value) -> Option<Stopped> {
    let rules = match class_of(name) {
        Class::Skip => return None,
        Class::Stop => None,
        Class::Read => Some(later_rule_set(args.get("signed")?.as_str()?, known)?),
    };
    Some(Stopped {
        number,
        event: name.to_owned(),
        rules,
    })
}

/// The statements that materialize `event`, whose class is `class`.
fn materialize_as(
    class: Class,
    event: &Logged,
    db: &dyn Db,
    pages: Pages,
) -> Result<Vec<SqlStatement>, Failure> {
    // The tree's right edge says how many events the tables hold, so its
    // rows are the one read of the head.
    let edge = read_edge(db)?;
    if class == Class::Stop || crate::tree::leaves(&edge) + 1 != event.number {
        return Ok(Vec::new());
    }
    let mut writes = Writes::default();
    grow_tree(event, edge, &mut writes);
    if event.number == 1 && pages == Pages::Written {
        // Whatever the event is, so no later event asks for the row.
        crate::book_rows::write_system(&mut writes);
    }
    if class == Class::Read {
        crate::tables::materialize_entry(event, db, &mut writes, pages)?;
    }
    Ok(writes.0)
}

/// The tree's right edge: one row for each perfect subtree, so at most one
/// for each doubling of the log.
fn read_edge(db: &dyn Db) -> Result<crate::tree::Edge, Failure> {
    let mut edge = crate::tree::Edge::new();
    for row in db.rows("SELECT level, hash FROM tree_edge", &[])? {
        edge.insert(
            u32::try_from(row.get::<i64>(0)?).unwrap_or(0),
            row.get::<String>(1)?,
        );
    }
    Ok(edge)
}

/// Adds `event`'s leaf to the tree whose right edge is `edge`: its row in
/// `tree`, with the head at it, and what it changes of the edge, the
/// subtrees that it joins and the one that they make.
fn grow_tree(event: &Logged, mut edge: crate::tree::Edge, writes: &mut Writes) {
    let leaf = crate::tree::leaf(&event.placed());
    let level = crate::tree::push(&mut edge, leaf.clone());
    let head = crate::tree::head(&edge);
    writes.exec(
        "INSERT OR REPLACE INTO tree (number, leaf, head) VALUES (?, ?, ?)",
        crate::binds![event.number, leaf, head],
    );
    if level > 0 {
        writes.exec(
            "DELETE FROM tree_edge WHERE level < ?",
            crate::binds![i64::from(level)],
        );
    }
    writes.exec(
        "INSERT INTO tree_edge (level, hash) VALUES (?, ?)",
        crate::binds![i64::from(level), &edge[&level]],
    );
}

/// Each row of the table `table` read through `db`, in order, as JSON.
pub fn rows_of(db: &dyn Db, table: &str) -> Result<Vec<Value>, Failure> {
    let table = TABLES
        .iter()
        .find(|known| known.name == table)
        .ok_or_else(|| Failure::not_run(format!("the store has no table {table}")))?;
    let columns: Vec<String> = table
        .columns
        .iter()
        .map(|column| format!("\"{}\"", column.name))
        .collect();
    let keys: Vec<String> = table
        .columns
        .iter()
        .filter(|column| column.primary_key)
        .map(|column| format!("\"{}\"", column.name))
        .collect();
    let order = if keys.is_empty() {
        columns.join(", ")
    } else {
        keys.join(", ")
    };
    let sql = format!(
        "SELECT {} FROM \"{}\" ORDER BY {order}",
        columns.join(", "),
        table.name
    );
    Ok(db
        .rows(&sql, &[])?
        .into_iter()
        .map(|row| Value::Array(row.0))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::Memory;

    /// An event `name` at `number`. Its arguments hold to no schema, so
    /// the judge records an entry of one that it reads as not counted.
    fn event(number: u64, name: &str) -> Logged {
        Logged {
            number,
            parent: number - 1,
            name: name.to_owned(),
            client: "client".to_owned(),
            session: "session".to_owned(),
            args: serde_json::json!({ "signed": format!("entry {number}") }),
        }
    }

    /// Runs `event`, of the class `class`, on `db`; whether it gave a
    /// statement.
    fn run(db: &Memory, class: Class, event: &Logged) -> bool {
        let statements = materialize_as(class, event, db, Pages::Written).unwrap();
        db.run(&statements);
        !statements.is_empty()
    }

    fn all(db: &Memory) -> Vec<(&'static str, Vec<Value>)> {
        table_names()
            .into_iter()
            .map(|table| (table, rows_of(db, table).unwrap()))
            .collect()
    }

    fn numbers(db: &Memory, table: &str, column: &str) -> Vec<u64> {
        db.rows(
            &format!("SELECT {column} FROM {table} ORDER BY {column}"),
            &[],
        )
        .unwrap()
        .into_iter()
        .map(|row| row.get(0).unwrap())
        .collect()
    }

    #[test]
    fn an_event_that_stops_the_tables_and_each_after_it_give_nothing() {
        for stops in ["v6.IntentAnswered", "v99.Example"] {
            let db = Memory::new();
            db.run(&materialize(&event(1, "v1.Proposed"), &db).unwrap());
            let before = all(&db);
            assert_eq!(numbers(&db, "tree", "number"), [1]);
            for later in [event(2, stops), event(3, "v1.Proposed"), event(4, stops)] {
                assert_eq!(materialize(&later, &db).unwrap(), [], "{}", later.number);
            }
            assert_eq!(all(&db), before);
        }
    }

    #[test]
    fn a_skipped_event_between_two_entries_leaves_its_leaf_alone() {
        let db = Memory::new();
        assert!(run(&db, Class::Read, &event(1, "v1.Proposed")));
        let before = all(&db);
        assert!(run(&db, Class::Skip, &event(2, "v9.Seen")));
        for ((table, now), (_, then)) in all(&db).into_iter().zip(before) {
            assert_eq!(now == then, !table.starts_with("tree"), "{table}");
        }
        assert!(run(&db, Class::Read, &event(3, "v1.Proposed")));
        assert_eq!(numbers(&db, "tree", "number"), [1, 2, 3]);
        assert_eq!(numbers(&db, "judgments", "seq"), [1, 3]);
    }

    /// One log under two builds: the tables of one that does not read
    /// entry 2 stop before it, and one that reads it fills them from the
    /// whole log, from the stop on as from the first event.
    #[test]
    fn a_build_that_reads_the_event_fills_the_tables_of_one_that_stopped() {
        let log = [
            event(1, "v1.Proposed"),
            event(2, "v6.IntentAnswered"),
            event(3, "v1.Proposed"),
        ];
        let filled = |db: &Memory, answered: Class| {
            for event in &log {
                let class = match event.number {
                    2 => answered,
                    _ => class_of(&event.name),
                };
                run(db, class, event);
            }
        };
        let stopped = Memory::new();
        filled(&stopped, Class::Stop);
        assert_eq!(numbers(&stopped, "tree", "number"), [1]);
        assert_eq!(numbers(&stopped, "judgments", "seq"), [1]);

        let whole = Memory::new();
        filled(&whole, Class::Read);
        assert_eq!(numbers(&whole, "tree", "number"), [1, 2, 3]);
        assert_eq!(numbers(&whole, "judgments", "seq"), [1, 2, 3]);

        filled(&stopped, Class::Read);
        assert_eq!(all(&stopped), all(&whole));
    }

    /// An agent's proposal of `name` under the rule set `rules`, as the
    /// event `number`.
    fn proposal(number: u64, name: &str, rules: u32) -> Logged {
        let entry = crate::entry::Entry {
            at: 1_763_424_000 + number,
            rules,
            read: None,
            actor: crate::entry::Actor::Agent {
                provenance: "run-1".to_owned(),
            },
            act: crate::entry::Act::Proposed {
                claim: Box::new(crate::claim::Proposal::new(
                    crate::claim::Kind::Invariant,
                    name,
                    "Every amount names its currency.",
                    Vec::new(),
                    None,
                    None,
                    None,
                )),
                imported: None,
                attach: None,
                correlation: None,
            },
        };
        let made = crate::entry::Event::of(&entry.signed_part(), None, &[]);
        Logged {
            args: made.args(),
            ..event(number, &made.name)
        }
    }

    /// One log under two judges, with an entry of the newest rule set in
    /// its middle and good entries around it: a judge that knows only the
    /// rule set before stops before that entry and judges none after it,
    /// and one that knows it counts every entry, from the stop on as from
    /// the first event.
    #[test]
    fn a_judge_that_does_not_know_an_entrys_rule_set_stops_before_it() {
        let newest = crate::judge::RULES;
        let log = [
            proposal(1, "first-claim", newest - 1),
            proposal(2, "second-claim", newest),
            proposal(3, "third-claim", newest - 1),
        ];
        let filled = |db: &Memory, known: u32, log: &[Logged]| {
            for event in log {
                db.run(&materialize_knowing(known, event, db, Pages::Written).unwrap());
            }
        };
        let names = |db: &Memory| -> Vec<String> {
            db.rows("SELECT name FROM claims ORDER BY name", &[])
                .unwrap()
                .into_iter()
                .map(|row| row.get(0).unwrap())
                .collect()
        };
        let before = Memory::new();
        filled(&before, newest - 1, &log[..1]);
        assert_eq!(names(&before), ["first-claim"]);

        let older = Memory::new();
        filled(&older, newest - 1, &log);
        assert_eq!(all(&older), all(&before));
        assert_eq!(
            stop_knowing(newest - 1, 2, &log[1].name, &log[1].args),
            Some(Stopped {
                number: 2,
                event: "v1.Proposed".to_owned(),
                rules: Some(u64::from(newest)),
            })
        );

        let whole = Memory::new();
        filled(&whole, newest, &log);
        assert_eq!(
            names(&whole),
            ["first-claim", "second-claim", "third-claim"]
        );
        assert!(whole
            .rows("SELECT seq FROM judgments WHERE counted = 0", &[])
            .unwrap()
            .is_empty());

        filled(&older, newest, &log);
        assert_eq!(all(&older), all(&whole));
    }

    /// An entry of a later rule set stops the tables whatever form it has,
    /// since a later rule set may bring fields that this judge lacks.
    #[test]
    fn an_entry_of_a_later_rule_set_in_a_form_that_the_judge_lacks() {
        let db = Memory::new();
        db.run(&materialize(&proposal(1, "first-claim", 1), &db).unwrap());
        let before = all(&db);
        let later = crate::judge::RULES + 1;
        let mut unknown = proposal(2, "second-claim", later);
        let signed = unknown.args["signed"].as_str().unwrap();
        unknown.args["signed"] = signed.replacen('{', r#"{"brought":[1],"#, 1).into();
        assert_eq!(materialize(&unknown, &db).unwrap(), []);
        assert_eq!(all(&db), before);
        let stop = stop_at(2, &unknown.name, &unknown.args).unwrap();
        assert_eq!(stop.rules, Some(u64::from(later)));
        let words = stop.words();
        assert!(
            words.contains(&format!("entry 2, v1.Proposed, of rule set {later}")),
            "{words}"
        );
        assert!(words.contains("a newer boom judges it"), "{words}");
    }

    #[test]
    fn an_event_that_is_not_the_next_gives_nothing() {
        let db = Memory::new();
        assert!(!run(&db, Class::Read, &event(2, "v1.Proposed")));
        assert!(!run(&db, Class::Skip, &event(2, "v9.Seen")));
        assert!(run(&db, Class::Read, &event(1, "v1.Proposed")));
        assert!(!run(&db, Class::Read, &event(1, "v1.Proposed")));
        assert!(!run(&db, Class::Read, &event(3, "v1.Proposed")));
        assert_eq!(numbers(&db, "tree", "number"), [1]);
    }
}
