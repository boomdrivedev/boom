//! The example ledgers that boom publishes in `examples/` for each reader
//! of its store: each one a ledger's events in the order
//! of its log, the rows of each table after them, the batches that
//! wait on a person, the batches that each accept or reject closed,
//! the page of each version of a narrative and of each version of another
//! claim that a note is on, the notes of its person not yet sent, its
//! sends, its design book, each level of its tables with the claims that
//! bind it, and the acts that end the round on each batch that waits, as
//! the judge writes them, each with the authors of the versions that it
//! names, then the acts that each intent's state allows.
//! Each example's events are brought into a new store as
//! the sync brings another copy's events, and the rows, batches, pages,
//! notes, sends, book, levels and acts that boom makes of them are
//! compared with the example's
//! (boom-publishes-example-ledgers-that-its-tests-replay;
//! booms-judge-crate-writes-the-signed-part-of-a-persons-act-on-a-batch;
//! booms-judge-crate-gives-each-level-with-the-claims-that-bind-it).
//!
//! The writer, [`write_examples`], runs only by hand, where a person or an
//! agent changes the examples:
//! `devenv shell -- moon run boom:test-files -- tests::examples::write_examples -- --ignored`.
//! It writes an example that has no file from its scenario, and for one
//! whose file stands, it keeps the events and writes the rows, both
//! lists of batches, the pages, the notes not yet sent, the sends, the
//! book, the levels and the acts again from the replay: events are appended and never changed
//! (events-are-appended-never-changed).

use std::path::{Path, PathBuf};
use std::time::Duration;

use livestore::{create_store, make_shutdown_deferred, InMemoryAdapter, StoreOptions};
use livestore_schema::Event as _;
use livestore_sync::testing::{
    ClientIdentity, EventFactory, MockSyncBackend, MockSyncBackendOptions, Sequence,
};
use livestore_sync::{OnSyncError, SyncOptions};
use serde::ser::{Serialize, SerializeMap, Serializer};
use serde_json::{json, Value};

use super::support::{PasskeyAssertion, Place};

/// The folder of the examples, `examples/` at the root of the repository.
pub fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

/// Each example of `examples/`, by its name, read as JSON, in the order of
/// their names.
pub fn examples() -> Vec<(String, Value)> {
    let mut found: Vec<(String, Value)> = std::fs::read_dir(folder())
        .unwrap_or_else(|error| panic!("examples/ cannot be read: {error}"))
        .map(|entry| {
            let path = entry.unwrap().path();
            let name = path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .trim_end_matches(".json")
                .to_owned();
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("{} cannot be read: {error}", path.display()));
            let value = serde_json::from_str(&text)
                .unwrap_or_else(|error| panic!("{} is no JSON: {error}", path.display()));
            (name, value)
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

/// A table's rows, each row its columns by name, in the table's order.
pub type Rows = Vec<Vec<(String, Value)>>;

/// What boom makes of an example's events: the rows of each table, by the
/// table's name, each row an object of its columns; the batches that
/// wait on a person, each judged as the accept of the example's
/// `accepter`, in the JSON of `boom accept --waiting --json` with no
/// command; the batches that each accept or reject closed; the page of
/// each version of a narrative and of each version of another claim that
/// a note is on; the notes of the `accepter` not yet sent; the sends after
/// entry 0; the design book; the levels; and the acts that end the round on
/// each batch that waits, then those that each intent's state allows.
#[derive(Debug, Clone, PartialEq)]
pub struct Made {
    /// Each table's rows, in the order of its primary key.
    pub tables: Vec<(String, Rows)>,
    /// The batches that wait, the oldest first.
    pub waiting: Vec<Value>,
    /// The batches that each accept or reject closed, the oldest first.
    pub closed: Vec<Value>,
    /// The judge's page of each version of a narrative and of each version
    /// of another claim that a note is on, by the entry that proposed it,
    /// with the image address [`ADDRESS`].
    pub pages: Vec<Value>,
    /// The notes of the example's `accepter` not yet sent, in the order
    /// written.
    pub unsent: Vec<Value>,
    /// Each counted send after entry 0, the oldest first.
    pub sends: Vec<Value>,
    /// The judge's design book, of the view `book`.
    pub book: Value,
    /// The judge's levels: the whole system, each repository and each
    /// context, each with the claims that bind it.
    pub levels: Vec<Value>,
    /// The acts that end the round on each batch that waits, as
    /// [`acts_of`] gives them, then the acts that each intent's state
    /// allows, as [`acts_of_intents`] gives them.
    pub acts: Vec<Value>,
    /// The judge's intents, each with its state and its claims, which no
    /// file holds: the example's tables hold their rows.
    pub intents: Vec<Value>,
    /// The judge's acts on an intent after entry 0, which no file holds.
    pub intent_acts: Vec<Value>,
    /// The last entry that the judge's acts on an intent name as their
    /// head.
    pub intent_head: u64,
}

/// The image address of an example's pages: each image of a page is
/// `blob:sha256-<hex>`, as its body names it, so a page loads nothing
/// from any host.
pub const ADDRESS: &str = "blob:sha256-";

/// The value of the column `column` of `row`.
fn column<'a>(row: &'a [(String, Value)], column: &str) -> &'a Value {
    row.iter()
        .find(|(name, _)| name == column)
        .map_or(&Value::Null, |(_, value)| value)
}

/// Each version that gets a page, as its name and its version: each row of
/// `versions` whose claim's `kind` is `narrative`, and each row of another
/// claim whose version a row of `notes` names, all by its `proposed_in`.
fn paged_versions(tables: &[(String, Rows)]) -> Vec<(String, String)> {
    let rows = |table: &str| {
        tables
            .iter()
            .find(|(name, _)| name == table)
            .map(|(_, rows)| rows.as_slice())
            .unwrap_or_default()
    };
    let text = |row: &[(String, Value)], name: &str| {
        column(row, name).as_str().unwrap_or_default().to_owned()
    };
    let narratives: Vec<(String, String)> = rows("claims")
        .iter()
        .filter(|row| column(row, "kind") == "narrative")
        .map(|row| (text(row, "name"), text(row, "term")))
        .collect();
    let noted: Vec<(String, String)> = rows("notes")
        .iter()
        .map(|row| (text(row, "claim"), text(row, "version")))
        .collect();
    let mut found: Vec<(u64, String, String)> = rows("versions")
        .iter()
        .filter(|row| {
            narratives.contains(&(text(row, "name"), text(row, "term")))
                || noted.contains(&(text(row, "name"), text(row, "version")))
        })
        .map(|row| {
            (
                column(row, "proposed_in").as_u64().unwrap_or_default(),
                text(row, "name"),
                text(row, "version"),
            )
        })
        .collect();
    found.sort();
    found
        .into_iter()
        .map(|(_, name, version)| (name, version))
        .collect()
}

/// The acts that end the round on each batch of `waiting`, in its order,
/// as the judge writes them through the host's interface, as the
/// WebAssembly module writes them: the accept of `accepter` where the
/// batch's `refused` is null, then the send back, with the reason
/// `Not now.` where the batch gives no note, which a send back with no
/// note needs, then the drop with the reason `Not now.`, each at the time
/// of the log's last entry and read up to its last event. Each is its
/// `asked`, the act as the module's `act` takes it, `signed` and
/// `signed_data`, and `authors`, the judge's authors of `signed` as the
/// module's `authors` gives them
/// (a-boom-record-is-accepted-only-by-a-member-who-may-accept-it). A
/// refusal of one fails, naming the example `name` and the act.
fn acts_of(db: &dyn boom::db::Db, name: &str, accepter: &str, waiting: &[Value]) -> Vec<Value> {
    let (fixed, at) = last_of(db);
    let mut acts = Vec::new();
    for batch in waiting {
        let noted = batch["notes"]
            .as_array()
            .is_some_and(|notes| !notes.is_empty());
        let mut endings = Vec::new();
        if batch["refused"].is_null() {
            endings.push(("accept", ""));
        }
        endings.push(("send_back", if noted { "" } else { "Not now." }));
        endings.push(("drop", "Not now."));
        for (act, reason) in endings {
            let asked = json!({
                "act": act,
                "claim": batch["claim"],
                "version": batch["version"],
                "person": accepter,
                "at": at,
                "fixed": fixed,
                "reason": reason,
            });
            acts.push(act_with_authors(db, name, &asked));
        }
    }
    acts
}

/// The example that holds a person's acts on several batches at once, and
/// whose `acts` gives, after those on each batch, those on all of them.
const SEVERAL: &str = "several-batches";

/// The accept of `accepter` of all of `waiting` in one entry, their send
/// back and their drop, each in the form of [`acts_of`], its `asked` naming
/// each batch in `batches`
/// (the-book-and-the-drawer-take-notes-and-send-them).
fn acts_of_all(db: &dyn boom::db::Db, name: &str, accepter: &str, waiting: &[Value]) -> Vec<Value> {
    let (fixed, at) = last_of(db);
    let batches: Vec<Value> = waiting
        .iter()
        .map(|batch| {
            json!({
                "claim": batch["claim"],
                "version": batch["version"],
                "shape": batch["shape"],
            })
        })
        .collect();
    [("accept", ""), ("send_back", ""), ("drop", "Not now.")]
        .into_iter()
        .map(|(act, reason)| {
            let asked = json!({
                "act": act,
                "batches": batches,
                "person": accepter,
                "at": at,
                "fixed": fixed,
                "reason": reason,
            });
            act_with_authors(db, name, &asked)
        })
        .collect()
}

/// The act `asked` on one batch or on several, with its `signed`, its
/// `signed_data` and its `authors`.
fn act_with_authors(db: &dyn boom::db::Db, name: &str, asked: &Value) -> Value {
    let given = given_act(db, name, asked);
    let signed = given["signed"].as_str().unwrap_or_default();
    let authors = boom_judge::host::authors(signed, db).unwrap_or_else(|failure| {
        panic!("the example {name}: the judge gives no authors of {signed}: {failure:?}")
    });
    let authors: Value = serde_json::from_str(&authors).expect("authors are JSON");
    json!({
        "asked": asked,
        "signed": given["signed"],
        "signed_data": given["signed_data"],
        "authors": authors,
    })
}

/// The number of the log's last entry, and its time.
fn last_of(db: &dyn boom::db::Db) -> (u64, u64) {
    let (fixed, _) = boom::store::head_entry(db).unwrap();
    let at = boom::store::signed_at(db, fixed)
        .unwrap()
        .map(|signed| boom::entry::Entry::parse(&signed).unwrap().at)
        .unwrap_or_default();
    (fixed, at)
}

/// What the judge gives for the act `asked` through the host's interface,
/// a refusal of it naming the example `name` and the act.
fn given_act(db: &dyn boom::db::Db, name: &str, asked: &Value) -> Value {
    let given = boom_judge::host::act(&asked.to_string(), db).unwrap_or_else(|failure| {
        panic!("the example {name}: the judge refuses the act {asked}: {failure:?}")
    });
    serde_json::from_str(&given).expect("an act is JSON")
}

/// The example whose accepts of an intent name what they start.
const STARTS: &str = "starts";

/// The digest of what a yes to `intents`, each `<name>@<version>`, starts
/// in the example `starts`: the SHA-256 of the canonical JSON of the
/// elaboration's subject, its intents, its kind and its repository.
fn started(intents: &[&str]) -> String {
    // Each text is ASCII with nothing to escape, and the keys are sorted,
    // so this is RFC 8785's form.
    let starts = json!({
        "intents": intents,
        "kind": "boomdrive/research@4",
        "repository": "acme/shop",
        "subject": "A faster checkout",
    });
    boom::sha256_hex(starts.to_string().as_bytes())
}

/// The digest of the schema's first example of `starts`.
#[test]
fn the_digest_of_what_a_yes_starts() {
    assert_eq!(
        started(&["checkout-in-under-a-minute@7c41d0e2a9b3"]),
        "9a10b92a57dbb8acfd772096099849468ca0840f43c5387836c4b670a4dc4ed6"
    );
}

/// The acts of `accepter` that the state of each intent of `intents`
/// allows, in its order, as the judge writes them through the host's
/// interface: the accept and the reject of its version that waits, and
/// the split of a proposed intent into two; the mark done and the cancel
/// of an intent in progress; and the reopen of a done one. In the example
/// `starts` the accept names what it starts. Each is at the
/// time of the log's last entry and read up to its last event, and gives
/// its `asked`, `signed` and `signed_data`, and no `authors`, which the
/// judge gives of an act on claims alone.
fn acts_of_intents(
    db: &dyn boom::db::Db,
    name: &str,
    accepter: &str,
    intents: &[Value],
) -> Vec<Value> {
    let (fixed, at) = last_of(db);
    let mut acts = Vec::new();
    for intent in intents {
        let named = intent["name"].as_str().unwrap();
        let state = intent["state"].as_str().unwrap();
        let mut allowed = Vec::new();
        if !intent["waiting"].is_null() {
            allowed.extend([("accept", "waiting"), ("reject", "waiting")]);
            if state == "proposed" {
                allowed.push(("split", "waiting"));
            }
        }
        match state {
            "in_progress" => allowed.extend([("done", "words"), ("cancel", "words")]),
            "done" => allowed.push(("reopen", "words")),
            _ => {}
        }
        for (act, version) in allowed {
            let mut asked = json!({
                "act": act,
                "intent": named,
                "version": intent[version]["version"],
                "person": accepter,
                "at": at,
                "fixed": fixed,
            });
            if act == "split" {
                asked["into"] = json!([
                    {"name": format!("{named}-first-part"), "subject": format!("The first part of {named}.")},
                    {"name": format!("{named}-second-part"), "subject": format!("The second part of {named}.")},
                ]);
            }
            if name == STARTS && act == "accept" {
                let version = intent[version]["version"].as_str().unwrap();
                asked["starts"] = json!(started(&[&format!("{named}@{version}")]));
            }
            let given = given_act(db, name, &asked);
            acts.push(json!({
                "asked": asked,
                "signed": given["signed"],
                "signed_data": given["signed_data"],
            }));
        }
    }
    acts
}

/// Each table's rows that `db` holds, as objects of their columns, the
/// batches that wait, judged as `accepter`'s accept, the batches that
/// each accept or reject closed, the page of each version of a narrative
/// and of each version of another claim that a note is on, `accepter`'s
/// notes not yet sent, the sends after entry 0, the design book, the
/// levels, the acts that end the round on each batch that waits and the
/// acts that each intent's state allows, of the example `name`.
fn made_of(db: &dyn boom::db::Db, name: &str, accepter: &str) -> Made {
    let tables: Vec<(String, Rows)> = boom::ledger::TABLES
        .iter()
        .map(|table| {
            let columns: Vec<String> = table
                .columns
                .iter()
                .map(|column| column.name.clone())
                .collect();
            let rows = boom::ledger::rows_of(db, &table.name)
                .unwrap()
                .into_iter()
                .map(|row| {
                    let Value::Array(values) = row else {
                        panic!("a row of {} is no list", table.name)
                    };
                    columns.iter().cloned().zip(values).collect()
                })
                .collect();
            (table.name.clone(), rows)
        })
        .collect();
    // Through the host's interface, as the WebAssembly module reads them,
    // so both builds hold one function to the examples.
    let waiting: Vec<Value> =
        serde_json::from_str(&boom_judge::host::waiting(accepter, db).unwrap())
            .expect("the batches that wait are a JSON array");
    let closed = serde_json::from_str(&boom_judge::host::closed(db).unwrap())
        .expect("the closed batches are a JSON array");
    let pages = paged_versions(&tables)
        .iter()
        .map(|(name, version)| {
            serde_json::from_str(&boom_judge::host::narrative(name, version, ADDRESS, db).unwrap())
                .expect("a page is JSON")
        })
        .collect();
    let unsent = serde_json::from_str(&boom_judge::host::unsent(accepter, db).unwrap())
        .expect("the notes not yet sent are a JSON array");
    let sends = serde_json::from_str(&boom_judge::host::sends(0, db).unwrap())
        .expect("the sends are a JSON array");
    let book =
        serde_json::from_str(&boom_judge::host::book("", db).unwrap()).expect("the book is JSON");
    let levels = serde_json::from_str(&boom_judge::host::levels(db).unwrap())
        .expect("the levels are a JSON array");
    let intents = boom::intent::intents(db, &[]).unwrap();
    let mut acts = acts_of(db, name, accepter, &waiting);
    if name == SEVERAL {
        acts.extend(acts_of_all(db, name, accepter, &waiting));
    }
    acts.extend(acts_of_intents(db, name, accepter, &intents));
    let after = boom::intent::acts_after(db, 0).unwrap();
    Made {
        tables,
        waiting,
        closed,
        pages,
        unsent,
        sends,
        book,
        levels,
        acts,
        intents,
        intent_acts: after
            .acts
            .iter()
            .map(boom::intent::IntentAct::json)
            .collect(),
        intent_head: after.head,
    }
}

/// Brings `events`, each as a log holds it, into a new store as the sync
/// brings another copy's events, each at its number with its parent, its
/// client and its session, and gives what boom makes of them, the batches
/// judged as `accepter`'s accept, a refusal of an act naming the example
/// `name`.
pub fn replayed(name: &str, events: &[Value], accepter: &str) -> Made {
    read_from(events, |db| made_of(db, name, accepter))
}

/// What `read` gives of the tables of the example `name`, its events
/// brought into a new store as [`replayed`] brings them.
pub fn read_of<T>(name: &str, read: impl FnOnce(&dyn boom::db::Db) -> T) -> T {
    let (_, example) = examples()
        .into_iter()
        .find(|(found, _)| found == name)
        .unwrap_or_else(|| panic!("examples/ holds no {name}"));
    read_from(example["events"].as_array().unwrap(), read)
}

/// The signed part of each entry of the example `name`, as JSON, with
/// whether it counts once this boom makes the tables from its events. A
/// leaf of the tree holds its event's client, so a signed act names a head
/// that only the example's own clients and numbers give.
pub fn judged(name: &str) -> Vec<(bool, Value)> {
    read_of(name, |db| {
        db.rows(
            "SELECT acts.signed, judgments.counted FROM acts \
             JOIN judgments ON judgments.seq = acts.seq ORDER BY acts.seq",
            &[],
        )
        .unwrap()
        .iter()
        .map(|row| {
            let signed: String = row.get(0).unwrap();
            let counted: bool = row.get(1).unwrap();
            (counted, serde_json::from_str(&signed).unwrap())
        })
        .collect()
    })
}

fn read_from<T>(events: &[Value], read: impl FnOnce(&dyn boom::db::Db) -> T) -> T {
    let events: Vec<boom::ledger::Logged> = events
        .iter()
        .map(|event| {
            serde_json::from_value(event.clone())
                .unwrap_or_else(|error| panic!("an event is not as a log holds it: {error}"))
        })
        .collect();
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(synced(events, read))
}

async fn synced<T>(
    events: Vec<boom::ledger::Logged>,
    read: impl FnOnce(&dyn boom::db::Db) -> T,
) -> T {
    let backend = MockSyncBackend::new(MockSyncBackendOptions::default());
    let adapter = InMemoryAdapter {
        client_id: "examples-replay".to_owned(),
        sync: Some(SyncOptions {
            backend: Some(backend.constructor()),
            on_sync_error: OnSyncError::Shutdown,
            ..SyncOptions::default()
        }),
        ..InMemoryAdapter::default()
    };
    let mut options = StoreOptions::new(
        boom::ledger::schema().build(),
        adapter.build(),
        "boom_examples",
    );
    options.shutdown_deferred = Some(make_shutdown_deferred());
    let store = create_store(options).await.unwrap();
    let object: Vec<_> = events
        .iter()
        .map(|event| {
            let parent = if event.parent == 0 {
                Sequence::Root
            } else {
                Sequence::At(i64::try_from(event.parent).unwrap())
            };
            EventFactory::starting_at(
                ClientIdentity::with_session(&event.client, &event.session),
                i64::try_from(event.number).unwrap(),
                parent,
            )
            .next(&event.name, event.args.clone())
        })
        .collect();
    backend.advance(object).await;
    backend.connect();
    let mut waited = Duration::ZERO;
    // The store's head follows each event, one that changes no table among
    // them, and the tree each event before one that stops the tables.
    let head = format!("e{}", events.len());
    let judged = events
        .iter()
        .take_while(|event| boom::ledger::stop_at(event.number, &event.name, &event.args).is_none())
        .count();
    let taken = || {
        store.sync_status().local_head == head
            && store
                .query_raw("SELECT number FROM tree", &[])
                .unwrap()
                .len()
                >= judged
    };
    while !taken() {
        assert!(
            waited < Duration::from_secs(30),
            "the store did not take the example's {} events",
            events.len()
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
        waited += Duration::from_millis(10);
    }
    let made = store
        .sqlite_db_wrapper()
        .with_conn(|conn| read(&boom::db::Sqlite(conn)));
    store.shutdown(None).await;
    made
}

/// The first place where the example `name` differs from what boom makes
/// of its events, naming the example, the table, `waiting`, `closed`,
/// `pages`, `unsent`, `sends`, `book`, `levels` or `acts`, and the first
/// row, batch, page, note, send, level or act that differs, or the book;
/// none where they are the same, as JSON values.
pub fn difference(name: &str, example: &Value, made: &Made) -> Option<String> {
    let given = example["tables"].as_object().cloned().unwrap_or_default();
    for (table, rows) in &made.tables {
        let rows: Vec<Value> = rows
            .iter()
            .map(|row| Value::Object(row.iter().cloned().collect()))
            .collect();
        let Some(Value::Array(written)) = given.get(table) else {
            return Some(format!(
                "the example {name} does not name the table {table}"
            ));
        };
        if let Some(found) = first_difference(written, &rows) {
            return Some(format!("the example {name}, the table {table}: {found}"));
        }
    }
    for table in given.keys() {
        if !made.tables.iter().any(|(known, _)| known == table) {
            return Some(format!(
                "the example {name} names the table {table}, which boom's store does not hold"
            ));
        }
    }
    let written = example["waiting"].as_array().cloned().unwrap_or_default();
    if let Some(found) = first_difference(&written, &made.waiting) {
        return Some(format!("the example {name}, waiting: {found}"));
    }
    let written = example["closed"].as_array().cloned().unwrap_or_default();
    if let Some(found) = first_difference(&written, &made.closed) {
        return Some(format!("the example {name}, closed: {found}"));
    }
    let written = example["pages"].as_array().cloned().unwrap_or_default();
    if let Some(found) = first_differing(&written, &made.pages, "page") {
        return Some(format!("the example {name}, pages: {found}"));
    }
    let written = example["unsent"].as_array().cloned().unwrap_or_default();
    if let Some(found) = first_differing(&written, &made.unsent, "note") {
        return Some(format!("the example {name}, unsent: {found}"));
    }
    let written = example["sends"].as_array().cloned().unwrap_or_default();
    if let Some(found) = first_differing(&written, &made.sends, "send") {
        return Some(format!("the example {name}, sends: {found}"));
    }
    if let Some(found) = book_difference(name, example, made) {
        return Some(found);
    }
    if let Some(found) = levels_difference(name, example, made) {
        return Some(found);
    }
    acts_difference(name, example, made)
}

/// Where the example `name`'s `levels` differ from the levels that the
/// judge gives, the first level that differs in words, naming the example
/// and `levels`.
fn levels_difference(name: &str, example: &Value, made: &Made) -> Option<String> {
    let written = example["levels"].as_array().cloned().unwrap_or_default();
    first_differing(&written, &made.levels, "level")
        .map(|found| format!("the example {name}, levels: {found}"))
}

/// Where the example `name`'s `acts` differ from the acts that the judge
/// writes, with the authors that it gives of each, the first act that
/// differs in words, naming the example and `acts`.
fn acts_difference(name: &str, example: &Value, made: &Made) -> Option<String> {
    let written = example["acts"].as_array().cloned().unwrap_or_default();
    first_differing(&written, &made.acts, "act")
        .map(|found| format!("the example {name}, acts: {found}"))
}

/// Where the example `name`'s `book` differs from the book that boom
/// makes, the difference in words, naming the example and `book`.
fn book_difference(name: &str, example: &Value, made: &Made) -> Option<String> {
    (example["book"] != made.book).then(|| {
        format!(
            "the example {name}, book: {} in the example, and boom makes {}",
            example["book"], made.book
        )
    })
}

/// The first row at which `written` and `made` differ, in words.
fn first_difference(written: &[Value], made: &[Value]) -> Option<String> {
    first_differing(written, made, "row")
}

/// The first `what`, a row or a page, at which `written` and `made`
/// differ, in words.
fn first_differing(written: &[Value], made: &[Value], what: &str) -> Option<String> {
    for at in 0..written.len().max(made.len()) {
        match (written.get(at), made.get(at)) {
            (Some(written), Some(made)) if written == made => {}
            (Some(written), Some(made)) => {
                return Some(format!(
                    "{what} {} is {written} in the example, and boom makes {made}",
                    at + 1
                ))
            }
            (Some(written), None) => {
                return Some(format!(
                    "{what} {} is {written} in the example, and boom makes no such {what}",
                    at + 1
                ))
            }
            (None, Some(made)) => {
                return Some(format!(
                    "boom makes {what} {}, {made}, which the example does not give",
                    at + 1
                ))
            }
            (None, None) => {}
        }
    }
    None
}

/// The rows of each of the store's tables, after each example's events are
/// brought into a new store as the sync brings them, are the example's rows of that table,
/// and the native judge's notes not yet sent of the example's `accepter`,
/// its sends after entry 0 and its acts that end each round are the
/// example's `unsent`, `sends` and `acts`.
#[test]
fn an_example_replayed() {
    let examples = examples();
    assert!(!examples.is_empty(), "examples/ holds no example");
    let mut differences = Vec::new();
    for (name, example) in &examples {
        let accepter = example["accepter"].as_str().unwrap_or_default();
        let made = replayed(name, example["events"].as_array().unwrap(), accepter);
        let only_tables = Made {
            tables: made.tables,
            waiting: example["waiting"].as_array().cloned().unwrap_or_default(),
            closed: example["closed"].as_array().cloned().unwrap_or_default(),
            pages: example["pages"].as_array().cloned().unwrap_or_default(),
            unsent: made.unsent,
            sends: made.sends,
            book: example["book"].clone(),
            levels: example["levels"].as_array().cloned().unwrap_or_default(),
            acts: made.acts,
            intents: made.intents,
            intent_acts: made.intent_acts,
            intent_head: made.intent_head,
        };
        differences.extend(difference(name, example, &only_tables));
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

/// The batches that wait on a person after each example's events, each judged as the accept
/// of the example's `accepter`, are the example's `waiting`, in its order.
#[test]
fn the_batches_of_an_example_replayed() {
    let examples = examples();
    assert!(!examples.is_empty(), "examples/ holds no example");
    let mut differences = Vec::new();
    for (name, example) in &examples {
        let accepter = example["accepter"].as_str().unwrap_or_default();
        let made = replayed(name, example["events"].as_array().unwrap(), accepter);
        let written = example["waiting"].as_array().cloned().unwrap_or_default();
        differences.extend(
            first_difference(&written, &made.waiting)
                .map(|found| format!("the example {name}, waiting: {found}")),
        );
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

/// The batches that each accept or reject closed after each example's
/// events are the example's `closed`, in its order.
#[test]
fn the_closed_batches_of_an_example_replayed() {
    let examples = examples();
    assert!(!examples.is_empty(), "examples/ holds no example");
    let mut differences = Vec::new();
    for (name, example) in &examples {
        let accepter = example["accepter"].as_str().unwrap_or_default();
        let made = replayed(name, example["events"].as_array().unwrap(), accepter);
        let written = example["closed"].as_array().cloned().unwrap_or_default();
        differences.extend(
            first_difference(&written, &made.closed)
                .map(|found| format!("the example {name}, closed: {found}")),
        );
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

/// The judge's page of each version of a narrative, and of each version
/// of another claim that a note is on, after each example's events, with
/// the image address [`ADDRESS`], is the example's `pages`, in its order.
#[test]
fn the_pages_of_an_example_replayed() {
    let examples = examples();
    assert!(!examples.is_empty(), "examples/ holds no example");
    let mut differences = Vec::new();
    for (name, example) in &examples {
        let accepter = example["accepter"].as_str().unwrap_or_default();
        let made = replayed(name, example["events"].as_array().unwrap(), accepter);
        let written = example["pages"].as_array().cloned().unwrap_or_default();
        differences.extend(
            first_differing(&written, &made.pages, "page")
                .map(|found| format!("the example {name}, pages: {found}")),
        );
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

/// The judge's design book after each example's events, with no outline
/// named, is the example's `book`.
#[test]
fn the_book_of_an_example_replayed() {
    let examples = examples();
    assert!(!examples.is_empty(), "examples/ holds no example");
    let mut differences = Vec::new();
    for (name, example) in &examples {
        let accepter = example["accepter"].as_str().unwrap_or_default();
        let made = replayed(name, example["events"].as_array().unwrap(), accepter);
        differences.extend(book_difference(name, example, &made));
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

/// The acts that the native judge writes for each batch that waits, then
/// for each intent, after each example's events, each asked as its `asked`
/// gives it, are the example's `acts`, each with its `signed` and its
/// `signed_data`, and, for an act on a batch, the judge's `authors` of its
/// `signed`, in its order.
#[test]
fn the_acts_of_an_example_replayed() {
    let examples = examples();
    assert!(!examples.is_empty(), "examples/ holds no example");
    let mut differences = Vec::new();
    for (name, example) in &examples {
        let accepter = example["accepter"].as_str().unwrap_or_default();
        let made = replayed(name, example["events"].as_array().unwrap(), accepter);
        differences.extend(acts_difference(name, example, &made));
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

/// The example `narratives` gives the send back and the drop of the batch
/// of `pricing`, whose accept Boom refuses, and no accept of it.
#[test]
fn the_acts_of_a_refused_batch() {
    let (_, example) = examples()
        .into_iter()
        .find(|(name, _)| name == "narratives")
        .unwrap();
    let batch = example["waiting"]
        .as_array()
        .unwrap()
        .iter()
        .find(|batch| batch["claim"] == "pricing")
        .expect("the batch of pricing waits");
    assert!(batch["refused"].is_string(), "{batch}");
    let acts: Vec<&Value> = example["acts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|act| act["asked"]["claim"] == "pricing")
        .collect();
    let endings: Vec<&Value> = acts.iter().map(|act| &act["asked"]["act"]).collect();
    assert_eq!(endings, [&json!("send_back"), &json!("drop")]);
    for act in acts {
        let signed: Value = serde_json::from_str(act["signed"].as_str().unwrap()).unwrap();
        assert_eq!(signed["act"], "rejected", "{signed}");
    }
}

/// The example `several-batches` holds an accept and a send back that each
/// closed two batches, which `closed` gives apart with one number and one
/// act; the send back names a note on each. The two accepted batches are of
/// one origin, whose round goes on with its next ruling, and the two sent
/// back are of two. Its `acts` ends with the accept, the send back and the
/// drop of both batches that wait, each one signed part.
#[test]
fn an_act_on_several_batches_among_the_examples() {
    let (_, example) = examples()
        .into_iter()
        .find(|(name, _)| name == SEVERAL)
        .expect("examples/ holds several-batches");
    let closed: Vec<(&str, &str, u64)> = example["closed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|batch| {
            (
                batch["claim"].as_str().unwrap(),
                batch["act"].as_str().unwrap(),
                batch["number"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        closed,
        [
            ("money-has-currency", "accepted", 4),
            ("amounts-in-cents", "accepted", 4),
            ("boom-end-to-end", "rejected", 9),
            ("rates-are-floats", "rejected", 9),
        ]
    );
    let sent_back = signed_of(&example["events"][8]);
    assert_eq!(sent_back["round"], "send_back");
    assert_eq!(sent_back["notes"].as_array().map(Vec::len), Some(2));
    let several: Vec<(&Value, Value)> = example["acts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|act| act["asked"]["batches"].is_array())
        .map(|act| {
            let signed = serde_json::from_str(act["signed"].as_str().unwrap()).unwrap();
            (&act["asked"]["act"], signed)
        })
        .collect();
    let endings: Vec<&Value> = several.iter().map(|(act, _)| *act).collect();
    assert_eq!(endings, ["accept", "send_back", "drop"]);
    for (act, signed) in &several {
        let names: Vec<&Value> = signed["versions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|named| &named["name"])
            .collect();
        assert_eq!(
            names,
            [
                "change-records",
                "status-read-from-events",
                "refund-within-payment"
            ],
            "{act}"
        );
    }
    assert_eq!(several[1].1["notes"].as_array().map(Vec::len), Some(2));
}

/// The rounds of the two origins of the example `several-batches`: each
/// waits for the batch that its origin has left.
#[test]
fn the_rounds_of_the_example_of_several_batches() {
    use boom_judge::round::{round, Round, Target};
    for (origin, claim) in [
        ("elaboration:shop/money", "refund-within-payment"),
        ("elaboration:shop/story", "change-records"),
    ] {
        let target = Target::Origin(boom::claim::Origin::elaboration(origin).unwrap());
        let Round::Waits { waiting } = read_of(SEVERAL, |db| round(db, &target)).unwrap() else {
            panic!("the round of {origin} ended");
        };
        let names: Vec<&str> = waiting.iter().map(|named| named.name.as_str()).collect();
        assert_eq!(names, [claim]);
    }
}

/// The example `lineage`, whose `waiting` is empty, gives `acts` empty.
#[test]
fn an_example_with_no_batch_that_waits() {
    let (_, example) = examples()
        .into_iter()
        .find(|(name, _)| name == "lineage")
        .unwrap();
    assert_eq!(example["waiting"], json!([]));
    assert_eq!(example["acts"], json!([]));
}

/// A copy of `narratives` whose book gives a narrative another count of
/// open notes differs from what boom makes, and the difference names the
/// example and `book`.
#[test]
fn a_book_that_boom_does_not_make() {
    let (name, mut example) = examples()
        .into_iter()
        .find(|(name, _)| name == "narratives")
        .unwrap();
    let accepter = example["accepter"].as_str().unwrap_or_default().to_owned();
    let made = replayed(&name, example["events"].as_array().unwrap(), &accepter);
    assert_eq!(book_difference(&name, &example, &made), None);
    let entry = &mut example["book"]["system"]["narratives"][0]["open_notes"];
    *entry = Value::from(entry.as_u64().unwrap() + 1);
    let found = book_difference(&name, &example, &made).expect("the books differ");
    assert!(
        found.starts_with("the example narratives, book: "),
        "{found}"
    );
}

/// The example `sends` gives the page of the version of
/// `status-read-from-events` that its note is on, with the note at
/// paragraph 0.
#[test]
fn the_page_of_an_invariant_that_a_note_is_on() {
    let (_, example) = examples()
        .into_iter()
        .find(|(name, _)| name == "sends")
        .unwrap();
    let noted = example["tables"]["notes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|note| note["claim"] == "status-read-from-events")
        .expect("a note on status-read-from-events")
        .clone();
    let page = example["pages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|page| {
            page["claim"] == "status-read-from-events" && page["version"] == noted["version"]
        })
        .expect("the page of the version that the note is on");
    assert_eq!(page["kind"], "invariant");
    let notes = page["paragraphs"][0]["notes"].as_array().unwrap();
    assert_eq!(notes.len(), 1, "{page}");
    assert_eq!(notes[0]["note"], noted["name"]);
}

/// The example `claims`, whose tables hold no outline, gives a book with
/// `outline` null.
#[test]
fn an_example_with_no_outline() {
    let (_, example) = examples()
        .into_iter()
        .find(|(name, _)| name == "claims")
        .unwrap();
    assert!(
        !example["tables"]["claims"]
            .as_array()
            .unwrap()
            .iter()
            .any(|claim| claim["kind"] == "outline"),
        "the example claims holds an outline"
    );
    assert_eq!(
        example["book"]["outline"],
        Value::Null,
        "{}",
        example["book"]
    );
}

/// The judge's levels after each example's events are the example's
/// `levels`, in its order.
#[test]
fn the_levels_of_an_example_replayed() {
    let examples = examples();
    assert!(!examples.is_empty(), "examples/ holds no example");
    let mut differences = Vec::new();
    for (name, example) in &examples {
        let accepter = example["accepter"].as_str().unwrap_or_default();
        let made = replayed(name, example["events"].as_array().unwrap(), accepter);
        differences.extend(levels_difference(name, example, &made));
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

/// A copy of `claims-by-level` whose `levels` gives a claim at a level
/// that the judge does not place it at differs from what boom makes, and
/// the difference names the example and `levels`.
#[test]
fn levels_that_boom_does_not_make() {
    let (name, mut example) = examples()
        .into_iter()
        .find(|(name, _)| name == "claims-by-level")
        .expect("examples/ holds claims-by-level");
    let accepter = example["accepter"].as_str().unwrap_or_default().to_owned();
    let made = replayed(&name, example["events"].as_array().unwrap(), &accepter);
    assert_eq!(difference(&name, &example, &made), None);
    let levels = example["levels"].as_array_mut().unwrap();
    let context = levels
        .iter()
        .position(|level| !level["context"].is_null() && level["accepted"] != json!([]))
        .expect("a context's level with a claim");
    let claim = levels[context]["accepted"][0].clone();
    assert_eq!(levels[0]["level"], "system");
    levels[0]["accepted"].as_array_mut().unwrap().push(claim);
    let found = difference(&name, &example, &made).expect("the levels differ");
    assert!(
        found.starts_with("the example claims-by-level, levels: "),
        "{found}"
    );
}

/// The example `passkeys`, whose tables hold no repository and no
/// context, gives the one level `system`.
#[test]
fn an_example_with_no_repository() {
    let (_, example) = examples()
        .into_iter()
        .find(|(name, _)| name == "passkeys")
        .expect("examples/ holds passkeys");
    assert_eq!(example["tables"]["repositories"], json!([]));
    assert!(
        !example["tables"]["claims"]
            .as_array()
            .unwrap()
            .iter()
            .any(|claim| claim["kind"] == "context"),
        "the example passkeys holds a context"
    );
    let levels = example["levels"].as_array().unwrap();
    let ids: Vec<&Value> = levels.iter().map(|level| &level["level"]).collect();
    assert_eq!(ids, [&json!("system")], "{levels:?}");
}

/// An example as its file holds it: its description, its accepter, its
/// events, its tables, each row's columns in the table's order, its
/// batches that wait, its closed batches, its pages, its notes not yet
/// sent, its sends, its book, its levels and its acts.
struct File<'a> {
    description: &'a str,
    accepter: &'a str,
    events: &'a [Value],
    made: &'a Made,
}

/// A row, its columns in the table's order.
struct Row<'a>(&'a [(String, Value)]);

impl Serialize for Row<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (column, value) in self.0 {
            map.serialize_entry(column, value)?;
        }
        map.end()
    }
}

/// The tables, each by its name in the store's order.
struct Tables<'a>(&'a [(String, Rows)]);

impl Serialize for Tables<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (table, rows) in self.0 {
            let rows: Vec<Row<'_>> = rows.iter().map(|row| Row(row)).collect();
            map.serialize_entry(table, &rows)?;
        }
        map.end()
    }
}

/// An event as a log holds it, its fields in the order of
/// [`boom::ledger::Logged`].
struct Logged<'a>(&'a Value);

impl Serialize for Logged<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let fields = ["number", "parent", "name", "client", "session", "args"];
        let mut map = serializer.serialize_map(Some(fields.len()))?;
        for field in fields {
            map.serialize_entry(field, &self.0[field])?;
        }
        map.end()
    }
}

impl Serialize for File<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let events: Vec<Logged<'_>> = self.events.iter().map(Logged).collect();
        let mut map = serializer.serialize_map(Some(12))?;
        map.serialize_entry("description", self.description)?;
        map.serialize_entry("accepter", self.accepter)?;
        map.serialize_entry("events", &events)?;
        map.serialize_entry("tables", &Tables(&self.made.tables))?;
        map.serialize_entry("waiting", &self.made.waiting)?;
        map.serialize_entry("closed", &self.made.closed)?;
        map.serialize_entry("pages", &self.made.pages)?;
        map.serialize_entry("unsent", &self.made.unsent)?;
        map.serialize_entry("sends", &self.made.sends)?;
        map.serialize_entry("book", &self.made.book)?;
        map.serialize_entry("levels", &self.made.levels)?;
        map.serialize_entry("acts", &self.made.acts)?;
        map.end()
    }
}

/// An example's scenario: its name, its description, and what it does in
/// a new place, giving the person whose accept its batches are judged as.
pub struct Scenario {
    /// The example's name, kebab case.
    pub name: &'static str,
    /// The example in one sentence.
    pub description: &'static str,
    /// Runs the scenario in `place`, giving the accepter's name.
    pub run: fn(&Place) -> &'static str,
}

/// Each example's scenario.
pub fn scenarios() -> Vec<Scenario> {
    vec![Scenario {
        name: "claims",
        description: "Persons and a repository registered; claims of each kind proposed, with their edges, a context that a version binds, a draft amended, a supersession and a revision; versions accepted one and several at a time, rejected together and withdrawn.",
        run: claims,
    },
    Scenario {
        name: "narratives",
        description: "A narrative that includes claims and names an image, a note on a paragraph and the version that answers it, the outline of the design book, a narrative that includes a rejected version, whose batch Boom refuses, and a note on an invariant's statement that holds the words selected in it, with the invariant's next version, which answers it and which a person accepts.",
        run: narratives,
    },
    Scenario {
        name: "lineage",
        description: "A plan's approval that links another tool's entry, a version of a change record that links the approval with its files, and another tool's entry that links both.",
        run: lineage,
    },
    Scenario {
        name: "older-forms",
        description: "Entries as older booms wrote them: versions in the old form with scenarios, an accept of rule set 0 that names its version by name and version, a reject of rule set 1, imported versions with their history, a signed act of rule set 2, a reject of rule set 3, an older boom's event that carries a file in its blobs, a registration of rule set 4, a proposal of rule set 5, a signed accept of rule set 6, a signed accept of rule set 7, a signed accept of rule set 8, and an intent's proposal of rule set 9, which counts for nothing.",
        run: older_forms,
    },
    Scenario {
        name: "refused",
        description: "Entries that count for nothing, each in the form of its event: an accept by a key that the store does not register, a signature that does not verify, an accept of a version that the log does not hold, another tool's entry that links an entry that the log does not hold, an accept of rule set 6 that a person's registered passkey signs, and an owner's add of a key under rule set 7.",
        run: refused,
    },
    Scenario {
        name: "accepts-and-rejects",
        description: "Persons registered; a narrative accepted with the two versions that it includes, a cause accepted with the two new versions that name it, two rulings rejected in one entry, a ruling accepted alone, and a withdrawal and a newer draft, which close no batch.",
        run: accepts_and_rejects,
    },
    Scenario {
        name: "rounds",
        description: "A person's rounds: two notes on a narrative sent back, its next version that answers both accepted, a ruling dropped with no reason, and a ruling sent back with a reason and no note.",
        run: rounds,
    },
    Scenario {
        name: SEVERAL,
        description: "A person's acts on several batches at once, each one entry that one touch signs: two rulings of one origin accepted together, a narrative and a ruling of two origins sent back together with a note on each, and a narrative with a claim that it includes and a ruling that wait, with a note on each.",
        run: several_batches,
    },
    Scenario {
        name: "sends",
        description: "A person's notes sent in one act with no key: a note on the statement of an accepted invariant with the words selected in it and a note on a paragraph of an accepted narrative, sent together, and a note on an accepted decision, which stays not yet sent.",
        run: sends,
    },
    Scenario {
        name: "pages",
        description: "A narrative whose body holds a paragraph of each kind, a diagram, raw HTML and an image beside it, which includes an invariant that two of its paragraphs name and one that no paragraph names.",
        run: pages,
    },
    Scenario {
        name: "passkeys",
        description: "A person registered with a passkey's key, who accepts a ruling with the passkey's signature.",
        run: passkeys,
    },
    Scenario {
        name: "keys",
        description: "A person who holds a security key and a passkey and signs with each, until an owner removes the security key and its signature counts for nothing.",
        run: keys,
    },
    Scenario {
        name: "claims-by-level",
        description: "Two repositories registered; an invariant and an assumption of the whole system, a decision of both repositories, a term of one, a context of one repository and a context of both, each with an invariant that binds it, an accepted narrative of the whole system that includes the system's invariant, an open note on the decision, and a proposed invariant that waits.",
        run: claims_by_level,
    },
    Scenario {
        name: "cloud-acts",
        description: "A member's accept, send back and drop as the cloud writes them, each the judge's signed part signed by the member's passkey in a version 2 event, and a person's accept of their own ruling as the cloud writes it, which counts for nothing, so the ruling waits on another person.",
        run: cloud_acts,
    },
    Scenario {
        name: "intents",
        description: "Intents of a drive apart from the claims: an agent's draft superseded by a newer draft, which a person splits into two, accepting one and rejecting the other; a person's own intent, which an invariant names with the other intent in progress, marked done, reopened and marked done again; a person's own intent that they cancel; and an agent's intent that waits, which an agent's unsigned accept leaves waiting.",
        run: intents,
    },
    Scenario {
        name: STARTS,
        description: "A person's yes to two intents that starts one elaboration: an accept of each, both with the same digest of what the yes starts, signed with the rest; and an intent that waits, whose accept names what it starts.",
        run: starts,
    },
    Scenario {
        name: "relationships",
        description: "Four contexts and three terms accepted, and the relationships between the contexts: an accepted shared kernel of two equals; two accepted relationships of the same two contexts, each upstream of the other with a term of its own, one of them an open host service that also offers a published language; one that waits with a note on it, and with a signed note of rule set 12 that counts for nothing, since a note carries no signature from rule set 11; and one of another program that counts for nothing, since its term crosses already. A later version of a context leaves the two relationships that name it out of date, and an agent's invariant of rule set 11 waits.",
        run: relationships,
    },
    Scenario {
        name: "context-terms",
        description: "Terms of contexts: two contexts of a repository accepted, each with a body that says what it offers and leaves; a term that binds one of them, and one word with a term of the repository and a term of a context; a term moved from the repository to a context, whose accept takes the repository's term out of force; a move that waits; and an entry of another program whose term binds two contexts, which counts for nothing. An agent's invariant of rule set 12 waits.",
        run: context_terms,
    },
    Scenario {
        name: "context-map",
        description: "The context map of a shop: a repository with an invariant, a decision, an assumption and a term, a context of two repositories, and one with an invariant, a decision and an assumption; a customer and its supplier with a term that crosses and two claims behind it, one of them in a narrative; a shared kernel of two equals; a narrative that includes a relationship and one that binds a context; and a context and a relationship that wait, which the map leaves out.",
        run: context_map,
    },
    Scenario {
        name: "stopped",
        description: "A log whose tables stop: a person registered and an agent's invariant, then a person's answer to an intent in the words of version 6 of the store, which boom does not read, and another invariant after it. Each table and each other part is that of the events before the answer.",
        run: stopped,
    },
    Scenario {
        name: "correlation-ids",
        description: "Versions with a correlation id: two of one elaboration that two agents proposed, one of them with an intent, which a person accepted as one batch; a version of another id, which waits as a ruling; a version with none; an entry of rule set 13 with an id, which counts for nothing; and the elaboration's next batch, a relationship and a narrative that includes an invariant, with a note on the narrative.",
        run: correlation_ids,
    },
    Scenario {
        name: "layouts",
        description: "An outline whose text is its layout: a template for the drive and one for a repository, with pages of the whole system, of that repository and of another under their headings, a page under no heading, one whose heading its level lacks and one that the outline does not hold; an outline of rule set 13 whose body is any text, which a person rejected; and an outline of another program whose text names a repository that nobody registered, which counts for nothing.",
        run: layouts,
    },
    Scenario {
        name: "stopped-by-rule-set",
        description: "A log whose tables stop before an entry of a rule set that boom does not know: a person registered and an agent's invariant, then an agent's invariant of rule set 99, and another invariant after it. Each table and each other part is that of the events before the entry of rule set 99.",
        run: stopped_by_rule_set,
    },
    Scenario {
        name: "tiers",
        description: "The tiers of contexts: an accepted context that gives both, one that gives its testing tier alone and one that gives neither, a version of the first that waits, gives its path a lighter testing tier and holds a note, and a version of rule set 15 that gives a tier, which counts for nothing.",
        run: tiers,
    },
    Scenario {
        name: "supersessions",
        description: "Versions that supersede several claims, each with its reason: one whose accept took two invariants and a decision out of force, one that supersedes an invariant and a decision and waits, and one whose accept counts for nothing, since a claim that it supersedes moved on.",
        run: supersessions,
    },
    Scenario {
        name: "deprecations",
        description: "Claims that a person took out of force with nothing in their place: an invariant and a decision in one act, where a narrative still includes the invariant and a version that amends it waits; a narrative alone; an act that counts for nothing, since one of its claims moved on; and an act of rule set 15, which counts for nothing.",
        run: deprecations,
    }]
}

/// Writes each example of [`scenarios`]: one with no file from its
/// scenario, in a new place, and one whose file stands with its events as
/// written and its tables and batches made again from the replay.
#[test]
#[ignore = "writes examples/: run it by hand where the examples change"]
fn write_examples() {
    std::fs::create_dir_all(folder()).unwrap();
    for scenario in scenarios() {
        let path = folder().join(format!("{}.json", scenario.name));
        let (description, accepter, events) = if path.exists() {
            let example: Value =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            (
                example["description"].as_str().unwrap().to_owned(),
                example["accepter"].as_str().unwrap().to_owned(),
                example["events"].as_array().unwrap().clone(),
            )
        } else {
            let place = Place::new();
            let accepter = (scenario.run)(&place);
            let logged = place.opened().events().unwrap();
            let events: Vec<Value> = logged
                .iter()
                .map(|event| serde_json::to_value(event).unwrap())
                .collect();
            // The place's own tables are what the replay makes.
            let own = place
                .opened()
                .read(|db| Ok(made_of(db, scenario.name, accepter)))
                .unwrap();
            let made = replayed(scenario.name, &events, accepter);
            assert_eq!(
                own, made,
                "the place's tables are not what the replay of {} makes",
                scenario.name
            );
            (scenario.description.to_owned(), accepter.to_owned(), events)
        };
        let made = replayed(scenario.name, &events, &accepter);
        let file = File {
            description: &description,
            accepter: &accepter,
            events: &events,
            made: &made,
        };
        let mut text = serde_json::to_string_pretty(&file).unwrap();
        text.push('\n');
        std::fs::write(&path, text).unwrap();
    }
}

/// A body of Markdown for an example's version.
fn body(place: &Place, name: &str, text: &str) -> String {
    place.file(name, text)
}

/// The version that a `boom propose --json` gives.
fn version(answer: &Value) -> String {
    answer["version"].as_str().unwrap().to_owned()
}

/// Runs `args` with `--json`, asserting that it answers.
fn ran(place: &Place, args: &[&str]) -> Value {
    place.json(args)
}

/// The example `claims`: ada makes the store, registers bo and the
/// repository `shop`; an agent proposes claims of each kind with their
/// edges, a context that a version binds, a draft and its amendment, a
/// supersession and a revision; ada accepts one version and then several,
/// bo rejects two, and the agent withdraws one. A ruling and a revision
/// wait.
fn claims(place: &Place) -> &'static str {
    let ada = place.made();
    let bo = place.registered(&ada, "bo", 2);
    place.repo_added(&ada, "shop", "https://github.com/example/shop");
    let cents_body = body(
        place,
        "amounts-in-cents.md",
        "Breaks the rule:\n- an amount that is a float\n",
    );
    let cents = version(&ran(
        place,
        &[
            "propose",
            "invariant",
            "amounts-in-cents",
            "Every amount is kept in cents.",
            "--body",
            &cents_body,
            "--repository",
            "shop",
            "--provenance",
            "run-1",
        ],
    ));
    let fits = version(&ran(
        place,
        &[
            "propose",
            "assumption",
            "cents-fit-in-64-bits",
            "No amount exceeds 2^63 cents.",
            "--repository",
            "shop",
            "--provenance",
            "run-1",
        ],
    ));
    let decision_body = body(
        place,
        "money-is-an-integer.md",
        "## Context\n\nFloats round.\n\n## Options\n\n1. Integers of cents.\n   - Good: each sum is exact.\n2. Floats.\n   - Bad: a sum loses cents.\n\n## Decision\n\nChosen option: 1, because each sum is exact.\n\n## Consequences\n\n- Good: money is an integer of cents.\n",
    );
    let origin = body(
        place,
        "money-notes.md",
        "Notes from the session on money.\n",
    );
    let decision = version(&ran(
        place,
        &[
            "propose",
            "decision",
            "money-is-an-integer",
            "Money is an integer number of cents.",
            "--body",
            &decision_body,
            "--source",
            "amounts-in-cents",
            "--changes",
            "cents-fit-in-64-bits",
            "--origin",
            &origin,
            "--origin",
            "git:shop@9e8d7c6b5a4f3e2d1c0b9a8f7e6d5c4b3a2f1e0d:docs/money.md",
            "--origin",
            "elaboration:shop/money",
            "--repository",
            "shop",
            "--provenance",
            "run-1",
        ],
    ));
    let term = version(&ran(
        place,
        &[
            "propose",
            "term",
            "amount",
            "An amount is a number of cents and its currency.",
            "--replaces",
            "sum",
            "--replaces",
            "total",
            "--repository",
            "shop",
            "--provenance",
            "run-1",
        ],
    ));
    let billing = version(&ran(
        place,
        &[
            "propose",
            "context",
            "billing",
            "Billing issues the invoices.",
            "--path",
            "shop:src/billing/**",
            "--provenance",
            "run-1",
        ],
    ));
    let immutable = version(&ran(
        place,
        &[
            "propose",
            "invariant",
            "invoices-never-change",
            "An invoice never changes once it is issued.",
            "--context",
            "billing",
            "--provenance",
            "run-1",
        ],
    ));
    let draft = version(&ran(
        place,
        &[
            "propose",
            "invariant",
            "refunds-name-their-payment",
            "A refund names its payment.",
            "--repository",
            "shop",
            "--provenance",
            "run-1",
        ],
    ));
    let refunds = version(&ran(
        place,
        &[
            "propose",
            "invariant",
            "refunds-name-their-payment",
            "Each refund names the payment that it returns.",
            "--amends",
            &draft,
            "--provenance",
            "run-1",
        ],
    ));
    let tax = version(&ran(
        place,
        &[
            "propose",
            "assumption",
            "prices-include-tax",
            "Every price includes its tax.",
            "--repository",
            "shop",
            "--provenance",
            "run-1",
        ],
    ));
    let discounts = version(&ran(
        place,
        &[
            "propose",
            "invariant",
            "discounts-are-percentages",
            "A discount is a percentage of its price.",
            "--repository",
            "shop",
            "--provenance",
            "run-1",
        ],
    ));
    // ada accepts one version, and then several in one act.
    place.accepted("amounts-in-cents", &cents, &ada);
    ran(
        place,
        &[
            "accept",
            &format!("cents-fit-in-64-bits@{fits}"),
            &format!("money-is-an-integer@{decision}"),
            &format!("amount@{term}"),
            &format!("billing@{billing}"),
            &format!("refunds-name-their-payment@{refunds}"),
            "--key",
            &ada,
        ],
    );
    // bo rejects two versions in one act, and the agent withdraws one.
    ran(
        place,
        &[
            "reject",
            &format!("invoices-never-change@{immutable}"),
            &format!("prices-include-tax@{tax}"),
            "--reason",
            "Billing decides these.",
            "--key",
            &bo,
        ],
    );
    ran(
        place,
        &[
            "withdraw",
            &format!("discounts-are-percentages@{discounts}"),
            "--reason",
            "A duplicate of a rule of billing.",
            "--provenance",
            "run-1",
        ],
    );
    // A supersession and a revision wait on a person.
    ran(
        place,
        &[
            "supersede",
            "cents-fit-in-64-bits",
            "amounts-fit-in-128-bits",
            "No amount exceeds 2^127 cents.",
            "--reason",
            "Amounts in some currencies grow larger.",
            "--provenance",
            "run-1",
        ],
    );
    ran(
        place,
        &[
            "propose",
            "invariant",
            "money-names-its-currency",
            "Every amount names its currency.",
            "--repository",
            "shop",
            "--provenance",
            "run-2",
        ],
    );
    ran(
        place,
        &[
            "propose",
            "invariant",
            "amounts-in-cents",
            "Every amount is kept in cents of its currency.",
            "--amends",
            &cents,
            "--cause",
            "money-names-its-currency",
            "--provenance",
            "run-2",
        ],
    );
    "ada"
}

/// The example `accepts-and-rejects`: ada makes the store and registers
/// bo; ada accepts a narrative with the two proposed versions that it
/// includes, then a cause with the new version of each of the two that
/// names it; bo rejects two rulings in one entry with a reason; ada
/// accepts one ruling alone; the agent withdraws a version, and a newer
/// draft supersedes a draft, which waits.
fn accepts_and_rejects(place: &Place) -> &'static str {
    let ada = place.made();
    let bo = place.registered(&ada, "bo", 2);
    // A narrative accepted with the two versions that it includes.
    let status = place.proposed(
        "status-read-from-events",
        "A record never holds its status.",
    );
    let cents = place.proposed("amounts-in-cents", "Every amount is kept in cents.");
    let story_body = body(
        place,
        "money-end-to-end.md",
        "# Money, end to end

A record never holds its status, and every amount is kept in cents.
",
    );
    let story = version(&ran(
        place,
        &[
            "propose",
            "narrative",
            "money-end-to-end",
            "Money, end to end",
            "--body",
            &story_body,
            "--includes",
            "status-read-from-events",
            "--includes",
            "amounts-in-cents",
            "--provenance",
            "run-1",
        ],
    ));
    place.accepted("money-end-to-end", &story, &ada);
    // A cause accepted with the two new versions that name it.
    let cause = place.proposed(
        "money-names-its-currency",
        "Every amount names its currency.",
    );
    for (name, statement, base) in [
        (
            "status-read-from-events",
            "No record holds its status, and each reads it from its events.",
            &status,
        ),
        (
            "amounts-in-cents",
            "Every amount is kept in cents of its currency.",
            &cents,
        ),
    ] {
        ran(
            place,
            &[
                "propose",
                "invariant",
                name,
                statement,
                "--amends",
                base,
                "--cause",
                "money-names-its-currency",
                "--provenance",
                "run-2",
            ],
        );
    }
    ran(
        place,
        &[
            "accept",
            "--cause",
            &format!("money-names-its-currency@{cause}"),
            "--key",
            &ada,
        ],
    );
    // Two rulings rejected in one entry, with a reason.
    let tax = place.proposed("prices-include-tax", "Every price includes its tax.");
    let discounts = place.proposed(
        "discounts-are-percentages",
        "A discount is a percentage of its price.",
    );
    ran(
        place,
        &[
            "reject",
            &format!("prices-include-tax@{tax}"),
            &format!("discounts-are-percentages@{discounts}"),
            "--reason",
            "Billing decides these.",
            "--key",
            &bo,
        ],
    );
    // A ruling accepted alone.
    let refunds = place.proposed("refunds-name-their-payment", "A refund names its payment.");
    place.accepted("refunds-name-their-payment", &refunds, &ada);
    // A withdrawal, and a newer draft that supersedes a draft: neither
    // closes a batch.
    let duplicate = place.proposed("invoices-are-numbered", "Each invoice has a number.");
    ran(
        place,
        &[
            "withdraw",
            &format!("invoices-are-numbered@{duplicate}"),
            "--reason",
            "A duplicate of a rule of billing.",
            "--provenance",
            "run-1",
        ],
    );
    let draft = place.proposed("invoices-never-change", "An invoice never changes.");
    place.amended(
        "invoices-never-change",
        "An invoice never changes once it is issued.",
        &draft,
    );
    "ada"
}

/// Whether `name` is kebab case.
fn kebab(name: &str) -> bool {
    boom::claim::check_name(name).is_ok()
}

/// `examples/` holds one example at least, each entry a file `<name>.json` whose name is kebab case,
/// each holding `description`, `accepter`, `events`, `tables`, `waiting`,
/// `closed`, `pages`, `unsent`, `sends`, `book`, `levels` and `acts`.
#[test]
fn the_examples_folder() {
    let mut names = Vec::new();
    let mut wrong = Vec::new();
    for entry in std::fs::read_dir(folder()).unwrap() {
        let entry = entry.unwrap();
        let file_name = entry.file_name().to_string_lossy().into_owned();
        let Some(name) = file_name.strip_suffix(".json") else {
            wrong.push(format!("{file_name} is no <name>.json"));
            continue;
        };
        if !entry.file_type().unwrap().is_file() {
            wrong.push(format!("{file_name} is no file"));
        }
        if !kebab(name) {
            wrong.push(format!("{file_name}: {name} is not kebab case"));
        }
        names.push(name.to_owned());
    }
    assert!(!names.is_empty(), "examples/ holds no example");
    for (name, example) in examples() {
        let Some(object) = example.as_object() else {
            wrong.push(format!("{name}.json holds no object"));
            continue;
        };
        let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
        keys.sort_unstable();
        if keys
            != [
                "accepter",
                "acts",
                "book",
                "closed",
                "description",
                "events",
                "levels",
                "pages",
                "sends",
                "tables",
                "unsent",
                "waiting",
            ]
        {
            wrong.push(format!("{name}.json holds {keys:?}"));
        }
        let typed = example["description"].is_string()
            && example["accepter"].is_string()
            && example["events"].is_array()
            && example["tables"].is_object()
            && example["waiting"].is_array()
            && example["closed"].is_array()
            && example["pages"].is_array()
            && example["unsent"].is_array()
            && example["sends"].is_array()
            && example["book"].is_object()
            && example["levels"].is_array()
            && example["acts"].is_array();
        if !typed {
            wrong.push(format!("{name}.json holds a field of another type"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Each example's numbers run from 1 with no gap, each `parent` is the number before it, each
/// event holds to its schema, and each signed part to its entry's
/// definition; the event of `stopped` that boom does not read holds to its
/// published file.
#[test]
fn the_events_of_each_example() {
    let mut wrong = Vec::new();
    for (name, example) in examples() {
        for (at, event) in example["events"].as_array().unwrap().iter().enumerate() {
            let number = at as u64 + 1;
            let event_name = event["name"].as_str().unwrap_or_default();
            if event["number"].as_u64() != Some(number) {
                wrong.push(format!(
                    "{name}: event {number} is numbered {}",
                    event["number"]
                ));
            }
            if event["parent"].as_u64() != Some(number - 1) {
                wrong.push(format!(
                    "{name}: event {number} names the parent {}",
                    event["parent"]
                ));
            }
            // The event that stops the example's tables.
            if name == "stopped" && event_name == "v6.IntentAnswered" {
                if let Err(why) = boom::events::check(event_name, &event["args"]) {
                    wrong.push(format!("{name}: event {number}: {why:?}"));
                }
                continue;
            }
            if let Err(why) =
                boom::entry::held_to_schema(event_name, &event["args"], boom::checkers::own())
            {
                wrong.push(format!("{name}: event {number}: {why}"));
            }
            let signed = event["args"]["signed"].as_str().unwrap_or_default();
            if let Err(why) = boom::entry::held_to_definition(event_name, signed) {
                wrong.push(format!("{name}: event {number}: {why}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A copy of `claims` whose row of the table `claims` names another `standing` differs from
/// what boom makes of its events, and the difference names the example,
/// the table and the row.
#[test]
fn a_row_that_boom_does_not_make() {
    let (_, example) = examples()
        .into_iter()
        .find(|(name, _)| name == "claims")
        .expect("examples/ holds claims");
    let made = replayed(
        "claims",
        example["events"].as_array().unwrap(),
        example["accepter"].as_str().unwrap(),
    );
    assert_eq!(difference("claims", &example, &made), None);
    let mut copy = example.clone();
    let rows = copy["tables"]["claims"].as_array_mut().unwrap();
    let at = rows
        .iter()
        .position(|row| row["standing"].is_string())
        .expect("a claim of claims stands");
    rows[at]["standing"] = Value::String("000000000000".to_owned());
    let changed = rows[at].to_string();
    let found = difference("claims", &copy, &made).expect("the copy differs");
    assert!(found.contains("the example claims"), "{found}");
    assert!(found.contains("the table claims"), "{found}");
    assert!(found.contains(&format!("row {}", at + 1)), "{found}");
    assert!(found.contains(&changed), "{found}");
}

/// The example `narratives`: an agent proposes two invariants and the
/// narrative `boom-end-to-end`, which includes them and names an image;
/// ada notes a paragraph, and a new version answers the note; the outline
/// of the design book holds the narrative; ada rejects an invariant that
/// the narrative `pricing` includes. The narrative's batch waits, and the
/// batch of `pricing`, which Boom refuses.
fn narratives(place: &Place) -> &'static str {
    let ada = place.made();
    let status = version(&ran(
        place,
        &[
            "propose",
            "invariant",
            "status-read-from-events",
            "A record never holds its status.",
            "--provenance",
            "run-1",
        ],
    ));
    ran(
        place,
        &[
            "propose",
            "invariant",
            "persons-sign-their-acts",
            "A person signs each act with a security key.",
            "--provenance",
            "run-1",
        ],
    );
    let folder = place.dir.path().join("narrative");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("parts.svg"),
        r#"<svg xmlns="http://www.w3.org/2000/svg"><text>agent, person, store</text></svg>"#,
    )
    .unwrap();
    let first = folder.join("boom-end-to-end.md");
    std::fs::write(
        &first,
        "# Boom, end to end\n\nAn agent proposes and a person accepts.\n\n![The parts](parts.svg)\n\nA record never holds its status.\n",
    )
    .unwrap();
    let first = super::support::path_arg(&first);
    let v1 = version(&ran(
        place,
        &[
            "propose",
            "narrative",
            "boom-end-to-end",
            "Boom, end to end",
            "--body",
            &first,
            "--includes",
            "status-read-from-events",
            "--includes",
            "persons-sign-their-acts",
            "--provenance",
            "run-1",
        ],
    ));
    let note = place.noted(
        &format!("boom-end-to-end@{v1}"),
        2,
        "Say who accepts, and with what.",
    )["note"]
        .as_str()
        .unwrap()
        .to_owned();
    let second = folder.join("boom-end-to-end-2.md");
    std::fs::write(
        &second,
        "# Boom, end to end\n\nAn agent proposes, and a person accepts with a security key.\n\n![The parts](parts.svg)\n\nA record never holds its status.\n",
    )
    .unwrap();
    let second = super::support::path_arg(&second);
    let answer = format!("{note}=The paragraph names the person and the key.");
    ran(
        place,
        &[
            "propose",
            "narrative",
            "boom-end-to-end",
            "Boom, end to end",
            "--body",
            &second,
            "--amends",
            &v1,
            "--answers",
            &answer,
            "--includes",
            "status-read-from-events",
            "--includes",
            "persons-sign-their-acts",
            "--provenance",
            "run-2",
        ],
    );
    ran(
        place,
        &[
            "propose",
            "outline",
            "the-design-book",
            "The design book",
            "--view",
            "book",
            "--narrative",
            "boom-end-to-end",
            "--provenance",
            "run-1",
        ],
    );
    let prices = version(&ran(
        place,
        &[
            "propose",
            "invariant",
            "prices-are-final",
            "A price never changes once it is shown.",
            "--provenance",
            "run-1",
        ],
    ));
    ran(
        place,
        &[
            "reject",
            &format!("prices-are-final@{prices}"),
            "--reason",
            "Prices change with the currency.",
            "--key",
            &ada,
        ],
    );
    place.narrative(
        "pricing",
        "How prices are shown",
        "# Pricing\n\nA price is shown in its currency.\n",
        &["--includes", &format!("prices-are-final@{prices}")],
    );
    // chuck's note on the statement of an invariant, on the words he
    // selected in it, and the invariant's next version, which answers it
    // and which ada accepts
    // (a-note-is-on-a-paragraph-of-any-claims-version).
    place.registered(&ada, "chuck", 3);
    let log = version(&ran(
        place,
        &[
            "propose",
            "invariant",
            "a-store-keeps-one-log",
            "A store keeps one log of its events.",
            "--provenance",
            "run-1",
        ],
    ));
    let noted = ran(
        place,
        &[
            "note",
            &format!("a-store-keeps-one-log@{log}"),
            "--paragraph",
            "0",
            "--selected",
            "one log",
            "Say whose log.",
            "--person",
            "chuck",
        ],
    );
    let answer = format!(
        "{}=It names the drive's store.",
        noted["note"].as_str().unwrap()
    );
    let next = version(&ran(
        place,
        &[
            "propose",
            "invariant",
            "a-store-keeps-one-log",
            "A drive's store keeps one log of its events.",
            "--amends",
            &log,
            "--answers",
            &answer,
            "--provenance",
            "run-2",
        ],
    ));
    ran(
        place,
        &[
            "accept",
            &format!("a-store-keeps-one-log@{next}"),
            "--key",
            &ada,
        ],
    );
    assert!(!status.is_empty());
    "ada"
}

/// The example `lineage`: ada accepts an invariant; another tool appends
/// the end of an elaboration; ada approves a plan that links it and covers
/// the invariant; an agent records a version of a change record that
/// links the approval, with its files; and another tool appends its
/// landing, linking the approval and the change record.
fn lineage(place: &Place) -> &'static str {
    let ada = place.made();
    let status = version(&ran(
        place,
        &[
            "propose",
            "invariant",
            "status-read-from-events",
            "A record never holds its status.",
            "--provenance",
            "run-1",
        ],
    ));
    place.accepted("status-read-from-events", &status, &ada);
    let ended = ran(
        place,
        &[
            "append",
            "sounding.elaboration-ended",
            "--provenance",
            "sounding run-7",
        ],
    )["act_hash"]
        .as_str()
        .unwrap()
        .to_owned();
    let plan = place.file("plan.md", "# The plan\n\nOne unit: contexts.\n");
    ran(
        place,
        &[
            "approve",
            &plan,
            "--link",
            &ended,
            "--covers",
            "status-read-from-events",
            "--key",
            &ada,
        ],
    );
    let approval = place.log().last().unwrap()["act_hash"]
        .as_str()
        .unwrap()
        .to_owned();
    let root = place.dir.path().join("openspec/changes/contexts-own-paths");
    std::fs::create_dir_all(root.join("specs/change-records")).unwrap();
    std::fs::write(
        root.join("proposal.md"),
        "## Why\n\nA context owns its paths.\n",
    )
    .unwrap();
    std::fs::write(root.join("design.md"), "Contexts own paths.\n").unwrap();
    std::fs::write(root.join("tasks.md"), "- [x] 1.1 Build it\n").unwrap();
    std::fs::write(
        root.join("specs/change-records/spec.md"),
        "## ADDED Requirements\n",
    )
    .unwrap();
    ran(
        place,
        &[
            "record",
            "change",
            "boom:contexts-own-paths",
            "--approval",
            &approval,
            "--unit",
            "contexts",
            "--bolt",
            "b-12",
            "--covers",
            "status-read-from-events",
            "--origin",
            "git:boom@9e8d7c6b5a4f3e2d1c0b9a8f7e6d5c4b3a2f1e0d:openspec/changes/contexts-own-paths",
            "--provenance",
            "run-1",
        ],
    );
    let recorded = place.log().last().unwrap()["act_hash"]
        .as_str()
        .unwrap()
        .to_owned();
    let content = place.file(
        "landed.json",
        r#"{"bolt":"b-12","revision":"9e8d7c6b5a4f3e2d1c0b9a8f7e6d5c4b3a2f1e0d"}"#,
    );
    ran(
        place,
        &[
            "append",
            "sluice.landed",
            "--link",
            &approval,
            "--link",
            &recorded,
            "--content",
            &content,
            "--provenance",
            "sluice host deneb",
        ],
    );
    "ada"
}

/// An agent's proposal of a first version of the invariant `name` in the
/// old form, with `scenarios`, written under the rule set `rules`.
fn old_proposal(name: &str, statement: &str, scenarios: &[&str], rules: u32) -> boom::entry::Entry {
    boom::entry::Entry {
        at: 1_763_424_100,
        rules,
        read: None,
        actor: boom::entry::Actor::Agent {
            provenance: "run-1".to_owned(),
        },
        act: boom::entry::Act::Proposed {
            claim: Box::new(boom::claim::Proposal::new(
                boom::claim::Kind::Invariant,
                name,
                statement,
                scenarios
                    .iter()
                    .map(|scenario| (*scenario).to_owned())
                    .collect(),
                None,
                None,
                None,
            )),
            imported: None,
            attach: None,
            correlation: None,
        },
    }
}

/// The version of a proposal's entry.
fn proposed_version(entry: &boom::entry::Entry) -> String {
    let boom::entry::Act::Proposed { claim, .. } = &entry.act else {
        panic!("{entry:?} is no proposal")
    };
    claim.version.clone()
}

/// `person`'s act `act`, written under the rule set `rules`.
fn persons(person: &str, act: boom::entry::Act, rules: u32) -> boom::entry::Entry {
    boom::entry::Entry {
        at: 1_763_424_200,
        rules,
        read: None,
        actor: boom::entry::Actor::Person(person.to_owned()),
        act,
    }
}

/// The example `older-forms`: entries made by hand as older booms wrote
/// them, each one that counts but an intent's proposal of rule set 9,
/// before intents came.
fn older_forms(place: &Place) -> &'static str {
    use boom::entry::{Act, Blob, Event, Named};
    let ada = place.made();
    let key = Path::new(&ada);
    // A version in the old form, with scenarios, and ada's accept of rule
    // set 0, which names no rule set and names its version by `name` and
    // `version`.
    let money = old_proposal(
        "money-has-currency",
        "Every amount names its currency.",
        &["Given an amount, it names its currency."],
        0,
    );
    place.append_by_hand(&money, None);
    place.append_by_hand(
        &persons(
            "ada",
            Act::accepted("money-has-currency", &proposed_version(&money)),
            0,
        ),
        Some(key),
    );
    // A reject of rule set 1.
    let floats = old_proposal(
        "amounts-are-floats",
        "Amounts are kept as floats.",
        &["Given an amount, it is a float."],
        1,
    );
    place.append_by_hand(&floats, None);
    place.append_by_hand(
        &persons(
            "ada",
            Act::Rejected {
                versions: vec![Named {
                    name: "amounts-are-floats".to_owned(),
                    version: proposed_version(&floats),
                }],
                reason: "Floats round.".to_owned(),
                round: None,
            },
            1,
        ),
        Some(key),
    );
    // A signed act of rule set 2, which names how far ada had read and her
    // last signed act.
    let refunds = old_proposal(
        "refunds-name-their-payment",
        "A refund names its payment.",
        &[],
        2,
    );
    place.append_by_hand(&refunds, None);
    place.append_by_hand(
        &persons(
            "ada",
            Act::accepted("refunds-name-their-payment", &proposed_version(&refunds)),
            2,
        ),
        Some(key),
    );
    // A reject of rule set 3, which says no round.
    let floats_again = old_proposal(
        "amounts-are-strings",
        "Amounts are kept as strings.",
        &[],
        3,
    );
    place.append_by_hand(&floats_again, None);
    place.append_by_hand(
        &persons(
            "ada",
            Act::Rejected {
                versions: vec![Named {
                    name: "amounts-are-strings".to_owned(),
                    version: proposed_version(&floats_again),
                }],
                reason: "Strings do not add.".to_owned(),
                round: None,
            },
            3,
        ),
        Some(key),
    );
    // Imported versions, one with its history.
    let folder = place.folder(
        "adr",
        &[
            (
                "0002-amounts-as-floats.md",
                "---\nstatus: superseded by [ADR-0003](0003-amounts-in-cents.md)\ndate: 2026-01-03\ndecision-makers:\n- ada\n---\n\n# Amounts are floats\n\nAmounts are kept as floats.\n",
            ),
            (
                "0003-amounts-in-cents.md",
                "---\nstatus: accepted\ndate: 2026-01-04\ndecision-makers: ada\n---\n\n# Amounts are kept in cents\n\n## Context\n\nFloats round.\n\n## Decision\n\nEvery amount is an integer of cents.\n",
            ),
        ],
    );
    let drafts = place.file(
        "drafts.json",
        &serde_json::json!({
            "format": "boom-import-drafts/2",
            "records": {"0003-amounts-in-cents.md": {}},
        })
        .to_string(),
    );
    ran(
        place,
        &[
            "import",
            "adr",
            &folder,
            "--repository",
            "shop",
            "--drafts",
            &drafts,
            "--provenance",
            "run-1",
        ],
    );
    // An older boom's event, with no files, that carries the file that its
    // entry names in its blobs.
    let mockup: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\">the parts</svg>\n";
    let mut parts = old_proposal("parts-are-drawn", "Each part is drawn.", &[], 2);
    if let Act::Proposed { claim, .. } = &mut parts.act {
        claim.origin = vec![boom::claim::Origin::File {
            name: "parts.svg".to_owned(),
            fingerprint: boom::sha256_hex(mockup),
        }];
        claim.version = claim.fingerprint(None);
    }
    let event = Event {
        files: None,
        ..Event::of(&parts.signed_part(), None, &[Blob::of(mockup)])
    };
    place.commit_by_hand(&[event]);
    // ada's registration of bo under rule set 4, the rule set before a
    // note is on any claim.
    let bo = place.key("bo", 2);
    let bo_key = boom::sign::read_public_key(Path::new(&format!("{bo}.pub"))).unwrap();
    place.append_by_hand(
        &persons(
            "ada",
            Act::Registered {
                person: "bo".to_owned(),
                key: boom::sign::key_line(&bo_key),
                owner: false,
            },
            4,
        ),
        Some(key),
    );
    // An agent's proposal under rule set 5, the rule set before a person
    // sends.
    place.append_by_hand(
        &old_proposal(
            "prices-are-shown-in-their-currency",
            "A price is shown in its currency.",
            &[],
            5,
        ),
        None,
    );
    // ada's signed accept of rule set 6, the rule set before a passkey
    // signs, of an agent's proposal of rule set 6.
    let names = old_proposal(
        "currencies-are-named-by-iso-code",
        "A currency is named by its ISO 4217 code.",
        &[],
        6,
    );
    place.append_by_hand(&names, None);
    place.append_by_hand(
        &persons(
            "ada",
            Act::accepted(
                "currencies-are-named-by-iso-code",
                &proposed_version(&names),
            ),
            6,
        ),
        Some(key),
    );
    // ada's signed accept of rule set 7, the rule set before an owner adds
    // or removes a key, of an agent's proposal of rule set 7.
    let codes = old_proposal(
        "currency-codes-are-upper-case",
        "A currency's code is written in upper case.",
        &[],
        7,
    );
    place.append_by_hand(&codes, None);
    place.append_by_hand(
        &persons(
            "ada",
            Act::accepted("currency-codes-are-upper-case", &proposed_version(&codes)),
            7,
        ),
        Some(key),
    );
    // ada's signed accept of rule set 8, from which an owner adds or
    // removes a key, of an agent's proposal of rule set 8.
    let symbols = old_proposal(
        "currency-symbols-follow-the-amount",
        "A currency's symbol follows its amount.",
        &[],
        8,
    );
    place.append_by_hand(&symbols, None);
    place.append_by_hand(
        &persons(
            "ada",
            Act::accepted(
                "currency-symbols-follow-the-amount",
                &proposed_version(&symbols),
            ),
            8,
        ),
        Some(key),
    );
    // An agent's proposal of an intent under rule set 9, the rule set
    // before intents, which counts for nothing.
    place.append_by_hand(
        &boom::entry::Entry {
            at: 1_763_424_300,
            rules: boom::judge::INTENTS - 1,
            read: None,
            actor: boom::entry::Actor::Agent {
                provenance: "run-1".to_owned(),
            },
            act: Act::IntentProposed {
                intent: Box::new(boom::intent::version(
                    "currencies-convert-at-the-days-rate",
                    None,
                    "Each amount converts at the day's rate.",
                    None,
                    None,
                )),
            },
        },
        None,
    );
    "ada"
}

/// The example `intents`: an agent proposes `checkout-in-under-a-minute`
/// and a newer draft of it, which ada splits into two intents, accepting
/// one and rejecting the other; ada opens `orders-ship-in-a-day` by her
/// own version, an agent proposes an invariant that names both intents in
/// progress, and ada marks `orders-ship-in-a-day` done, reopens it and
/// marks it done again; ada opens `gift-wrap-at-checkout` and cancels it;
/// an agent proposes `returns-within-a-month`, which waits, and an agent's
/// unsigned accept of it counts for nothing
/// (boom-keeps-each-intent;
/// a-person-accepts-rejects-or-splits-an-intents-version;
/// a-reader-names-each-event-by-its-stores-generated-definition).
fn intents(place: &Place) -> &'static str {
    let ada = place.made();
    let checkout = "checkout-in-under-a-minute";
    let first = version(&ran(
        place,
        &[
            "intent",
            "propose",
            checkout,
            "Users complete checkout in under a minute.",
            "--provenance",
            "run-1",
        ],
    ));
    let words = body(
        place,
        "checkout.md",
        "Checkout takes one page, and each payment one tap.\n",
    );
    let draft = version(&ran(
        place,
        &[
            "intent",
            "propose",
            checkout,
            "Users complete checkout in under a minute, on any device.",
            "--amends",
            &first,
            "--body",
            &words,
            "--provenance",
            "run-1",
        ],
    ));
    ran(
        place,
        &[
            "intent",
            "split",
            &format!("{checkout}@{draft}"),
            "--into",
            "card-checkout-in-under-a-minute=A card payment completes checkout in under a minute.",
            "--into",
            "wallet-checkout-in-under-a-minute=A wallet payment completes checkout in under a minute.",
            "--key",
            &ada,
        ],
    );
    ran(
        place,
        &[
            "intent",
            "accept",
            "card-checkout-in-under-a-minute",
            "--key",
            &ada,
        ],
    );
    ran(
        place,
        &[
            "intent",
            "reject",
            "wallet-checkout-in-under-a-minute",
            "--key",
            &ada,
        ],
    );
    ran(
        place,
        &[
            "intent",
            "propose",
            "orders-ship-in-a-day",
            "Each order ships within a day.",
            "--key",
            &ada,
        ],
    );
    ran(
        place,
        &[
            "propose",
            "invariant",
            "each-paid-order-ships-in-a-day",
            "Each paid order ships within a day of its payment.",
            "--intent",
            "orders-ship-in-a-day",
            "--intent",
            "card-checkout-in-under-a-minute",
            "--system",
            "--provenance",
            "run-1",
        ],
    );
    for act in ["done", "reopen", "done"] {
        ran(
            place,
            &["intent", act, "orders-ship-in-a-day", "--key", &ada],
        );
    }
    ran(
        place,
        &[
            "intent",
            "propose",
            "gift-wrap-at-checkout",
            "A buyer wraps a gift at checkout.",
            "--key",
            &ada,
        ],
    );
    ran(
        place,
        &["intent", "cancel", "gift-wrap-at-checkout", "--key", &ada],
    );
    let waits = version(&ran(
        place,
        &[
            "intent",
            "propose",
            "returns-within-a-month",
            "A buyer returns an order within a month.",
            "--provenance",
            "run-2",
        ],
    ));
    // An agent's accept, with no signature, which only a person gives.
    let accept = boom::entry::Entry {
        at: 1_763_424_000,
        rules: boom::judge::RULES,
        read: Some(boom::entry::Read {
            read_up_to: boom::entry::ReadUpTo {
                number: 1,
                head: "ab".repeat(32),
            },
            signers_last_act: None,
        }),
        actor: boom::entry::Actor::Agent {
            provenance: "run-2".to_owned(),
        },
        act: boom::entry::Act::IntentAnswered {
            name: "returns-within-a-month".to_owned(),
            version: waits,
            answer: boom::entry::IntentAnswer::Accept,
            starts: None,
            into: Vec::new(),
        },
    };
    place.commit_by_hand(&[boom::entry::Event::of(&accept.signed_part(), None, &[])]);
    "ada"
}

/// The example `starts`: an agent proposes three intents, and ada accepts
/// two of them with one yes, which starts one elaboration: an accept of
/// each, as the judge gives it for a page, both with the digest of the whole
/// (every-answer-to-a-decision-is-a-signed-claim).
fn starts(place: &Place) -> &'static str {
    let ada = place.made();
    let proposed = [
        (
            "refunds-reach-the-buyer",
            "Each refund reaches its buyer within a day.",
        ),
        (
            "checkout-in-under-a-minute",
            "Users complete checkout in under a minute.",
        ),
        ("orders-ship-in-a-day", "Each order ships within a day."),
    ]
    .map(|(name, subject)| {
        let answer = ran(
            place,
            &["intent", "propose", name, subject, "--provenance", "run-1"],
        );
        (name, version(&answer))
    });
    let accepted = &proposed[..2];
    let named: Vec<String> = accepted
        .iter()
        .map(|(name, version)| format!("{name}@{version}"))
        .collect();
    let digest = started(&named.iter().map(String::as_str).collect::<Vec<_>>());
    for (name, version) in accepted {
        let given = place
            .opened()
            .read(|db| {
                let (fixed, at) = last_of(db);
                let asked = json!({
                    "act": "accept",
                    "intent": name,
                    "version": version,
                    "person": "ada",
                    "at": at,
                    "fixed": fixed,
                    "starts": digest,
                });
                Ok(given_act(db, STARTS, &asked))
            })
            .unwrap();
        let signed = given["signed"].as_str().unwrap();
        let signature = place
            .keys
            .sign_with(Path::new(&ada), "boom", signed.as_bytes());
        place.synced_by_hand(&[boom::entry::Event::of(signed, Some(&signature), &[])]);
    }
    "ada"
}

/// The example `tiers`: ada accepts the context `payments` with both tiers,
/// `billing` with a testing tier and `search` with neither; an agent
/// proposes a version of `payments` with a lighter testing tier, which
/// waits with ada's note on its statement; and another program commits a
/// tier of rule set 15, which counts for nothing
/// (a-context-can-hold-its-own-planning-level).
fn tiers(place: &Place) -> &'static str {
    let ada = place.made();
    let context = |name: &str, statement: &str, extra: &[&str]| {
        let glob = format!("shop:src/{name}/**");
        let mut args = vec!["propose", "context", name, statement, "--path", &glob];
        args.extend(extra);
        args.extend(["--provenance", "run-1"]);
        version(&ran(place, &args))
    };
    let statement = "Payments charges a customer's card and refunds it.";
    let payments = context(
        "payments",
        statement,
        &["--testing-tier", "critical", "--planning-tier", "manual"],
    );
    place.accepted("payments", &payments, &ada);
    let billing = context(
        "billing",
        "Billing issues the invoices.",
        &["--testing-tier", "standard"],
    );
    place.accepted("billing", &billing, &ada);
    let search = context("search", "Search finds the shop's goods.", &[]);
    place.accepted("search", &search, &ada);
    let waits = context(
        "payments",
        statement,
        &[
            "--testing-tier",
            "standard",
            "--planning-tier",
            "manual",
            "--amends",
            &payments,
        ],
    );
    place.noted(
        &format!("payments@{waits}"),
        0,
        "Say why a refund needs fewer tests now.",
    );
    // A tier of rule set 15, before a context gave one.
    let entry = boom::entry::Entry {
        at: 1_763_424_000,
        rules: boom::judge::TIERS - 1,
        read: None,
        actor: boom::entry::Actor::Agent {
            provenance: "run-2".to_owned(),
        },
        act: boom::entry::Act::Proposed {
            claim: Box::new(
                boom::claim::Proposal::context(
                    "shipping",
                    "Shipping sends each parcel.",
                    None,
                    None,
                    &["shop:src/shipping/**".to_owned()],
                )
                .giving_tiers(None, Some(boom::tier::PlanningTier::Auto)),
            ),
            imported: None,
            attach: Some(boom::entry::Attach {
                repositories: vec!["shop".to_owned()],
                contexts: Vec::new(),
            }),
            correlation: None,
        },
    };
    place.commit_by_hand(&[boom::entry::Event::of(&entry.signed_part(), None, &[])]);
    "ada"
}

/// The example `supersessions`: ada accepts two invariants and a decision
/// of `shop`, and then an invariant that supersedes the three; an
/// invariant that supersedes an accepted invariant and an accepted
/// decision waits; and ada accepts a newer version of one of two claims
/// that another version supersedes, so her accept of that version counts
/// for nothing
/// (boom-publishes-example-ledgers-that-its-tests-replay).
fn supersessions(place: &Place) -> &'static str {
    let ada = place.made();
    let accepted = |kind: &str, name: &str, words: &str| {
        let claim = place.of_shop(kind, name, words, &[]);
        ran(place, &["accept", &claim, "--key", &ada]);
        claim
    };
    let superseding = |name: &str, words: &str, claims: [(&str, &str); 2]| {
        let given = claims.map(|(claim, reason)| format!("{claim}={reason}"));
        place.of_shop(
            "invariant",
            name,
            words,
            &["--supersedes", &given[0], "--supersedes", &given[1]],
        )
    };
    let three = place.three_of_shop(&ada);
    let retiring = place.retiring(&three);
    ran(place, &["accept", &retiring, "--key", &ada]);
    // One version supersedes an invariant and a decision, and waits.
    let shown = accepted(
        "invariant",
        "prices-are-shown-with-tax",
        "Each price is shown with its tax.",
    );
    let monthly = accepted(
        "decision",
        "prices-change-each-month",
        "The shop changes its prices one time each month.",
    );
    superseding(
        "the-catalog-gives-each-price",
        "Each price that a buyer sees is the catalog's price at that moment.",
        [
            (&shown, "The catalog's price holds its tax."),
            (&monthly, "The catalog changes a price at any moment."),
        ],
    );
    // One of the two claims that a version supersedes moves on, so ada's
    // accept of the version, which another program commits, counts for
    // nothing.
    let stock = accepted(
        "invariant",
        "stock-is-counted-each-night",
        "The stock is counted each night.",
    );
    let shelves = accepted(
        "invariant",
        "each-shelf-has-one-product",
        "Each shelf holds one product.",
    );
    let counting = superseding(
        "each-sale-changes-the-stock",
        "Each sale changes the count of its product at once.",
        [
            (&stock, "Each sale counts the stock."),
            (&shelves, "The count is by product, not by shelf."),
        ],
    );
    let (name, version) = shelves.split_once('@').unwrap();
    let next = place.amended(name, "Each shelf holds one product or none.", version);
    place.accepted(name, &next, &ada);
    let (name, version) = counting.split_once('@').unwrap();
    place.append_by_hand(
        &persons(
            "ada",
            boom::entry::Act::accepted(name, version),
            boom::judge::RULES,
        ),
        Some(Path::new(&ada)),
    );
    "ada"
}
/// The example `deprecations`: ada accepts three claims of `shop` and two
/// narratives, one of which includes the first claim; a version that amends
/// the first waits; she takes the first and the third out of force in one
/// act, and then the narrative that includes nothing. Another program's act
/// on an old version of the second claim and on an accepted claim counts for
/// nothing, and so does one of rule set 15
/// (boom-supersede-retires-an-accepted-claim).
fn deprecations(place: &Place) -> &'static str {
    let ada = place.made();
    let three = place.three_of_shop(&ada);
    let narrative = |name: &str, title: &str, extra: &[&str]| {
        let given = place.narrative(name, title, super::support::NARRATIVE, extra);
        let narrative = format!("{name}@{}", version(&given));
        ran(place, &["accept", &narrative, "--key", &ada]);
        narrative
    };
    narrative(
        "refunds-end-to-end",
        "Refunds, end to end",
        &["--includes", &three[0]],
    );
    let alone = narrative("how-a-clerk-refunds", "How a clerk refunds", &[]);
    let (name, first) = three[0].split_once('@').unwrap();
    place.amended(name, "No refund is over what its order cost.", first);
    let why = "The shop gives no refund by hand any more.";
    ran(
        place,
        &[
            "deprecate",
            &three[0],
            &three[2],
            "--reason",
            why,
            "--key",
            &ada,
        ],
    );
    ran(
        place,
        &["deprecate", &alone, "--reason", why, "--key", &ada],
    );
    let kept = place.of_shop(
        "invariant",
        "a-price-holds-its-tax",
        "A price holds its tax.",
        &[],
    );
    ran(place, &["accept", &kept, "--key", &ada]);
    let (name, second) = three[1].split_once('@').unwrap();
    let newer = place.amended(
        name,
        "A refund names the payment that it gives back.",
        second,
    );
    place.accepted(name, &newer, &ada);
    for (claims, rules) in [
        (vec![&kept, &three[1]], boom::judge::RULES),
        (vec![&kept], 15),
    ] {
        let versions = claims
            .into_iter()
            .map(|claim| {
                let (name, version) = claim.split_once('@').unwrap();
                boom::entry::Named {
                    name: name.to_owned(),
                    version: version.to_owned(),
                }
            })
            .collect();
        let act = boom::entry::Act::Deprecated {
            versions,
            reason: why.to_owned(),
        };
        place.append_by_hand(&persons("ada", act, rules), Some(Path::new(&ada)));
    }
    "ada"
}

/// The example `sends`: chuck accepts an agent's invariant and an agent's
/// narrative, writes a note on the invariant's statement with selected
/// words and a note on a paragraph of the narrative, and sends both with
/// `boom send`; then writes a note on an accepted decision, which stays
/// not yet sent
/// (the-person-sends-the-notes-written-outside-a-round-in-one-act).
fn sends(place: &Place) -> &'static str {
    let chuck = place.made_by("chuck");
    let status = place.proposed(
        "status-read-from-events",
        "A record never holds its status.",
    );
    place.accepted("status-read-from-events", &status, &chuck);
    let story = version(&place.narrative(
        "boom-end-to-end",
        "Boom, end to end",
        super::support::NARRATIVE,
        &[
            "--origin",
            "elaboration:boom/notes-reach-the-work",
            "--provenance",
            "run-1",
        ],
    ));
    place.accepted("boom-end-to-end", &story, &chuck);
    ran(
        place,
        &[
            "note",
            &format!("status-read-from-events@{status}"),
            "--paragraph",
            "0",
            "--selected",
            "its status",
            "Say which record.",
        ],
    );
    place.noted(&format!("boom-end-to-end@{story}"), 2, "Name the claim.");
    let sent = ran(place, &["send"]);
    assert_eq!(sent["notes"].as_array().map(Vec::len), Some(2), "{sent}");
    let cents = place.proposed_decision("amounts-in-cents", "Amounts are kept in cents.");
    place.accepted("amounts-in-cents", &cents, &chuck);
    place.noted(
        &format!("amounts-in-cents@{cents}"),
        0,
        "Say which amounts.",
    );
    "chuck"
}

/// The example `rounds`: ada ends her rounds. She writes two notes on the
/// narrative `boom-end-to-end` and sends it back; an agent proposes its
/// next version, which answers both, and ada accepts it; she drops a
/// ruling with no reason, and sends a ruling back with a reason and no
/// note (a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop).
fn rounds(place: &Place) -> &'static str {
    let ada = place.made();
    let story = version(&place.narrative(
        "boom-end-to-end",
        "Boom, end to end",
        super::support::NARRATIVE,
        &[],
    ));
    let target = format!("boom-end-to-end@{story}");
    let note = |paragraph: u64, words: &str| {
        place.noted(&target, paragraph, words)["note"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let first = note(2, "Name the claim.");
    let second = note(3, "Say what a drive is.");
    ran(place, &["reject", &target, "--send-back", "--key", &ada]);
    let next = version(&place.narrative(
        "boom-end-to-end",
        "Boom, end to end",
        &format!(
            "{}\nA drive is a store with its runner.\n",
            super::support::NARRATIVE
        ),
        &[
            "--amends",
            &story,
            "--answers",
            &format!("{first}=Paragraph 2 names it now."),
            "--answers",
            &format!("{second}=Paragraph 6 says it."),
            "--provenance",
            "run-2",
        ],
    ));
    place.accepted("boom-end-to-end", &next, &ada);
    let money = place.proposed("money-has-currency", "Every amount names its currency.");
    ran(
        place,
        &[
            "reject",
            &format!("money-has-currency@{money}"),
            "--drop",
            "--key",
            &ada,
        ],
    );
    let floats = place.proposed("amounts-are-floats", "Amounts are kept as floats.");
    ran(
        place,
        &[
            "reject",
            &format!("amounts-are-floats@{floats}"),
            "--send-back",
            "--reason",
            "Say why a float rounds.",
            "--key",
            &ada,
        ],
    );
    "ada"
}

/// The example `several-batches`: agents propose for two origins, and ada
/// answers two batches in one entry each time, as the judge writes it. She
/// accepts two rulings of one origin, and sends back a narrative of the
/// other with a ruling of the first, with a note on each. A narrative that
/// includes an invariant, and a ruling, then wait, with a note on each
/// (the-book-and-the-drawer-take-notes-and-send-them,
/// a-round-of-an-origin-ends-when-none-of-its-versions-waits).
fn several_batches(place: &Place) -> &'static str {
    use boom_judge::act::Ending;
    const MONEY: &str = "elaboration:shop/money";
    const STORY: &str = "elaboration:shop/story";
    let ada = place.made();
    let ruling = |name: &str, statement: &str| {
        let args = ["propose", "invariant", name, statement, "--origin", MONEY];
        version(&ran(
            place,
            &[&args[..], &["--provenance", "run-1"]].concat(),
        ))
    };
    let answered = |ending: Ending, batches: &[(&str, &str)]| {
        let written = cloud_written(place, ending, batches, "ada");
        let signature = place
            .keys
            .sign_with(Path::new(&ada), "boom", written.signed.as_bytes());
        place.commit_by_hand(&[boom::entry::Event::of(
            &written.signed,
            Some(&signature),
            &[],
        )]);
    };
    let money = ruling("money-has-currency", "Every amount names its currency.");
    let cents = ruling("amounts-in-cents", "Every amount is kept in cents.");
    answered(
        Ending::Accept,
        &[("money-has-currency", &money), ("amounts-in-cents", &cents)],
    );
    let story = version(&place.narrative(
        "boom-end-to-end",
        "Boom, end to end",
        super::support::NARRATIVE,
        &["--origin", STORY],
    ));
    let floats = ruling("rates-are-floats", "A rate is kept as a float.");
    place.noted(&format!("boom-end-to-end@{story}"), 2, "Name the claim.");
    place.noted(
        &format!("rates-are-floats@{floats}"),
        0,
        "Say why a float rounds.",
    );
    answered(
        Ending::SendBack,
        &[("boom-end-to-end", &story), ("rates-are-floats", &floats)],
    );
    place.proposed(
        "status-read-from-events",
        "A record never holds its status.",
    );
    let records = version(&place.narrative(
        "change-records",
        "Change records",
        super::support::NARRATIVE,
        &["--includes", "status-read-from-events", "--origin", STORY],
    ));
    let refund = ruling(
        "refund-within-payment",
        "A refund never exceeds the payment.",
    );
    place.noted(&format!("change-records@{records}"), 2, "Say which record.");
    place.noted(
        &format!("refund-within-payment@{refund}"),
        0,
        "Say which payment.",
    );
    "ada"
}

/// The correlation id of the elaboration of the example `correlation-ids`.
const RUN: &str = "5e0c3b1f9a2d47c8b6e1d0a4f7c92b35";

/// The example `correlation-ids`: two agents of one elaboration propose an
/// invariant each, one with an intent, and ada accepts the elaboration's
/// batch; a version of another id and one of none wait as rulings, an id of
/// rule set 13 counts for nothing, and the elaboration's next batch waits,
/// with ada's note on its narrative
/// (a-version-carries-the-correlation-id-of-the-place-that-proposed-it).
fn correlation_ids(place: &Place) -> &'static str {
    let ada = super::relationships::two_contexts(place);
    let intent = version(&ran(
        place,
        &[
            "intent",
            "propose",
            "refunds-in-a-day",
            "A person gets a refund within a day.",
            "--key",
            &ada,
        ],
    ));
    let intent = format!("refunds-in-a-day@{intent}");
    let invariant = |id: &str, by: &str, name: &str, statement: &str, extra: &[&str]| {
        let mut args = vec!["propose", "invariant", name, statement];
        args.extend(extra);
        args.extend(["--provenance", by]);
        version(&place.json_under(id, &args))
    };
    invariant(
        RUN,
        "run-1",
        "refund-within-payment",
        "A refund never exceeds the payment.",
        &["--intent", &intent],
    );
    invariant(
        RUN,
        "run-2",
        "refunds-name-an-order",
        "A refund names its order.",
        &[],
    );
    ran(place, &["accept", "--correlation", RUN, "--key", &ada]);
    invariant(
        "Prices, round 2",
        "run-3",
        "prices-in-cents",
        "A price is kept in cents.",
        &[],
    );
    place.proposed("money-has-currency", "Every amount names its currency.");
    let mut early = old_proposal(
        "each-order-has-one-address",
        "Each order has one address.",
        &[],
        13,
    );
    let boom::entry::Act::Proposed { correlation, .. } = &mut early.act else {
        unreachable!("a proposal");
    };
    *correlation = Some(RUN.to_owned());
    place.append_by_hand(&early, None);
    place.json_under(
        RUN,
        &[
            "propose",
            "relationship",
            "checkout-conforms-to-catalog",
            "Checkout takes the words of the catalog as they are.",
            "--pattern",
            "conformist",
            "--upstream",
            "catalog",
            "--downstream",
            "checkout",
            "--provenance",
            "run-2",
        ],
    );
    invariant(
        RUN,
        "run-2",
        "status-read-from-events",
        "A record never holds its status.",
        &[],
    );
    let page = body(place, "refunds.md", super::support::NARRATIVE);
    let story = version(&place.json_under(
        RUN,
        &[
            "propose",
            "narrative",
            "refunds-end-to-end",
            "Refunds, end to end",
            "--body",
            &page,
            "--includes",
            "status-read-from-events",
            "--provenance",
            "run-1",
        ],
    ));
    place.noted(
        &format!("refunds-end-to-end@{story}"),
        2,
        "Say what a refund is.",
    );
    "ada"
}

/// The example `layouts`: an outline whose text is its layout.
fn layouts(place: &Place) -> &'static str {
    let ada = place.made();
    for name in ["till", "stock"] {
        place.repo_added(&ada, name, &format!("https://example.com/{name}.git"));
    }
    for (name, title, binds) in [
        (
            "what-the-shop-sells",
            "What the shop sells",
            &["--system"][..],
        ),
        (
            "how-to-read-this-book",
            "How to read this book",
            &["--system"],
        ),
        (
            "what-the-till-is",
            "What the till is",
            &["--repository", "till"],
        ),
        (
            "selling-a-thing",
            "Selling a thing",
            &["--repository", "till"],
        ),
        ("a-late-page", "A late page", &["--repository", "till"]),
        (
            "counting-the-stock",
            "Counting the stock",
            &["--repository", "stock"],
        ),
    ] {
        let text = "## Every command\n\nWhat it prints.\n";
        version(&place.narrative(name, title, text, binds));
    }
    let held = place.show("how-to-read-this-book")["newest"]["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let held = format!("how-to-read-this-book@{held}");
    // Another program's, whose text names a repository that nobody
    // registered.
    let unknown = "[repositories]\nshelf = { template = \"boom\" }\n";
    let wrong = super::layouts::by_hand(boom::judge::RULES, &[&held], unknown);
    super::layouts::committed(place, &wrong, unknown);
    // An outline of rule set 13, whose body is any text.
    let words = "The book, in words.\n";
    let early = super::layouts::by_hand(13, &[&held], words);
    super::layouts::committed(place, &early, words);
    let first = place.show("the-design-book")["newest"]["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let of_the_first = format!("the-design-book@{first}");
    ran(
        place,
        &[
            "reject",
            &of_the_first,
            "--reason",
            "The book has no headings.",
            "--key",
            &ada,
        ],
    );
    let text = body(
        place,
        "outline.toml",
        r#"template = "house"
instructions = "Name each price."

[repositories]
till = { template = "command-line", instructions = "Show the till." }

[[templates.house.headings]]
title = "Overview"
description = "What it is, and who uses it"

[templates.command-line]
instructions = "Show each command with what it prints."

[[templates.command-line.headings]]
title = "Commands"
description = "What a person types"
sections = ["Every command", "When it says no"]

[[templates.command-line.headings]]
title = "Overview"
description = "What the tool is"

[pages]
Overview = ["what-the-shop-sells", "what-the-till-is"]
Commands = ["selling-a-thing", "counting-the-stock"]
"#,
    );
    let outline = version(&ran(
        place,
        &[
            "propose",
            "outline",
            "the-design-book",
            "The design book",
            "--view",
            "book",
            "--narrative",
            "how-to-read-this-book",
            "--body",
            &text,
            "--amends",
            &first,
            "--provenance",
            "run-1",
        ],
    ));
    place.accepted("the-design-book", &outline, &ada);
    "ada"
}

/// The example `refused`: entries in the form of their events that boom
/// counts for nothing.
fn refused(place: &Place) -> &'static str {
    use boom::entry::{Act, Actor, Entry, Event};
    let ada = place.made();
    // bo, registered with a passkey's key.
    let passkey = place.registered_passkey(&ada, "bo", 3);
    let bo = place.key("bo-security-key", 2);
    let money = place.proposed("money-has-currency", "Every amount names its currency.");
    // An accept by bo, signed by a key that the store does not register.
    place.append_by_hand(
        &persons(
            "bo",
            Act::accepted("money-has-currency", &money),
            boom::judge::RULES,
        ),
        Some(Path::new(&bo)),
    );
    // ada's accept, whose signature is over other bytes and does not
    // verify.
    let mut accept = persons(
        "ada",
        Act::accepted("money-has-currency", &money),
        boom::judge::RULES,
    );
    accept.read = Some(place.opened().reading("ada").unwrap());
    let signed = accept.signed_part();
    let signature = place
        .keys
        .sign_with(Path::new(&ada), "boom", b"another entry's signed part");
    place.commit_by_hand(&[Event::of(&signed, Some(&signature), &[])]);
    // ada's accept of a version that the log does not hold.
    place.append_by_hand(
        &persons(
            "ada",
            Act::accepted("money-has-currency", "000000000000"),
            boom::judge::RULES,
        ),
        Some(Path::new(&ada)),
    );
    // Another tool's entry that links an entry that the log does not hold.
    place.append_by_hand(
        &Entry {
            at: 1_763_424_300,
            rules: boom::judge::RULES,
            read: None,
            actor: Actor::Agent {
                provenance: "sluice host deneb".to_owned(),
            },
            act: Act::Other {
                act: "sluice.landed".to_owned(),
                links: vec!["0".repeat(64)],
                content: r#"{"bolt":"b-12"}"#.to_owned(),
            },
        },
        None,
    );
    // bo's accept of rule set 6, signed by bo's registered passkey with bo
    // present: a passkey's signature comes with rule set 7.
    place.append_by_hand(
        &persons(
            "bo",
            Act::accepted("money-has-currency", &money),
            boom::judge::PASSKEYS - 1,
        ),
        Some(Path::new(&passkey)),
    );
    // ada's add of bo's security key to bo under rule set 7: adding a key
    // comes with rule set 8.
    let bo_key = boom::sign::read_public_key(Path::new(&format!("{bo}.pub"))).unwrap();
    place.append_by_hand(
        &persons(
            "ada",
            Act::KeyAdded {
                person: "bo".to_owned(),
                key: boom::sign::key_line(&bo_key),
            },
            boom::judge::KEYS - 1,
        ),
        Some(Path::new(&ada)),
    );
    "ada"
}

/// The example `passkeys`: ada makes the store and registers bo with a
/// passkey's key, an agent proposes an invariant, and bo accepts it with
/// the passkey's signature
/// (a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key).
fn passkeys(place: &Place) -> &'static str {
    let ada = place.made();
    let bo = place.registered_passkey(&ada, "bo", 2);
    let money = place.proposed("money-has-currency", "Every amount names its currency.");
    place.accepted("money-has-currency", &money, &bo);
    "bo"
}

/// The example `keys`: ada makes the store and registers bo with bo's
/// security key; an agent proposes three invariants; bo accepts the first
/// with the security key; ada adds bo's passkey's key, and bo accepts the
/// second with the passkey; ada removes bo's security key, and bo's accept
/// of the third, signed by the removed security key with bo present and
/// committed by another program, counts for nothing, so the third waits
/// (a-persons-act-counts-only-by-a-key-they-held-at-its-place).
fn keys(place: &Place) -> &'static str {
    use boom::entry::Act;
    let ada = place.made();
    let bo = place.registered(&ada, "bo", 2);
    let passkey = place.passkey("bo-passkey", 3);
    let money = place.proposed("money-has-currency", "Every amount names its currency.");
    let cents = place.proposed("amounts-in-cents", "Every amount is kept in cents.");
    let codes = place.proposed(
        "currency-codes-are-upper-case",
        "A currency's code is written in upper case.",
    );
    place.accepted("money-has-currency", &money, &bo);
    ran(
        place,
        &["key", "add", "bo", &format!("{passkey}.pub"), "--key", &ada],
    );
    place.accepted("amounts-in-cents", &cents, &passkey);
    ran(
        place,
        &["key", "remove", "bo", &format!("{bo}.pub"), "--key", &ada],
    );
    place.append_by_hand(
        &persons(
            "bo",
            Act::accepted("currency-codes-are-upper-case", &codes),
            boom::judge::RULES,
        ),
        Some(Path::new(&bo)),
    );
    "bo"
}

/// The example `relationships`: ada accepts the contexts `catalog`,
/// `checkout`, `core-utils` and `shipping` of `shop` and three terms, and
/// the relationships between the contexts of each form
/// (a-relationship-between-two-contexts-is-a-claim-of-its-own-kind).
fn relationships(place: &Place) -> &'static str {
    use boom::entry::{Act, Actor, Attach, Entry};
    let ada = place.made();
    let agreed = |args: &[&str]| -> String {
        let mut all = args.to_vec();
        all.extend(["--provenance", "run-1"]);
        let version = version(&ran(place, &all));
        place.accepted(args[2], &version, &ada);
        version
    };
    let mut catalog = String::new();
    for (name, statement) in [
        ("catalog", "What the shop sells, and at what price."),
        ("checkout", "What a person buys, and how they pay."),
        ("core-utils", "What each part of the shop counts with."),
        ("shipping", "How an order reaches the person."),
    ] {
        let glob = format!("shop:src/{name}/**");
        let version = agreed(&["propose", "context", name, statement, "--path", &glob]);
        if name == "catalog" {
            catalog = version;
        }
    }
    for (name, meaning) in [
        ("price", "What a thing costs."),
        ("money", "An amount and its currency."),
        ("order-placed", "A person bought what an order names."),
    ] {
        agreed(&["propose", "term", name, meaning, "--repository", "shop"]);
    }
    agreed(&[
        "propose",
        "relationship",
        "checkout-and-core-utils-share-money",
        "Both count money in one way, and change it together.",
        "--pattern",
        "shared_kernel",
        "--between",
        "core-utils",
        "--between",
        "checkout",
        "--term",
        "money=core-utils",
    ]);
    let price = {
        agreed(&[
            "propose",
            "relationship",
            "checkout-takes-the-prices-of-catalog",
            "The catalog gives each price in one published form, and checkout takes it as it is.",
            "--pattern",
            "open_host_service",
            "--upstream",
            "catalog",
            "--upstream-role",
            "published_language",
            "--downstream",
            "checkout",
            "--downstream-role",
            "conformist",
            "--term",
            "price=catalog",
        ]);
        place.last_proposal("checkout-takes-the-prices-of-catalog")
    };
    agreed(&[
        "propose",
        "relationship",
        "catalog-translates-the-orders",
        "The catalog counts what is sold, in words of its own.",
        "--pattern",
        "anticorruption_layer",
        "--upstream",
        "checkout",
        "--downstream",
        "catalog",
        "--term",
        "order-placed=checkout",
    ]);
    // Another program's, which the first of `price` leaves for nothing.
    let mut again = price;
    again.name = "checkout-reads-the-prices".to_owned();
    again.version = again.fingerprint(None);
    let of_shop = || {
        Some(Attach {
            repositories: vec!["shop".to_owned()],
            contexts: Vec::new(),
        })
    };
    place.append_by_hand(
        &Entry {
            at: 1_763_424_400,
            rules: boom::judge::RULES,
            read: None,
            actor: Actor::Agent {
                provenance: "run-2".to_owned(),
            },
            act: Act::Proposed {
                claim: Box::new(again),
                imported: None,
                attach: of_shop(),
                correlation: None,
            },
        },
        None,
    );
    let plans = "Checkout plans what an order holds with shipping, which needs it to send one.";
    let waits = version(&ran(
        place,
        &[
            "propose",
            "relationship",
            "shipping-is-a-customer-of-checkout",
            plans,
            "--pattern",
            "customer_supplier",
            "--upstream",
            "checkout",
            "--downstream",
            "shipping",
            "--provenance",
            "run-1",
        ],
    ));
    // A signed note of rule set 12, which counts for nothing, and is still
    // the last act that ada signed.
    place.append_by_hand(
        &Entry {
            at: 1_763_424_000,
            rules: boom::judge::RELATIONSHIPS,
            read: None,
            actor: Actor::Person("ada".to_owned()),
            act: Act::Noted {
                name: "shipping-is-a-customer-of-checkout".to_owned(),
                version: waits.clone(),
                paragraph: 0,
                fingerprint: boom::sha256_hex(plans.as_bytes())[..12].to_owned(),
                words: "Say who plans it.".to_owned(),
                selected: None,
            },
        },
        Some(Path::new(&ada)),
    );
    agreed(&[
        "propose",
        "context",
        "catalog",
        "What the shop sells, and at what price, today.",
        "--path",
        "shop:src/catalog/**",
        "--amends",
        &catalog,
    ]);
    place.append_by_hand(
        &old_proposal(
            "each-order-has-one-address",
            "Each order has one address.",
            &[],
            11,
        ),
        None,
    );
    place.noted(
        &format!("shipping-is-a-customer-of-checkout@{waits}"),
        0,
        "Say who plans it.",
    );
    "ada"
}

/// The example `context-terms`: ada accepts the contexts `billing` and
/// `checkout` of `shop`, terms of the repository and of each context, and
/// the move of one to `billing`; another move waits, and a term of two
/// contexts counts for nothing
/// (a-term-binds-one-repository,
/// a-contexts-language-is-the-terms-that-bind-it).
fn context_terms(place: &Place) -> &'static str {
    use boom::claim::{Binding, Proposal};
    use boom::entry::{Act, Actor, Attach, Entry};
    let ada = place.made();
    let agreed = |args: &[&str]| -> String {
        let mut all = args.to_vec();
        all.extend(["--provenance", "run-1"]);
        let version = version(&ran(place, &all));
        place.accepted(args[2], &version, &ada);
        version
    };
    let mut contexts = Vec::new();
    for (name, statement, text) in [
        (
            "billing",
            "Billing asks for each payment, and gives money back.",
            "It offers its neighbours:\n\n- the state of each payment\n\nIt leaves to them:\n\n- what an order holds\n",
        ),
        (
            "checkout",
            "Checkout takes a cart to a placed order.",
            "It offers its neighbours:\n\n- each placed order\n\nIt leaves to them:\n\n- how a person pays\n",
        ),
    ] {
        let glob = format!("shop:src/{name}/**");
        let file = body(place, &format!("{name}.md"), text);
        let version = agreed(&[
            "propose", "context", name, statement, "--body", &file, "--path", &glob,
        ]);
        contexts.push(format!("{name}@{version}"));
    }
    let term = |name: &str, meaning: &str, extra: &[&str]| {
        let mut args = vec!["propose", "term", name, meaning];
        args.extend(extra);
        agreed(&args)
    };
    term(
        "order-placed",
        "A person has paid for a cart.",
        &["--context", "checkout"],
    );
    // One word of the repository and of a context.
    term("plan", "The work ahead.", &["--repository", "shop"]);
    term(
        "plan",
        "What a person pays for each month.",
        &["--context", "billing"],
    );
    // A term that moves to its context, and one whose move waits.
    let refund = term("refund", "Money given back.", &["--repository", "shop"]);
    term(
        "refund",
        "Money that billing gives back for an order.",
        &["--amends", &refund, "--context", "billing"],
    );
    let cart = term("cart", "What a person will buy.", &["--repository", "shop"]);
    ran(
        place,
        &[
            "propose",
            "term",
            "cart",
            "What a person will buy, before they pay.",
            "--amends",
            &cart,
            "--context",
            "checkout",
            "--provenance",
            "run-1",
        ],
    );
    place.append_by_hand(
        &Entry {
            at: 1_763_424_400,
            rules: boom::judge::RULES,
            read: None,
            actor: Actor::Agent {
                provenance: "run-2".to_owned(),
            },
            act: Act::Proposed {
                claim: Box::new(Proposal::term(
                    "price",
                    "What a thing costs.",
                    None,
                    None,
                    &Binding::Context("billing".to_owned()),
                    &[],
                )),
                imported: None,
                attach: Some(Attach {
                    repositories: Vec::new(),
                    contexts,
                }),
                correlation: None,
            },
        },
        None,
    );
    place.append_by_hand(
        &old_proposal(
            "each-order-has-one-address",
            "Each order has one address.",
            &[],
            12,
        ),
        None,
    );
    "ada"
}

/// The example `context-map`: ada accepts the contexts `catalog`, of `shop`
/// and `till`, `checkout` and `core-utils`, claims of `shop` and of
/// `checkout` of each kind that each can bind, two relationships and two narratives, and a
/// context and a relationship wait
/// (a-stores-materializers-write-what-a-view-reads).
fn context_map(place: &Place) -> &'static str {
    let ada = place.made();
    let proposed = |args: &[&str]| -> String {
        let mut all = vec!["propose"];
        all.extend(args);
        all.extend(["--provenance", "run-1"]);
        version(&ran(place, &all))
    };
    let agreed = |args: &[&str]| -> String {
        let version = proposed(args);
        place.accepted(args[1], &version, &ada);
        version
    };
    place.repo_added(&ada, "shop", super::support::SHOP_REMOTE);
    agreed(&[
        "context",
        "catalog",
        "What the shop sells, and at what price.",
        "--path",
        "shop:src/catalog/**",
        "--path",
        "till:src/catalog/**",
    ]);
    agreed(&[
        "context",
        "checkout",
        "What a person buys, and how they pay.",
        "--path",
        "shop:src/checkout/**",
    ]);
    agreed(&[
        "context",
        "core-utils",
        "What each part of the shop counts with.",
        "--path",
        "shop:src/core-utils/**",
    ]);
    let decision = place.decision_body();
    let shop = ["--repository", "shop"];
    let of_checkout = ["--context", "checkout"];
    for (claim, bound) in [
        (
            [
                "invariant",
                "each-sale-has-a-receipt",
                "Each sale has a receipt.",
            ],
            shop,
        ),
        (
            [
                "assumption",
                "a-shop-has-one-currency",
                "A shop has one currency.",
            ],
            shop,
        ),
        (["term", "price", "What a thing costs."], shop),
        (
            [
                "invariant",
                "orders-keep-their-price",
                "An order keeps the price that it was placed at.",
            ],
            of_checkout,
        ),
        (
            [
                "assumption",
                "a-person-pays-once",
                "A person pays for an order one time.",
            ],
            of_checkout,
        ),
    ] {
        agreed(&[&claim[..], &bound].concat());
    }
    for (claim, bound) in [
        (
            [
                "decision",
                "receipts-are-printed",
                "The till prints each receipt.",
            ],
            shop,
        ),
        (
            [
                "decision",
                "checkout-asks-for-each-price",
                "Checkout asks the catalog for each price.",
            ],
            of_checkout,
        ),
    ] {
        agreed(&[&claim[..], &bound, &["--body", &decision]].concat());
    }
    agreed(&[
        "relationship",
        "checkout-is-a-customer-of-catalog",
        "The catalog plans its prices with checkout, which needs each to sell.",
        "--pattern",
        "customer_supplier",
        "--upstream",
        "catalog",
        "--downstream",
        "checkout",
        "--term",
        "price=catalog",
        "--source",
        "orders-keep-their-price",
        "--source",
        "checkout-asks-for-each-price",
    ]);
    agreed(&[
        "relationship",
        "checkout-and-core-utils-share-money",
        "Both count money in one way, and change it together.",
        "--pattern",
        "shared_kernel",
        "--between",
        "core-utils",
        "--between",
        "checkout",
    ]);
    let told = |name: &str, title: &str, text: &str, extra: &[&str]| {
        let body = body(place, &format!("{name}.md"), text);
        let head = ["narrative", name, title, "--body", &body];
        agreed(&[&head[..], extra].concat());
    };
    told(
        "how-a-price-reaches-an-order",
        "How a price reaches an order",
        "The catalog gives the price, and the order keeps it.\n",
        &[
            "--includes",
            "checkout-is-a-customer-of-catalog",
            "--includes",
            "orders-keep-their-price",
        ],
    );
    told(
        "what-the-shop-counts-with",
        "What the shop counts with",
        "Each part counts money in one way.\n",
        &["--context", "core-utils"],
    );
    proposed(&[
        "context",
        "shipping",
        "How an order reaches the person.",
        "--path",
        "shop:src/shipping/**",
    ]);
    proposed(&[
        "relationship",
        "shipping-conforms-to-checkout",
        "Shipping takes each order as checkout writes it.",
        "--pattern",
        "conformist",
        "--upstream",
        "checkout",
        "--downstream",
        "shipping",
    ]);
    "ada"
}

/// The signed part of `person`'s act that ends the round on each batch of
/// `batches`, the claim and the version of its head, as the judge writes
/// it for the cloud, at the time of the log's last entry and read up to it.
fn cloud_written(
    place: &Place,
    ending: boom_judge::act::Ending,
    batches: &[(&str, &str)],
    person: &str,
) -> boom_judge::act::Written {
    place
        .opened()
        .read(|db| {
            let (fixed, _) = boom::store::head_entry(db)?;
            let at = boom::store::signed_at(db, fixed)?
                .map(|signed| boom::entry::Entry::parse(&signed).unwrap().at)
                .unwrap_or_default();
            boom_judge::act::written(
                db,
                &boom_judge::act::Asked {
                    ending,
                    batches: batches
                        .iter()
                        .map(|(claim, version)| boom_judge::act::Head::of(*claim, *version))
                        .collect(),
                    person: person.to_owned(),
                    at,
                    fixed,
                    reason: String::new(),
                },
            )
        })
        .unwrap()
}

/// The example `cloud-acts`: ada makes the store and registers bo with a
/// passkey's key; an agent proposes two rulings and a narrative; bo writes
/// a note on the narrative; the cloud writes bo's accept of one ruling,
/// bo's send back of the narrative and bo's drop of the other ruling, each
/// the signed part that the judge writes, signed by bo's passkey as a
/// browser signs, in a `v2.Accepted` or `v2.Rejected` event. ada then
/// proposes a ruling with her key, and the cloud writes ada's accept of
/// it as `v2.Accepted`, which counts for nothing, so the ruling waits on
/// another person, and its acts are ada's send back and drop, by its
/// author. The place's store speaks versions 1 and 2, and the version 2
/// events are committed by hand, as the cloud's typed method writes them
/// (a-members-act-on-a-batch-is-written-by-a-typed-method-under-their-own-permission).
fn cloud_acts(place: &Place) -> &'static str {
    use boom::entry::{Act, Entry, Event};
    use boom_judge::act::Ending;
    let ada = place.made();
    let bo = place.registered_passkey(&ada, "bo", 2);
    let money = place.proposed("money-has-currency", "Every amount names its currency.");
    let cents = place.proposed("amounts-in-cents", "Every amount is kept in cents.");
    let story = version(&place.narrative(
        "money-in-boom",
        "Money in Boom",
        "# Money in Boom\n\nAn amount names its currency and is kept in cents.\n",
        &[],
    ));
    ran(
        place,
        &[
            "note",
            &format!("money-in-boom@{story}"),
            "--paragraph",
            "2",
            "Say which currencies.",
            "--person",
            "bo",
        ],
    );
    for (ending, claim, version, event) in [
        (Ending::Accept, "money-has-currency", &money, "v2.Accepted"),
        (Ending::SendBack, "money-in-boom", &story, "v2.Rejected"),
        (Ending::Drop, "amounts-in-cents", &cents, "v2.Rejected"),
    ] {
        let written = cloud_written(place, ending, &[(claim, version)], "bo");
        let assertion = PasskeyAssertion {
            challenge: Some(written.signed_data.clone()),
            ..PasskeyAssertion::default()
        };
        let signature =
            place
                .keys
                .sign_as_passkey(Path::new(&bo), &assertion, written.signed.as_bytes());
        place.synced_by_hand(&[Event {
            name: event.to_owned(),
            ..Event::of(&written.signed, Some(&signature), &[])
        }]);
    }
    let codes = version(&ran(
        place,
        &[
            "propose",
            "invariant",
            "currency-codes-are-upper-case",
            "A currency's code is written in upper case.",
            "--key",
            &ada,
        ],
    ));
    // The judge writes no accept of a batch that waits on another person,
    // so ada's accept is the entry of her drop with the act of an accept.
    let dropped = cloud_written(
        place,
        Ending::Drop,
        &[("currency-codes-are-upper-case", &codes)],
        "ada",
    );
    let Act::Rejected { versions, .. } = &dropped.entry.act else {
        panic!("a drop is a reject");
    };
    let accept = Entry {
        act: Act::Accepted {
            versions: versions.clone(),
        },
        ..dropped.entry.clone()
    }
    .signed_part();
    let signature = place
        .keys
        .sign_with(Path::new(&ada), "boom", accept.as_bytes());
    place.synced_by_hand(&[Event {
        name: "v2.Accepted".to_owned(),
        ..Event::of(&accept, Some(&signature), &[])
    }]);
    "ada"
}

/// The example `stopped`: an agent proposes `money-has-currency` in ada's
/// store, and the sync brings an answer to an intent as a
/// `v6.IntentAnswered`, which boom does not read, and then an agent's
/// `after-the-stop`, so the tables stop at entry 2
/// (no-event-stops-a-stores-tables).
fn stopped(place: &Place) -> &'static str {
    place.made();
    place.proposed("money-has-currency", "Every amount names its currency.");
    place.stopped_by("v6.IntentAnswered");
    "ada"
}

/// The rule set of the entry that stops the example `stopped-by-rule-set`:
/// one that no boom knows for long, so the example stays as it is.
const UNKNOWN_RULE_SET: u32 = 99;

/// The example `stopped-by-rule-set`: an agent proposes
/// `money-has-currency` in ada's store, and the sync brings an agent's
/// proposal of rule set 99, which boom does not know, and then an agent's
/// `after-the-stop`, so the tables stop at entry 2
/// (each-event-is-critical-unless-its-schema-marks-it-skippable).
fn stopped_by_rule_set(place: &Place) -> &'static str {
    place.made();
    place.proposed("money-has-currency", "Every amount names its currency.");
    place.stopped_by_rule_set(UNKNOWN_RULE_SET);
    "ada"
}

/// The body of the narrative of the example `claims-by-level`.
const SHOP_BODY: &str =
    "# The shop\n\nThe shop keeps one log of its sales: `a-store-keeps-one-log` says so.\n";

/// The example `claims-by-level`: ada makes the store and registers the
/// repositories `shop` and `till`; an agent proposes an invariant and an
/// assumption of the whole system, a decision of both repositories, a
/// term of `shop`, the context `billing` of `shop` and the context
/// `ledger` of both, each with an invariant that binds it, and a narrative
/// of the whole system that includes the system's invariant, which ada
/// accepts; ada writes a note on the decision that no version answers, and
/// an invariant of `till` waits
/// (booms-judge-crate-gives-each-level-with-the-claims-that-bind-it).
fn claims_by_level(place: &Place) -> &'static str {
    let ada = place.made();
    place.repo_added(&ada, "shop", "https://github.com/example/shop");
    place.repo_added(&ada, "till", "https://github.com/example/till");
    let accepted = |name: &str, args: &[&str]| -> String {
        let mut all = vec!["propose"];
        all.extend(args);
        all.extend(["--provenance", "run-1"]);
        let proposed = version(&ran(place, &all));
        place.accepted(name, &proposed, &ada);
        proposed
    };
    accepted(
        "a-store-keeps-one-log",
        &[
            "invariant",
            "a-store-keeps-one-log",
            "A store keeps one log.",
            "--system",
        ],
    );
    accepted(
        "each-sale-has-one-price",
        &[
            "assumption",
            "each-sale-has-one-price",
            "Each sale has one price.",
            "--system",
        ],
    );
    let decision = place.decision_body();
    let prices = accepted(
        "prices-are-shown-with-tax",
        &[
            "decision",
            "prices-are-shown-with-tax",
            "Prices are shown with their tax.",
            "--body",
            &decision,
            "--repository",
            "shop",
            "--repository",
            "till",
        ],
    );
    accepted(
        "basket",
        &[
            "term",
            "basket",
            "The goods that a customer picks before paying.",
            "--repository",
            "shop",
        ],
    );
    accepted(
        "billing",
        &[
            "context",
            "billing",
            "Billing issues the invoices.",
            "--path",
            "shop:src/billing/**",
        ],
    );
    accepted(
        "invoices-never-change",
        &[
            "invariant",
            "invoices-never-change",
            "An invoice never changes once issued.",
            "--context",
            "billing",
        ],
    );
    accepted(
        "ledger",
        &[
            "context",
            "ledger",
            "The ledger keeps the entries of each sale.",
            "--path",
            "shop:src/ledger/**",
            "--path",
            "till:src/ledger/**",
        ],
    );
    accepted(
        "entries-balance",
        &[
            "invariant",
            "entries-balance",
            "The entries of a sale balance.",
            "--context",
            "ledger",
        ],
    );
    let story = version(&place.narrative(
        "the-shop-end-to-end",
        "The shop, end to end",
        SHOP_BODY,
        &["--system", "--includes", "a-store-keeps-one-log"],
    ));
    place.accepted("the-shop-end-to-end", &story, &ada);
    place.noted(
        &format!("prices-are-shown-with-tax@{prices}"),
        0,
        "Say which tax.",
    );
    ran(
        place,
        &[
            "propose",
            "invariant",
            "a-till-prints-each-receipt",
            "A till prints a receipt for each sale.",
            "--repository",
            "till",
            "--provenance",
            "run-1",
        ],
    );
    "ada"
}

/// The body of the example `pages`: a heading, a paragraph that names
/// `status-read-from-events`, an image beside the body, a fenced
/// `mermaid` block, a block quote, a table, a `<script>` block, a list of
/// two items and a paragraph that names `status-read-from-events` again.
const PAGES_BODY: &str = "# Boom's pages

A record never holds its status: `status-read-from-events` says how.

![The parts](parts.svg)

```mermaid
flowchart LR
  agent --> person
```

> A person accepts with a security key.

| who | does |
|---|---|
| agent | proposes |
| person | accepts |

<script>alert(1)</script>

- An agent proposes.
- A person accepts.

So `status-read-from-events` holds for each record.
";

/// The example `pages`: an agent proposes two invariants and the
/// narrative `booms-pages`, whose body is [`PAGES_BODY`] beside its image,
/// and which includes both invariants: the first after its paragraph, the
/// second after the body.
fn pages(place: &Place) -> &'static str {
    place.made();
    for (name, statement) in [
        (
            "status-read-from-events",
            "A record never holds its status.",
        ),
        (
            "persons-sign-their-acts",
            "A person signs each act with a security key.",
        ),
    ] {
        ran(
            place,
            &[
                "propose",
                "invariant",
                name,
                statement,
                "--provenance",
                "run-1",
            ],
        );
    }
    let folder = place.dir.path().join("pages");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("parts.svg"),
        r#"<svg xmlns="http://www.w3.org/2000/svg"><text>agent, person, store</text></svg>"#,
    )
    .unwrap();
    let body = folder.join("booms-pages.md");
    std::fs::write(&body, PAGES_BODY).unwrap();
    let body = super::support::path_arg(&body);
    ran(
        place,
        &[
            "propose",
            "narrative",
            "booms-pages",
            "Boom's pages",
            "--body",
            &body,
            "--includes",
            "status-read-from-events",
            "--includes",
            "persons-sign-their-acts",
            "--provenance",
            "run-1",
        ],
    );
    "ada"
}

/// What none of `examples` holds, each in words: an event of the store
/// schema, an entry of a rule set from 0 to the newest, an entry that
/// counts for nothing, a person's act of rule set 7 or later signed by a
/// passkey that counts, a row of a table of the store, a batch of a shape,
/// a batch whose accept Boom refuses, a closed batch of a shape, a
/// batch that an accept closed and one that a reject closed, a send back
/// that names a note and a drop, a send and a note not yet sent, and on a
/// page a paragraph of each kind, a diagram, an image, a claim after its
/// paragraph and a claim that no paragraph names. The replay alone would
/// not find a table that no example fills.
/// The signed part of an example's event, as JSON.
fn signed_of(event: &Value) -> Value {
    serde_json::from_str(event["args"]["signed"].as_str().unwrap_or("{}")).unwrap_or_default()
}

/// The kind of each claim that an example's events propose, by its name.
fn kinds_of(examples: &[(String, Value)]) -> std::collections::BTreeMap<String, String> {
    examples
        .iter()
        .flat_map(|(_, example)| example["events"].as_array().into_iter().flatten())
        .map(signed_of)
        .filter(|signed| signed["act"] == "proposed")
        .filter_map(|signed| {
            Some((
                signed["claim"]["name"].as_str()?.to_owned(),
                signed["claim"]["kind"].as_str()?.to_owned(),
            ))
        })
        .collect()
}

/// Whether `signed`, the signed part of a note, is on a claim that is not
/// a narrative, by the kinds of `kinds`.
fn on_another_kind(kinds: &std::collections::BTreeMap<String, String>, signed: &Value) -> bool {
    signed["act"] == "noted"
        && signed["name"]
            .as_str()
            .and_then(|name| kinds.get(name))
            .is_some_and(|kind| kind != "narrative")
}

/// The name of the note that `signed`, the signed part of a note, writes.
fn note_named_by(signed: &Value) -> Option<String> {
    let entry = boom::entry::Entry::parse(&signed.to_string()).ok()?;
    let (
        boom::entry::Actor::Person(person),
        boom::entry::Act::Noted {
            name,
            version,
            paragraph,
            words,
            selected,
            ..
        },
    ) = (&entry.actor, &entry.act)
    else {
        return None;
    };
    Some(boom::narrative::note_name(
        name,
        version,
        *paragraph,
        words,
        person,
        selected.as_ref(),
    ))
}

/// A key as an OpenSSH line with no comment, where `key` reads as one.
fn key_line_of(key: &str) -> Option<String> {
    ssh_key::PublicKey::from_openssh(key)
        .ok()
        .map(|key| boom::sign::key_line(&key))
}

/// The numbers of the events of `example` signed by a key after a counted
/// `key_added` entry that added it, and of those signed by a key after a
/// counted `key_removed` entry that removed it, whether they count or not.
fn keys_acts(
    example: &Value,
) -> (
    std::collections::BTreeSet<u64>,
    std::collections::BTreeSet<u64>,
) {
    use std::collections::BTreeSet;
    let counted = counted_of(example);
    let (mut added, mut removed) = (BTreeSet::new(), BTreeSet::new());
    let (mut by_added, mut by_removed) = (BTreeSet::new(), BTreeSet::new());
    for event in example["events"].as_array().into_iter().flatten() {
        let number = event["number"].as_u64().unwrap_or_default();
        let signer = event["args"]["signature"]
            .as_str()
            .and_then(boom::sign::signing_key)
            .map(|key| boom::sign::key_line(&key));
        if let Some(signer) = &signer {
            if added.contains(signer) {
                by_added.insert(number);
            }
            if removed.contains(signer) {
                by_removed.insert(number);
            }
        }
        let signed = signed_of(event);
        if !counted.contains(&number) {
            continue;
        }
        let key = signed["key"].as_str().and_then(key_line_of);
        match (signed["act"].as_str(), key) {
            (Some("key_added"), Some(key)) => {
                added.insert(key);
            }
            (Some("key_removed"), Some(key)) => {
                removed.insert(key);
            }
            _ => {}
        }
    }
    (by_added, by_removed)
}

/// The numbers of the entries of `example` that count.
fn counted_of(example: &Value) -> std::collections::BTreeSet<u64> {
    example["tables"]["judgments"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|judgment| judgment["counted"] == 1)
        .filter_map(|judgment| judgment["seq"].as_u64())
        .collect()
}

/// What the examples' levels hold, read level by level.
#[derive(Default)]
struct Levels {
    /// Whether the whole system gives a claim.
    system: bool,
    /// Whether a repository's level gives a claim.
    repository: bool,
    /// Whether a context's level gives a claim.
    context: bool,
    /// Whether a context is a level under two repositories.
    two_repositories: bool,
    /// The kinds of the claims that the levels give.
    kinds: std::collections::BTreeSet<String>,
    /// Whether one version of a claim is at two levels of an example.
    two_levels: bool,
    /// Whether a level gives a proposed version.
    proposed: bool,
    /// Whether a claim gives a narrative that includes it.
    included: bool,
    /// Whether a claim gives an open note.
    noted: bool,
}

impl Levels {
    /// Reads the `levels` of `example`.
    fn read(&mut self, example: &Value) {
        use std::collections::{BTreeMap, BTreeSet};
        let mut repositories_of: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut levels_of: BTreeMap<(String, String), usize> = BTreeMap::new();
        for level in example["levels"].as_array().into_iter().flatten() {
            let claims: Vec<&Value> = ["accepted", "proposed"]
                .iter()
                .flat_map(|list| level[*list].as_array().into_iter().flatten())
                .collect();
            let held = !claims.is_empty();
            if let Some(context) = level["context"]["name"].as_str() {
                self.context |= held;
                repositories_of
                    .entry(context.to_owned())
                    .or_default()
                    .insert(level["repository"].as_str().unwrap_or_default().to_owned());
            } else if level["repository"].is_string() {
                self.repository |= held;
            } else {
                self.system |= held;
            }
            self.proposed |= level["proposed"]
                .as_array()
                .is_some_and(|proposed| !proposed.is_empty());
            for claim in claims {
                self.kinds
                    .insert(claim["kind"].as_str().unwrap_or_default().to_owned());
                self.included |= claim["narratives"]
                    .as_array()
                    .is_some_and(|narratives| !narratives.is_empty());
                self.noted |= claim["open_notes"].as_u64().is_some_and(|open| open > 0);
                *levels_of
                    .entry((
                        claim["claim"].as_str().unwrap_or_default().to_owned(),
                        claim["version"].as_str().unwrap_or_default().to_owned(),
                    ))
                    .or_default() += 1;
            }
        }
        self.two_repositories |= repositories_of.values().any(|of| of.len() > 1);
        self.two_levels |= levels_of.values().any(|count| *count > 1);
    }

    /// What no example's levels hold, in words.
    fn not_held(&self) -> Vec<String> {
        let mut missing = Vec::new();
        for (held, words) in [
            (self.system, "the whole system with a claim"),
            (self.repository, "a repository with a claim"),
            (self.context, "a context with a claim"),
            (self.two_repositories, "a context of two repositories"),
        ] {
            if !held {
                missing.push(words.to_owned());
            }
        }
        for (kind, words) in [
            ("invariant", "an invariant"),
            ("decision", "a decision"),
            ("assumption", "an assumption"),
            ("term", "a term"),
        ] {
            if !self.kinds.contains(kind) {
                missing.push(format!("{words} at a level"));
            }
        }
        for (held, words) in [
            (self.two_levels, "a claim at two levels"),
            (self.proposed, "a proposed version at a level"),
            (self.included, "a claim that a narrative includes"),
            (self.noted, "a claim with an open note"),
        ] {
            if !held {
                missing.push(words.to_owned());
            }
        }
        missing
    }
}

/// The forms of a relationship that no example holds, in words.
fn relationships_not_held(examples: &[(String, Value)]) -> Vec<String> {
    use boom::relationship::{Parties, Relationship};
    let name_of = |stored: &str| stored.split_once('@').unwrap().0.to_owned();
    let mut held = [false; 6];
    for (_, example) in examples {
        let counted = counted_of(example);
        let rows = |table: &str| {
            example["tables"][table]
                .as_array()
                .cloned()
                .unwrap_or_default()
        };
        let versions = rows("versions");
        let status = |name: &str, version: &str| {
            versions
                .iter()
                .find(|row| row["name"] == name && row["version"] == version)
                .and_then(|row| row["status"].as_str())
                .unwrap_or_default()
                .to_owned()
        };
        // The pair and the terms of each accepted relationship.
        let mut accepted: Vec<(Vec<String>, Vec<String>)> = Vec::new();
        for event in example["events"].as_array().into_iter().flatten() {
            let claim = signed_of(event)["claim"].clone();
            let Ok(relationship) =
                serde_json::from_value::<Relationship>(claim["relationship"].clone())
            else {
                continue;
            };
            let number = event["number"].as_u64().unwrap_or_default();
            if !counted.contains(&number) {
                held[5] |= rows("judgments").iter().any(|row| {
                    row["seq"] == number
                        && row["reason"]
                            .as_str()
                            .is_some_and(|reason| reason.contains("already"))
                });
                continue;
            }
            let name = claim["name"].as_str().unwrap_or_default();
            let version = claim["version"].as_str().unwrap_or_default();
            let status_of = status(name, version);
            if status_of == "proposed" {
                held[2] |= rows("notes")
                    .iter()
                    .any(|note| note["claim"] == name && note["version"] == version);
            }
            if status_of != "accepted" {
                continue;
            }
            match &relationship.parties {
                Parties::Equals(_) => held[0] = true,
                Parties::Sides { upstream, .. } => {
                    held[1] |= upstream.roles.len() == 2 && !relationship.terms.is_empty();
                }
            }
            held[3] |= relationship.contexts().into_iter().any(|stored| {
                let (context, meant) = stored.split_once('@').unwrap();
                status(context, meant) == "superseded"
            });
            accepted.push((
                relationship.pair().into_iter().map(str::to_owned).collect(),
                relationship
                    .terms
                    .iter()
                    .map(|crossing| name_of(&crossing.term))
                    .collect(),
            ));
        }
        held[4] |= accepted.iter().enumerate().any(|(at, (pair, terms))| {
            accepted[..at].iter().any(|(other, others)| {
                pair == other && !terms.is_empty() && !others.is_empty() && terms != others
            })
        });
    }
    [
        "a relationship of two equals",
        "a relationship with two upstream roles and a term that crosses",
        "a relationship that waits with a note on it",
        "a relationship whose context is out of date",
        "two relationships of the same two contexts with a term each",
        "a relationship whose term crosses already",
    ]
    .into_iter()
    .zip(held)
    .filter(|(_, held)| !held)
    .map(|(words, _)| words.to_owned())
    .collect()
}

/// The parts of a term of a context that no example holds, in words.
fn context_terms_not_held(examples: &[(String, Value)]) -> Vec<String> {
    let mut held = [false; 5];
    for (_, example) in examples {
        let rows = |table: &str| {
            example["tables"][table]
                .as_array()
                .cloned()
                .unwrap_or_default()
        };
        let claims = rows("claims");
        let versions = rows("versions");
        let of_context = |row: &Value| {
            row["term"]
                .as_str()
                .is_some_and(|term| term.starts_with("context:"))
        };
        for claim in claims.iter().filter(|claim| of_context(claim)) {
            if claim["standing"].is_null() {
                continue;
            }
            held[0] = true;
            held[1] |= claims.iter().any(|other| {
                other["name"] == claim["name"]
                    && !of_context(other)
                    && other["term"] != ""
                    && !other["standing"].is_null()
            });
        }
        // A version of a context's term whose base is a repository's.
        for version in versions.iter().filter(|version| of_context(version)) {
            let Some(moved) = versions.iter().find(|other| {
                other["name"] == version["name"]
                    && other["version"] == version["base"]
                    && !of_context(other)
                    && other["term"] != ""
            }) else {
                continue;
            };
            held[2] |= version["status"] == "accepted" && moved["status"] == "superseded";
            held[3] |= version["status"] == "proposed" && moved["status"] == "accepted";
        }
        let counted = counted_of(example);
        held[4] |= example["events"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|event| {
                let signed = signed_of(event);
                signed["claim"]["kind"] == "term"
                    && signed["attach"]["contexts"]
                        .as_array()
                        .is_some_and(|contexts| contexts.len() > 1)
                    && !counted.contains(&event["number"].as_u64().unwrap_or_default())
            });
    }
    [
        "an accepted term that binds a context",
        "a word with a term of a repository and a term of a context",
        "an accepted move of a term to a context",
        "a move of a term that waits",
        "a term that binds two contexts",
    ]
    .into_iter()
    .zip(held)
    .filter(|(_, held)| !held)
    .map(|(words, _)| words.to_owned())
    .collect()
}

/// Whether the claim of `signed`, the signed part of a proposal, gives its
/// testing tier and its planning tier.
fn tiers_given(signed: &Value) -> (bool, bool) {
    let claim = &signed["claim"];
    (
        claim["testing_tier"].is_string(),
        claim["planning_tier"].is_string(),
    )
}

/// What the examples hold of a context's tiers.
#[derive(Default)]
struct TiersHeld {
    /// Whether an accepted context gives both tiers.
    both: bool,
    /// Whether a context that counts gives one tier.
    one: bool,
    /// Whether a context that counts gives no tier.
    neither: bool,
    /// Whether a page gives a lighter tier.
    lighter: bool,
    /// Whether a proposal that gives a tier counts for nothing.
    uncounted: bool,
}

impl TiersHeld {
    /// Reads the proposals and the pages of `example`.
    fn read(&mut self, example: &Value) {
        let counted = counted_of(example);
        let accepted = |name: &Value, version: &Value| {
            example["tables"]["versions"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|row| {
                    row["name"] == *name
                        && row["version"] == *version
                        && row["status"] == "accepted"
                })
        };
        for event in example["events"].as_array().into_iter().flatten() {
            let signed = signed_of(event);
            if signed["act"] != "proposed" {
                continue;
            }
            let given = tiers_given(&signed);
            if !counted.contains(&event["number"].as_u64().unwrap_or_default()) {
                self.uncounted |= event["name"] == "v8.Proposed" && given != (false, false);
                continue;
            }
            let claim = &signed["claim"];
            if claim["kind"] != "context" {
                continue;
            }
            match given {
                (true, true) => self.both |= accepted(&claim["name"], &claim["version"]),
                (false, false) => self.neither = true,
                _ => self.one = true,
            }
        }
        for page in example["pages"].as_array().into_iter().flatten() {
            self.lighter |= page["lighter"]
                .as_array()
                .is_some_and(|lighter| !lighter.is_empty());
        }
    }

    /// What no example holds of a context's tiers, in words.
    fn not_held(&self) -> Vec<String> {
        [
            (self.both, "an accepted context that gives both tiers"),
            (self.one, "a context that gives one tier"),
            (self.neither, "a context that gives neither tier"),
            (self.lighter, "a page that gives a lighter tier"),
            (
                self.uncounted,
                "a proposal that gives a tier and counts for nothing",
            ),
        ]
        .into_iter()
        .filter(|(held, _)| !held)
        .map(|(_, words)| words.to_owned())
        .collect()
    }
}

pub fn not_held(examples: &[(String, Value)]) -> Vec<String> {
    use std::collections::BTreeSet;
    let kinds_of_claims = kinds_of(examples);
    let mut events = BTreeSet::new();
    let mut rule_sets = BTreeSet::new();
    let mut tables = BTreeSet::new();
    let mut shapes = BTreeSet::new();
    let mut uncounted = false;
    let mut refused = false;
    let mut closed_shapes = BTreeSet::new();
    let mut closing_acts = BTreeSet::new();
    let mut kinds = BTreeSet::new();
    let mut diagram = false;
    let mut image = false;
    let mut placed = false;
    let mut unnamed = false;
    let mut sent_back = false;
    let mut dropped = false;
    let mut noted_signed = false;
    let mut noted_unsigned = false;
    let mut sent_back_unsigned = false;
    let mut noted_on_another_kind = false;
    let mut noted_on_a_statement = false;
    let mut noted_on_selected_words = false;
    let mut answered_by_another_kind = false;
    let mut sent = false;
    let mut unsent = false;
    let mut batch_noted = false;
    let mut other_noted = false;
    let mut passkey_act = false;
    let mut added_key_act = false;
    let mut removed_key_act = false;
    let mut correlated = false;
    let mut levels = Levels::default();
    let mut tiers = TiersHeld::default();
    let mut intent_states = BTreeSet::new();
    let mut reopened = false;
    let mut superseded_intent = false;
    let mut second_intent = false;
    let mut uncounted_intent = false;
    let mut leaving = false;
    for (_, example) in examples {
        levels.read(example);
        tiers.read(example);
        for row in example["tables"]["intents"]
            .as_array()
            .into_iter()
            .flatten()
        {
            intent_states.insert(row["state"].as_str().unwrap_or_default().to_owned());
        }
        superseded_intent |= example["tables"]["intent_versions"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|row| row["status"] == "superseded");
        second_intent |= example["tables"]["claim_intents"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|row| row["position"] == 1);
        let counted = counted_of(example);
        let (by_added, by_removed) = keys_acts(example);
        added_key_act |= by_added.iter().any(|number| counted.contains(number));
        removed_key_act |= by_removed.iter().any(|number| !counted.contains(number));
        sent |= example["sends"]
            .as_array()
            .is_some_and(|sends| !sends.is_empty());
        unsent |= example["unsent"]
            .as_array()
            .is_some_and(|notes| !notes.is_empty());
        let mut unsigned_notes = BTreeSet::new();
        for event in example["events"].as_array().into_iter().flatten() {
            events.insert(event["name"].as_str().unwrap_or_default().to_owned());
            let signed = signed_of(event);
            rule_sets.insert(signed["rules"].as_u64().unwrap_or(0));
            passkey_act |= signed["rules"]
                .as_u64()
                .is_some_and(|rules| rules >= u64::from(boom::judge::PASSKEYS))
                && event["args"]["signature"]
                    .as_str()
                    .is_some_and(|signature| {
                        boom::sign::form(signature) == boom::sign::Form::Passkey
                    })
                && event["number"]
                    .as_u64()
                    .is_some_and(|number| counted.contains(&number));
            let counts = event["number"]
                .as_u64()
                .is_some_and(|number| counted.contains(&number));
            if counts && signed["act"] == "noted" {
                if event["args"]["signature"].is_string() {
                    noted_signed = true;
                } else if signed["rules"].as_u64() >= Some(u64::from(boom::judge::UNSIGNED_NOTES)) {
                    noted_unsigned = true;
                    unsigned_notes.extend(note_named_by(&signed));
                }
            }
            if signed["act"] == "noted" {
                noted_on_another_kind |= on_another_kind(&kinds_of_claims, &signed);
                noted_on_a_statement |= signed["paragraph"] == 0;
                noted_on_selected_words |= signed["selected"].is_object();
            }
            correlated |=
                counts && signed["act"] == "proposed" && signed["correlation"].is_string();
            if signed["act"] == "proposed" {
                answered_by_another_kind |= signed["claim"]["kind"] != "narrative"
                    && signed["claim"]["answers"]
                        .as_array()
                        .is_some_and(|answers| !answers.is_empty());
            }
            let number = event["number"].as_u64().unwrap_or_default();
            if signed["act"]
                .as_str()
                .is_some_and(|act| boom::intent::ACTS.contains(&act))
            {
                if counted.contains(&number) {
                    reopened |= event["name"] == "v6.IntentReopened";
                } else {
                    uncounted_intent = true;
                }
            }
            if signed["act"] == "rejected" {
                sent_back_unsigned |= counts
                    && signed["round"] == "send_back"
                    && signed["notes"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .any(|note| unsigned_notes.contains(note));
                sent_back |= signed["round"] == "send_back"
                    && signed["notes"]
                        .as_array()
                        .is_some_and(|notes| !notes.is_empty());
                dropped |= signed["round"] == "drop";
            }
        }
        for (table, rows) in example["tables"].as_object().into_iter().flatten() {
            if rows.as_array().is_some_and(|rows| !rows.is_empty()) {
                tables.insert(table.clone());
            }
        }
        for judgment in example["tables"]["judgments"]
            .as_array()
            .into_iter()
            .flatten()
        {
            uncounted |= judgment["counted"] == 0;
        }
        for batch in example["waiting"].as_array().into_iter().flatten() {
            shapes.insert(batch["shape"].as_str().unwrap_or_default().to_owned());
            refused |= !batch["refused"].is_null();
            batch_noted |= batch["notes"]
                .as_array()
                .is_some_and(|notes| !notes.is_empty());
            leaving |= batch["leaves_force"]
                .as_array()
                .is_some_and(|claims| !claims.is_empty());
        }
        for batch in example["closed"].as_array().into_iter().flatten() {
            closed_shapes.insert(batch["shape"].as_str().unwrap_or_default().to_owned());
            closing_acts.insert(batch["act"].as_str().unwrap_or_default().to_owned());
        }
        for page in example["pages"].as_array().into_iter().flatten() {
            for paragraph in page["paragraphs"].as_array().into_iter().flatten() {
                kinds.insert(paragraph["kind"].as_str().unwrap_or_default().to_owned());
                let html = paragraph["html"].as_str().unwrap_or_default();
                diagram |= html.contains(boom_judge::html::DIAGRAM);
                image |= html.contains("<img ");
                placed |= paragraph["claims"]
                    .as_array()
                    .is_some_and(|claims| !claims.is_empty());
            }
            unnamed |= page["unnamed"]
                .as_array()
                .is_some_and(|claims| !claims.is_empty());
            other_noted |= page["others"]
                .as_array()
                .is_some_and(|notes| !notes.is_empty());
        }
    }
    let mut missing = Vec::new();
    for act in ["accept", "reject", "split", "done", "reopen", "cancel"] {
        let held = examples.iter().any(|(_, example)| {
            example["acts"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|given| given["asked"]["intent"].is_string() && given["asked"]["act"] == act)
        });
        if !held {
            missing.push(format!("the act {act} on an intent"));
        }
    }
    for &event in boom::entry::EVENT_NAMES.iter() {
        if !events.contains(event) {
            missing.push(format!("the event {event}"));
        }
    }
    for rules in 0..=u64::from(boom::judge::RULES) {
        if !rule_sets.contains(&rules) {
            missing.push(format!("an entry of rule set {rules}"));
        }
    }
    for state in boom::intent::IntentState::ALL {
        if !intent_states.contains(state.as_str()) {
            missing.push(format!("an intent in the state {}", state.as_str()));
        }
    }
    for (held, words) in [
        (reopened, "a v6.IntentReopened event that counts"),
        (
            superseded_intent,
            "a version of an intent that is superseded",
        ),
        (
            second_intent,
            "a claim's version that names a second intent",
        ),
        (
            uncounted_intent,
            "an entry of an intent that counts for nothing",
        ),
    ] {
        if !held {
            missing.push(words.to_owned());
        }
    }
    if !uncounted {
        missing.push("an entry that counts for nothing".to_owned());
    }
    for table in boom::ledger::table_names() {
        if !tables.contains(table) {
            missing.push(format!("a row of the table {table}"));
        }
    }
    use boom::batch::Shape;
    for shape in [
        Shape::Elaboration,
        Shape::Narrative,
        Shape::Revision,
        Shape::Ruling,
    ] {
        if !shapes.contains(shape.as_str()) {
            missing.push(format!("a batch of the shape {}", shape.as_str()));
        }
    }
    if !refused {
        missing.push("a batch whose accept Boom refuses".to_owned());
    }
    for shape in [
        Shape::Elaboration,
        Shape::Narrative,
        Shape::Revision,
        Shape::Ruling,
    ] {
        if !closed_shapes.contains(shape.as_str()) {
            missing.push(format!("a closed batch of the shape {}", shape.as_str()));
        }
    }
    for (act, words) in [("accepted", "an accept"), ("rejected", "a reject")] {
        if !closing_acts.contains(act) {
            missing.push(format!("a batch that {words} closed"));
        }
    }
    for (held, words) in [
        (sent_back, "a send back that names a note"),
        (dropped, "a drop"),
        (noted_signed, "a note that its person's key signed"),
        (noted_unsigned, "a note with no signature"),
        (
            sent_back_unsigned,
            "a send back that names a note with no signature",
        ),
        (
            noted_on_another_kind,
            "a note on a claim that is not a narrative",
        ),
        (noted_on_a_statement, "a note on a statement"),
        (noted_on_selected_words, "a note that holds selected words"),
        (
            answered_by_another_kind,
            "a version of a claim that is not a narrative that answers a note",
        ),
        (sent, "a send"),
        (unsent, "a note not yet sent"),
        (batch_noted, "a batch that waits with a note"),
        (leaving, "a batch that takes claims out of force"),
        (other_noted, "a page with a note of another version"),
        (passkey_act, "a person's act signed by a passkey"),
        (
            added_key_act,
            "a person's act signed by a key that an owner added",
        ),
        (removed_key_act, "a person's act signed by a removed key"),
        (correlated, "a version with a correlation id"),
    ] {
        if !held {
            missing.push(words.to_owned());
        }
    }
    for kind in [
        "heading", "text", "image", "code", "quote", "table", "html", "item",
    ] {
        if !kinds.contains(kind) {
            missing.push(format!("a paragraph of the kind {kind}"));
        }
    }
    missing.extend(levels.not_held());
    missing.extend(relationships_not_held(examples));
    missing.extend(context_terms_not_held(examples));
    missing.extend(map_not_held(examples));
    missing.extend(tiers.not_held());
    for (held, words) in [
        (diagram, "a diagram"),
        (image, "an image"),
        (placed, "a claim after its paragraph"),
        (unnamed, "a claim that no paragraph names"),
    ] {
        if !held {
            missing.push(words.to_owned());
        }
    }
    missing
}

/// The parts of the context map that no example's tables hold, in words.
fn map_not_held(examples: &[(String, Value)]) -> Vec<String> {
    // Whether a row of `table` in an example is one that `is` takes.
    let holds = |table: &str, is: &dyn Fn(&Value) -> bool| {
        examples.iter().any(|(_, example)| {
            example["tables"][table]
                .as_array()
                .is_some_and(|rows| rows.iter().any(is))
        })
    };
    let counts = |row: &Value, kinds: &[&str]| {
        kinds
            .iter()
            .all(|kind| row[kind].as_u64().is_some_and(|count| count > 0))
    };
    let of_a_context = ["invariants", "decisions", "assumptions"];
    let of_a_repository = ["invariants", "decisions", "assumptions", "terms"];
    let of_two_repositories = |row: &Value| {
        row["repositories"]
            .as_str()
            .and_then(|list| serde_json::from_str::<Vec<String>>(list).ok())
            .is_some_and(|list| list.len() == 2)
    };
    [
        (
            holds("map_repositories", &|row| counts(row, &of_a_repository)),
            "a repository of the map with a count of each kind",
        ),
        (
            holds("map_contexts", &of_two_repositories),
            "a context of the map with two repositories",
        ),
        (
            holds("map_contexts", &|row| counts(row, &of_a_context)),
            "a context of the map with invariants, decisions and assumptions",
        ),
        (
            holds("map_contexts", &|row| counts(row, &["terms"])),
            "a context of the map that counts a term",
        ),
        (
            holds("map_relationships", &|row| row["equals"] == 0),
            "a relationship of the map with an upstream side",
        ),
        (
            holds("map_relationships", &|row| row["equals"] == 1),
            "a relationship of the map between two equals",
        ),
        (
            holds("map_claims", &|row| row["in_narrative"] == 1),
            "a claim behind a relationship that a narrative includes",
        ),
        (
            holds("map_claims", &|row| row["in_narrative"] == 0),
            "a claim behind a relationship that no narrative includes",
        ),
        (
            holds("map_terms", &|_| true),
            "a term that crosses a relationship of the map",
        ),
        (
            holds("map_narratives", &|row| row["kind"] == "context"),
            "a narrative that crosses a context",
        ),
        (
            holds("map_narratives", &|row| row["kind"] == "relationship"),
            "a narrative that crosses a relationship",
        ),
    ]
    .into_iter()
    .filter(|(held, _)| !held)
    .map(|(_, words)| words.to_owned())
    .collect()
}

/// Together, the examples hold each of the twenty-three events that boom
/// reads, an entry of each rule set from 0 to 16, an intent in each of its six states, with
/// a reopen that counts, each of the six acts on an intent as the judge
/// writes it, a superseded version of an intent, a claim's
/// version that names two intents and an entry of an intent that counts
/// for nothing, a person's act signed by a passkey, a
/// person's act that counts signed by a key that an owner added, a
/// person's act signed by a key after its removal, which counts for
/// nothing, an entry that counts for nothing, a row of each
/// table, a batch of each shape, with a refused batch, a closed batch of
/// each shape, with a batch that an accept closed and a batch that a
/// reject closed, a send back that names a note and a drop, a note that its
/// person's key signed, a note with no signature and a send back that names
/// one, each of which counts, a send and a note not yet sent, a batch that waits with a note,
/// a batch that takes claims out of force and a page with a
/// note of another version; a note on a
/// claim that is not a narrative, a note on a statement, a note that
/// holds selected words, and a version of a claim that is not a narrative
/// that answers a note; and pages with a paragraph of each of the
/// eight kinds, a diagram, an image, a claim after its paragraph and a
/// claim that no paragraph names; and levels that hold the whole system,
/// a repository and a context, each with a claim, a context of two
/// repositories, an invariant, a decision, an assumption and a term, a
/// claim at two levels, a proposed version, a claim that a narrative
/// includes and a claim with an open note; a relationship of each form;
/// each part of a term of a context, as [`context_terms_not_held`] names
/// them; each part of the context map, as [`map_not_held`] names them; and
/// what [`TiersHeld`] holds of a context's tiers.
///
/// With each `v2.Rejected` event taken out of every example, the check
/// names the event `v2.Rejected`.
#[test]
fn what_the_examples_hold() {
    assert_eq!(boom::entry::EVENT_NAMES.len(), 24);
    assert_eq!(boom::judge::RULES, 16);
    let mut examples = examples();
    let missing = not_held(&examples);
    assert!(
        missing.is_empty(),
        "no example holds {}",
        missing.join(", ")
    );
    for (_, example) in &mut examples {
        if let Some(events) = example["events"].as_array_mut() {
            events.retain(|event| event["name"] != boom::events::v2::Rejected::NAME);
        }
    }
    assert_eq!(not_held(&examples), ["the event v2.Rejected"]);
}

/// Together, the examples hold a relationship of each form.
#[test]
fn relationships_among_the_examples() {
    assert_eq!(relationships_not_held(&examples()), Vec::<String>::new());
}

/// Together, the examples hold each part of a term of a context.
#[test]
fn terms_of_contexts_among_the_examples() {
    assert_eq!(context_terms_not_held(&examples()), Vec::<String>::new());
}

/// With each accepted term of a context taken out of every example, the
/// check of what the examples hold names a term that binds a context.
#[test]
fn a_term_of_a_context_that_no_example_holds() {
    let mut examples = examples();
    for (_, example) in &mut examples {
        for table in ["claims", "versions"] {
            if let Some(rows) = example["tables"][table].as_array_mut() {
                rows.retain(|row| {
                    let accepted = !row["standing"].is_null() || row["status"] == "accepted";
                    !(accepted
                        && row["term"]
                            .as_str()
                            .is_some_and(|term| term.starts_with("context:")))
                });
            }
        }
    }
    let missing = not_held(&examples);
    assert!(
        missing
            .iter()
            .any(|words| words == "an accepted term that binds a context"),
        "{missing:?}"
    );
}

/// Together, the examples' tables hold each part of the context map. With
/// each row of `map_relationships` of two equals taken out of every
/// example, the check of what the examples hold names a relationship of
/// the map between two equals.
#[test]
fn the_maps_of_the_examples() {
    let mut examples = examples();
    assert_eq!(map_not_held(&examples), Vec::<String>::new());
    for (_, example) in &mut examples {
        if let Some(rows) = example["tables"]["map_relationships"].as_array_mut() {
            rows.retain(|row| row["equals"] != 1);
        }
    }
    assert_eq!(
        not_held(&examples),
        ["a relationship of the map between two equals"]
    );
}

/// With each relationship of two equals taken out of every example, the
/// check of what the examples hold names a relationship of two equals.
#[test]
fn a_form_that_no_example_holds() {
    let mut examples = examples();
    for (_, example) in &mut examples {
        if let Some(events) = example["events"].as_array_mut() {
            events
                .retain(|event| !signed_of(event)["claim"]["relationship"]["contexts"].is_array());
        }
    }
    assert_eq!(not_held(&examples), ["a relationship of two equals"]);
}

/// The example `cloud-acts` holds a member's accept, send back that names
/// a note and drop, as `v2.Accepted` and `v2.Rejected` events signed by
/// bo's passkey, which count, and ada's accept of her own ruling as a
/// `v2.Accepted` event, which counts for nothing: it waits on another
/// person.
#[test]
fn a_members_acts_among_the_examples() {
    let (_, example) = examples()
        .into_iter()
        .find(|(name, _)| name == "cloud-acts")
        .expect("examples/ holds cloud-acts");
    let counted = counted_of(&example);
    let found: Vec<Value> = example["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| {
            event["name"] == boom::events::v2::Accepted::NAME
                || event["name"] == boom::events::v2::Rejected::NAME
        })
        .map(|event| {
            let signed = signed_of(event);
            let number = event["number"].as_u64().unwrap();
            json!({
                "event": event["name"],
                "person": signed["actor"]["person"],
                "round": signed["round"],
                "notes": signed["notes"].as_array().map_or(0, Vec::len),
                "passkey": event["args"]["signature"]
                    .as_str()
                    .is_some_and(|signature| boom::sign::form(signature) == boom::sign::Form::Passkey),
                "counted": counted.contains(&number),
            })
        })
        .collect();
    assert_eq!(
        found,
        [
            json!({"event": "v2.Accepted", "person": "bo", "round": null, "notes": 0, "passkey": true, "counted": true}),
            json!({"event": "v2.Rejected", "person": "bo", "round": "send_back", "notes": 1, "passkey": true, "counted": true}),
            json!({"event": "v2.Rejected", "person": "bo", "round": "drop", "notes": 0, "passkey": true, "counted": true}),
            json!({"event": "v2.Accepted", "person": "ada", "round": null, "notes": 0, "passkey": false, "counted": false}),
        ]
    );
    let last = example["events"].as_array().unwrap().last().unwrap();
    let judgment = example["tables"]["judgments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|judgment| judgment["seq"] == last["number"])
        .unwrap();
    assert!(
        judgment["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("waits on another person")),
        "{judgment}"
    );
}

/// The example `cloud-acts`, whose `accepter` ada proposed the ruling
/// that waits, gives the send back and the drop of its batch, and no
/// accept of it, each with `authors` that say `by_author` true.
#[test]
fn the_acts_of_an_authors_own_batch() {
    let (_, example) = examples()
        .into_iter()
        .find(|(name, _)| name == "cloud-acts")
        .expect("examples/ holds cloud-acts");
    assert_eq!(example["accepter"], "ada");
    let batch = example["waiting"]
        .as_array()
        .unwrap()
        .iter()
        .find(|batch| batch["proposer"] == json!({"person": "ada"}))
        .expect("ada's ruling waits");
    assert!(batch["refused"].is_string(), "{batch}");
    let acts: Vec<&Value> = example["acts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|act| act["asked"]["claim"] == batch["claim"])
        .collect();
    let endings: Vec<&Value> = acts.iter().map(|act| &act["asked"]["act"]).collect();
    assert_eq!(endings, [&json!("send_back"), &json!("drop")]);
    for act in acts {
        assert_eq!(
            act["authors"],
            json!({
                "person": "ada",
                "versions": [{
                    "claim": batch["claim"],
                    "version": batch["version"],
                    "author": {"person": "ada"},
                }],
                "by_author": true,
            }),
            "{act}"
        );
    }
}

/// With each event whose signature is a passkey's taken out of every
/// example, the check of what the examples hold names the event
/// `v2.Rejected`, which only a member's passkey signs in the examples, a
/// person's act signed by a passkey, and the act of the passkey's key
/// that an owner added.
#[test]
fn a_passkeys_signature_that_no_example_holds() {
    let mut examples = examples();
    for (_, example) in &mut examples {
        if let Some(events) = example["events"].as_array_mut() {
            events.retain(|event| {
                event["args"]["signature"].as_str().is_none_or(|signature| {
                    boom::sign::form(signature) != boom::sign::Form::Passkey
                })
            });
        }
    }
    // The one key that an owner added in the examples is a passkey's, so
    // its act goes with the passkeys' signatures.
    assert_eq!(
        not_held(&examples),
        [
            "the event v2.Rejected",
            "a person's act signed by a passkey",
            "a person's act signed by a key that an owner added"
        ]
    );
}

/// With each event signed by a key after a `key_added` entry that added it
/// taken out of every example, the check of what the examples hold names
/// a person's act signed by a key that an owner added.
#[test]
fn an_added_keys_act_that_no_example_holds() {
    let mut examples = examples();
    for (_, example) in &mut examples {
        let (by_added, _) = keys_acts(example);
        if let Some(events) = example["events"].as_array_mut() {
            events
                .retain(|event| !by_added.contains(&event["number"].as_u64().unwrap_or_default()));
        }
    }
    assert_eq!(
        not_held(&examples),
        ["a person's act signed by a key that an owner added"]
    );
}

/// With each event signed by a key after the `key_removed` entry that
/// removed it taken out of every example, the check of what the examples
/// hold names a person's act signed by a removed key.
#[test]
fn a_removed_keys_act_that_no_example_holds() {
    let mut examples = examples();
    for (_, example) in &mut examples {
        let (_, by_removed) = keys_acts(example);
        if let Some(events) = example["events"].as_array_mut() {
            events.retain(|event| {
                !by_removed.contains(&event["number"].as_u64().unwrap_or_default())
            });
        }
    }
    assert_eq!(
        not_held(&examples),
        ["a person's act signed by a removed key"]
    );
}

/// With each level of a context taken out of every example's `levels`, the
/// check of what the examples hold names a context with a claim.
#[test]
fn a_contexts_level_that_no_example_holds() {
    let mut examples = examples();
    for (_, example) in &mut examples {
        if let Some(levels) = example["levels"].as_array_mut() {
            levels.retain(|level| level["context"].is_null());
        }
    }
    let missing = not_held(&examples);
    assert!(
        missing.contains(&"a context with a claim".to_owned()),
        "{missing:?}"
    );
}

/// With each claim kept at the first level that gives it alone, in every
/// example's `levels`, the check of what the examples hold names a claim at
/// two levels.
#[test]
fn a_claim_at_two_levels_that_no_example_holds() {
    let mut examples = examples();
    for (_, example) in &mut examples {
        let mut seen = std::collections::BTreeSet::new();
        for level in example["levels"].as_array_mut().into_iter().flatten() {
            for list in ["accepted", "proposed"] {
                if let Some(claims) = level[list].as_array_mut() {
                    claims.retain(|claim| {
                        seen.insert((claim["claim"].to_string(), claim["version"].to_string()))
                    });
                }
            }
        }
    }
    assert_eq!(not_held(&examples), ["a claim at two levels"]);
}

/// With the rows of the table `notes` taken out of every example, the check
/// of what the examples hold names the table `notes`, and the relationship
/// whose note is one of them.
#[test]
fn a_table_that_no_example_fills() {
    let mut examples = examples();
    for (_, example) in &mut examples {
        example["tables"]["notes"] = Value::Array(Vec::new());
    }
    assert_eq!(
        not_held(&examples),
        [
            "a row of the table notes",
            "a relationship that waits with a note on it"
        ]
    );
}

/// The example `correlation-ids` holds two versions of one id that two
/// agents proposed, the first a `v7.Proposed` with an intent, a version of
/// another id, a `v8.Proposed` of a relationship with an id, a version with
/// none, an entry of rule set 13 whose id counts for nothing, a note on a
/// version of an id, and an elaboration's batch that waits and one that an
/// accept closed.
#[test]
fn correlation_ids_among_the_examples() {
    let (_, example) = examples()
        .into_iter()
        .find(|(name, _)| name == "correlation-ids")
        .expect("examples/ holds correlation-ids");
    let counted = counted_of(&example);
    let of_kind = |of: &dyn Fn(&str, &Value, bool) -> bool| {
        example["events"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|event| {
                let counts = counted.contains(&event["number"].as_u64().unwrap());
                of(event["name"].as_str().unwrap(), &signed_of(event), counts)
            })
            .count()
    };
    let provenance = |signed: &Value| signed["actor"]["agent"]["provenance"].clone();
    assert_eq!(
        of_kind(&|name, signed, counts| {
            name == "v7.Proposed"
                && counts
                && signed["correlation"] == RUN
                && signed["claim"]["intents"]
                    .as_array()
                    .is_some_and(|intents| !intents.is_empty())
                && provenance(signed) == "run-1"
        }),
        1
    );
    assert!(
        of_kind(&|_, signed, counts| {
            counts && signed["correlation"] == RUN && provenance(signed) == "run-2"
        }) >= 1
    );
    assert_eq!(
        of_kind(&|_, signed, counts| {
            counts && signed["correlation"].is_string() && signed["correlation"] != RUN
        }),
        1
    );
    assert_eq!(
        of_kind(&|name, signed, counts| {
            name == "v8.Proposed"
                && counts
                && signed["claim"]["kind"] == "relationship"
                && signed["correlation"].is_string()
        }),
        1
    );
    assert!(
        of_kind(&|_, signed, counts| {
            counts && signed["act"] == "proposed" && signed["correlation"].is_null()
        }) >= 1
    );
    assert_eq!(
        of_kind(&|_, signed, counts| {
            !counts && signed["rules"] == 13 && signed["correlation"].is_string()
        }),
        1
    );
    for list in ["waiting", "closed"] {
        let elaborations: Vec<&Value> = example[list]
            .as_array()
            .unwrap()
            .iter()
            .filter(|batch| batch["shape"] == "elaboration")
            .collect();
        assert_eq!(elaborations.len(), 1, "{list}");
        assert_eq!(elaborations[0]["correlation"], RUN, "{list}");
        if list == "waiting" {
            let notes = elaborations[0]["notes"].as_array().unwrap();
            assert_eq!(notes.len(), 1, "{notes:?}");
            assert_eq!(notes[0]["correlation"], RUN, "{notes:?}");
        }
    }
}

/// With each `correlation` of an entry that counts taken out of every
/// example, the check of what the examples hold names a version with a
/// correlation id.
#[test]
fn correlation_ids_that_no_example_holds() {
    let mut examples = examples();
    for (_, example) in &mut examples {
        let counted = counted_of(example);
        for event in example["events"].as_array_mut().into_iter().flatten() {
            if !counted.contains(&event["number"].as_u64().unwrap()) {
                continue;
            }
            let mut signed = signed_of(event);
            if signed
                .as_object_mut()
                .is_some_and(|signed| signed.remove("correlation").is_some())
            {
                event["args"]["signed"] = json!(signed.to_string());
            }
        }
    }
    assert_eq!(not_held(&examples), ["a version with a correlation id"]);
}

/// With each closed batch of the shape `revision` taken out of every
/// example, the check of what the examples hold names a closed batch of
/// the shape `revision`.
#[test]
fn a_shape_that_no_example_closes() {
    let mut examples = examples();
    for (_, example) in &mut examples {
        if let Some(closed) = example["closed"].as_array_mut() {
            closed.retain(|batch| batch["shape"] != "revision");
        }
    }
    assert_eq!(
        not_held(&examples),
        ["a closed batch of the shape revision"]
    );
}

/// With each `unsent` of every example emptied, the check of what the
/// examples hold names a note not yet sent.
#[test]
fn a_note_not_yet_sent_that_no_example_holds() {
    let mut examples = examples();
    for (_, example) in &mut examples {
        example["unsent"] = Value::Array(Vec::new());
    }
    assert_eq!(not_held(&examples), ["a note not yet sent"]);
}

/// With the `notes` of each batch that waits emptied in every example, the
/// check of what the examples hold names a batch that waits with a note.
#[test]
fn a_waiting_batchs_note_that_no_example_holds() {
    let mut examples = examples();
    for (_, example) in &mut examples {
        for batch in example["waiting"].as_array_mut().into_iter().flatten() {
            batch["notes"] = Value::Array(Vec::new());
        }
    }
    assert_eq!(not_held(&examples), ["a batch that waits with a note"]);
}

/// With the `leaves_force` of each batch that waits emptied in every
/// example, the check of what the examples hold names a batch that takes
/// claims out of force.
#[test]
fn a_list_that_no_example_holds() {
    let mut examples = examples();
    for (_, example) in &mut examples {
        for batch in example["waiting"].as_array_mut().into_iter().flatten() {
            batch["leaves_force"] = Value::Array(Vec::new());
        }
    }
    assert_eq!(
        not_held(&examples),
        ["a batch that takes claims out of force"]
    );
}

/// Together, the examples hold a batch that waits whose `leaves_force`
/// names an invariant and a decision, an accept that counts after which
/// three claims of one version's list are superseded, an accept that
/// counts for nothing whose judgment names the claim that moved on, and a
/// `v1.Proposed` that counts whose `supersedes` is one object.
#[test]
fn supersessions_among_the_examples() {
    let (mut waits, mut retired, mut moved_on, mut older) = (false, false, false, false);
    for (_, example) in &examples() {
        for batch in example["waiting"].as_array().into_iter().flatten() {
            let kinds: Vec<&str> = batch["leaves_force"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|left| left["kind"].as_str())
                .collect();
            waits |= kinds.contains(&"invariant") && kinds.contains(&"decision");
        }
        let counted = counted_of(example);
        let superseded = |claim: &str| {
            example["tables"]["versions"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|row| {
                    claim
                        == format!(
                            "{}@{}",
                            row["name"].as_str().unwrap(),
                            row["version"].as_str().unwrap()
                        )
                        && row["status"] == "superseded"
                })
        };
        // The claims that each version's list names, by the version.
        let mut lists: std::collections::BTreeMap<String, Vec<String>> =
            std::collections::BTreeMap::new();
        for event in example["events"].as_array().into_iter().flatten() {
            let number = event["number"].as_u64().unwrap();
            let signed = signed_of(event);
            let supersedes = &signed["claim"]["supersedes"];
            older |= event["name"] == "v1.Proposed"
                && supersedes.is_object()
                && counted.contains(&number);
            if let Some(list) = supersedes.as_array() {
                lists.insert(
                    signed["claim"]["version"].as_str().unwrap().to_owned(),
                    list.iter()
                        .map(|one| one["claim"].as_str().unwrap().to_owned())
                        .collect(),
                );
            }
            if signed["act"] != "accepted" {
                continue;
            }
            let Some(list) = signed["version"].as_str().and_then(|at| lists.get(at)) else {
                continue;
            };
            if counted.contains(&number) {
                retired |= list.len() == 3 && list.iter().all(|claim| superseded(claim));
            } else {
                let judged = example["tables"]["judgments"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|row| row["seq"] == number)
                    .unwrap();
                let reason = judged["reason"].as_str().unwrap();
                moved_on |= list
                    .iter()
                    .filter_map(|claim| Some((claim, claim.split_once('@')?.0)))
                    .any(|(claim, name)| superseded(claim) && reason.contains(name));
            }
        }
    }
    assert!(
        waits,
        "no batch takes an invariant and a decision out of force"
    );
    assert!(retired, "no accept took three claims out of force");
    assert!(
        moved_on,
        "no accept counts for nothing by a claim that moved on"
    );
    assert!(older, "no v1.Proposed holds one superseded claim");
}

/// Together, the examples hold a deprecation that counts and takes two
/// claims out of force, which keep their accept, and one that counts for
/// nothing, whose claims stay as they were.
#[test]
fn deprecations_among_the_examples() {
    let (mut taken, mut refused) = (false, false);
    for (_, example) in &examples() {
        let counted = counted_of(example);
        for event in example["events"].as_array().into_iter().flatten() {
            let signed = signed_of(event);
            if signed["act"] != "deprecated" {
                continue;
            }
            assert_eq!(event["name"], "v8.Deprecated");
            let rows: Vec<&Value> = signed["versions"]
                .as_array()
                .unwrap()
                .iter()
                .map(|named| {
                    example["tables"]["versions"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|row| {
                            row["name"] == named["name"] && row["version"] == named["version"]
                        })
                        .unwrap()
                })
                .collect();
            if counted.contains(&event["number"].as_u64().unwrap()) {
                assert!(rows
                    .iter()
                    .all(|row| row["status"] == "deprecated" && row["decided_by"] == "ada"));
                taken |= rows.len() == 2;
            } else {
                refused |= rows.iter().all(|row| row["status"] != "deprecated");
            }
        }
    }
    assert!(taken, "no deprecation takes two claims out of force");
    assert!(refused, "no deprecation counts for nothing");
}

/// With the `others` of each page emptied in every example, the check of
/// what the examples hold names a page with a note of another version.
#[test]
fn a_note_of_another_version_that_no_page_holds() {
    let mut examples = examples();
    for (_, example) in &mut examples {
        for page in example["pages"].as_array_mut().into_iter().flatten() {
            page["others"] = Value::Array(Vec::new());
        }
    }
    assert_eq!(
        not_held(&examples),
        ["a page with a note of another version"]
    );
}

/// With each paragraph of the kind `table` taken out of every example's
/// pages, the check of what the examples hold names a paragraph of the
/// kind `table`.
#[test]
fn a_kind_of_paragraph_that_no_page_holds() {
    let mut examples = examples();
    for (_, example) in &mut examples {
        for page in example["pages"].as_array_mut().into_iter().flatten() {
            if let Some(paragraphs) = page["paragraphs"].as_array_mut() {
                paragraphs.retain(|paragraph| paragraph["kind"] != "table");
            }
        }
    }
    assert_eq!(not_held(&examples), ["a paragraph of the kind table"]);
}

/// With each reject that says `send_back` taken out of every example's
/// events, the check of what the examples hold names a send back that
/// names a note.
#[test]
fn a_round_that_no_example_sends_back() {
    let mut examples = examples();
    for (_, example) in &mut examples {
        if let Some(events) = example["events"].as_array_mut() {
            events.retain(|event| {
                let signed: Value =
                    serde_json::from_str(event["args"]["signed"].as_str().unwrap_or("{}"))
                        .unwrap_or_default();
                !(signed["act"] == "rejected" && signed["round"] == "send_back")
            });
        }
    }
    assert_eq!(
        not_held(&examples),
        [
            "a send back that names a note",
            "a send back that names a note with no signature"
        ]
    );
}

/// Of the two notes of the example `relationships`, the signed one of rule
/// set 12 counts for nothing, since a set holds each rule of the sets
/// before it, and the one with no signature counts. The accept that ada
/// signed after the signed note, and which names it as her last signed
/// act, counts.
#[test]
fn a_signed_note_of_rule_set_12_among_the_examples() {
    let (_, example) = examples()
        .into_iter()
        .find(|(name, _)| name == "relationships")
        .expect("examples/ holds relationships");
    let counted = counted_of(&example);
    let events = example["events"].as_array().unwrap();
    let number = |event: &Value| event["number"].as_u64().unwrap();
    let notes: Vec<(u64, bool, bool)> = events
        .iter()
        .filter(|event| signed_of(event)["act"] == "noted")
        .map(|event| {
            (
                signed_of(event)["rules"].as_u64().unwrap(),
                event["args"]["signature"].is_string(),
                counted.contains(&number(event)),
            )
        })
        .collect();
    assert_eq!(notes, [(12, true, false), (13, false, true)]);
    let signed_note = events
        .iter()
        .find(|event| signed_of(event)["act"] == "noted")
        .unwrap();
    let hash = boom::entry::act_hash(signed_note["args"]["signed"].as_str().unwrap());
    let after = events
        .iter()
        .find(|event| signed_of(event)["signers_last_act"] == hash.as_str())
        .expect("an act names the signed note");
    assert_eq!(signed_of(after)["act"], "accepted");
    assert!(counted.contains(&number(after)));
}

/// With each note that has a signature taken out of every example's events,
/// the check of what the examples hold names a note that its person's key
/// signed; with each that has none, a note with no signature and a send
/// back that names one.
#[test]
fn a_form_of_note_that_no_example_holds() {
    for (signature, named) in [
        (true, &["a note that its person's key signed"][..]),
        (
            false,
            &[
                "a note with no signature",
                "a send back that names a note with no signature",
            ],
        ),
    ] {
        let mut examples = examples();
        for (_, example) in &mut examples {
            if let Some(events) = example["events"].as_array_mut() {
                events.retain(|event| {
                    signed_of(event)["act"] != "noted"
                        || event["args"]["signature"].is_string() != signature
                });
            }
        }
        let missing = not_held(&examples);
        for named in named {
            assert!(missing.contains(&(*named).to_owned()), "{missing:?}");
        }
    }
}

/// With each note on a claim that is not a narrative taken out of every
/// example's events, the check of what the examples hold names a note on
/// a claim that is not a narrative.
#[test]
fn a_note_on_a_claim_that_no_example_writes() {
    let mut examples = examples();
    let kinds = kinds_of(&examples);
    for (_, example) in &mut examples {
        if let Some(events) = example["events"].as_array_mut() {
            events.retain(|event| !on_another_kind(&kinds, &signed_of(event)));
        }
    }
    let missing = not_held(&examples);
    assert!(
        missing.contains(&"a note on a claim that is not a narrative".to_owned()),
        "{missing:?}"
    );
}

/// With each note that holds selected words taken out of every example's
/// events, the check of what the examples hold names a note that holds
/// selected words.
#[test]
fn selected_words_that_no_example_holds() {
    let mut examples = examples();
    for (_, example) in &mut examples {
        if let Some(events) = example["events"].as_array_mut() {
            events.retain(|event| {
                let signed = signed_of(event);
                !(signed["act"] == "noted" && signed["selected"].is_object())
            });
        }
    }
    let missing = not_held(&examples);
    assert!(
        missing.contains(&"a note that holds selected words".to_owned()),
        "{missing:?}"
    );
}

// The examples hold each state of an intent

/// Whether the event `name` is one of an intent that boom reads: version
/// 6's, but for its answer, and version 7's answer.
fn of_an_intent(name: &str) -> bool {
    (name.starts_with("v6.") || name == "v7.IntentAnswered")
        && boom::entry::EVENT_NAMES.contains(&name)
}

/// Together, the examples hold a row of `intents` in each of the six
/// states, a `v6.IntentReopened` event that counts, an `intent_versions`
/// row with the status `superseded`, a `claim_intents` row at position 1
/// and an entry of an intent that counts for nothing.
#[test]
fn intents_among_the_examples() {
    let examples = examples();
    let rows = |table: &str| -> Vec<Value> {
        examples
            .iter()
            .flat_map(|(_, example)| {
                example["tables"][table]
                    .as_array()
                    .cloned()
                    .unwrap_or_default()
            })
            .collect()
    };
    let states: std::collections::BTreeSet<String> = rows("intents")
        .iter()
        .map(|row| row["state"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        states,
        [
            "canceled",
            "done",
            "in_progress",
            "proposed",
            "rejected",
            "split"
        ]
        .into_iter()
        .map(str::to_owned)
        .collect()
    );
    assert!(rows("intent_versions")
        .iter()
        .any(|row| row["status"] == "superseded"));
    assert!(rows("claim_intents").iter().any(|row| row["position"] == 1));
    let mut reopened = false;
    let mut uncounted = false;
    for (_, example) in &examples {
        let counted = counted_of(example);
        for event in example["events"].as_array().into_iter().flatten() {
            let number = event["number"].as_u64().unwrap();
            let name = event["name"].as_str().unwrap();
            reopened |= name == "v6.IntentReopened" && counted.contains(&number);
            uncounted |= of_an_intent(name) && !counted.contains(&number);
        }
    }
    assert!(reopened, "no example holds a reopen that counts");
    assert!(
        uncounted,
        "no example holds an entry of an intent that counts for nothing"
    );
    assert!(not_held(&examples).is_empty());
}

/// The example `stopped` holds one event that boom does not read, and
/// `stopped-by-rule-set` one entry of a rule set that boom does not know,
/// each with an entry before it and one after it; the example's tree ends
/// at the entry before it, and `judgments` has no row from it on. No other
/// example holds an event that stops the tables.
#[test]
fn the_examples_that_stop() {
    let unread = |example: &Value| -> Vec<u64> {
        example["events"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|event| {
                let number = event["number"].as_u64().unwrap();
                boom::ledger::stop_at(number, event["name"].as_str().unwrap(), &event["args"])
            })
            .map(|stop| stop.number)
            .collect()
    };
    let mut stops = Vec::new();
    for (name, example) in examples() {
        let unread = unread(&example);
        if unread.is_empty() {
            continue;
        }
        stops.push(name);
        let [stop] = unread[..] else {
            panic!("{unread:?}")
        };
        let last = example["events"].as_array().unwrap().len() as u64;
        assert!(1 < stop && stop < last, "{stop} of {last}");
        let numbers = |table: &str, column: &str| -> Vec<u64> {
            example["tables"][table]
                .as_array()
                .unwrap()
                .iter()
                .map(|row| row[column].as_u64().unwrap())
                .collect()
        };
        let before: Vec<u64> = (1..stop).collect();
        assert_eq!(numbers("tree", "number"), before);
        assert_eq!(numbers("judgments", "seq"), before);
    }
    assert_eq!(stops, ["stopped", "stopped-by-rule-set"]);
}

/// With each row of `intents` in the state `split` taken out of every
/// example, the check of what the examples hold names the state `split`.
#[test]
fn a_state_that_no_example_holds() {
    let mut examples = examples();
    for (_, example) in &mut examples {
        if let Some(rows) = example["tables"]["intents"].as_array_mut() {
            rows.retain(|row| row["state"] != "split");
        }
    }
    let missing = not_held(&examples);
    assert!(
        missing.contains(&"an intent in the state split".to_owned()),
        "{missing:?}"
    );
}

/// With each `v6.IntentCanceled` event taken out of every example, the
/// check of what the examples hold names the event `v6.IntentCanceled`.
#[test]
fn an_intents_event_that_no_example_holds() {
    let mut examples = examples();
    for (_, example) in &mut examples {
        if let Some(events) = example["events"].as_array_mut() {
            events.retain(|event| event["name"] != "v6.IntentCanceled");
        }
    }
    let missing = not_held(&examples);
    assert!(
        missing.contains(&"the event v6.IntentCanceled".to_owned()),
        "{missing:?}"
    );
}

/// The example `starts` holds two accepts that count, each a
/// `v7.IntentAnswered` whose signed part holds one and the same digest, the
/// one of the yes to both, and gives the accept of the intent that waits
/// with what it starts.
#[test]
fn what_a_yes_starts_among_the_examples() {
    let (_, example) = examples()
        .into_iter()
        .find(|(name, _)| name == STARTS)
        .expect("examples/ holds starts");
    let counted = counted_of(&example);
    let accepts: Vec<Value> = example["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["name"] == "v7.IntentAnswered")
        .filter(|event| counted.contains(&event["number"].as_u64().unwrap()))
        .map(signed_of)
        .collect();
    let named: Vec<String> = accepts
        .iter()
        .map(|signed| {
            format!(
                "{}@{}",
                signed["name"].as_str().unwrap(),
                signed["version"].as_str().unwrap()
            )
        })
        .collect();
    assert_eq!(named.len(), 2);
    let digest = started(&named.iter().map(String::as_str).collect::<Vec<_>>());
    for signed in &accepts {
        assert_eq!(signed["answer"], "accept");
        assert_eq!(signed["starts"], digest.as_str());
    }
    let accept = example["acts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|act| act["asked"]["act"] == "accept")
        .expect("an intent waits");
    let signed: Value = serde_json::from_str(accept["signed"].as_str().unwrap()).unwrap();
    assert!(signed["starts"].is_string());
    assert_eq!(signed["starts"], accept["asked"]["starts"]);
}

/// The example `intents` brought into a new store: each intent that the
/// judge reads has the state that its row of `intents` gives, and its
/// claims are the claim versions that the rows of `claim_intents` name
/// for it.
#[test]
fn the_intents_of_the_example() {
    let (_, example) = examples()
        .into_iter()
        .find(|(name, _)| name == "intents")
        .expect("examples/ holds intents");
    let made = replayed(
        "intents",
        example["events"].as_array().unwrap(),
        example["accepter"].as_str().unwrap(),
    );
    let rows = example["tables"]["intents"].as_array().unwrap();
    assert_eq!(made.intents.len(), rows.len());
    for intent in &made.intents {
        let name = intent["name"].as_str().unwrap();
        let row = rows
            .iter()
            .find(|row| row["name"] == name)
            .unwrap_or_else(|| panic!("no row of intents names {name}"));
        assert_eq!(intent["state"], row["state"], "{name}");
        let claims: Vec<(Value, Value, Value)> = intent["claims"]
            .as_array()
            .unwrap()
            .iter()
            .map(|claim| {
                (
                    claim["claim"].clone(),
                    claim["version"].clone(),
                    claim["intent_version"].clone(),
                )
            })
            .collect();
        let named: Vec<(Value, Value, Value)> = example["tables"]["claim_intents"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["intent"] == name)
            .map(|row| {
                (
                    row["name"].clone(),
                    row["version"].clone(),
                    row["intent_version"].clone(),
                )
            })
            .collect();
        assert_eq!(claims, named, "{name}");
    }
    assert!(made
        .intents
        .iter()
        .any(|intent| !intent["claims"].as_array().unwrap().is_empty()));
}

/// The example `intents` brought into a new store: the acts on an intent
/// after entry 0 are its counted entries of an intent, in their order, and
/// their head is its last event.
#[test]
fn the_intent_acts_of_the_example() {
    let (_, example) = examples()
        .into_iter()
        .find(|(name, _)| name == "intents")
        .expect("examples/ holds intents");
    let events = example["events"].as_array().unwrap();
    let made = replayed("intents", events, example["accepter"].as_str().unwrap());
    let counted = counted_of(&example);
    let entries: Vec<u64> = events
        .iter()
        .filter(|event| of_an_intent(event["name"].as_str().unwrap()))
        .map(|event| event["number"].as_u64().unwrap())
        .filter(|number| counted.contains(number))
        .collect();
    let acts: Vec<u64> = made
        .intent_acts
        .iter()
        .map(|act| act["entry"].as_u64().unwrap())
        .collect();
    assert_eq!(acts, entries);
    assert_eq!(
        made.intent_head,
        events.last().unwrap()["number"].as_u64().unwrap()
    );
}

// The examples hold a context's tiers

/// The example `tiers` holds an accepted context with both tiers, one with
/// one and one with neither, the page of a version that waits, whose
/// `lighter` names its one glob, and an uncounted `v8.Proposed` whose
/// claim gives a tier.
#[test]
fn tiers_among_the_examples() {
    let (_, example) = examples()
        .into_iter()
        .find(|(name, _)| name == "tiers")
        .expect("examples/ holds tiers");
    let accepted: std::collections::BTreeMap<String, (bool, bool)> = example["tables"]["versions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["status"] == "accepted")
        .map(|row| {
            let claim: Value = serde_json::from_str(row["proposal"].as_str().unwrap()).unwrap();
            (
                row["name"].as_str().unwrap().to_owned(),
                tiers_given(&json!({ "claim": claim })),
            )
        })
        .collect();
    assert_eq!(accepted["payments"], (true, true));
    assert_eq!(accepted["billing"], (true, false));
    assert_eq!(accepted["search"], (false, false));
    let lighter: Vec<&Value> = example["pages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|page| &page["lighter"])
        .collect();
    assert_eq!(
        lighter,
        [&json!([{
            "tier": "testing_tier",
            "glob": "shop:src/payments/**",
            "from": "critical",
            "to": "standard",
        }])]
    );
    let counted = counted_of(&example);
    let uncounted: Vec<&str> = example["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| !counted.contains(&event["number"].as_u64().unwrap()))
        .map(|event| event["name"].as_str().unwrap())
        .collect();
    assert_eq!(uncounted, ["v8.Proposed"]);
    let mut held = TiersHeld::default();
    held.read(&example);
    assert_eq!(held.not_held(), Vec::<String>::new());
}

/// With the `lighter` of each page emptied, the check of what the examples
/// hold names a page that gives a lighter tier.
#[test]
fn a_lighter_tier_that_no_example_holds() {
    let mut examples = examples();
    for (_, example) in &mut examples {
        for page in example["pages"].as_array_mut().into_iter().flatten() {
            if page.get("lighter").is_some() {
                page["lighter"] = json!([]);
            }
        }
    }
    assert_eq!(not_held(&examples), ["a page that gives a lighter tier"]);
}
