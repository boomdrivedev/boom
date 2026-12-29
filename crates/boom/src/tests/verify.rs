//! boom verify: the tree checked, the whole log replayed, and each table
//! built again where it differs from the replay, each one named, and its
//! answer given as JSON too.

use super::support;

use serde_json::json;
use support::Place;

#[test]
fn verify_answered_as_json_on_a_new_store() {
    let place = Place::new();
    place.made();
    let head = place.head();
    let outcome = place.run(&["verify", "--json"]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stdout.lines().count(), 1, "{outcome:?}");
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["format"], "boom-verify/2");
    assert_eq!(answer["head"], head);
    assert_eq!(answer["head"]["number"], 1);
    assert_eq!(answer["tree"], "holds");
    assert_eq!(answer["rebuilt"], json!([]));
}

#[test]
fn nothing_differs_where_the_tables_were_kept_in_step() {
    let place = Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    place.accepted("money-has-currency", &version, &ada);
    place.proposed(
        "refund-within-payment",
        "A refund never exceeds the payment.",
    );
    let rows = place.rows();
    let answer = place.json(&["verify"]);
    assert_eq!(answer["rebuilt"], json!([]));
    assert_eq!(answer["tree"], "holds");
    assert_eq!(answer["head"], place.head());
    assert_eq!(answer["head"]["number"], 4);
    assert_eq!(place.rows(), rows, "verify commits nothing");
    let words = place.run(&["verify"]);
    assert_eq!(words.code, 0, "{words:?}");
    assert!(
        words.stdout.contains("The tree holds, to entry 4"),
        "{words:?}"
    );
    assert!(words.stdout.contains("No table differed"), "{words:?}");
}

#[test]
fn tables_dropped_are_built_again_and_named() {
    let place = Place::new();
    place.three_entries();
    place
        .sqlite()
        .execute_batch("DROP TABLE persons; DROP TABLE judgments;")
        .unwrap();
    let answer = place.json(&["verify"]);
    assert_eq!(answer["rebuilt"], json!(["persons", "judgments"]));
    assert_eq!(place.json(&["verify"])["rebuilt"], json!([]));
}

#[test]
fn a_table_edited_by_hand_is_built_again() {
    let place = Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    place.accepted("money-has-currency", &version, &ada);
    place
        .sqlite()
        .execute(
            "UPDATE versions SET statement = 'Forged.' WHERE name = 'money-has-currency'",
            [],
        )
        .unwrap();
    let answer = place.json(&["verify"]);
    assert_eq!(answer["rebuilt"], json!(["versions"]));
    let shown = place.show(&format!("money-has-currency@{version}"));
    assert_eq!(shown["statement"], "Every amount names its currency.");
}

#[test]
fn an_older_entry_changed_is_found_and_nothing_written() {
    let place = Place::new();
    place.three_entries();
    place.alter_event(2, "its currency", "any currency");
    let rows = place.rows();
    let outcome = place.run(&["verify"]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert!(
        outcome.stderr.contains("is altered: entry 2 "),
        "{outcome:?}"
    );
    assert!(outcome.stdout.is_empty(), "{outcome:?}");
    assert_eq!(place.rows(), rows);
}

/// An entry changed and the tables lost: the tables are built again from
/// the changed log, tree and all, and the head that a later signed act
/// names finds the change
/// (boom-verify-checks-the-head-that-each-signed-act-names).
#[test]
fn an_entry_changed_and_the_tables_lost_is_found() {
    let place = Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    place.proposed(
        "refund-within-payment",
        "A refund never exceeds the payment.",
    );
    place.accepted("money-has-currency", &version, &ada);
    place.alter_event(2, "its currency", "any currency");
    place.tables_deleted();
    let rows = place.rows();
    let outcome = place.run(&["verify"]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert!(
        outcome
            .stderr
            .contains("is altered: entry 4, signed by ada, read the log up to entry 3 "),
        "{outcome:?}"
    );
    assert!(outcome.stdout.is_empty(), "{outcome:?}");
    assert_eq!(place.rows(), rows);
}

/// The tables lost from a log that no one changed: the heads that the
/// signed acts name hold, and `boom verify` passes.
#[test]
fn the_tables_lost_from_a_log_unchanged() {
    let place = Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    place.accepted("money-has-currency", &version, &ada);
    place.tables_deleted();
    let verified = place.json(&["verify"]);
    assert_eq!(verified["format"], "boom-verify/2");
    assert_eq!(place.status("money-has-currency", &version), "accepted");
}

/// The batches' rows are for a reader that runs no judge: a row that
/// another program changed changes no answer of boom, and boom verify
/// builds it again.
#[test]
fn no_command_reads_the_batches_rows() {
    let place = Place::new();
    place.made();
    let statement = "Every amount names its currency.";
    place.proposed("money-has-currency", statement);
    let title = || -> String {
        place
            .sqlite()
            .query_row("SELECT title FROM waiting_batches", [], |row| row.get(0))
            .unwrap()
    };
    let before = place.json(&["accept", "--waiting"]);
    assert_eq!(before["batches"][0]["title"], statement);
    place
        .sqlite()
        .execute("UPDATE waiting_batches SET title = 'Forged.'", [])
        .unwrap();
    assert_eq!(title(), "Forged.");
    assert_eq!(place.json(&["accept", "--waiting"]), before);
    let answer = place.json(&["verify"]);
    assert_eq!(answer["rebuilt"], json!(["waiting_batches"]));
    assert_eq!(title(), statement);
}

/// The context map's rows are for a reader that runs no judge: a row that
/// another program changed changes no answer of boom, and boom verify
/// builds it again.
#[test]
fn no_command_reads_the_maps_rows() {
    let place = Place::new();
    let ada = place.made();
    let statement = "What the shop sells.";
    let answer = place.json(&[
        "propose",
        "context",
        "catalog",
        statement,
        "--path",
        "shop:src/catalog/**",
        "--provenance",
        "run-1",
    ]);
    place.accepted("catalog", answer["version"].as_str().unwrap(), &ada);
    let row = || -> String {
        place
            .sqlite()
            .query_row(
                "SELECT statement FROM map_contexts WHERE context = 'catalog'",
                [],
                |row| row.get(0),
            )
            .unwrap()
    };
    let before = place.json(&["show", "catalog"]);
    assert_eq!(row(), statement);
    place
        .sqlite()
        .execute("UPDATE map_contexts SET statement = 'Forged.'", [])
        .unwrap();
    assert_eq!(row(), "Forged.");
    assert_eq!(place.json(&["show", "catalog"]), before);
    let answer = place.json(&["verify"]);
    assert_eq!(answer["rebuilt"], json!(["map_contexts"]));
    assert_eq!(row(), statement);
}

/// The rows of the book's pages are for a reader that runs no judge: a
/// paragraph's row that another program changed changes nothing on the
/// page that `boom page` serves, and boom verify builds it again.
#[test]
fn no_command_reads_the_pages_rows() {
    let place = Place::new();
    place.made();
    let words = "Boom keeps claims.";
    place.narrative(
        "boom-end-to-end",
        "Boom, end to end",
        super::support::NARRATIVE,
        &[],
    );
    let page = || -> String {
        let context = boom::page::Context {
            base: "/t".to_owned(),
            person: Some("ada".to_owned()),
            ..boom::page::Context::default()
        };
        place
            .opened()
            .read(|db| boom::page::narrative_page(db, "boom-end-to-end", None, &context))
            .unwrap()
    };
    let html = || -> String {
        place
            .sqlite()
            .query_row(
                "SELECT html FROM page_paragraphs WHERE number = 2",
                [],
                |row| row.get(0),
            )
            .unwrap()
    };
    let (before, written) = (page(), html());
    assert!(before.contains(words), "{before}");
    assert!(written.contains(words), "{written}");
    let edited = place
        .sqlite()
        .execute(
            "UPDATE page_paragraphs SET html = '<p>Forged.</p>' WHERE number = 2",
            [],
        )
        .unwrap();
    assert_eq!(edited, 1);
    assert_eq!(html(), "<p>Forged.</p>");
    assert_eq!(page(), before);
    let answer = place.json(&["verify"]);
    assert_eq!(answer["rebuilt"], json!(["page_paragraphs"]));
    assert_eq!(html(), written);
}

/// Each event of the place's log, each column of it that boom reads, as the
/// file holds it.
fn log_as_held(place: &Place) -> Vec<(i64, i64, [String; 4])> {
    let log = place.eventlog();
    let mut statement = log
        .prepare(
            "SELECT seqNumGlobal, parentSeqNumGlobal, name, argsJson, clientId, sessionId \
             FROM eventlog ORDER BY seqNumGlobal",
        )
        .unwrap();
    statement
        .query_map([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                [row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?],
            ))
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

/// Each table's rows of the place's store, as its file holds them.
fn tables(place: &Place) -> Vec<(String, Vec<serde_json::Value>)> {
    let db = place.sqlite();
    boom::ledger::TABLES
        .iter()
        .map(|table| {
            let rows = boom::ledger::rows_of(&db, &table.name).unwrap();
            (table.name.clone(), rows)
        })
        .collect()
}

/// A store with an accepted claim and one that waits, whose table of
/// versions another program then edits.
fn edited(place: &Place) {
    let ada = place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    place.accepted("money-has-currency", &version, &ada);
    place.proposed(
        "refund-within-payment",
        "A refund never exceeds the payment.",
    );
    place
        .sqlite()
        .execute(
            "UPDATE versions SET statement = 'Forged.' WHERE name = 'money-has-currency'",
            [],
        )
        .unwrap();
}

/// `boom verify` that ends once it took the tables away and before it opened
/// the store loses nothing: the next command builds them from the log.
#[test]
fn a_verify_that_stops_in_the_middle_loses_nothing() {
    let place = Place::new();
    edited(&place);
    let log = log_as_held(&place);
    let mut store = place.opened();
    let ended = store
        .verify_then(|| Err(boom::Failure::not_run("the test ends it here")))
        .unwrap_err();
    assert!(
        matches!(&ended, boom::Failure::NotRun(why) if why == "the test ends it here"),
        "{ended:?}"
    );
    drop(store);
    assert!(place.state_files().is_empty(), "{:?}", place.state_files());

    let query = place.json(&["query", "--repository", "shop"]);
    let claims = query["claims"].as_array().unwrap();
    assert_eq!(claims.len(), 1, "{query}");
    assert_eq!(claims[0]["name"], "money-has-currency", "{query}");
    assert_eq!(claims[0]["statement"], "Every amount names its currency.");
    assert_eq!(log_as_held(&place), log);
    assert_eq!(place.json(&["verify"])["rebuilt"], json!([]));
}

/// Where the log does not hold, `boom verify` takes no table away, though
/// one differs.
#[test]
fn a_changed_entry_leaves_the_tables_as_they_were() {
    let place = Place::new();
    edited(&place);
    place.alter_event(2, "its currency", "any currency");
    let (before, files) = (tables(&place), place.state_files());
    let outcome = place.run(&["verify"]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert!(
        outcome.stderr.contains("is altered: entry 2 "),
        "{outcome:?}"
    );
    assert_eq!(tables(&place), before);
    assert_eq!(place.state_files(), files);
}

#[test]
fn the_log_is_the_same_after_the_tables_are_built_again() {
    let place = Place::new();
    edited(&place);
    let log = log_as_held(&place);
    assert_eq!(place.json(&["verify"])["rebuilt"], json!(["versions"]));
    assert_eq!(log_as_held(&place), log);
    let replayed = boom::ledger::replay(&place.opened().events().unwrap()).unwrap();
    for (table, rows) in tables(&place) {
        assert_eq!(
            rows,
            boom::ledger::rows_of(&replayed, &table).unwrap(),
            "{table}"
        );
    }
}
