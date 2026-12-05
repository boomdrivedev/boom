//! boom verify: the tree checked, the whole log replayed, and each table
//! built again where it differs from the replay, each one named
//! (record-store, "boom verify checks the log and rebuilds the views";
//! command-line, "Verify answered as JSON").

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
