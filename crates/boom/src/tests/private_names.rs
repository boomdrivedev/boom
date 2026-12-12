//! The drive's private list: an owner adds a name and removes one, each
//! by a signed act of rule set 9, no answer of boom gives a name of it,
//! and boom refuses a version that holds one
//! (boom-refuses-a-version-that-names-a-private-name,
//! public-design-names-no-client).

use std::path::Path;

use super::support;

use serde_json::json;
use support::Place;

/// An owner's add of `name` to the drive's private list, or its removal,
/// by `actor` under rule set `rules`, naming no read:
/// [`Place::append_by_hand`] gives it the read that boom would.
fn private_name_act(actor: &str, added: bool, name: &str, rules: u32) -> boom::entry::Entry {
    let name = name.to_owned();
    boom::entry::Entry {
        at: 1_763_424_600,
        rules,
        read: None,
        actor: boom::entry::Actor::Person(actor.to_owned()),
        act: if added {
            boom::entry::Act::PrivateNameAdded { name }
        } else {
            boom::entry::Act::PrivateNameRemoved { name }
        },
    }
}

/// The names that the drive's private list holds, read from the store's
/// tables.
fn listed(place: &Place) -> Vec<String> {
    let state = place
        .opened()
        .state_for(&boom::store::Scope::default())
        .unwrap();
    state
        .private_list()
        .into_iter()
        .map(str::to_owned)
        .collect()
}

/// The rows of the table `table` of the store's tables of this shape.
fn rows(place: &Place, table: &str) -> Vec<serde_json::Value> {
    boom::ledger::rows_of(&place.sqlite(), table).unwrap()
}

// The drive's private list is a table

/// ada, an owner, adds `Example Client` and `Pat Example`, entries 2 and
/// 3, and removes `Pat Example`, entry 4, each committed as another
/// program would: `private_names` holds a row for each, and a full replay
/// of the log gives the same list.
#[test]
fn a_table_of_the_list() {
    let place = Place::new();
    let ada = place.made();
    let ada_key = Some(Path::new(&ada));
    let rules = boom::judge::RULES;
    place.append_by_hand(
        &private_name_act("ada", true, "Example Client", rules),
        ada_key,
    );
    place.append_by_hand(
        &private_name_act("ada", true, "Pat Example", rules),
        ada_key,
    );
    place.append_by_hand(
        &private_name_act("ada", false, "Pat Example", rules),
        ada_key,
    );
    let log = place.log();
    assert!(log.iter().all(|entry| entry["counted"] == true), "{log:?}");
    assert_eq!(
        rows(&place, "private_names"),
        [
            json!(["example client", 2, null]),
            json!(["pat example", 3, 4])
        ]
    );
    assert_eq!(listed(&place), ["example client"]);
    let verified = place.json(&["verify"]);
    assert_eq!(verified["rebuilt"], json!([]), "{verified}");
    assert_eq!(verified["tree"], "holds");
}

/// Tables that a boom made whose tables had no `private_names` are built
/// again from the whole log once ada's add of `Example Client` reaches
/// the store from another machine.
#[test]
fn a_table_of_the_list_built_again() {
    let place = Place::new();
    let ada = place.made();
    let mut entry = private_name_act("ada", true, "Example Client", boom::judge::RULES);
    entry.read = Some(place.opened().reading("ada").unwrap());
    let signed = entry.signed_part();
    let signature = place
        .keys
        .sign_with(Path::new(&ada), "boom", signed.as_bytes());
    place
        .sqlite()
        .execute_batch("DROP TABLE private_names;")
        .unwrap();
    place.older_form();
    place.synced_by_hand(&[boom::entry::Event::of(&signed, Some(&signature), &[])]);
    assert_eq!(
        rows(&place, "private_names"),
        [json!(["example client", 2, null])]
    );
    assert_eq!(listed(&place), ["example client"]);
}
