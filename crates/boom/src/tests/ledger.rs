//! The store's LiveStore schema, whose tables are the views: its tables
//! made by its materializers, each the judge's, opened in weir-resident's
//! kit and held to what the judge replays from the same entries.

use std::sync::PoisonError;

use boom::ledger::{self, Logged};
use boom::store;
use serde_json::Value;
use weir_resident::kit::{self, Setup};

use super::support::{self, Place};

/// A log of a case of the tests' support: each event that a store made
/// by commands holds, its name and its arguments.
fn case(place: &Place) -> Vec<(String, Value)> {
    place
        .opened()
        .events()
        .unwrap()
        .into_iter()
        .map(|event| (event.name, event.args))
        .collect()
}

/// The cases: the support's three entries; an accept, an amendment and a
/// reject; a narrative and a note on it; and an accept written by hand
/// with no signature, which counts for nothing.
fn cases() -> Vec<Vec<(String, Value)>> {
    let three = Place::new();
    three.three_entries();

    let decided = Place::new();
    let ada = decided.made();
    let first = decided.proposed("money-has-currency", "Every amount names its currency.");
    decided.accepted("money-has-currency", &first, &ada);
    let second = decided.amended(
        "money-has-currency",
        "Every amount names one currency.",
        &first,
    );
    decided.json(&[
        "reject",
        &format!("money-has-currency@{second}"),
        "--reason",
        "One currency is too few.",
        "--key",
        &ada,
    ]);

    let noted = Place::new();
    noted.made_by("chuck");
    let narrative = noted.narrative(
        "boom-end-to-end",
        "Boom, end to end",
        support::NARRATIVE,
        &[],
    );
    let target = format!("boom-end-to-end@{}", narrative["version"].as_str().unwrap());
    noted.noted(&target, 2, "Say what a claim is.");

    let by_hand = Place::new();
    by_hand.made();
    let version = by_hand.proposed("money-has-currency", "Every amount names its currency.");
    by_hand.append_by_hand(
        &support::accept_entry("ada", "money-has-currency", &version),
        None,
    );

    [three, decided, noted, by_hand].iter().map(case).collect()
}

/// The state that `state` holds, as words: its first owner, its persons,
/// its claims, its notes and its counted acts.
fn words(state: &boom::judge::State) -> String {
    format!(
        "{:?}\n{:?}\n{:?}\n{:?}\n{:?}",
        state.first_owner, state.persons, state.claims, state.notes, state.acts
    )
}

#[test]
fn each_table_is_what_the_judge_replays() {
    for events in cases() {
        let (held, rows, logged) = kit::run(Setup::default(), |kit| async move {
            let store = kit.store(ledger::schema(), ledger::SPOKEN).await;
            let inputs = events
                .iter()
                .map(|(name, args)| ledger::raw(name, args.clone()).unwrap())
                .collect();
            store.commit(inputs).await.unwrap();
            let leader = store.leader().unwrap();
            let db = leader.db().lock().unwrap_or_else(PoisonError::into_inner);
            let conn = boom::db::Sqlite(db.state_conn());
            let held = words(&store::load_state(&conn).unwrap());
            let rows: Vec<Vec<Value>> = ledger::table_names()
                .into_iter()
                .map(|table| ledger::rows_of(&conn, table).unwrap())
                .collect();
            let mut statement = db
                .eventlog_conn()
                .prepare(
                    "SELECT seqNumGlobal, parentSeqNumGlobal, name, argsJson, clientId, \
                     sessionId FROM eventlog ORDER BY seqNumGlobal",
                )
                .unwrap();
            let logged: Vec<Logged> = statement
                .query_map([], |row| {
                    Ok(Logged {
                        number: row.get::<_, i64>(0)? as u64,
                        parent: row.get::<_, i64>(1)? as u64,
                        name: row.get(2)?,
                        args: serde_json::from_str(&row.get::<_, String>(3)?).unwrap(),
                        client: row.get(4)?,
                        session: row.get(5)?,
                    })
                })
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
            (held, rows, logged)
        });
        // The judge's replay of the same entries, reading each body the
        // events carry.
        let read: Vec<boom::entry::Event> = logged
            .iter()
            .map(|event| boom::entry::Event::read(&event.name, &event.args).unwrap())
            .collect();
        let bodies: std::collections::BTreeMap<String, Vec<u8>> = read
            .iter()
            .flat_map(|event| event.blobs.iter())
            .map(|blob| (blob.fingerprint.clone(), blob.bytes.clone()))
            .collect();
        // The tree's heads that the signed acts name, as the store's tree
        // gives them.
        let at = ledger::table_names()
            .iter()
            .position(|table| *table == "tree")
            .unwrap();
        let heads = rows[at]
            .iter()
            .map(|row| {
                (
                    row[0].as_u64().unwrap(),
                    row[2].as_str().unwrap().to_owned(),
                )
            })
            .chain([(0, boom::tree::EMPTY.to_owned())])
            .collect();
        let seeded = boom::judge::State {
            heads,
            ..boom::judge::State::default()
        };
        let (replayed, judgments) = boom::judge::replay_from(
            seeded,
            read.iter().zip(&logged).map(|(event, logged)| {
                (
                    logged.number,
                    event.signed.as_str(),
                    event.signature.as_deref(),
                )
            }),
            |state, entry| {
                if let boom::entry::Act::Proposed { claim, .. } = &entry.act {
                    if let Some(text) = claim
                        .body
                        .as_ref()
                        .and_then(|body| bodies.get(body))
                        .and_then(|bytes| String::from_utf8(bytes.clone()).ok())
                    {
                        state.paragraphs.insert(
                            claim.body.clone().unwrap(),
                            boom::narrative::fingerprints(&text),
                        );
                    }
                }
            },
        );
        assert_eq!(held, words(&replayed));
        let judged: Vec<Value> = judgments
            .iter()
            .map(|(seq, judgment)| {
                Value::Array(vec![
                    (*seq).into(),
                    i64::from(judgment.counted).into(),
                    judgment.reason.clone().into(),
                ])
            })
            .collect();
        let at = ledger::table_names()
            .iter()
            .position(|table| *table == "judgments")
            .unwrap();
        assert_eq!(rows[at], judged);
        // And each table is the one the same materializers make in memory.
        let again = ledger::replay(&logged).unwrap();
        for (table, held) in ledger::table_names().into_iter().zip(&rows) {
            assert_eq!(held, &ledger::rows_of(&again, table).unwrap(), "{table}");
        }
    }
}
