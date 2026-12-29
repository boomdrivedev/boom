//! The design book, search and what waits on a person, each a table of
//! the store, each held to what a replay of the whole log computes.

use super::support;

use boom::ledger;
use serde_json::{json, Value};
use support::{Place, NARRATIVE};

/// The rows of the store's table `table`.
fn rows(place: &Place, table: &str) -> Vec<Value> {
    ledger::rows_of(&place.sqlite(), table).unwrap()
}

/// Each of the three tables is what the same materializers make from a
/// replay of the whole log, and the book is what the judge's state of a
/// replay computes.
fn each_table_is_the_replays(place: &Place) {
    let events = place.opened().events().unwrap();
    let replayed = ledger::replay(&events).unwrap();
    for table in ["book", "search", "waiting"] {
        assert_eq!(
            rows(place, table),
            ledger::rows_of(&replayed, table).unwrap(),
            "{table}"
        );
    }
    let state = boom::store::load_state(&replayed).unwrap();
    assert_eq!(
        boom::view::kept(&place.sqlite()).unwrap(),
        boom::view::book(&state, None)
    );
}

#[test]
fn the_book_read_from_its_table() {
    let place = Place::new();
    let ada = place.made();
    let mut held = Vec::new();
    for name in ["the-drives-log", "boom-end-to-end"] {
        let answer = place.narrative(name, &format!("The narrative {name}"), NARRATIVE, &[]);
        let version = answer["version"].as_str().unwrap().to_owned();
        place.accepted(name, &version, &ada);
        held.push(name);
    }
    let outline = place.json(&[
        "propose",
        "outline",
        "boomdrive-design-book",
        "The design book of Boomdrive",
        "--view",
        "book",
        "--narrative",
        "boom-end-to-end",
        "--narrative",
        "the-drives-log",
        "--provenance",
        "run-1",
    ]);
    let version = outline["version"].as_str().unwrap().to_owned();
    place.accepted("boomdrive-design-book", &version, &ada);
    // Each row by its name, with the place that the outline gives it.
    let book = rows(&place, "book");
    let placed: Vec<(&str, &serde_json::Value)> = book
        .iter()
        .map(|row| (row[0].as_str().unwrap(), &row[4]))
        .collect();
    assert_eq!(
        placed,
        [
            ("boom-end-to-end", &json!(0)),
            ("boomdrive-design-book", &json!(null)),
            ("the-drives-log", &json!(1)),
        ]
    );
    let shown = place.show("boomdrive-design-book");
    let events = place.opened().events().unwrap();
    let state = boom::store::load_state(&ledger::replay(&events).unwrap()).unwrap();
    assert_eq!(
        shown["book"],
        json!(boom::view::book(&state, Some("boomdrive-design-book")))
    );
    each_table_is_the_replays(&place);
    // `boom show <outline>` reads the book from its table.
    let edited = place
        .sqlite()
        .execute(
            "UPDATE book SET title = 'A title edited in the table' WHERE name = 'the-drives-log'",
            [],
        )
        .unwrap();
    assert_eq!(edited, 1);
    let shown = place.show("boomdrive-design-book");
    assert!(
        shown["book"]
            .to_string()
            .contains("A title edited in the table"),
        "{shown}"
    );
    place.json(&["verify"]);
    each_table_is_the_replays(&place);
}

#[test]
fn search_reads_its_table() {
    let place = Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    assert_eq!(rows(&place, "search"), Vec::<Value>::new());
    place.accepted("money-has-currency", &version, &ada);
    let search = rows(&place, "search");
    assert_eq!(search.len(), 1);
    assert_eq!(search[0][0], "money-has-currency");
    assert_eq!(search[0][4], "Every amount names its currency.");
    let found = place.json(&["search", "currency", "--all"]);
    assert_eq!(found["claims"][0]["name"], "money-has-currency");
    // The search reads its words from the table.
    place
        .sqlite()
        .execute(
            "UPDATE search SET statement = 'Every amount names its unit.'",
            [],
        )
        .unwrap();
    let found = place.json(&["search", "unit", "--all"]);
    assert_eq!(found["claims"][0]["name"], "money-has-currency");
    place.json(&["verify"]);
    each_table_is_the_replays(&place);
}

#[test]
fn what_waits() {
    let place = Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    let waiting = rows(&place, "waiting");
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0][0], "money-has-currency");
    assert_eq!(waiting[0][2], version.as_str());
    assert_eq!(
        waiting[0][3],
        json!({"agent": {"provenance": "run-1"}}).to_string()
    );
    assert_eq!(waiting[0][4], 2);
    each_table_is_the_replays(&place);
    // `boom accept --waiting` makes its batches from the table.
    let batches = |place: &Place| place.json(&["accept", "--waiting"])["batches"].clone();
    assert_eq!(batches(&place).as_array().unwrap().len(), 1);
    place.sqlite().execute("DELETE FROM waiting", []).unwrap();
    assert_eq!(batches(&place), json!([]));
    place.json(&["verify"]);
    assert_eq!(batches(&place).as_array().unwrap().len(), 1);
    each_table_is_the_replays(&place);
    place.accepted("money-has-currency", &version, &ada);
    assert_eq!(rows(&place, "waiting"), Vec::<Value>::new());
    each_table_is_the_replays(&place);
}
